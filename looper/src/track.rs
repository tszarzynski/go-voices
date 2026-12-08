//! One loop of notes: recorded from the P-6, played on one GO:KEYS part.

use alloc::vec::Vec;

use crate::transport::TICKS_PER_BAR;

/// The loop lengths a track can have, in bars.
pub const BARS: [u8; 4] = [1, 2, 4, 8];

/// What a [`Track`] is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Nothing recorded.
    Empty,
    /// Recording from the next bar; a loop already there plays until then.
    Armed,
    /// Recording, from the tick at `start`.
    Recording {
        /// The position recording started at, a bar's start.
        start: u32,
    },
    /// Playing its loop.
    Playing,
}

/// A note in the loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Event {
    /// Ticks from the loop's start.
    tick: u32,
    note: u8,
    /// 0 for a note off.
    velocity: u8,
}

/// A loop of notes on one part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    bars: u8,
    state: State,
    muted: bool,
    events: Vec<Event>,
    /// Notes recorded on whose note off hasn't come, a bit each.
    held: u128,
    /// Notes this track has played and not yet let go, a bit each.
    sounding: u128,
}

impl Default for Track {
    fn default() -> Self {
        Self::new()
    }
}

/// A note's bit in a set of notes.
const fn bit(note: u8) -> u128 {
    1 << (note & 0x7F)
}

/// The notes in a set, lowest first.
fn notes(set: u128) -> impl Iterator<Item = u8> {
    (0..128).filter(move |&note| set & bit(note) != 0)
}

impl Track {
    /// Empty, a bar long.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bars: 1,
            state: State::Empty,
            muted: false,
            events: Vec::new(),
            held: 0,
            sounding: 0,
        }
    }

    /// What it's doing.
    #[must_use]
    pub const fn state(&self) -> State {
        self.state
    }

    /// Its length, in bars.
    #[must_use]
    pub const fn bars(&self) -> u8 {
        self.bars
    }

    /// Whether it's muted.
    #[must_use]
    pub const fn muted(&self) -> bool {
        self.muted
    }

    /// Its length, in ticks.
    #[must_use]
    pub const fn length(&self) -> u32 {
        self.bars as u32 * TICKS_PER_BAR
    }

    /// Sets the length, one of [`BARS`], for the next recording. Ignored
    /// while it records.
    pub fn set_bars(&mut self, bars: u8) {
        if BARS.contains(&bars) && !matches!(self.state, State::Recording { .. }) {
            self.bars = bars;
        }
    }

    /// The record button: arms it (from empty or playing), or cancels
    /// recording.
    pub const fn arm(&mut self) {
        self.state = match self.state {
            State::Empty | State::Playing => State::Armed,
            State::Armed if !self.events.is_empty() => State::Playing,
            State::Armed | State::Recording { .. } => State::Empty,
        };
    }

    /// The P-6 started from the top, or stopped: a recording under way is
    /// thrown away and waits for the next bar again.
    pub const fn restart(&mut self) {
        if let State::Recording { .. } = self.state {
            self.state = State::Armed;
        }
    }

    /// Mutes or unmutes it; muting lets go of what it plays.
    pub fn set_muted(&mut self, muted: bool) -> u128 {
        self.muted = muted;
        if muted { self.silence() } else { 0 }
    }

    /// Forgets the loop; lets go of what it plays.
    pub fn clear(&mut self) -> u128 {
        self.state = State::Empty;
        self.events.clear();
        self.held = 0;
        self.silence()
    }

    /// The notes it's playing, now let go: send their note offs.
    pub fn silence(&mut self) -> u128 {
        core::mem::take(&mut self.sounding)
    }

    /// A note from the P-6 at `position`; kept if it's recording then.
    /// `velocity` 0 is a note off.
    pub fn record(&mut self, position: u32, note: u8, velocity: u8) {
        let State::Recording { start } = self.state else {
            return;
        };
        let length = self.length();
        if !(start..start + length).contains(&position) {
            return;
        }
        let mut tick = position % length;
        if velocity == 0 {
            if self.held & bit(note) == 0 {
                return;
            }
            self.held &= !bit(note);
            // An on and off on the same tick would play the off first.
            let on = self
                .events
                .iter()
                .rev()
                .find(|e| e.note == note && e.velocity > 0);
            if on.is_some_and(|on| on.tick == tick) {
                tick = (tick + 1) % length;
            }
        } else {
            self.held |= bit(note);
        }
        self.events.push(Event {
            tick,
            note,
            velocity,
        });
    }

    /// The clock reached `position`: a recording that's a loop long ends,
    /// with a note off at the loop's start for each note still held.
    pub fn reached(&mut self, position: u32) {
        let State::Recording { start } = self.state else {
            return;
        };
        if position < start + self.length() {
            return;
        }
        let tick = start % self.length();
        let held = core::mem::take(&mut self.held);
        self.events.extend(notes(held).map(|note| Event {
            tick,
            note,
            velocity: 0,
        }));
        self.state = State::Playing;
    }

    /// Where its loop counts from, in ticks since Start: playing (an armed
    /// track's old loop too), 0, as it plays at `position % length`;
    /// recording, where it started. None when it has nothing to show.
    #[must_use]
    pub const fn loop_from(&self) -> Option<u32> {
        match self.state {
            State::Playing => Some(0),
            State::Armed if !self.events.is_empty() => Some(0),
            State::Recording { start } => Some(start),
            State::Empty | State::Armed => None,
        }
    }

    /// What to play at `position`, a tick that's about to come: note offs
    /// first, then note ons, as (note, velocity). An armed track starts
    /// recording here if it's a bar's start, letting go of its old loop.
    pub fn play(&mut self, position: u32, out: &mut Vec<(u8, u8)>) {
        match self.state {
            State::Armed if position.is_multiple_of(TICKS_PER_BAR) => {
                out.extend(notes(self.silence()).map(|note| (note, 0)));
                self.events.clear();
                self.held = 0;
                self.state = State::Recording { start: position };
                return;
            }
            State::Armed | State::Playing => {}
            State::Recording { start } if position >= start + self.length() => {}
            State::Empty | State::Recording { .. } => return,
        }
        if self.muted {
            return;
        }
        let tick = position % self.length();
        let due = self.events.iter().filter(|e| e.tick == tick);
        let offs = due.clone().filter(|e| e.velocity == 0);
        let ons = due.filter(|e| e.velocity > 0);
        for e in offs.chain(ons) {
            if e.velocity == 0 {
                self.sounding &= !bit(e.note);
            } else {
                self.sounding |= bit(e.note);
            }
            out.push((e.note, e.velocity));
        }
    }
}

/// The notes in a set, as note offs.
pub fn offs(set: u128) -> impl Iterator<Item = (u8, u8)> {
    notes(set).map(|note| (note, 0))
}
