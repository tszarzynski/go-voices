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
    mfx::Param,
    part::{Control, Unit},
};

/// Where the keyboard's tempo is being brought.
#[derive(Debug, Default)]
pub struct PanelTempo {
    /// The keyboard's tempo is the app's to set: a preset recalled, or the
    /// Tempo set or loaded off the default. Till then the keyboard keeps
    /// its own; from then on, every keyboard that connects is brought to it.
    owned: bool,
    /// The tempo last aimed at, on the keyboard connected now; none since
    /// it connected, or since a preset was recalled (the panel may have
    /// moved since, so it's read afresh).
    aimed: Option<i16>,
    /// Reads sent, the last one's number: its answer drives the next
    /// presses.
    reads: u32,
    /// Answers heard. They come back in the order the reads went, so the
    /// one that makes this `reads` is the last read's, and any before it
    /// are older (D-71).
    heard: u32,
    /// The last read asked again, unanswered in time, in a row.
    retries: u8,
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
/// to go: then it's read again, as it may wait behind a long recall.
const WAIT: Duration = Duration::from_secs(3);

/// Reads asked again with no answer before the app gives up on a target
/// (till the Tempo next moves): the keyboard isn't answering.
const MOST_RETRIES: u8 = 3;

/// Aims at the preset recalled's tempo, whatever was aimed at before.
pub(super) const fn recalled(model: &mut Model) {
    model.panel_tempo.owned = true;
    model.panel_tempo.aimed = None;
}

/// A keyboard connected or let go: nothing's out or aimed at, so the
/// app's tempo is aimed at afresh (if it's the app's to set).
pub(super) fn reset(model: &mut Model) {
    let PanelTempo { owned, reads, .. } = model.panel_tempo;
    model.panel_tempo = PanelTempo {
        owned,
        reads,
        heard: reads,
        ..PanelTempo::default()
    };
}

impl PanelTempo {
    /// Whether a read is out, its answer still to come.
    const fn reading(&self) -> bool {
        self.heard != self.reads
    }

    /// Aims at `tempo`, afresh. Whether to read the panel now: not while a
    /// read is out, as the run under way turns to it at its answer.
    const fn aim(&mut self, tempo: i16) -> bool {
        self.aimed = Some(tempo);
        self.stuck = 0;
        self.before = None;
        self.retries = 0;
        !self.reading()
    }

    /// The panel's tempo read `now`: the presses to send before reading it
    /// again (up if more than none, down if fewer), or none if it's there,
    /// not asked for, an older read's, or stuck.
    fn answered(&mut self, now: i16) -> Option<i16> {
        if !self.reading() {
            // Not asked for, or after the app gave up on it.
            return None;
        }
        self.heard = self.heard.wrapping_add(1);
        if self.reading() {
            // An older read's: what the panel was before presses still out.
            return None;
        }
        self.retries = 0;
        let aimed = self.aimed.filter(|&aimed| aimed != now)?;
        if self.before == Some(now) {
            self.stuck += 1;
            if self.stuck >= MOST_STUCK {
                return None;
            }
        } else {
            self.stuck = 0;
        }
        self.before = Some(now);
        Some(aimed - now)
    }

