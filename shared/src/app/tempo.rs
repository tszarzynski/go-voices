//! The keyboard's own tempo, the panel's, brought to the app's Tempo (D-71).
//!
//! Synced rates (LFOs and delays set to note values) follow only the
//! panel's tempo, which a write doesn't set; pressing its tempo buttons over
//! MIDI does, a bpm a press. So the app reads the panel's tempo, presses
//! the difference and reads it again, till it's there. One target, the
//! tempo last aimed at: whatever sets the app's Tempo (a preset recalled,
//! the Tempo knob, Undo) moves it, and a run under way turns to it at its
//! next answer instead of starting over.
//!
//! An effect's note values follow neither tempo: the keyboard plays them at
//! a fixed 120 (heard, 16 December 2026). So the app writes each as a time
//! or rate at its own Tempo, and writes them again when it moves (D-72).

use alloc::vec::Vec;
use core::time::Duration;

use crux_core::Command;

use super::{Effect, Event, Model, send};
use crate::{
    go_keys,
    mfx::{Param, Slot},
    part::{Control, Unit},
};

/// Where the keyboard's tempo is being brought.
#[derive(Debug, Default)]
pub struct PanelTempo {
    /// The tempo last aimed at.
    aimed: Option<i16>,
    /// A preset was recalled: its tempo is aimed at, even the one aimed
    /// at last or the default, as the panel may have moved since.
    again: bool,
    /// The read out, by number: its answer drives the next presses.
    asked: Option<u32>,
    /// The last read's number.
    reads: u32,
    /// What the panel read before the last presses, to tell if they moved it.
    before: Option<i16>,
    /// Rounds of presses in a row that didn't move it.
    stuck: u8,
    /// The tempo effects' note values were last written at; none, not yet
    /// since a keyboard connected (each effect then writes all of itself).
    effects: Option<i16>,
}

/// Rounds of presses that leave the tempo where it was before the app
/// gives up on a target: the keyboard isn't taking them.
const MOST_STUCK: u8 = 2;

/// How long a read's answer is waited for, past the time its presses take
/// to go: then it's taken as lost, and the next tempo asked reads again.
const WAIT: Duration = Duration::from_secs(3);

/// Aims at the preset recalled's tempo, whatever was aimed at before.
pub(super) const fn recalled(model: &mut Model) {
    model.panel_tempo.again = true;
}

/// A keyboard connected or let go: nothing's out, and what was aimed at is
/// aimed at again (if the app set it).
pub(super) fn reset(model: &mut Model) {
    let again = model.panel_tempo.aimed.is_some();
    model.panel_tempo = PanelTempo {
        again,
        reads: model.panel_tempo.reads,
        ..PanelTempo::default()
    };
}

/// After every event: if the app's Tempo isn't what the keyboard was last
/// brought to, it's aimed at. Not the default left alone since launch (the
/// keyboard keeps its own). The P-6's tempo, while it leads, is the app's:
/// held to whole numbers and moved at bar lines (`loops::held_tempo`), so
/// the keyboard's follows it without chasing its drift.
pub(super) fn follow(model: &mut Model) -> Command<Effect, Event> {
    let tempo = model.value(Control::Tempo);
    let set = model.panel_tempo.again
        || model.panel_tempo.aimed.is_some()
        || model.touched.contains(&Control::Tempo)
        || tempo != model.default_value(Control::Tempo);
    let wanted =
        !core::mem::take(&mut model.panel_tempo.again) && model.panel_tempo.aimed == Some(tempo);
    if !set || wanted || model.keyboards().next().is_none() {
        return Command::done();
    }
    let panel = &mut model.panel_tempo;
    panel.aimed = Some(tempo);
    panel.stuck = 0;
    panel.before = None;
    if panel.asked.is_some() {
        // The run under way turns to it at its answer.
        return Command::done();
    }
    ask(model, Vec::new())
}

/// After every event: if the app's Tempo has moved since the effects' note
/// values were written, each is written again at the new one (D-72): only
/// those settings, so the effects play on. An effect written whole takes
/// the Tempo it's written at too (`outgoing::effect_unit`).
pub(super) fn effects_follow(model: &mut Model) -> Command<Effect, Event> {
    let tempo = model.value(Control::Tempo);
    let was = model.panel_tempo.effects.replace(tempo);
    if was.is_none_or(|was| was == tempo) || model.keyboards().next().is_none() {
        return Command::done();
    }
    let bytes: Vec<u8> = Unit::ALL
        .into_iter()
        .filter_map(|unit| {
            let kind = model.effect(unit)?;
            let value = |param: &Param| model.value(Control::EffectSetting(unit, Slot(param.slot)));
            let parameters = kind.parameters(value, tempo);
            Some(go_keys::effect_times(
                unit,
                &parameters,
                kind.on_notes(value),
            ))
        })
        .flatten()
        .collect();
    if bytes.is_empty() {
        return Command::done();
    }
    send(model, &bytes)
}

/// Sends `presses`, then a read of the panel's tempo, and waits for it.
fn ask(model: &mut Model, mut bytes: Vec<u8>) -> Command<Effect, Event> {
    let panel = &mut model.panel_tempo;
    panel.reads = panel.reads.wrapping_add(1);
    let read = panel.reads;
    panel.asked = Some(read);
    let presses = u32::try_from(bytes.len() / go_keys::tempo_press(true).len()).unwrap_or(u32::MAX);
    bytes.extend(go_keys::read_panel_tempo());
    let (timer, _) =
        crux_time::clock::Time::notify_after(WAIT + super::outgoing::GAP.saturating_mul(presses));
    send(model, &bytes).and(timer.then_send(move |_| Event::PanelTempoLost(read)))
}

/// The panel's tempo read `now`: there, done; else the difference pressed,
/// and read again.
pub(super) fn answered(model: &mut Model, now: i16) -> Command<Effect, Event> {
    let panel = &mut model.panel_tempo;
    if panel.asked.take().is_none() {
        return Command::done();
    }
    let Some(aimed) = panel.aimed else {
        return Command::done();
    };
    if now == aimed {
        return Command::done();
    }
    if panel.before == Some(now) {
        panel.stuck += 1;
        if panel.stuck >= MOST_STUCK {
            return Command::done();
        }
    } else {
        panel.stuck = 0;
    }
    panel.before = Some(now);
    let press = go_keys::tempo_press(aimed > now);
    let bytes = press.repeat(usize::from((aimed - now).unsigned_abs()));
    ask(model, bytes)
}

/// The read numbered `read` wasn't answered in time: lost, so the next
/// tempo aimed at reads again.
pub(super) fn lost(model: &mut Model, read: u32) -> Command<Effect, Event> {
    if model.panel_tempo.asked == Some(read) {
        model.panel_tempo.asked = None;
    }
    Command::done()
}
