//! A MIDI looper on a Roland P-6's clock. It records the notes the P-6's
//! granular track sends (channel 4) and plays them back on GO:KEYS parts
//! 1–7, one track a part, in time with the P-6.
//!
//! Nothing here touches MIDI ports or clocks: the shell hands [`Looper`]
//! what the P-6 sends with the time it arrived, and sends what comes back
//! at the time it says. Loop notes come a few ticks ahead ([`LOOKAHEAD`]),
//! so the shell can send them on time, and earlier by the Bluetooth delay
//! ([`Looper::set_latency_us`]).
//!
//! See `docs/p6-midi.md` for what the P-6 sends.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod track;
pub mod transport;

use alloc::vec::Vec;

use track::{State, Track, offs};
use transport::Transport;

/// Tracks, one for each GO:KEYS part from 1: Loop Mix owns 8, 9 and 11–16.
pub const TRACKS: usize = 7;

/// How many ticks ahead loop notes are given.
pub const LOOKAHEAD: u32 = 2;

/// The P-6's granular channel (G.CH 4), counted from 0.
const GRANULAR: u8 = 3;

/// The P-6's granular level (CC 7 on its granular channel).
const LEVEL: u8 = 7;

/// Where a message goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dest {
    /// The GO:KEYS, over Bluetooth.
    GoKeys,
    /// The P-6, over USB.
    P6,
}

/// A message to send, and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Out {
    /// When to send it, on the clock the shell's times are on.
    pub at_us: u64,
    /// Where to.
    pub dest: Dest,
    /// The message.
    pub bytes: [u8; 3],
}

/// The looper: its tracks, the P-6's clock, and the live notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Looper {
    transport: Transport,
    tracks: [Track; TRACKS],
    /// The track the P-6's notes play live, and record on.
    selected: Option<usize>,
    /// What the granular level goes back to when it's switched on.
    level: u8,
    /// Whether the P-6's granular sound is on (its level up).
    granular: bool,
    /// How much earlier to send loop notes, in microseconds.
    latency_us: u64,
    /// The last tick whose loop notes were given.
    given_to: Option<u32>,
    /// The time of the furthest tick given: note offs go no earlier.
    horizon_us: u64,
    /// Live notes held on each part, a bit each.
    live: [u128; TRACKS],
}

impl Default for Looper {
    fn default() -> Self {
        Self::new()
    }
}

/// A note on or off on GO:KEYS part `track + 1`.
const fn note(at_us: u64, track: usize, note: u8, velocity: u8) -> Out {
    #[expect(clippy::cast_possible_truncation, reason = "a track is below 16")]
    let channel = track as u8;
    let status = if velocity == 0 { 0x80 } else { 0x90 };
    Out {
        at_us,
        dest: Dest::GoKeys,
        bytes: [status | channel, note, velocity],
    }
}

impl Looper {
    /// Every track empty, none selected.
    #[must_use]
    pub fn new() -> Self {
        Self {
            transport: Transport::new(),
            tracks: core::array::from_fn(|_| Track::new()),
            selected: None,
            level: 100,
            granular: true,
            latency_us: 0,
            given_to: None,
            horizon_us: 0,
            live: [0; TRACKS],
        }
    }

    /// The tracks, part 1 first.
    #[must_use]
    pub const fn tracks(&self) -> &[Track; TRACKS] {
        &self.tracks
    }

    /// The selected track.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The P-6's tempo, in beats a minute.
    #[must_use]
    pub fn bpm(&self) -> u32 {
        self.transport.bpm()
    }

    /// Whether the P-6 is playing.
    #[must_use]
    pub const fn playing(&self) -> bool {
        self.transport.playing()
    }

    /// Sends loop notes this much earlier, for the Bluetooth delay.
    pub const fn set_latency_us(&mut self, latency_us: u64) {
        self.latency_us = latency_us;
    }