    /// The read numbered `read` wasn't answered in time: whether to read
    /// again. Not if it isn't the last or is answered; after
    /// [`MOST_RETRIES`], given up, any answer still to come ignored.
    const fn lost(&mut self, read: u32) -> bool {
        if read != self.reads || !self.reading() {
            return false;
        }
        self.retries += 1;
        if self.retries > MOST_RETRIES {
            self.heard = self.reads;
            self.retries = 0;
            return false;
        }
        true
    }
}

/// After every event: if the app's Tempo is its to set and isn't what the
/// keyboard connected was last brought to, it's aimed at. Not the default
/// left alone since launch (the keyboard keeps its own). While the P-6 leads, its tempo as passed on
/// at the last bar line (`Model::keyboard_tempo`), so the keyboard's
/// follows it without chasing its drift.
pub(super) fn follow(model: &mut Model) -> Command<Effect, Event> {
    let tempo = model.keyboard_tempo();
    model.panel_tempo.owned |=
        model.touched.contains(&Control::Tempo) || tempo != model.default_value(Control::Tempo);
    let panel = &model.panel_tempo;
    if !panel.owned || panel.aimed == Some(tempo) || model.keyboards().next().is_none() {
        return Command::done();
    }
    if model.panel_tempo.aim(tempo) {
        ask(model, 0)
    } else {
        Command::done()
    }
}

/// After every event: if the app's Tempo has moved since the effects' note
/// values were written, each is written again at the new one (D-72): only
/// those settings, so the effects play on. An effect written whole takes
/// the Tempo it's written at too (`outgoing::effect_unit`). Not while a
/// recall is held back by the pace.
pub(super) fn effects_follow(model: &mut Model) -> Command<Effect, Event> {
    if model.sound_pace.everything {
        // A recall held back: the keyboard's effects may still be another
        // preset's types, where these settings mean something else. It
        // writes them whole, at the Tempo, when it goes.
        return Command::done();
    }
    let tempo = model.keyboard_tempo();
    let was = model.panel_tempo.effects.replace(tempo);
    if was.is_none_or(|was| was == tempo) || model.keyboards().next().is_none() {
        return Command::done();
    }
    let bytes: Vec<u8> = Unit::ALL
        .into_iter()
        .filter_map(|unit| {
            let kind = model.effect(unit)?;
            let value = |param: &Param| model.value(Control::EffectSetting(unit, param.slot));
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

/// Sends `presses` (up if more than none, down if fewer), then a read of
/// the panel's tempo, and waits for it.
fn ask(model: &mut Model, presses: i16) -> Command<Effect, Event> {
    let panel = &mut model.panel_tempo;
    panel.reads = panel.reads.wrapping_add(1);
    let read = panel.reads;
    let count = presses.unsigned_abs();
    let mut bytes = go_keys::tempo_press(presses > 0).repeat(usize::from(count));
    bytes.extend(go_keys::read_panel_tempo());
    let (timer, _) = crux_time::clock::Time::notify_after(
        WAIT + super::outgoing::GAP.saturating_mul(u32::from(count)),
    );
    send(model, &bytes).and(timer.then_send(move |_| Event::PanelTempoLost(read)))
}

/// The panel's tempo read `now`: there, done; else the difference pressed,
/// and read again.
pub(super) fn answered(model: &mut Model, now: i16) -> Command<Effect, Event> {
    model
        .panel_tempo
        .answered(now)
        .map_or_else(Command::done, |presses| ask(model, presses))
}

/// The read numbered `read` wasn't answered in time. If it's the last one
/// and still out, it's read again (its answer may be late, behind a long
/// recall); after [`MOST_RETRIES`] the app gives up till the Tempo moves,
/// and any answer still to come is ignored.
pub(super) fn lost(model: &mut Model, read: u32) -> Command<Effect, Event> {
    if model.panel_tempo.lost(read) {
        ask(model, 0)
    } else {
        Command::done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Aimed at `tempo`, with a read out.
    fn asked(tempo: i16) -> PanelTempo {
        let mut panel = PanelTempo::default();
        assert!(panel.aim(tempo));
        panel.reads += 1;
        panel
    }

    #[test]
    fn the_difference_is_pressed_till_the_panel_is_there() {
        let mut panel = asked(100);
        assert_eq!(panel.answered(90), Some(10));
        panel.reads += 1;
        assert_eq!(panel.answered(103), Some(-3));
        panel.reads += 1;
        assert_eq!(panel.answered(100), None);
        assert_eq!(panel.answered(100), None, "not asked for");
    }

    #[test]
    fn an_older_read_s_answer_presses_nothing() {
        let mut panel = asked(100);
        panel.reads += 1;
        assert_eq!(panel.answered(90), None);
        assert_eq!(panel.answered(95), Some(5));
    }

    #[test]
    fn presses_that_don_t_move_it_give_up_after_a_while() {
        let mut panel = asked(100);
        for _ in 0..MOST_STUCK {
            assert_eq!(panel.answered(90), Some(10));
            panel.reads += 1;
        }
        assert_eq!(panel.answered(90), None);
    }

    #[test]
    fn a_lost_read_is_asked_again_a_few_times_then_given_up() {
        let mut panel = asked(100);
        assert!(!panel.lost(panel.reads + 1), "not the last read");
        for _ in 0..MOST_RETRIES {
            assert!(panel.lost(panel.reads));
        }
        assert!(!panel.lost(panel.reads));
        assert!(panel.aim(120), "nothing out: a new tempo reads at once");
    }
}
