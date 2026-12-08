//! One clip: a loop of notes recorded from the P-6, played on one GO:KEYS
//! part. Whatever it's asked to do (play, stop, record) happens at the
//! next bar.

use alloc::vec::Vec;

use crate::transport::TICKS_PER_BAR;

/// The loop lengths a clip can have, in bars.
pub const BARS: [u8; 4] = [1, 2, 4, 8];

/// What a [`Track`] (a clip) is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Nothing recorded.
    Empty,
    /// A loop, not playing.
    Stopped,
    /// A loop, playing from the next bar.
    Queued,
    /// Recording from the next bar.
    Armed {
        /// Whether its old loop plays until then.
        playing: bool,
    },
    /// Recording, from the tick at `start`.
    Recording {
        /// The position recording started at, a bar's start.
        start: u32,
    },
    /// Playing its loop.
    Playing,
    /// Playing its loop until the next bar, then stopped.
    Ending,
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

/// A clip: a loop of notes on one part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    bars: u8,
    state: State,
    muted: bool,
    /// Whether, playing, it takes the P-6's notes on top of its loop.
    overdub: bool,
    /// Where its loop started, in ticks since Start: it's at
    /// `(position − from) % length`.
    from: u32,
    events: Vec<Event>,
    /// Notes recorded on whose note off hasn't come, a bit each.
    held: u128,
    /// Notes this clip has played and not yet let go, a bit each.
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
            overdub: false,
            from: 0,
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

    /// Whether it's playing and taking the P-6's notes on top of its loop.
    #[must_use]
    pub const fn overdub(&self) -> bool {
        self.overdub && matches!(self.state, State::Playing)
    }

    /// Starts or ends overdubbing, playing; ended at `position`, notes still
    /// held are let go there.
    pub fn set_overdub(&mut self, on: bool, position: Option<u32>) {
        if on {
            self.overdub = self.state == State::Playing;
            return;
        }
        let tick = position.map_or(0, |p| p.saturating_sub(self.from) % self.length());
        self.end_overdub(tick);
    }

    /// Ends overdubbing: notes still held are let go at `tick` of the loop.
    fn end_overdub(&mut self, tick: u32) {
        if self.overdub() {
            let held = core::mem::take(&mut self.held);
            self.events.extend(notes(held).map(|note| Event {
                tick,
                note,
                velocity: 0,
            }));
        }
        self.overdub = false;
    }

    /// Its length, in ticks.
    #[must_use]
    pub const fn length(&self) -> u32 {
        self.bars as u32 * TICKS_PER_BAR
    }

    /// A stopped clip of `bars` bars playing these notes, as (tick from
    /// its start, note, velocity, 0 for a note off): what [`Track::notes`]
    /// gave. Notes past its end are left out; with none, it's empty.
    #[must_use]
    pub fn with_notes(bars: u8, notes: impl IntoIterator<Item = (u32, u8, u8)>) -> Self {
        let mut clip = Self::new();
        clip.set_bars(bars);
        let length = clip.length();
        clip.events = notes
            .into_iter()
            .filter(|&(tick, ..)| tick < length)
            .map(|(tick, note, velocity)| Event {
                tick,
                note: note & 0x7F,
                velocity: velocity & 0x7F,
            })
            .collect();
        clip.state = clip.idle();
        clip
    }

    /// Its notes, as (tick from its start, note, velocity, 0 for a note
    /// off), in the order played.
    pub fn notes(&self) -> impl Iterator<Item = (u32, u8, u8)> + '_ {
        self.events.iter().map(|e| (e.tick, e.note, e.velocity))
    }

    /// Whether it has a loop to play.
    #[must_use]
    pub const fn has_loop(&self) -> bool {
        match self.state {
            State::Stopped | State::Queued | State::Playing | State::Ending => true,
            State::Armed { .. } => !self.events.is_empty(),
            State::Empty | State::Recording { .. } => false,
        }
    }

    /// Whether it plays, will at the next bar, or records.
    #[must_use]
    pub const fn active(&self) -> bool {
        !matches!(self.state, State::Empty | State::Stopped)
    }

    /// Sets the length, one of [`BARS`], for the next recording. Ignored
    /// while it records.
    pub fn set_bars(&mut self, bars: u8) {
        if BARS.contains(&bars) && !matches!(self.state, State::Recording { .. }) {
            self.bars = bars;
        }
    }

    /// The record button: arms it (its old loop playing until the next bar
    /// if it plays), or cancels recording.
    pub fn arm(&mut self) {
        self.end_overdub(0);
        self.state = match self.state {
            State::Playing | State::Ending => State::Armed { playing: true },
            State::Empty | State::Stopped | State::Queued => State::Armed { playing: false },
            State::Armed { playing: true } => State::Playing,
            State::Armed { .. } | State::Recording { .. } => self.idle(),
        };
    }

    /// Plays its loop from the next bar; an ending one keeps playing.
    pub const fn queue(&mut self) {
        match self.state {
            State::Ending => self.state = State::Playing,
            State::Stopped => self.state = State::Queued,
            _ => {}
        }
    }

    /// Stops it at the next bar; a recording is thrown away.
    pub fn stop(&mut self) {
        self.end_overdub(0);
        self.state = match self.state {
            State::Playing | State::Armed { playing: true } => State::Ending,
            State::Queued => State::Stopped,
            State::Armed { .. } | State::Recording { .. } => self.idle(),
            state => state,
        };
    }

    /// Stopped if it has notes, else empty.
    const fn idle(&self) -> State {
        if self.events.is_empty() {
            State::Empty
        } else {
            State::Stopped
        }
    }

    /// The P-6 started from the top, or stopped: a recording under way is
    /// thrown away and waits for the next bar again, and loops count from
    /// the top.
    pub fn restart(&mut self) {
        self.end_overdub(0);
        self.from = 0;
        if let State::Recording { .. } = self.state {
            self.state = State::Armed { playing: false };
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
        self.overdub = false;
        self.events.clear();
        self.held = 0;
        self.silence()
    }

    /// Where its loop counts from, in ticks since Start, while it plays or
    /// records: it's at `(position − from) % length`.
    #[must_use]
    pub const fn loop_from(&self) -> Option<u32> {
        match self.state {
            State::Playing | State::Ending | State::Armed { playing: true } => Some(self.from),
            State::Recording { start } => Some(start),
            _ => None,
        }
    }

    /// The notes it's playing, now let go: send their note offs.
    pub fn silence(&mut self) -> u128 {
        core::mem::take(&mut self.sounding)
    }

    /// A note from the P-6 at `position`; kept if it's recording then, or
    /// overdubbing. `velocity` 0 is a note off.
    pub fn record(&mut self, position: u32, note: u8, velocity: u8) {
        let length = self.length();
        let mut tick = match self.state {
            State::Recording { start } if (start..start + length).contains(&position) => {
                position - start
            }
            State::Playing if self.overdub => position.saturating_sub(self.from) % length,
            _ => return,
        };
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
    /// with a note off at the loop's start for each note still held, and
    /// plays on. True if it ended.
    pub fn reached(&mut self, position: u32) -> bool {
        let State::Recording { start } = self.state else {
            return false;
        };
        if position < start + self.length() {
            return false;
        }
        let held = core::mem::take(&mut self.held);
        self.events.extend(notes(held).map(|note| Event {
            tick: 0,
            note,
            velocity: 0,
        }));
        self.from = start;
        self.state = State::Playing;
        true
    }

    /// What to play at `position`, a tick that's about to come, as (note,
    /// velocity). Where `position` is a multiple of `quantum` (launch
    /// quantise, in ticks) what was asked happens: an armed clip starts
    /// recording (its old loop gone: true), a queued one playing, and an
    /// ending one stops.
    pub fn play(&mut self, position: u32, quantum: u32, out: &mut Vec<(u8, u8)>) -> bool {
        let bar = position.is_multiple_of(quantum.max(1));
        match self.state {
            State::Ending if bar => {
                out.extend(offs(self.silence()));
                self.state = State::Stopped;
                self.overdub = false;
                return false;
            }
            State::Armed { .. } if bar => {
                out.extend(offs(self.silence()));
                self.events.clear();
                self.held = 0;
                self.state = State::Recording { start: position };
                return true;
            }
            State::Queued if bar => {
                self.from = position;
                self.state = State::Playing;
            }
            State::Armed { playing: true } | State::Playing | State::Ending => {}
            State::Recording { start } if position >= start + self.length() => {
                self.from = start;
            }
            _ => return false,
        }
        if self.muted {
            return false;
        }
        let tick = position.saturating_sub(self.from) % self.length();
        let due = self.events.iter().filter(|e| e.tick == tick);
        // Note offs first, so a note let go and played again sounds.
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
        false
    }
}

/// The notes in a set, as note offs.
pub fn offs(set: u128) -> impl Iterator<Item = (u8, u8)> {
    notes(set).map(|note| (note, 0))
}