    /// The granular level to go back to when it's switched on; the P-6
    /// sends its own as it's moved, and that's kept instead.
    pub const fn set_level(&mut self, level: u8) {
        self.level = level & 0x7F;
    }

    /// Sets a track's length in bars (1, 2, 4 or 8), for its next recording.
    pub fn set_bars(&mut self, track: usize, bars: u8) {
        if let Some(t) = self.tracks.get_mut(track) {
            t.set_bars(bars);
        }
    }

    /// Selects the track the P-6's notes play live on and record to, or
    /// none. Selecting one switches the P-6's granular sound off, so it
    /// isn't heard twice; none leaves it as it is.
    pub fn select(&mut self, track: Option<usize>, now_us: u64, out: &mut Vec<Out>) {
        self.selected = track.filter(|&t| t < TRACKS);
        if self.selected.is_some() {
            self.set_granular(false, now_us, out);
        }
    }

    /// Whether the P-6's granular sound is on.
    #[must_use]
    pub const fn granular(&self) -> bool {
        self.granular
    }

    /// Switches the P-6's granular sound on (at its last level) or off,
    /// with its level (CC 7).
    pub fn set_granular(&mut self, on: bool, now_us: u64, out: &mut Vec<Out>) {
        if on == self.granular {
            return;
        }
        self.granular = on;
        out.push(Out {
            at_us: now_us,
            dest: Dest::P6,
            bytes: [0xB0 | GRANULAR, LEVEL, if on { self.level } else { 0 }],
        });
    }

    /// The last bar's first tick, while the P-6 plays: its position, time
    /// and the tick's length then, in microseconds.
    #[must_use]
    pub const fn bar(&self) -> Option<(u32, u64, u64)> {
        self.transport.bar()
    }

    /// The record button on a track: records it from the next bar, or
    /// cancels.
    pub fn arm(&mut self, track: usize) {
        if let Some(t) = self.tracks.get_mut(track) {
            t.arm();
        }
    }

    /// Mutes or unmutes a track.
    pub fn set_muted(&mut self, track: usize, muted: bool, now_us: u64, out: &mut Vec<Out>) {
        if let Some(t) = self.tracks.get_mut(track) {
            let at = self.horizon_us.max(now_us);
            out.extend(offs(t.set_muted(muted)).map(|(n, v)| note(at, track, n, v)));
        }
    }

    /// Forgets a track's loop.
    pub fn clear(&mut self, track: usize, now_us: u64, out: &mut Vec<Out>) {
        if let Some(t) = self.tracks.get_mut(track) {
            let at = self.horizon_us.max(now_us);
            out.extend(offs(t.clear()).map(|(n, v)| note(at, track, n, v)));
        }
    }

    /// A message from the P-6, arrived at `now_us`: gives what to send.
    pub fn receive(&mut self, bytes: &[u8], now_us: u64, out: &mut Vec<Out>) {
        match *bytes {
            [0xF8, ..] => self.clock(now_us, out),
            // The P-6 takes Continue as Start.
            [0xFA | 0xFB, ..] => {
                self.stop_all(now_us, out);
                self.transport.start();
            }
            [0xFC, ..] => {
                self.stop_all(now_us, out);
                self.transport.stop();
            }
            // The granular level, moved on the P-6: on or off, and the
            // level to put back.
            [status, LEVEL, level] if status == 0xB0 | GRANULAR => {
                self.granular = level > 0;
                if level > 0 {
                    self.level = level & 0x7F;
                }
            }
            [status, key, velocity] if status & 0x0F == GRANULAR => {
                let velocity = match status & 0xF0 {
                    0x90 => velocity,
                    0x80 => 0,
                    _ => return,
                };
                self.live_note(key & 0x7F, velocity, now_us, out);
            }
            _ => {}
        }
    }

