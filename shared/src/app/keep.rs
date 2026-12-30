//! Keeping what changed: each change noted for Undo and the settings
//! written, a little after a run of changes.

use core::time::Duration;

use super::*;

/// How long after the last of a run of changes the settings are written: a
/// knob turned is written once, when it stops, not on every step.
pub const SAVE_DELAY: Duration = Duration::from_millis(500);

/// Keeps the settings (once they've been read), noting whether the preset
/// loaded has changed. They're written [`SAVE_DELAY`] after the last
/// change of a run, or at [`Event::SaveNow`].
pub(super) fn keep(model: &mut Model) -> Command<Effect, Event> {
    // Whose each is (D-76): the person's are sounds, never drafts; only
    // the app's carry a kind and a draft. Checked at every change kept,
    // so every test, the random runs too, holds to it.
    debug_assert!(
        model.presets.iter().all(|preset| preset.id.mine().is_some()
            && preset.kind == settings::Kind::Sound
            && !preset.draft),
        "one of the person's presets marked as the app's"
    );
    debug_assert!(
        model
            .app_presets
            .iter()
            .all(|preset| preset.id.app().is_some()),
        "one of the app's presets listed as the person's"
    );
    let setup = settings::setup(model);
    model.note_preset_edited(&setup);
    let kept = undo::kept(model, setup);
    if undo::is_step(model, &kept) {
        let cause = model.cause;
        model.history.note(kept, cause);
    } else {
        model.history.settle(kept);
    }
    if model.stored != Stored::Read {
        return Command::done();
    }
    // Each change waits anew: only the last one's wait writes.
    model.save_waiting = true;
    model.changes_kept = model.changes_kept.wrapping_add(1);
    let n = model.changes_kept;
    let (timer, _) = crux_time::clock::Time::notify_after(SAVE_DELAY);
    timer.then_send(move |_| Event::SaveDue(n))
}

/// Writes the settings kept, if a change waits to be.
pub(super) fn save_now(model: &mut Model) -> Command<Effect, Event> {
    if !core::mem::take(&mut model.save_waiting) || model.stored != Stored::Read {
        return Command::done();
    }
    let settings = settings::snapshot(model);
    // None if they can't be written: what's kept stays.
    crate::schema::save_reusing(&settings, &mut model.presets_written)
        .map_or_else(Command::done, |json| {
            settings::keep(crate::schema::KEY, json).build()
        })
}
