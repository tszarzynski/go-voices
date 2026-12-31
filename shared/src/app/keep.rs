//! Keeping what changed: each change noted for Undo and the settings
//! written, a little after a run of changes.

use core::time::Duration;

use super::*;

/// How long after the last of a run of changes the settings are written: a
/// knob turned is written once, when it stops, not on every step.
pub const SAVE_DELAY: Duration = Duration::from_millis(500);

/// How long after the first of a run of changes the settings are written
/// at the latest, however long the run goes on (the Looper recording, a
/// long sweep): what a quit loses is at most this.
pub const SAVE_AT_LATEST: Duration = Duration::from_secs(2);

/// Keeps the settings (once they've been read), noting whether the preset
/// loaded has changed. They're written [`SAVE_DELAY`] after the last
/// change of a run, [`SAVE_AT_LATEST`] after its first, or at
/// [`Event::SaveNow`].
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
    // Each change waits anew, the last one's wait cleared: only the
    // last one's writes. The run's first sets the latest it's written.
    model.changes_kept = model.changes_kept.wrapping_add(1);
    let n = model.changes_kept;
    if let Some(wait) = model.save_wait.take() {
        wait.clear();
    }
    let (timer, wait) = crux_time::clock::Time::notify_after(SAVE_DELAY);
    model.save_wait = Some(wait);
    let due = timer.then_send(move |_| Event::SaveDue(n));
    if core::mem::replace(&mut model.save_waiting, true) {
        return due;
    }
    model.run_from = n;
    let (latest, _) = crux_time::clock::Time::notify_after(SAVE_AT_LATEST);
    due.and(latest.then_send(move |_| Event::SaveLatest(n)))
}

/// How long without a press ends a run of nudges (↑ or ↓ on a knob) as
/// one step: what follows is a step of its own (31 Dec 2026, "A step
/// per pause").
pub const NUDGE_PAUSE: Duration = Duration::from_secs(1);

/// A nudge was the last change: the run ends after [`NUDGE_PAUSE`]
/// without another change, the last nudge's pause cleared.
pub(super) fn nudged(model: &mut Model) -> Command<Effect, Event> {
    if let Some(wait) = model.nudge_wait.take() {
        wait.clear();
    }
    let at = model.changes_kept;
    let (timer, wait) = crux_time::clock::Time::notify_after(NUDGE_PAUSE);
    model.nudge_wait = Some(wait);
    timer.then_send(move |_| Event::NudgePaused(at))
}

/// Writes the settings kept, if a change waits to be.
pub(super) fn save_now(model: &mut Model) -> Command<Effect, Event> {
    if !core::mem::take(&mut model.save_waiting) || model.stored != Stored::Read {
        return Command::done();
    }
    settings::save(&settings::snapshot(model))
}