    /// A note from the P-6's granular track: recorded on the selected
    /// track and on any recording, and played live on them unless they
    /// play their loop.
    fn live_note(&mut self, key: u8, velocity: u8, now_us: u64, out: &mut Vec<Out>) {
        let bit = 1u128 << key;
        if velocity == 0 {
            // Let go wherever it was played, selected or not now.
            for (track, held) in self.live.iter_mut().enumerate() {
                if *held & bit != 0 {
                    *held &= !bit;
                    out.push(note(now_us, track, key, 0));
                }
            }
        }
        let position = self.transport.position_at(now_us);
        for (track, t) in self.tracks.iter_mut().enumerate() {
            let recording = matches!(t.state(), State::Recording { .. });
            if self.selected != Some(track) && !recording {
                continue;
            }
            if let Some(position) = position {
                t.record(position, key, velocity);
            }
            if velocity > 0 && t.state() != State::Playing {
                self.live[track] |= bit;
                out.push(note(now_us, track, key, velocity));
            }
        }
    }

    /// A tick of the P-6's clock: recordings that are done end, and the
    /// loop notes up to [`LOOKAHEAD`] ticks ahead are given.
    fn clock(&mut self, now_us: u64, out: &mut Vec<Out>) {
        let Some(position) = self.transport.clock(now_us) else {
            return;
        };
        self.tracks.iter_mut().for_each(|t| t.reached(position));
        let from = self.given_to.map_or(position, |given| given + 1);
        let mut due = Vec::new();
        for ahead in from..=position + LOOKAHEAD {
            let at = self
                .transport
                .time_of(ahead)
                .unwrap_or(now_us)
                .saturating_sub(self.latency_us)
                .max(now_us);
            self.horizon_us = self.horizon_us.max(at);
            for (track, t) in self.tracks.iter_mut().enumerate() {
                due.clear();
                t.play(ahead, &mut due);
                out.extend(due.iter().map(|&(n, v)| note(at, track, n, v)));
            }
        }
        self.given_to = Some(position + LOOKAHEAD);
    }

    /// Start or Stop: every loop lets go, after what's already been given,
    /// and a recording under way starts again from the next bar.
    fn stop_all(&mut self, now_us: u64, out: &mut Vec<Out>) {
        let at = self.horizon_us.max(now_us);
        for (track, t) in self.tracks.iter_mut().enumerate() {
            t.restart();
            out.extend(offs(t.silence()).map(|(n, v)| note(at, track, n, v)));
        }
        self.given_to = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tick's length at 120 bpm.
    const TICK: u64 = 20_833;

    /// A looper fed by a pretend P-6, a tick at a time.
    struct Rig {
        looper: Looper,
        now: u64,
        /// The next tick's position.
        next: u32,
        out: Vec<Out>,
    }

    impl Rig {
        fn new() -> Self {
            Self {
                looper: Looper::new(),
                now: 1_000_000,
                next: 0,
                out: Vec::new(),
            }
        }

        fn send(&mut self, bytes: &[u8]) {
            self.looper.receive(bytes, self.now, &mut self.out);
        }

        fn start(&mut self) {
            self.send(&[0xFA]);
            self.next = 0;
        }

        /// Ticks until `position` is the last tick heard.
        fn to(&mut self, position: u32) {
            while self.next <= position {
                self.now += TICK;
                self.send(&[0xF8]);
                self.next += 1;
            }
        }

        /// What went to the GO:KEYS, as (time, bytes), forgotten here.
        fn keys(&mut self) -> Vec<(u64, [u8; 3])> {
            self.out
                .drain(..)
                .filter(|o| o.dest == Dest::GoKeys)
                .map(|o| (o.at_us, o.bytes))
                .collect()
        }

        /// When the tick at `position` comes.
        fn time_of(&self, position: u32) -> u64 {
            self.now + u64::from(position - (self.next - 1)) * TICK
        }
    }

    /// Track 2 (part 2) selected and armed, the P-6 started.
    fn recording() -> Rig {
        let mut rig = Rig::new();
        rig.looper.select(Some(1), rig.now, &mut rig.out);
        rig.looper.arm(1);
        rig.start();
        rig.to(0);
        rig.out.clear();
        rig
    }

    #[test]
    fn selecting_a_track_switches_the_granular_sound_off_and_none_leaves_it() {
        let mut rig = Rig::new();
        rig.looper.set_level(90);
        rig.looper.select(Some(0), 5, &mut rig.out);
        rig.looper.select(Some(3), 6, &mut rig.out);
        rig.looper.select(None, 7, &mut rig.out);
        assert!(!rig.looper.granular());
        rig.looper.set_granular(true, 8, &mut rig.out);
        let sent: Vec<_> = rig.out.iter().map(|o| (o.at_us, o.dest, o.bytes)).collect();
        assert_eq!(
            sent,
            [(5, Dest::P6, [0xB3, 7, 0]), (8, Dest::P6, [0xB3, 7, 90])]
        );
    }

    #[test]
    fn the_level_put_back_is_the_one_last_set_on_the_p6() {
        let mut rig = Rig::new();
        rig.send(&[0xB3, 7, 64]);
        rig.looper.select(Some(0), 5, &mut rig.out);
        assert!(!rig.looper.granular());
        rig.looper.set_granular(true, 6, &mut rig.out);
        assert_eq!(rig.out.last().map(|o| o.bytes), Some([0xB3, 7, 64]));
        // Turned all the way down by hand: off, the level kept.
        rig.send(&[0xB3, 7, 0]);
        assert!(!rig.looper.granular());
        rig.send(&[0xB3, 7, 30]);
        assert!(rig.looper.granular());
    }

    #[test]
    fn the_p6_plays_the_selected_part_live() {
        let mut rig = Rig::new();
        rig.looper.select(Some(2), rig.now, &mut rig.out);
        rig.send(&[0x93, 60, 100]);
        // Selection moves while the note is held: it's let go on part 3.
        rig.looper.select(Some(4), rig.now, &mut rig.out);
        rig.send(&[0x83, 60, 64]);
        let now = rig.now;
        assert_eq!(rig.keys(), [(now, [0x92, 60, 100]), (now, [0x82, 60, 0])]);
    }

    #[test]
    fn every_recording_track_takes_the_p6s_notes_not_only_the_selected() {
        let mut rig = recording();
        // Track 4 armed too, not selected: recording from the next bar.
        rig.looper.arm(3);
        rig.to(96);
        rig.out.clear();
        rig.send(&[0x93, 60, 100]);
        let now = rig.now;
        // Heard live on it as it records; track 2's loop plays its own.
        assert_eq!(rig.keys(), [(now, [0x93, 60, 100])]);
        rig.to(108);
        rig.send(&[0x83, 60, 64]);
        rig.to(192);
        assert_eq!(rig.looper.tracks()[3].state(), State::Playing);
        rig.keys();
        rig.to(190 + 96);
        assert!(rig.keys().iter().any(|(_, b)| *b == [0x93, 60, 100]));
    }

    #[test]
    fn a_recorded_bar_plays_back_on_the_part_in_time() {
        let mut rig = recording();
        rig.send(&[0x93, 60, 100]);
        rig.to(12);
        rig.send(&[0x83, 60, 64]);
        rig.keys();
        // Given two ticks ahead, at the time of its tick.
        rig.to(94);
        assert_eq!(rig.keys(), [(rig.time_of(96), [0x91, 60, 100])]);
        assert_eq!(
            rig.looper.tracks()[1].state(),
            State::Recording { start: 0 }
        );
        rig.to(96);
        assert_eq!(rig.looper.tracks()[1].state(), State::Playing);
        rig.to(106);
        assert_eq!(rig.keys(), [(rig.time_of(108), [0x81, 60, 0])]);
        // Round again.
        rig.to(190);
        assert_eq!(rig.keys(), [(rig.time_of(192), [0x91, 60, 100])]);
    }

    #[test]
    fn a_playing_part_doesnt_play_the_p6_live() {
        let mut rig = recording();
        rig.to(96);
        rig.keys();
        rig.send(&[0x93, 64, 100]);
        assert_eq!(rig.keys(), []);
    }

    #[test]
    fn recording_waits_for_the_next_bar() {
        let mut rig = Rig::new();
        rig.looper.select(Some(0), rig.now, &mut rig.out);
        rig.start();
        rig.to(10);
        rig.looper.arm(0);
        rig.send(&[0x93, 50, 100]);
        rig.send(&[0x83, 50, 0]);
        rig.to(96);
        rig.send(&[0x93, 52, 90]);
        rig.to(97);
        rig.send(&[0x83, 52, 0]);
        rig.keys();
        rig.to(192 + 4);
        let notes: Vec<_> = rig.keys().into_iter().map(|(_, b)| b).collect();
        assert_eq!(notes, [[0x90, 52, 90], [0x80, 52, 0]]);
    }

    #[test]
    fn loop_notes_go_earlier_by_the_latency() {
        let mut rig = recording();
        rig.looper.set_latency_us(10_000);
        rig.send(&[0x93, 60, 100]);
        rig.keys();
        rig.to(94);
        assert_eq!(rig.keys(), [(rig.time_of(96) - 10_000, [0x91, 60, 100])]);
    }

    #[test]
    fn a_note_held_past_the_end_is_let_go_at_the_loop_start() {
        let mut rig = recording();
        rig.to(90);
        rig.send(&[0x93, 60, 100]);
        rig.to(150);
        rig.keys();
        rig.to(190);
        let notes: Vec<_> = rig.keys().into_iter().map(|(_, b)| b).collect();
        assert_eq!(notes, [[0x91, 60, 100], [0x81, 60, 0]]);
    }

    #[test]
    fn an_off_on_its_on_tick_is_moved_after_it() {
        let mut rig = recording();
        rig.to(5);
        rig.send(&[0x93, 60, 100]);
        rig.send(&[0x83, 60, 0]);
        rig.to(96 + 3);
        rig.keys();
        rig.to(96 + 4);
        assert_eq!(rig.keys(), [(rig.time_of(102), [0x81, 60, 0])]);
    }

    #[test]
    fn muting_and_stopping_let_go_after_what_was_given() {
        let mut rig = recording();
        rig.send(&[0x93, 60, 100]);
        rig.to(94);
        rig.keys();
        let given = rig.time_of(96);
        rig.looper.set_muted(1, true, rig.now, &mut rig.out);
        assert_eq!(rig.keys(), [(given, [0x81, 60, 0])]);
        rig.to(200);
        assert_eq!(rig.keys(), [], "muted");

        rig.looper.set_muted(1, false, rig.now, &mut rig.out);
        rig.to(286);
        rig.keys();
        let given = rig.time_of(288);
        rig.send(&[0xFC]);
        assert_eq!(rig.keys(), [(given, [0x81, 60, 0])]);
    }

    #[test]
    fn starting_again_mid_recording_records_from_the_top() {
        let mut rig = recording();
        rig.to(40);
        rig.send(&[0x93, 40, 100]);
        rig.start();
        rig.to(0);
        rig.send(&[0x93, 41, 100]);
        rig.to(96);
        assert_eq!(rig.looper.tracks()[1].state(), State::Playing);
        rig.keys();
        rig.to(190);
        let notes: Vec<_> = rig.keys().into_iter().map(|(_, b)| b).collect();
        // 40 is gone; 41, held over the end, is let go before it plays.
        assert_eq!(notes, [[0x81, 41, 0], [0x91, 41, 100]]);
    }

    #[test]
    fn clearing_lets_go_and_empties_it() {
        let mut rig = recording();
        rig.send(&[0x93, 60, 100]);
        rig.to(96);
        rig.keys();
        rig.looper.clear(1, rig.now, &mut rig.out);
        assert_eq!(rig.keys().len(), 1);
        assert_eq!(rig.looper.tracks()[1].state(), State::Empty);
    }
}
