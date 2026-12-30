//! A MIDI looper on a Roland P-6's clock. It records the notes the P-6's
//! granular track sends (channel 4) and plays them back on GO:KEYS parts
//! 1–7, in time with the P-6. Each part is a track of [`SCENES`] clips, one
//! playing at a time, as in a session: a clip launched, stopped or
//! recorded starts at the next bar, and a scene launches a clip on every
//! track at once.
//!
//! Nothing here touches MIDI ports or clocks: the shell hands [`Looper`]
//! what the P-6 sends with the time it arrived, and sends what comes back
//! at the time it says. Loop notes come a few ticks ahead ([`LOOKAHEAD`]),
//! so the shell can send them on time, and earlier by the Bluetooth delay
//! ([`Looper::set_latency_us`]).
//!
//! See `docs/notes/p6-midi.md` for what the P-6 sends.

// Nothing from outside (MIDI, saved settings) may crash the core: no
// unwrap, expect or panic outside tests, except where an exemption says why.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod clip;
pub mod transport;

use alloc::vec::Vec;

use clip::{Clip, Played, State, bit, offs};
use transport::{TICKS_PER_BAR, Transport};

/// Tracks, one for each GO:KEYS part from 1: Loop Mix owns 8, 9 and 11–16.
pub const TRACKS: usize = 7;

/// Clips on each track, one for each scene.
pub const SCENES: usize = 8;

/// How many ticks ahead loop notes are given.
pub const LOOKAHEAD: u32 = 2;

/// The MIDI status bytes the looper reads and writes: a channel message's
/// with its channel (from 0) added.
pub mod status {
    /// A note off.
    pub const NOTE_OFF: u8 = 0x80;
    /// A note on; velocity 0 is a note off.
    pub const NOTE_ON: u8 = 0x90;
    /// A control change.
    pub const CONTROL: u8 = 0xB0;
    /// A clock tick, 24 a beat; and the first real-time byte.
    pub const CLOCK: u8 = 0xF8;
    /// Start.
    pub const START: u8 = 0xFA;
    /// Continue: the P-6 takes it as Start.
    pub const CONTINUE: u8 = 0xFB;
    /// Stop.
    pub const STOP: u8 = 0xFC;
}

use status::{CLOCK, CONTINUE, CONTROL, NOTE_OFF, NOTE_ON, START, STOP};

/// A note on's or off's velocity (an off's 0), `None` for any other
/// message.
const fn note_velocity(status: u8, velocity: u8) -> Option<u8> {
    match status & 0xF0 {
        NOTE_ON => Some(velocity & 0x7F),
        NOTE_OFF => Some(0),
        _ => None,
    }
}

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

/// A track as kept: its clips and settings, for [`Looper::load`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    /// Whether it's muted.
    pub muted: bool,
    /// Whether it records the GO:KEYS' part instead of the P-6.
    pub from_keys: bool,
    /// The length it records, in bars; 0 until it's ended.
    pub length: u8,
    /// Its clips, scene 1's first ([`Clip::with_notes`]).
    pub clips: Vec<Clip>,
}

/// The looper: its tracks' clips, the P-6's clock, and the live notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Looper {
    transport: Transport,
    clips: [[Clip; SCENES]; TRACKS],
    /// The clip each track goes back to once its one-shot has played.
    back_to: [Option<usize>; TRACKS],
    /// Whether each track is muted.
    muted: [bool; TRACKS],
    /// The length each track records, in bars; 0 until it's ended.
    lengths: [u8; TRACKS],
    /// Tracks that record the GO:KEYS' own part, not the P-6.
    from_keys: [bool; TRACKS],
    /// No P-6: every track records the GO:KEYS, whatever it's set to.
    keys_only: bool,
    /// How late the GO:KEYS' notes come, taken off when they're recorded.
    input_delay_us: u64,
    /// Launch quantise: what's asked happens at the next multiple of
    /// this, in ticks.
    quantum: u32,
    /// Counts changes to what would be kept: clips' notes and lengths,
    /// tracks' lengths, mutes and MIDI only.
    revision: u32,
    /// The armed tracks, a bit each: the P-6's notes play live on those
    /// it's the source of, and clicking an empty slot records on them.
    armed: u8,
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
    /// When the clock last stopped and its notes were let go: a new run's
    /// notes go after it.
    stopped_us: u64,
    /// Live notes held on each part, a bit each.
    live: [u128; TRACKS],
    /// The clock's scratch: one track's notes at one tick.
    due: Vec<(u8, u8)>,
    /// Each track's notes of the last [`clip::GRID`] ticks while a clip of
    /// its waits to record, as (position, note, velocity): a downbeat
    /// played early goes on its first tick.
    early: [Vec<(u32, u8, u8)>; TRACKS],
    /// What each track's been played lately, as (position, note,
    /// velocity) in order, for [`Looper::capture`].
    heard: [Vec<(u32, u8, u8)>; TRACKS],
}

impl Default for Looper {
    fn default() -> Self {
        Self::new()
    }
}

/// The notes in a set let go on a track's part at `at_us`.
fn let_go(set: u128, at_us: u64, track: usize) -> impl Iterator<Item = Out> {
    offs(set).map(move |(n, v)| note(at_us, track, n, v))
}

/// Keeps a note played, as (position, note, velocity), dropping what's
/// too old to make a clip of.
fn hear(heard: &mut Vec<(u32, u8, u8)>, position: u32, key: u8, velocity: u8) {
    let keep = TICKS_PER_BAR * (u32::from(clip::MOST_BARS) + 2);
    heard.retain(|&(at, ..)| at + keep >= position && at <= position);
    heard.push((position, key, velocity));
}

/// Where the last phrase played began: the first note after a bar or
/// more with none held.
fn phrase_start(heard: &[(u32, u8, u8)]) -> Option<u32> {
    let (mut held, mut quiet_since, mut start) = (0u128, None::<u32>, None);
    for &(at, note, velocity) in heard {
        if velocity > 0 {
            if held == 0 && quiet_since.is_none_or(|q| at >= q + TICKS_PER_BAR) {
                start = Some(at);
            }
            held |= bit(note);
        } else if held & bit(note) != 0 {
            held &= !bit(note);
            if held == 0 {
                quiet_since = Some(at);
            }
        }
    }
    start
}

/// The launch quantise there is, in ticks: half a bar, a bar or two.
pub const QUANTA: [u32; 3] = [TICKS_PER_BAR / 2, TICKS_PER_BAR, TICKS_PER_BAR * 2];

/// A note on or off on GO:KEYS part `track + 1`, at `at_us`.
const fn note(at_us: u64, track: usize, note: u8, velocity: u8) -> Out {
    #[expect(clippy::cast_possible_truncation, reason = "a track is below 16")]
    let channel = track as u8;
    let status = if velocity == 0 { NOTE_OFF } else { NOTE_ON };
    Out {
        at_us,
        dest: Dest::GoKeys,
        bytes: [status | channel, note, velocity],
    }
}

impl Looper {
    /// Every track empty, none armed.
    #[must_use]
    pub fn new() -> Self {
        Self {
            transport: Transport::new(),
            clips: core::array::from_fn(|_| core::array::from_fn(|_| Clip::new())),
            back_to: [None; TRACKS],
            muted: [false; TRACKS],
            lengths: [0; TRACKS],
            from_keys: [false; TRACKS],
            keys_only: false,
            input_delay_us: 0,
            quantum: TICKS_PER_BAR,
            revision: 0,
            armed: 0,
            level: 100,
            granular: true,
            latency_us: 0,
            given_to: None,
            horizon_us: 0,
            stopped_us: 0,
            live: [0; TRACKS],
            due: Vec::new(),
            early: [const { Vec::new() }; TRACKS],
            heard: [const { Vec::new() }; TRACKS],
        }
    }

    /// Counts changes to what would be kept (clips' notes and lengths,
    /// tracks' lengths, mutes and MIDI only), not to what's playing: kept
    /// when it moves.
    #[must_use]
    pub const fn revision(&self) -> u32 {
        self.revision
    }

    /// Launch quantise, in ticks: what's asked happens at the next multiple.
    #[must_use]
    pub const fn quantum(&self) -> u32 {
        self.quantum
    }

    /// Sets launch quantise, in ticks, one of [`QUANTA`].
    pub fn set_quantum(&mut self, ticks: u32) {
        if QUANTA.contains(&ticks) {
            self.quantum = ticks;
        }
    }

    /// Puts kept clips in place of every clip, each track's length, mute
    /// and MIDI only with them; what's playing is let go first. The
    /// clock and the granular sound stay; no track stays armed, so the
    /// P-6 plays none of the new setup's parts till one's armed again.
    pub fn load(
        &mut self,
        tracks: impl IntoIterator<Item = Kept>,
        now_us: u64,
        out: &mut Vec<Out>,
    ) {
        let at = self.horizon_us.max(now_us);
        for (track, clips) in self.clips.iter_mut().enumerate() {
            for clip in clips {
                out.extend(let_go(clip.clear(), at, track));
            }
        }
        *self = Self {
            transport: self.transport.clone(),
            level: self.level,
            granular: self.granular,
            latency_us: self.latency_us,
            input_delay_us: self.input_delay_us,
            keys_only: self.keys_only,
            given_to: self.given_to,
            horizon_us: self.horizon_us,
            live: self.live,
            quantum: self.quantum,
            revision: self.revision.wrapping_add(1),
            ..Self::new()
        };
        for (track, kept) in tracks.into_iter().take(TRACKS).enumerate() {
            self.muted[track] = kept.muted;
            self.lengths[track] = kept.length.min(clip::MOST_BARS);
            self.from_keys[track] = kept.from_keys;
            for (slot, clip) in self.clips[track].iter_mut().zip(kept.clips) {
                *slot = clip;
            }
            // Every slot, the empty ones kept trimmed too: what's recorded
            // into them later stays quiet.
            for slot in &mut self.clips[track] {
                slot.set_muted(kept.muted);
            }
        }
    }

    /// Whether a recording is under way or waits to start, or an overdub
    /// is on: what's kept is still changing, as notes come.
    #[must_use]
    pub fn taking(&self) -> bool {
        self.clips.iter().flatten().any(|clip| {
            clip.overdub() || matches!(clip.state(), State::Armed { .. } | State::Recording { .. })
        })
    }

    /// Puts kept clips back as [`Looper::load`] does, but only where
    /// they differ: every other clip plays on undisturbed. A clip put back
    /// where one played plays on in its place, in time; what that played
    /// is let go. Each track's mute, MIDI only and length too.
    pub fn restore(
        &mut self,
        tracks: impl IntoIterator<Item = Kept>,
        now_us: u64,
        out: &mut Vec<Out>,
    ) {
        let at = self.horizon_us.max(now_us);
        let mut kept: Vec<Kept> = tracks.into_iter().take(TRACKS).collect();
        kept.resize_with(TRACKS, Kept::default);
        for (track, kept) in kept.into_iter().enumerate() {
            if self.muted[track] != kept.muted {
                self.set_muted(track, kept.muted, now_us, out);
            }
            if self.from_keys[track] != kept.from_keys {
                self.set_from_keys(track, kept.from_keys, now_us, out);
            }
            self.lengths[track] = kept.length.min(clip::MOST_BARS);
            let mut clips = kept.clips.into_iter();
            for (scene, slot) in self.clips[track].iter_mut().enumerate() {
                let mut clip = clips.next().unwrap_or_default();
                if slot.same_kept(&clip) {
                    continue;
                }
                clip.set_muted(self.muted[track]);
                out.extend(let_go(clip.take_place_of(slot), at, track));
                *slot = clip;
                if self.back_to[track] == Some(scene) && !slot.has_loop() {
                    self.back_to[track] = None;
                }
            }
        }
        self.changed();
    }

    /// Each track's clips, part 1's first, scene 1's first in each.
    #[must_use]
    pub const fn clips(&self) -> &[[Clip; SCENES]; TRACKS] {
        &self.clips
    }

    /// Whether a track is set to record the GO:KEYS' part, not the P-6:
    /// what's kept, whether or not a P-6 is there.
    #[must_use]
    pub fn from_keys(&self, track: usize) -> bool {
        self.from_keys.get(track).copied().unwrap_or(false)
    }

    /// Whether a track records the GO:KEYS' part now: set to, or with no
    /// P-6 to record.
    #[must_use]
    pub fn records_keys(&self, track: usize) -> bool {
        track < TRACKS && (self.keys_only || self.from_keys(track))
    }

    /// No P-6 (or one again): every track records the GO:KEYS, or each
    /// what it's set to.
    pub const fn set_keys_only(&mut self, on: bool) {
        self.keys_only = on;
    }

    /// Makes a track record what's played on its part of the GO:KEYS (the
    /// keyboard sounds it itself), not the P-6, or the P-6 again; live
    /// notes from the P-6 it holds are let go.
    pub fn set_from_keys(&mut self, track: usize, on: bool, now_us: u64, out: &mut Vec<Out>) {
        let (Some(f), Some(held)) = (self.from_keys.get_mut(track), self.live.get_mut(track))
        else {
            return;
        };
        *f = on;
        out.extend(let_go(core::mem::take(held), now_us, track));
        self.changed();
    }

    /// Records the GO:KEYS' notes this much earlier than they came, for
    /// the Bluetooth delay.
    pub const fn set_input_delay_us(&mut self, delay_us: u64) {
        self.input_delay_us = delay_us;
    }

    /// A message from the GO:KEYS, arrived at `now_us`: a note played on
    /// a part whose track records the keyboard is recorded on its clips
    /// recording or overdubbing. Nothing's sent: the keyboard sounds it.
    pub fn receive_keys(&mut self, bytes: &[u8], now_us: u64) {
        let [status, key, velocity] = *bytes else {
            return;
        };
        let Some(velocity) = note_velocity(status, velocity) else {
            return;
        };
        let track = usize::from(status & 0x0F);
        if !self.records_keys(track) {
            return;
        }
        let Some(position) = self
            .transport
            .position_at(now_us.saturating_sub(self.input_delay_us))
        else {
            return;
        };
        self.remember_early(track, position, key & 0x7F, velocity);
        self.hear(track, position, key & 0x7F, velocity);
        for clip in &mut self.clips[track] {
            clip.record(position, key & 0x7F, velocity);
        }
    }

    /// Keeps a note played on a track, for [`Looper::capture`].
    fn hear(&mut self, track: usize, position: u32, key: u8, velocity: u8) {
        if let Some(heard) = self.heard.get_mut(track) {
            hear(heard, position, key, velocity);
        }
    }

    /// Makes a clip of what was just played on a track, in the slot at
    /// `scene` if that's empty, else its first empty one: from the bar
    /// line the phrase started at (after a bar or more of silence) to the
    /// nearest bar line, up to [`clip::MOST_BARS`] bars. It plays as if it
    /// had been recorded, the track's other clips stopping now; if that
    /// line's still to come, it records on till then. False if nothing
    /// was played, the clock's stopped, or there's no empty slot.
    pub fn capture(&mut self, track: usize, scene: usize, now_us: u64, out: &mut Vec<Out>) -> bool {
        let (Some(now), Some(heard), Some(clips)) = (
            self.transport.position(),
            self.heard.get(track),
            self.clips.get(track),
        ) else {
            return false;
        };
        let Some(first) = phrase_start(heard) else {
            return false;
        };
        let empty = |c: &Clip| c.state() == State::Empty;
        let Some(slot) = clips
            .get(scene)
            .filter(|c| empty(c))
            .map(|_| scene)
            .or_else(|| clips.iter().position(empty))
        else {
            return false;
        };
        // A note just before a bar line counts as on it.
        let start = (first + clip::GRID) / TICKS_PER_BAR * TICKS_PER_BAR;
        let end =
            ((now + TICKS_PER_BAR / 2) / TICKS_PER_BAR * TICKS_PER_BAR).max(start + TICKS_PER_BAR);
        let bars = ((end - start) / TICKS_PER_BAR).min(u32::from(clip::MOST_BARS));
        let start = end - bars * TICKS_PER_BAR;
        let notes: Vec<_> = heard
            .iter()
            .filter(|&&(at, ..)| at + clip::GRID >= start)
            .map(|&(at, note, velocity)| (at.max(start), note, velocity))
            .collect();
        self.ending_overdub(track);
        self.back_to[track] = None;
        let at = self.horizon_us.max(now_us);
        for (other, clip) in self.clips[track].iter_mut().enumerate() {
            if other == slot {
                clip.capture(
                    start,
                    u8::try_from(bars).unwrap_or(1),
                    notes.iter().copied(),
                );
            } else {
                out.extend(let_go(clip.stop_now(now), at, track));
            }
        }
        self.changed();
        true
    }

    /// Keeps a note played on a track while a clip of its waits to record:
    /// played just before it starts, it goes on its first tick.
    fn remember_early(&mut self, track: usize, position: u32, key: u8, velocity: u8) {
        let armed = self.clips[track]
            .iter()
            .any(|c| matches!(c.state(), State::Armed { .. }));
        let early = &mut self.early[track];
        early.retain(|&(at, ..)| armed && at + clip::GRID >= position);
        if armed {
            early.push((position, key, velocity));
        }
    }

    /// Whether a track is muted.
    #[must_use]
    pub fn muted(&self, track: usize) -> bool {
        self.muted.get(track).copied().unwrap_or(false)
    }

    /// Whether a track is armed.
    #[must_use]
    pub const fn armed(&self, track: usize) -> bool {
        track < TRACKS && self.armed & (1 << track) != 0
    }

    /// The clock's tempo, in beats a minute.
    #[cfg(test)]
    #[must_use]
    pub fn bpm(&self) -> u32 {
        self.transport.bpm()
    }

    /// The P-6's tempo, in tenths of a beat a minute.
    #[must_use]
    pub fn bpm_tenths(&self) -> u32 {
        self.transport.bpm_tenths()
    }

    /// Whether the clock runs: the P-6's, or the app's own.
    #[must_use]
    pub const fn playing(&self) -> bool {
        self.transport.playing()
    }

    /// When the clock last stopped (or the looper was put away) and its
    /// notes were let go: what's sent at it comes after the old run's
    /// notes and before the next run's.
    #[must_use]
    pub const fn stopped_us(&self) -> u64 {
        self.stopped_us
    }

    /// Sends loop notes this much earlier, for the Bluetooth delay.
    pub const fn set_latency_us(&mut self, latency_us: u64) {
        self.latency_us = latency_us;
    }

    /// The granular level to go back to when it's switched on; the P-6
    /// sends its own as it's moved, and that's kept instead.
    #[cfg(test)]
    pub const fn set_level(&mut self, level: u8) {
        self.level = level & 0x7F;
    }

    /// Arms only this track, or none. Arming one the P-6 plays switches
    /// its granular sound off, so it isn't heard twice; none leaves it as
    /// it is.
    #[cfg(test)]
    pub fn arm_only(&mut self, track: Option<usize>, now_us: u64, out: &mut Vec<Out>) {
        self.armed = 0;
        if let Some(track) = track {
            self.set_armed(track, false, now_us, out);
        }
    }

    /// The arm button on a track: armed, it's disarmed; else it's armed,
    /// with the others (`add`) or instead of those of its source (the P-6
    /// or the GO:KEYS), as Ableton's exclusive arm. Arming a track the
    /// P-6 plays switches the granular sound off.
    pub fn set_armed(&mut self, track: usize, add: bool, now_us: u64, out: &mut Vec<Out>) {
        if track >= TRACKS {
            return;
        }
        let bit = 1 << track;
        if self.armed & bit != 0 {
            self.armed &= !bit;
            return;
        }
        if !add {
            let keys = self.records_keys(track);
            for other in 0..TRACKS {
                if self.records_keys(other) == keys {
                    self.armed &= !(1 << other);
                }
            }
        }
        self.armed |= bit;
        // A track recording the GO:KEYS doesn't play the P-6's notes.
        if !self.records_keys(track) {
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
            bytes: [CONTROL | GRANULAR, LEVEL, if on { self.level } else { 0 }],
        });
    }

    /// The last bar's first tick, while the P-6 plays: its position, time
    /// and the tick's length then, in microseconds.
    #[must_use]
    pub const fn bar(&self) -> Option<(u32, u64, u64)> {
        self.transport.bar()
    }

    /// The record button on a track: cancels the clip it records, else
    /// records into its first empty slot from the next bar. A clip playing
    /// plays on until then.
    pub fn arm(&mut self, track: usize) {
        let Some(clips) = self.clips.get(track) else {
            return;
        };
        let recording =
            |c: &Clip| matches!(c.state(), State::Armed { .. } | State::Recording { .. });
        let scene = clips
            .iter()
            .position(recording)
            .or_else(|| clips.iter().position(|c| c.state() == State::Empty));
        if let Some(scene) = scene {
            self.record(track, scene);
        }
    }

    /// Starts or ends overdubbing a track's playing clip, now (at the last
    /// tick): it takes the P-6's notes on top of its loop, and plays them
    /// live.
    pub fn overdub(&mut self, track: usize, now_us: u64, out: &mut Vec<Out>) {
        let position = self.transport.position();
        let Some(clips) = self.clips.get_mut(track) else {
            return;
        };
        let Some(clip) = clips.iter_mut().find(|c| c.state() == State::Playing) else {
            return;
        };
        let on = !clip.overdub();
        clip.set_overdub(on, position);
        if !on {
            self.changed();
            // What it played live is let go.
            let held = core::mem::take(&mut self.live[track]);
            out.extend(let_go(held, now_us, track));
        }
    }

    /// Records into a clip slot from the next bar, over its loop if it has
    /// one; armed, that's cancelled; recording, it ends at the next bar
    /// line and plays.
    pub fn record(&mut self, track: usize, scene: usize) {
        let bars = self.length(track);
        self.change(track, scene, |clip, position| clip.arm(position, bars));
    }

    /// The length a track records, in bars; 0 until it's ended.
    #[must_use]
    pub fn length(&self, track: usize) -> u8 {
        self.lengths.get(track).copied().unwrap_or(0)
    }

    /// Sets the length a track records from now on: 1 to
    /// [`clip::MOST_BARS`] bars, or 0 until it's ended.
    pub fn set_length(&mut self, track: usize, bars: u8) {
        if let Some(length) = self.lengths.get_mut(track) {
            *length = bars.min(clip::MOST_BARS);
            self.changed();
        }
    }

    /// A clip slot clicked: its loop plays from the next bar, or playing,
    /// plays on. Empty, it records from the next bar if its track's
    /// armed, else stops the track; armed, that's cancelled; recording, it
    /// ends at the next bar line and plays. A one-shot plays through once,
    /// then the track goes back to the clip that played (or was about to),
    /// if any, unless it stops by then.
    pub fn launch(&mut self, track: usize, scene: usize) {
        let back = self.clips.get(track).and_then(|clips| {
            let playing = || {
                clips
                    .iter()
                    .position(|c| matches!(c.state(), State::Playing | State::Queued))
            };
            clips
                .get(scene)
                .filter(|c| c.once())
                .and_then(|_| self.back_to[track].or_else(playing))
                .filter(|&back| back != scene)
        });
        // An empty slot on a track not armed is its stop button.
        if !self.armed(track)
            && self
                .clips
                .get(track)
                .and_then(|c| c.get(scene))
                .is_some_and(|c| c.state() == State::Empty)
        {
            self.stop_clips(track);
            return;
        }
        let bars = self.length(track);
        self.change(track, scene, |clip, position| match clip.state() {
            State::Stopped | State::Queued | State::Ending => clip.queue(),
            State::Empty | State::Armed { .. } | State::Recording { .. } => {
                clip.arm(position, bars);
            }
            State::Playing => {}
        });
        if let Some(b) = self.back_to.get_mut(track) {
            *b = back;
        }
    }

    /// Makes a one-shot stop its track when it's played, or go back.
    pub fn set_stops(&mut self, track: usize, scene: usize, stops: bool) {
        if self
            .clips
            .get_mut(track)
            .and_then(|c| c.get_mut(scene))
            .is_some_and(|c| c.set_stops(stops))
        {
            self.changed();
        }
    }

    /// Makes a clip a one-shot, or a loop again.
    pub fn set_once(&mut self, track: usize, scene: usize, once: bool) {
        if self
            .clips
            .get_mut(track)
            .and_then(|c| c.get_mut(scene))
            .is_some_and(|c| c.set_once(once))
        {
            self.changed();
        }
    }

    /// Does `what` to a clip, given its track's length for recordings; if
    /// it then plays or records, the track's other clips stop.
    fn change(&mut self, track: usize, scene: usize, what: impl FnOnce(&mut Clip, Option<u32>)) {
        self.ending_overdub(track);
        if let Some(back) = self.back_to.get_mut(track) {
            *back = None;
        }
        let position = self.transport.position();
        let Some(clips) = self.clips.get_mut(track) else {
            return;
        };
        let Some(clip) = clips.get_mut(scene) else {
            return;
        };
        what(clip, position);
        if clip.active() {
            for (other, clip) in clips.iter_mut().enumerate() {
                if other != scene {
                    clip.stop(position);
                }
            }
        }
    }

    /// A scene launched: on each track its clip plays from the next bar,
    /// or, an empty slot, the track stops; unless the scene's clips are
    /// all fills (one-shots that go back), which play over the rest.
    pub fn launch_scene(&mut self, scene: usize) {
        let mut clips = self
            .clips
            .iter()
            .filter_map(|track| track.get(scene))
            .filter(|clip| clip.has_loop())
            .peekable();
        let fills = clips.peek().is_some() && clips.all(|clip| clip.once() && !clip.stops());
        for track in 0..TRACKS {
            match self.clips[track].get(scene) {
                Some(clip) if clip.has_loop() => {
                    if !clip.active() || clip.state() == State::Ending {
                        self.launch(track, scene);
                    }
                }
                // Recording, or about to, in this scene's slot: it goes on.
                Some(clip)
                    if matches!(clip.state(), State::Armed { .. } | State::Recording { .. }) => {}
                Some(_) if !fills => self.stop_clips(track),
                Some(_) | None => {}
            }
        }
    }

    /// Stops a track at the next bar.
    pub fn stop(&mut self, track: usize) {
        self.stop_clips(track);
    }

    /// Stops every track at the next bar.
    pub fn stop_all(&mut self) {
        (0..TRACKS).for_each(|track| self.stop_clips(track));
    }

    /// A track's overdub about to end, by what's asked of it: what it
    /// added is kept.
    fn ending_overdub(&mut self, track: usize) {
        if self
            .clips
            .get(track)
            .is_some_and(|c| c.iter().any(Clip::overdub))
        {
            self.changed();
        }
    }

    /// Stops a track's clips at the next bar.
    fn stop_clips(&mut self, track: usize) {
        self.ending_overdub(track);
        if let Some(back) = self.back_to.get_mut(track) {
            *back = None;
        }
        let position = self.transport.position();
        if let Some(clips) = self.clips.get_mut(track) {
            for clip in clips {
                clip.stop(position);
            }
        }
    }

    /// Mutes or unmutes a track.
    pub fn set_muted(&mut self, track: usize, muted: bool, now_us: u64, out: &mut Vec<Out>) {
        let at = self.horizon_us.max(now_us);
        if let (Some(m), Some(clips)) = (self.muted.get_mut(track), self.clips.get_mut(track)) {
            *m = muted;
            for clip in clips {
                out.extend(let_go(clip.set_muted(muted), at, track));
            }
            self.changed();
        }
    }

    /// Takes a track away with its clips, as its part is: the tracks after
    /// it move down one, as their parts do, and an empty one comes in at
    /// the end. What they play is let go on their old channels and plays
    /// on, on their new ones.
    pub fn remove_track(&mut self, track: usize, now_us: u64, out: &mut Vec<Out>) {
        if track >= TRACKS {
            return;
        }
        let at = self.horizon_us.max(now_us);
        for moved in track..TRACKS {
            for clip in &mut self.clips[moved] {
                out.extend(let_go(clip.silence(), at, moved));
            }
            out.extend(let_go(core::mem::take(&mut self.live[moved]), at, moved));
        }
        let last = TRACKS - 1;
        self.clips[track..].rotate_left(1);
        self.clips[last] = Default::default();
        self.back_to[track..].rotate_left(1);
        self.back_to[last] = None;
        self.muted[track..].rotate_left(1);
        self.muted[last] = false;
        self.lengths[track..].rotate_left(1);
        self.lengths[last] = 0;
        self.from_keys[track..].rotate_left(1);
        self.from_keys[last] = false;
        self.early[track..].rotate_left(1);
        self.early[last].clear();
        self.heard[track..].rotate_left(1);
        self.heard[last].clear();
        let below = self.armed & ((1 << track) - 1);
        self.armed = below | ((self.armed >> (track + 1)) << track);
        self.changed();
    }

    /// Quantises a clip's notes, or puts them back ([`Clip::quantise`]).
    pub fn quantise(&mut self, track: usize, scene: usize) {
        if self
            .clips
            .get_mut(track)
            .and_then(|c| c.get_mut(scene))
            .is_some_and(Clip::quantise)
        {
            self.changed();
        }
    }

    /// Doubles a clip's loop ([`Clip::double`]).
    pub fn double(&mut self, track: usize, scene: usize) {
        if self
            .clips
            .get_mut(track)
            .and_then(|c| c.get_mut(scene))
            .is_some_and(Clip::double)
        {
            self.changed();
        }
    }

    /// Names a clip with a loop, "" for none.
    pub fn name(&mut self, track: usize, scene: usize, name: &str) {
        if self
            .clips
            .get_mut(track)
            .and_then(|c| c.get_mut(scene))
            .is_some_and(|clip| clip.set_name(name))
        {
            self.changed();
        }
    }

    /// Forgets a clip's loop.
    pub fn clear(&mut self, track: usize, scene: usize, now_us: u64, out: &mut Vec<Out>) {
        let at = self.horizon_us.max(now_us);
        if let Some(clip) = self.clips.get_mut(track).and_then(|c| c.get_mut(scene)) {
            out.extend(let_go(clip.clear(), at, track));
            self.changed();
        }
    }

    /// A message from the P-6, arrived at `now_us`: gives what to send.
    pub fn receive(&mut self, bytes: &[u8], now_us: u64, out: &mut Vec<Out>) {
        match *bytes {
            [CLOCK, ..] => self.clock_tick(now_us, out),
            // The P-6 takes Continue as Start.
            [START | CONTINUE, ..] => self.clock_start(now_us, out),
            [STOP, ..] => self.clock_stop(now_us, out),
            // The granular level, moved on the P-6: on or off, and the
            // level to put back.
            [status, LEVEL, level] if status == CONTROL | GRANULAR => {
                self.granular = level > 0;
                if level > 0 {
                    self.level = level & 0x7F;
                }
            }
            [status, key, velocity] if status & 0x0F == GRANULAR => {
                if let Some(velocity) = note_velocity(status, velocity) {
                    self.live_note(key & 0x7F, velocity, now_us, out);
                }
            }
            _ => {}
        }
    }

    /// A note from the P-6's granular track, on the tracks it's the source
    /// of: played live on those armed, and recorded on any recording or
    /// overdubbing.
    fn live_note(&mut self, key: u8, velocity: u8, now_us: u64, out: &mut Vec<Out>) {
        let bit = bit(key);
        if velocity == 0 {
            // Let go wherever it was played, armed or not now.
            for (track, held) in self.live.iter_mut().enumerate() {
                if *held & bit != 0 {
                    *held &= !bit;
                    out.push(note(now_us, track, key, 0));
                }
            }
        }
        let position = self.transport.position_at(now_us);
        if let Some(position) = position {
            for track in 0..TRACKS {
                if !self.records_keys(track) {
                    self.remember_early(track, position, key, velocity);
                }
            }
        }
        let from_p6 = (0..TRACKS)
            .filter(|&track| !self.records_keys(track))
            .fold(0_u8, |tracks, track| tracks | 1 << track);
        let armed = self.armed;
        for (track, clips) in self.clips.iter_mut().enumerate() {
            if from_p6 & (1 << track) == 0 {
                continue;
            }
            let recording = clips
                .iter()
                .any(|c| matches!(c.state(), State::Recording { .. }) || c.overdub());
            if armed & (1 << track) == 0 && !recording {
                continue;
            }
            if let Some(position) = position {
                hear(&mut self.heard[track], position, key, velocity);
                for clip in clips.iter_mut() {
                    clip.record(position, key, velocity);
                }
            }
            let looping = clips
                .iter()
                .any(|c| matches!(c.state(), State::Playing | State::Ending) && !c.overdub());
            if velocity > 0 && !looping {
                self.live[track] |= bit;
                out.push(note(now_us, track, key, velocity));
            }
        }
    }

    /// The looper put away (switched off): every clip stops now, keeping
    /// its loop (a recording under way is thrown away); no track's armed;
    /// the clock stops; and what plays, looped or live, is let go.
    pub fn put_away(&mut self, now_us: u64, out: &mut Vec<Out>) {
        let at = self.horizon_us.max(now_us);
        self.stopped_us = at;
        let position = self.transport.position().unwrap_or(0);
        for (track, clips) in self.clips.iter_mut().enumerate() {
            let mut held = core::mem::take(&mut self.live[track]);
            for clip in clips {
                held |= clip.stop_now(position);
            }
            out.extend(let_go(held, at, track));
        }
        self.back_to = [None; TRACKS];
        self.armed = 0;
        self.early.iter_mut().for_each(Vec::clear);
        self.given_to = None;
        self.transport.stop();
        self.changed();
    }

    /// The clock started, the P-6's or the app's own: every clip from its
    /// top.
    pub fn clock_start(&mut self, now_us: u64, out: &mut Vec<Out>) {
        self.restart(false, now_us, out);
        self.transport.start();
    }

    /// The clock stopped, or the P-6 gone: a pad held now may never send
    /// its note-off, so what was played live is let go too.
    pub fn clock_stop(&mut self, now_us: u64, out: &mut Vec<Out>) {
        self.stopped_us = self.horizon_us.max(now_us);
        self.restart(true, now_us, out);
        self.transport.stop();
    }

    /// A tick of the clock, the P-6's or the app's own: recordings that are
    /// done end, and the loop notes up to [`LOOKAHEAD`] ticks ahead are
    /// given.
    pub fn clock_tick(&mut self, now_us: u64, out: &mut Vec<Out>) {
        let Some(position) = self.transport.clock(now_us) else {
            return;
        };
        let mut changed = false;
        for clip in self.clips.iter_mut().flatten() {
            changed |= clip.reached(position);
        }
        let from = self.given_to.map_or(position, |given| given + 1);
        let mut due = core::mem::take(&mut self.due);
        for ahead in from..=position + LOOKAHEAD {
            let at = self
                .transport
                .time_of(ahead)
                .unwrap_or(now_us)
                .saturating_sub(self.latency_us)
                .max(now_us)
                .max(self.stopped_us.saturating_add(1));
            self.horizon_us = self.horizon_us.max(at);
            for (track, clips) in self.clips.iter_mut().enumerate() {
                due.clear();
                let (mut done, mut stops) = (false, false);
                for clip in clips.iter_mut() {
                    match clip.play(ahead, self.quantum, &mut due) {
                        Played::Notes => {}
                        Played::Recording => {
                            changed = true;
                            // Played just before: on its first tick.
                            let early = &self.early[track];
                            for &(_, key, velocity) in
                                early.iter().filter(|&&(at, ..)| at + clip::GRID >= ahead)
                            {
                                clip.record(ahead, key, velocity);
                            }
                        }
                        Played::Done => {
                            done = true;
                            stops |= clip.stops();
                        }
                    }
                }
                // A one-shot played: its track goes back, on the beat, unless
                // it stops (Then Stop, as it's set now: it can change while
                // the clip's queued or playing).
                if done
                    && let Some(back) = self.back_to[track].take()
                    && !stops
                    && let Some(clip) = clips.get_mut(back)
                {
                    clip.start(ahead);
                    clip.play(ahead, self.quantum, &mut due);
                }
                // A clip ending lets go before the next one plays.
                due.sort_by_key(|&(_, velocity)| velocity > 0);
                out.extend(due.iter().map(|&(n, v)| note(at, track, n, v)));
            }
        }
        due.clear();
        self.due = due;
        self.given_to = Some(position + LOOKAHEAD);
        if changed {
            self.changed();
        }
    }

    /// What would be kept changed.
    const fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// Start or Stop: every loop lets go, after what's already been given,
    /// and a recording under way starts again from the next bar. `live`:
    /// what's played live lets go as well, each note once.
    fn restart(&mut self, live: bool, now_us: u64, out: &mut Vec<Out>) {
        (0..TRACKS).for_each(|track| self.ending_overdub(track));
        let (at, position) = (self.horizon_us.max(now_us), self.transport.position());
        for (track, clips) in self.clips.iter_mut().enumerate() {
            let mut held = if live {
                core::mem::take(&mut self.live[track])
            } else {
                0
            };
            for clip in clips {
                clip.restart(position);
                held |= clip.silence();
            }
            out.extend(let_go(held, at, track));
        }
        // Notes played early for the old run's next bar aren't the new
        // run's.
        self.early.iter_mut().for_each(Vec::clear);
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

    /// Track 2 (part 2) armed, the P-6 started.
    fn recording() -> Rig {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.looper.arm(1);
        rig.start();
        rig.to(0);
        // Ended as it starts: a bar long.
        rig.looper.arm(1);
        rig.out.clear();
        rig
    }

    #[test]
    fn arming_a_track_switches_the_granular_sound_off_and_none_leaves_it() {
        let mut rig = Rig::new();
        rig.looper.set_level(90);
        rig.looper.arm_only(Some(0), 5, &mut rig.out);
        rig.looper.arm_only(Some(3), 6, &mut rig.out);
        rig.looper.arm_only(None, 7, &mut rig.out);
        assert!(!rig.looper.granular());
        rig.looper.set_granular(true, 8, &mut rig.out);
        let sent: Vec<_> = rig.out.iter().map(|o| (o.at_us, o.dest, o.bytes)).collect();
        assert_eq!(
            sent,
            [(5, Dest::P6, [0xB3, 7, 0]), (8, Dest::P6, [0xB3, 7, 90])]
        );
    }

    #[test]
    fn a_session_loaded_keeps_the_level_last_set_on_the_p6() {
        let mut rig = Rig::new();
        rig.send(&[0xB3, 7, 64]);
        rig.looper.arm_only(Some(0), 5, &mut rig.out);
        rig.looper.load([], rig.now, &mut rig.out);
        rig.looper.set_granular(true, 6, &mut rig.out);
        assert_eq!(rig.out.last().map(|o| o.bytes), Some([0xB3, 7, 64]));
    }

    #[test]
    fn the_level_put_back_is_the_one_last_set_on_the_p6() {
        let mut rig = Rig::new();
        rig.send(&[0xB3, 7, 64]);
        rig.looper.arm_only(Some(0), 5, &mut rig.out);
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
    fn the_p6_plays_the_armed_part_live() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(2), rig.now, &mut rig.out);
        rig.send(&[0x93, 60, 100]);
        // Selection moves while the note is held: it's let go on part 3.
        rig.looper.arm_only(Some(4), rig.now, &mut rig.out);
        rig.send(&[0x83, 60, 64]);
        let now = rig.now;
        assert_eq!(rig.keys(), [(now, [0x92, 60, 100]), (now, [0x82, 60, 0])]);
    }

    #[test]
    fn every_recording_track_takes_the_p6s_notes_not_only_the_first_armed() {
        let mut rig = recording();
        // Track 4 armed too: recording from the next bar.
        rig.looper.arm(3);
        rig.to(96);
        rig.out.clear();
        rig.send(&[0x93, 60, 100]);
        let now = rig.now;
        // Heard live on it as it records; track 2's loop plays its own.
        assert_eq!(rig.keys(), [(now, [0x93, 60, 100])]);
        rig.to(108);
        rig.send(&[0x83, 60, 64]);
        rig.looper.arm(3);
        rig.to(192);
        assert_eq!(rig.looper.clips()[3][0].state(), State::Playing);
        rig.keys();
        rig.to(190 + 96);
        assert!(rig.keys().iter().any(|(_, b)| *b == [0x93, 60, 100]));
    }

    /// Track 2 with a bar's loop of note 60 in scene 1, playing, and of
    /// note 62 in scene 2, stopped; the clock at tick 190.
    fn two_clips() -> Rig {
        let mut rig = recording();
        rig.send(&[0x93, 60, 100]);
        rig.to(12);
        rig.send(&[0x83, 60, 64]);
        // Asked more than half a bar ahead: it records from the next.
        rig.to(40);
        rig.looper.launch(1, 1);
        rig.to(96);
        rig.send(&[0x93, 62, 100]);
        rig.to(108);
        rig.send(&[0x83, 62, 64]);
        // Ended in its first bar: a bar long.
        rig.looper.launch(1, 1);
        rig.to(200);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Playing);
        rig.looper.stop(1);
        rig.to(280);
        rig.looper.launch(1, 0);
        rig.to(380);
        rig.out.clear();
        rig
    }

    #[test]
    fn a_clip_launched_plays_from_the_next_bar_and_the_other_stops_then() {
        let mut rig = two_clips();
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing);
        rig.looper.launch(1, 1);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Queued);
        rig.to(382);
        let notes: Vec<_> = rig.keys().into_iter().map(|(_, b)| b).collect();
        // Scene 1's note let go, then scene 2's from its top.
        assert_eq!(notes, [[0x91, 62, 100]]);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Stopped);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Playing);
    }

    #[test]
    fn a_two_bar_clip_launched_mid_way_starts_from_its_top() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(0), rig.now, &mut rig.out);
        rig.looper.launch(0, 0);
        rig.start();
        rig.to(0);
        rig.send(&[0x93, 60, 100]);
        rig.to(6);
        rig.send(&[0x83, 60, 64]);
        // Ended in its second bar: two bars long.
        rig.to(130);
        rig.looper.launch(0, 0);
        rig.to(192);
        assert_eq!(rig.looper.clips()[0][0].bars(), 2);
        rig.looper.stop(0);
        rig.to(380);
        rig.looper.launch(0, 0);
        rig.out.clear();
        // Bar 4 (tick 384): the clip's first bar, not its second.
        rig.to(382);
        let keys = rig.keys();
        assert_eq!(keys, [(rig.time_of(384), [0x90, 60, 100])]);
        assert_eq!(rig.looper.clips()[0][0].loop_from(), Some(384));
    }

    #[test]
    fn a_recording_ends_at_the_bar_line_after_record_or_stop_and_is_kept() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.looper.arm(1);
        rig.start();
        rig.to(0);
        rig.send(&[0x93, 60, 100]);
        // Stopped in its third bar, the note still held: three bars.
        rig.to(230);
        rig.looper.stop(1);
        rig.keys();
        rig.to(400);
        let clip = &rig.looper.clips()[1][0];
        assert_eq!((clip.state(), clip.bars()), (State::Stopped, 3));
        assert_eq!(clip.notes().collect::<Vec<_>>(), [(0, 60, 100), (0, 60, 0)]);
        assert!(rig.keys().iter().all(|(_, b)| b[2] == 0), "not played");
        // Not ended: eight bars, the most.
        rig.looper.record(1, 1);
        rig.to(2000);
        assert_eq!(rig.looper.clips()[1][1].bars(), 8);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Playing);
    }

    #[test]
    fn a_recording_stopped_as_it_ends_is_kept_and_stops() {
        let mut rig = recording();
        rig.send(&[0x93, 60, 100]);
        rig.to(12);
        rig.send(&[0x83, 60, 64]);
        rig.to(80);
        rig.keys();
        rig.looper.stop(1);
        rig.to(200);
        let clip = &rig.looper.clips()[1][0];
        assert_eq!(clip.state(), State::Stopped);
        assert_eq!(
            clip.notes().collect::<Vec<_>>(),
            [(0, 60, 100), (12, 60, 0)]
        );
        assert!(
            rig.keys().iter().all(|(_, b)| b[1] != 60 || b[0] == 0x81),
            "not played"
        );
    }

    #[test]
    fn an_overdub_ended_by_stop_lets_held_notes_go_where_they_were() {
        let mut rig = two_clips();
        rig.to(400);
        rig.looper.overdub(1, rig.now, &mut rig.out);
        rig.send(&[0x93, 64, 100]);
        rig.to(420);
        rig.looper.stop(1);
        // Tick 420 is 36 into the loop.
        let notes: Vec<_> = rig.looper.clips()[1][0].notes().collect();
        assert!(
            notes.contains(&(16, 64, 100)) && notes.contains(&(36, 64, 0)),
            "{notes:?}"
        );
    }

    #[test]
    fn a_track_removed_takes_its_clips_and_the_tracks_after_it_move_down() {
        let mut rig = two_clips();
        rig.looper.arm_only(Some(3), rig.now, &mut rig.out);
        rig.looper.set_muted(4, true, rig.now, &mut rig.out);
        // Its loop's note sounding, from 384 to 396.
        rig.to(390);
        rig.out.clear();
        rig.looper.remove_track(0, rig.now, &mut rig.out);
        // Track 1's playing loop let go on its own channel, now track 0's.
        assert!(rig.keys().iter().any(|&(_, bytes)| bytes == [0x81, 60, 0]));
        assert_eq!(rig.looper.clips()[0][0].state(), State::Playing);
        assert!(
            rig.looper.clips()[1]
                .iter()
                .all(|c| c.state() == State::Empty)
        );
        assert!(rig.looper.armed(2) && !rig.looper.armed(3));
        assert!(rig.looper.muted(3) && !rig.looper.muted(4));
        assert!(
            rig.looper.clips()[TRACKS - 1]
                .iter()
                .all(|c| c.state() == State::Empty)
        );
        // Its loop plays on, on track 0's channel.
        rig.to(480);
        assert!(
            rig.keys()
                .iter()
                .any(|&(_, bytes)| bytes == [0x90, 60, 100])
        );
    }

    #[test]
    fn put_away_every_clip_stops_now_nothing_armed_and_what_plays_is_let_go() {
        let mut rig = two_clips();
        rig.looper.arm_only(Some(3), rig.now, &mut rig.out);
        // Its loop's note sounding, from 384 to 396.
        rig.to(390);
        rig.out.clear();
        rig.looper.put_away(rig.now, &mut rig.out);
        assert!(rig.keys().iter().any(|&(_, bytes)| bytes == [0x81, 60, 0]));
        let clips = rig.looper.clips();
        assert!(clips.iter().flatten().all(|c| !c.active()), "all stopped");
        assert_eq!(clips[1][0].state(), State::Stopped, "its loop kept");
        assert!((0..TRACKS).all(|track| !rig.looper.armed(track)));
        assert!(!rig.looper.playing());
    }

    #[test]
    fn a_one_shot_overdubbed_lets_held_notes_go_as_it_stops() {
        let mut rig = two_clips();
        rig.to(400);
        rig.looper.overdub(1, rig.now, &mut rig.out);
        rig.looper.set_once(1, 0, true);
        rig.send(&[0x93, 64, 100]);
        // Held past its top at 480, where it stops.
        rig.to(490);
        let clip = &rig.looper.clips()[1][0];
        assert_eq!(clip.state(), State::Stopped);
        let notes: Vec<_> = clip.notes().collect();
        assert!(
            notes.contains(&(16, 64, 100)) && notes.contains(&(0, 64, 0)),
            "{notes:?}"
        );
    }

    #[test]
    fn capture_lets_an_overdubs_held_notes_go_where_they_were() {
        let mut rig = two_clips();
        rig.to(400);
        rig.looper.overdub(1, rig.now, &mut rig.out);
        rig.send(&[0x93, 64, 100]);
        rig.to(420);
        assert!(rig.looper.capture(1, 2, rig.now, &mut rig.out));
        // Tick 420 is 36 into the loop.
        let notes: Vec<_> = rig.looper.clips()[1][0].notes().collect();
        assert!(
            notes.contains(&(16, 64, 100)) && notes.contains(&(36, 64, 0)),
            "{notes:?}"
        );
    }

    #[test]
    fn a_doubled_clip_plays_on_and_its_second_half_takes_an_overdub() {
        let mut rig = two_clips();
        rig.to(400);
        rig.looper.double(1, 0);
        let clip = &rig.looper.clips()[1][0];
        assert_eq!((clip.bars(), clip.length()), (2, 192));
        assert_eq!(
            clip.notes().collect::<Vec<_>>(),
            [(0, 60, 100), (12, 60, 0), (96, 60, 100), (108, 60, 0)]
        );
        // It played from 288: 400 is 112 in, its second half. Its top
        // comes at 480 as it would have.
        rig.keys();
        rig.to(478);
        assert_eq!(rig.keys(), [(rig.time_of(480), [0x91, 60, 100])]);
        // Overdubbed in the second half only.
        rig.to(576);
        rig.looper.overdub(1, rig.now, &mut rig.out);
        rig.send(&[0x93, 64, 100]);
        rig.to(580);
        rig.send(&[0x83, 64, 64]);
        let notes: Vec<_> = rig.looper.clips()[1][0].notes().collect();
        assert!(notes.contains(&(96, 64, 100)) && !notes.contains(&(0, 64, 100)));
    }

    #[test]
    fn eight_bars_or_a_recording_dont_double() {
        let mut rig = recording();
        let revision = rig.looper.revision();
        rig.looper.double(1, 0);
        assert_eq!(rig.looper.clips()[1][0].bars(), 1);
        assert_eq!(rig.looper.revision(), revision);
        let mut clip = Clip::with_notes(8, [(0, 60, 100)]);
        assert!(!clip.double());
    }

    #[test]
    fn a_one_shot_plays_once_then_its_track_goes_back_on_the_beat() {
        let mut rig = two_clips();
        rig.looper.set_once(1, 1, true);
        rig.looper.launch(1, 1);
        rig.to(382);
        rig.keys();
        assert_eq!(rig.looper.clips()[1][1].state(), State::Playing);
        // Its bar ends at 480: scene 1 again, from its top, then.
        rig.to(477);
        rig.keys();
        rig.to(478);
        assert_eq!(rig.keys(), [(rig.time_of(480), [0x91, 60, 100])]);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Stopped);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing);
        assert_eq!(rig.looper.clips()[1][0].loop_from(), Some(480));
        assert!(rig.looper.clips()[1][1].once(), "still a one-shot");
    }

    #[test]
    fn a_one_shot_that_stops_plays_once_then_leaves_its_track_silent() {
        let mut rig = two_clips();
        rig.looper.set_once(1, 1, true);
        rig.looper.set_stops(1, 1, true);
        assert!(rig.looper.clips()[1][1].stops());
        rig.looper.launch(1, 1);
        rig.to(382);
        rig.keys();
        assert_eq!(rig.looper.clips()[1][1].state(), State::Playing);
        // Its bar ends at 480: nothing after it.
        rig.to(700);
        assert!(
            rig.keys()
                .iter()
                .all(|(_, m)| m[2] == 0 || m[0] & 0xF0 == 0x80),
            "only lets go"
        );
        assert!(rig.looper.clips()[1].iter().all(|c| !c.active()));
        assert!(
            rig.looper.clips()[1][1].once() && rig.looper.clips()[1][1].stops(),
            "kept as it was"
        );
    }

    #[test]
    fn then_stop_set_as_a_one_shot_plays_decides_its_end() {
        // Set while it plays: it stops.
        let mut rig = two_clips();
        rig.looper.set_once(1, 1, true);
        rig.looper.launch(1, 1);
        rig.to(382);
        rig.keys();
        rig.looper.set_stops(1, 1, true);
        rig.to(700);
        rig.keys();
        assert!(rig.looper.clips()[1].iter().all(|c| !c.active()), "stopped");
        // Unset while it plays: it goes back.
        let mut rig = two_clips();
        rig.looper.set_once(1, 1, true);
        rig.looper.set_stops(1, 1, true);
        rig.looper.launch(1, 1);
        rig.to(382);
        rig.keys();
        rig.looper.set_stops(1, 1, false);
        rig.to(478);
        rig.keys();
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing, "back");
    }

    #[test]
    fn only_a_one_shot_stops_and_a_loop_again_no_longer_does() {
        let mut rig = two_clips();
        rig.looper.set_stops(1, 1, true);
        assert!(!rig.looper.clips()[1][1].stops(), "a loop doesn't");
        rig.looper.set_once(1, 1, true);
        rig.looper.set_stops(1, 1, true);
        rig.looper.set_once(1, 1, false);
        assert!(!rig.looper.clips()[1][1].stops());
        rig.looper.set_once(1, 1, true);
        assert!(
            !rig.looper.clips()[1][1].stops(),
            "made a one-shot again, it goes back"
        );
    }

    #[test]
    fn an_ending_set_to_play_once_again_stays_an_ending() {
        let mut rig = two_clips();
        rig.looper.set_once(1, 1, true);
        rig.looper.set_stops(1, 1, true);
        let revision = rig.looper.revision();
        rig.looper.set_once(1, 1, true);
        assert!(rig.looper.clips()[1][1].stops());
        assert_eq!(rig.looper.revision(), revision, "nothing changed");
    }

    #[test]
    fn a_loop_made_a_one_shot_as_it_plays_ends_at_its_next_top() {
        let mut rig = two_clips();
        // Scene 1 plays from 288, a bar long: past its first passes.
        rig.to(500);
        rig.looper.set_once(1, 0, true);
        // Played ahead: its top at 576 is reached at 574.
        rig.to(570);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing);
        rig.to(576);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Stopped);
    }

    #[test]
    fn a_one_shot_stopped_or_from_silence_doesnt_go_back() {
        let mut rig = two_clips();
        rig.looper.set_once(1, 1, true);
        rig.looper.launch(1, 1);
        rig.to(400);
        rig.looper.stop(1);
        rig.to(600);
        assert!(rig.looper.clips()[1].iter().all(|c| !c.active()));
        // Launched with nothing playing: once, then nothing.
        rig.looper.launch(1, 1);
        rig.to(800);
        assert!(rig.looper.clips()[1].iter().all(|c| !c.active()));
    }

    #[test]
    fn recording_into_a_one_shot_makes_it_a_loop() {
        let mut rig = two_clips();
        let revision = rig.looper.revision();
        rig.looper.set_once(1, 1, true);
        assert_ne!(rig.looper.revision(), revision);
        rig.looper.record(1, 1);
        assert!(!rig.looper.clips()[1][1].once());
        assert!(!Clip::new().set_once(true), "an empty slot can't be one");
    }

    #[test]
    fn quantising_snaps_notes_to_sixteenths_keeping_their_lengths_and_undoes() {
        // 60 a little late, 62 early and held over the loop's end.
        let played = [(0, 62, 0), (8, 60, 100), (20, 60, 0), (92, 62, 100)];
        let mut clip = Clip::with_notes(1, played);
        assert!(clip.quantise() && clip.quantised());
        assert_eq!(
            clip.notes().collect::<Vec<_>>(),
            [(6, 60, 100), (18, 60, 0), (90, 62, 100), (94, 62, 0)]
        );
        assert!(clip.quantise() && !clip.quantised());
        assert_eq!(clip.notes().collect::<Vec<_>>(), played);
    }

    #[test]
    fn quantising_ends_a_note_where_the_next_of_its_pitch_starts() {
        // The first moved later, the second earlier: they'd overlap.
        let mut clip = Clip::with_notes(1, [(3, 60, 100), (10, 60, 0), (14, 60, 100), (17, 60, 0)]);
        assert!(clip.quantise());
        assert_eq!(
            clip.notes().collect::<Vec<_>>(),
            [(6, 60, 100), (12, 60, 0), (12, 60, 100), (15, 60, 0)]
        );
    }

    #[test]
    fn a_quantised_clip_changed_keeps_its_notes_as_they_are() {
        let mut rig = two_clips();
        let revision = rig.looper.revision();
        rig.looper.quantise(1, 0);
        assert_ne!(rig.looper.revision(), revision);
        assert!(rig.looper.clips()[1][0].quantised());
        rig.looper.double(1, 0);
        assert!(
            !rig.looper.clips()[1][0].quantised(),
            "doubled: nothing to undo"
        );
        let mut empty = Clip::new();
        assert!(!empty.quantise());
    }

    #[test]
    fn a_track_from_the_keys_records_its_part_moved_back_by_the_input_delay() {
        let mut rig = Rig::new();
        rig.looper.set_from_keys(1, true, rig.now, &mut rig.out);
        rig.looper.set_input_delay_us(10_000);
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        assert!(rig.looper.granular(), "the P-6's sound stays");
        rig.looper.arm(1);
        rig.start();
        rig.to(11);
        // Played at tick 12, come 10 ms late; part 2 is channel 2.
        let late = rig.time_of(12) + 10_000;
        rig.looper.receive_keys(&[0x91, 64, 90], late);
        // The P-6's notes and other parts' aren't recorded here.
        rig.send(&[0x93, 60, 100]);
        rig.looper.receive_keys(&[0x92, 67, 90], late);
        rig.to(24);
        rig.looper.receive_keys(&[0x81, 64, 0], rig.now);
        rig.looper.arm(1);
        rig.to(96);
        let clip = &rig.looper.clips()[1][0];
        assert_eq!(clip.state(), State::Playing);
        assert_eq!(
            clip.notes().collect::<Vec<_>>(),
            [(12, 64, 90), (24, 64, 0)]
        );
        assert!(
            rig.keys().iter().all(|(_, b)| b[1] != 60),
            "the P-6's note isn't played on it"
        );
    }

    #[test]
    fn with_no_p6_every_track_records_its_part_on_the_keys() {
        let mut rig = Rig::new();
        rig.looper.set_keys_only(true);
        assert!(rig.looper.records_keys(1));
        assert!(!rig.looper.from_keys(1), "its own choice kept for a P-6");
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.looper.arm(1);
        rig.start();
        rig.to(11);
        rig.looper.receive_keys(&[0x91, 64, 90], rig.time_of(12));
        rig.to(24);
        rig.looper.receive_keys(&[0x81, 64, 0], rig.now);
        rig.looper.arm(1);
        rig.to(96);
        assert_eq!(
            rig.looper.clips()[1][0].notes().collect::<Vec<_>>(),
            [(12, 64, 90), (24, 64, 0)]
        );
        rig.looper.set_keys_only(false);
        assert!(!rig.looper.records_keys(1));
    }

    #[test]
    fn with_no_p6_a_note_on_a_channel_with_no_track_is_ignored() {
        let mut rig = Rig::new();
        rig.looper.set_keys_only(true);
        assert!(!rig.looper.records_keys(TRACKS));
        rig.start();
        rig.to(11);
        // Drums on channel 10, past the last track.
        rig.looper.receive_keys(&[0x99, 36, 100], rig.now);
        rig.looper.receive_keys(&[0x8F, 36, 0], rig.now);
    }

    #[test]
    fn record_asked_under_half_a_bar_before_it_counts_in_a_bar_more() {
        let mut rig = Rig::new();
        rig.start();
        rig.to(50);
        rig.looper.arm(1);
        assert_eq!(rig.looper.clips()[1][0].count_in(96), Some((50, 192)));
        rig.to(150);
        assert!(matches!(
            rig.looper.clips()[1][0].state(),
            State::Armed { .. }
        ));
        rig.to(192);
        assert!(matches!(
            rig.looper.clips()[1][0].state(),
            State::Recording { start: 192, .. }
        ));
        // Half a bar or more ahead: the next bar.
        let mut rig = Rig::new();
        rig.start();
        rig.to(48);
        rig.looper.arm(1);
        assert_eq!(rig.looper.clips()[1][0].count_in(96), Some((48, 96)));
    }

    #[test]
    fn arming_is_exclusive_among_a_sources_tracks_and_an_empty_slot_off_it_stops() {
        let mut rig = Rig::new();
        rig.looper.set_from_keys(2, true, rig.now, &mut rig.out);
        rig.looper.set_armed(0, false, rig.now, &mut rig.out);
        rig.looper.set_armed(2, false, rig.now, &mut rig.out);
        // The P-6's track and the keys' are armed together.
        assert!(rig.looper.armed(0) && rig.looper.armed(2));
        // Another P-6 track takes over from the first; added, both are.
        rig.looper.set_armed(1, false, rig.now, &mut rig.out);
        assert!(!rig.looper.armed(0) && rig.looper.armed(1) && rig.looper.armed(2));
        rig.looper.set_armed(0, true, rig.now, &mut rig.out);
        assert!(rig.looper.armed(0) && rig.looper.armed(1));
        // Again: disarmed.
        rig.looper.set_armed(0, false, rig.now, &mut rig.out);
        assert!(!rig.looper.armed(0));
        // Not armed, an empty slot stops its track; armed, it records.
        rig.looper.launch(0, 0);
        assert_eq!(rig.looper.clips()[0][0].state(), State::Empty);
        rig.looper.launch(1, 0);
        assert!(matches!(
            rig.looper.clips()[1][0].state(),
            State::Armed { .. }
        ));
    }

    #[test]
    fn a_clip_armed_before_stop_and_start_records_from_the_next_bar() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.start();
        rig.to(5000);
        rig.looper.arm(1);
        rig.send(&[0xFC]);
        rig.start();
        rig.to(200);
        // Counted in from the new start, not the old run's position.
        assert!(matches!(
            rig.looper.clips()[1][0].state(),
            State::Recording { .. }
        ));
    }

    #[test]
    fn launching_a_scene_leaves_a_track_recording_in_it_recording() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.looper.arm(1);
        rig.start();
        rig.to(10);
        rig.looper.launch_scene(0);
        rig.to(200);
        assert!(matches!(
            rig.looper.clips()[1][0].state(),
            State::Recording { .. }
        ));
    }

    #[test]
    fn stop_lets_go_of_notes_played_live() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.start();
        rig.to(10);
        rig.send(&[0x93, 60, 100]);
        rig.keys();
        // The P-6 stops, or goes, with the pad held: its note-off won't come.
        rig.send(&[0xFC]);
        assert!(rig.keys().iter().any(|(_, bytes)| *bytes == [0x81, 60, 0]));
    }

    #[test]
    fn a_new_recording_isnt_a_one_shot() {
        let mut rig = two_clips();
        rig.looper.record(1, 0);
        rig.looper.set_once(1, 0, true);
        let at = rig.next + TICKS_PER_BAR * 2;
        rig.to(at);
        assert!(!rig.looper.clips()[1][0].once());
    }

    #[test]
    fn naming_an_empty_clip_changes_nothing() {
        let mut rig = two_clips();
        let revision = rig.looper.revision();
        rig.looper.name(1, 5, "Nothing");
        assert_eq!(rig.looper.revision(), revision);
    }

    #[test]
    fn a_clips_name_goes_with_its_notes() {
        let mut rig = two_clips();
        rig.looper.name(1, 0, "  Riff ");
        assert_eq!(rig.looper.clips()[1][0].name(), "Riff");
        // An empty one takes none.
        rig.looper.name(1, 5, "Nothing");
        assert_eq!(rig.looper.clips()[1][5].name(), "");
        rig.looper.clear(1, 0, rig.now, &mut rig.out);
        assert_eq!(rig.looper.clips()[1][0].name(), "");
    }

    #[test]
    fn a_recording_ended_just_past_a_bar_line_ends_at_it() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.looper.arm(1);
        rig.start();
        rig.to(0);
        rig.send(&[0x93, 60, 100]);
        rig.to(100);
        rig.send(&[0x83, 60, 0]);
        // A beat into bar 3: two bars, what came after dropped.
        rig.to(200);
        rig.send(&[0x93, 62, 100]);
        rig.looper.arm(1);
        rig.to(201);
        let clip = &rig.looper.clips()[1][0];
        assert_eq!((clip.state(), clip.length()), (State::Playing, 192));
        assert_eq!(
            clip.notes().collect::<Vec<_>>(),
            [(0, 60, 100), (100, 60, 0)]
        );
    }

    #[test]
    fn capture_makes_a_clip_of_the_last_phrase_to_the_nearest_bar_line() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.start();
        // An old phrase, then more than a bar of silence.
        rig.to(10);
        rig.send(&[0x93, 50, 100]);
        rig.to(20);
        rig.send(&[0x83, 50, 0]);
        // Two bars from bar 3, a touch early.
        rig.to(190);
        rig.send(&[0x93, 60, 100]);
        rig.to(246);
        rig.send(&[0x83, 60, 0]);
        rig.to(296);
        rig.send(&[0x93, 62, 100]);
        rig.to(306);
        rig.send(&[0x83, 62, 0]);
        // Captured a little late, in bar 5.
        rig.to(396);
        assert!(rig.looper.capture(1, 2, rig.now, &mut rig.out));
        rig.to(397);
        let clip = &rig.looper.clips()[1][2];
        assert_eq!((clip.state(), clip.length()), (State::Playing, 192));
        assert_eq!(
            clip.notes().collect::<Vec<_>>(),
            [(0, 60, 100), (54, 60, 0), (104, 62, 100), (114, 62, 0)]
        );
        // Plays in time: bar 7 is its top.
        rig.keys();
        rig.to(96 * 6);
        assert!(rig.keys().iter().any(|(_, b)| *b == [0x91, 60, 100]));
    }

    #[test]
    fn capture_before_the_bar_line_records_on_till_it() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.start();
        rig.to(0);
        rig.send(&[0x93, 60, 100]);
        rig.to(80);
        assert!(rig.looper.capture(1, 0, rig.now, &mut rig.out));
        assert!(matches!(
            rig.looper.clips()[1][0].state(),
            State::Recording { start: 0, .. }
        ));
        rig.to(90);
        rig.send(&[0x83, 60, 0]);
        rig.to(97);
        let clip = &rig.looper.clips()[1][0];
        assert_eq!((clip.state(), clip.length()), (State::Playing, 96));
        assert_eq!(
            clip.notes().collect::<Vec<_>>(),
            [(0, 60, 100), (90, 60, 0)]
        );
        // Nothing played, nothing captured.
        let mut rig = Rig::new();
        rig.start();
        rig.to(100);
        assert!(!rig.looper.capture(1, 0, rig.now, &mut rig.out));
    }

    #[test]
    fn a_track_with_a_length_records_that_many_bars_then_plays() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.looper.set_length(1, 2);
        rig.looper.arm(1);
        rig.start();
        rig.to(0);
        rig.send(&[0x93, 60, 100]);
        rig.to(100);
        rig.send(&[0x83, 60, 0]);
        rig.to(191);
        assert!(matches!(
            rig.looper.clips()[1][0].state(),
            State::Recording { .. }
        ));
        rig.to(192);
        let clip = &rig.looper.clips()[1][0];
        assert_eq!((clip.state(), clip.length()), (State::Playing, 192));
        assert_eq!(rig.looper.length(1), 2);
        // Kept, and free again with 0.
        rig.looper.set_length(1, 0);
        assert_eq!(rig.looper.length(1), 0);
    }

    #[test]
    fn a_downbeat_played_a_touch_early_is_recorded_on_the_first_tick() {
        let mut rig = Rig::new();
        rig.looper.arm_only(Some(1), rig.now, &mut rig.out);
        rig.start();
        rig.to(40);
        rig.looper.arm(1);
        rig.to(95);
        rig.send(&[0x93, 60, 100]);
        rig.to(100);
        rig.send(&[0x83, 60, 64]);
        rig.to(192);
        let notes: Vec<_> = rig.looper.clips()[1][0].notes().collect();
        assert_eq!(notes, [(0, 60, 100), (4, 60, 0)]);
    }

    #[test]
    fn a_downbeat_played_a_sixteenth_early_is_recorded_on_the_first_tick() {
        let mut rig = Rig::new();
        rig.looper.set_from_keys(1, true, rig.now, &mut rig.out);
        rig.looper.set_input_delay_us(0);
        rig.start();
        rig.to(40);
        rig.looper.arm(1);
        // Five ticks early, from the keys; one before that is too early.
        rig.to(89);
        rig.looper.receive_keys(&[0x91, 62, 80], rig.now);
        rig.looper.receive_keys(&[0x81, 62, 0], rig.now);
        rig.to(91);
        rig.looper.receive_keys(&[0x91, 64, 90], rig.now);
        rig.to(100);
        rig.looper.receive_keys(&[0x81, 64, 0], rig.now);
        rig.to(192);
        let notes: Vec<_> = rig.looper.clips()[1][0].notes().collect();
        assert_eq!(notes, [(0, 64, 90), (4, 64, 0)]);
    }

    #[test]
    fn with_half_a_bar_quantise_a_clip_launched_starts_at_the_next_half_bar() {
        let mut rig = two_clips();
        rig.looper.set_quantum(48);
        rig.to(400);
        rig.looper.launch(1, 1);
        // Tick 432 is given two ahead, at 430.
        rig.to(429);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Queued);
        rig.to(430);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Playing);
        assert_eq!(rig.looper.clips()[1][1].loop_from(), Some(432));
    }

    #[test]
    fn clips_kept_and_loaded_play_as_they_did() {
        let mut rig = two_clips();
        let kept: Vec<_> = rig.looper.clips()[1]
            .iter()
            .map(|c| Clip::with_notes(c.bars(), c.notes()))
            .collect();
        assert_eq!(kept[0].state(), State::Stopped);
        assert_eq!(kept[2].state(), State::Empty);
        let before = rig.looper.revision();
        // Loaded while scene 1's note plays: let go first.
        rig.to(384);
        rig.keys();
        rig.looper.load(
            [
                Kept::default(),
                Kept {
                    muted: false,
                    from_keys: false,
                    length: 0,
                    clips: kept,
                },
            ],
            rig.now,
            &mut rig.out,
        );
        assert_eq!(
            rig.keys().iter().map(|(_, b)| *b).collect::<Vec<_>>(),
            [[0x81, 60, 0]]
        );
        assert_ne!(rig.looper.revision(), before);
        rig.looper.launch(1, 0);
        rig.to(478);
        assert_eq!(rig.keys(), [(rig.time_of(480), [0x91, 60, 100])]);
    }

    #[test]
    fn a_muted_track_loaded_keeps_every_slot_muted_not_only_its_clips() {
        let mut rig = Rig::new();
        rig.looper.load(
            [Kept {
                muted: true,
                from_keys: false,
                length: 0,
                clips: vec![Clip::with_notes(1, [(0, 60, 100)])],
            }],
            rig.now,
            &mut rig.out,
        );
        assert!(rig.looper.clips()[0].iter().all(Clip::muted));
    }

    #[test]
    fn the_revision_moves_when_a_recording_ends_not_as_loops_play() {
        let mut rig = recording();
        rig.send(&[0x93, 60, 100]);
        rig.to(90);
        let recording = rig.looper.revision();
        rig.to(96);
        assert_ne!(rig.looper.revision(), recording);
        let playing = rig.looper.revision();
        rig.to(300);
        assert_eq!(rig.looper.revision(), playing);
    }

    #[test]
    fn a_scene_plays_each_tracks_clip_and_stops_tracks_with_none() {
        let mut rig = two_clips();
        rig.looper.launch_scene(1);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Queued);
        rig.looper.launch_scene(5);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Ending);
        assert_eq!(rig.looper.clips()[1][1].state(), State::Stopped);
        rig.to(382);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Stopped);
    }

    /// A band of three tracks loaded: drums (track 0) a loop in scene 0,
    /// a one-shot in scene 1 (`then_stops` or going back), a one-shot
    /// that stops in scene 2 and a loop in scene 3; bass (track 1) a loop
    /// in scene 0 only; keys (track 2) a loop in scene 0 and the same
    /// one-shot as the drums' in scene 3.
    fn band(then_stops: bool) -> Rig {
        let mut rig = Rig::new();
        let mut fill = Clip::with_notes(1, [(0, 38, 100), (12, 38, 0)]);
        fill.set_once(true);
        fill.set_stops(then_stops);
        let mut ending = Clip::with_notes(1, [(0, 49, 100), (12, 49, 0)]);
        ending.set_once(true);
        ending.set_stops(true);
        let kept = |clips| Kept {
            muted: false,
            from_keys: false,
            length: 0,
            clips,
        };
        rig.looper.load(
            [
                kept(vec![
                    Clip::with_notes(1, [(0, 36, 100), (12, 36, 0)]),
                    fill.clone(),
                    ending,
                    Clip::with_notes(1, [(0, 35, 100), (12, 35, 0)]),
                ]),
                kept(vec![Clip::with_notes(1, [(0, 33, 100), (12, 33, 0)])]),
                kept(vec![
                    Clip::with_notes(1, [(0, 60, 100), (12, 60, 0)]),
                    Clip::default(),
                    Clip::default(),
                    fill,
                ]),
            ],
            rig.now,
            &mut rig.out,
        );
        rig.start();
        rig.looper.launch_scene(0);
        rig.to(150);
        rig
    }

    #[test]
    fn a_scene_of_fills_leaves_the_tracks_without_one_playing() {
        let mut rig = band(false);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing);
        rig.looper.launch_scene(1);
        rig.to(250);
        assert_eq!(rig.looper.clips()[0][1].state(), State::Playing, "the fill");
        assert_eq!(
            rig.looper.clips()[1][0].state(),
            State::Playing,
            "the bass plays on"
        );
        // The fill played: the drums go back, the bass never stopped.
        rig.to(400);
        assert_eq!(rig.looper.clips()[0][0].state(), State::Playing);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing);
    }

    #[test]
    fn a_scene_of_endings_stops_the_tracks_without_one() {
        let mut rig = band(true);
        rig.looper.launch_scene(2);
        rig.to(400);
        assert!(rig.looper.clips()[0].iter().all(|c| !c.active()));
        assert!(
            rig.looper.clips()[1].iter().all(|c| !c.active()),
            "the bass stopped"
        );
        // And a scene of a loop and a fill stops the tracks without one,
        // as ever.
        let mut rig = band(false);
        rig.looper.launch_scene(3);
        rig.to(250);
        assert_eq!(rig.looper.clips()[0][3].state(), State::Playing, "the loop");
        assert_eq!(rig.looper.clips()[2][3].state(), State::Playing, "the fill");
        assert!(
            rig.looper.clips()[1].iter().all(|c| !c.active()),
            "the bass stopped"
        );
    }

    #[test]
    fn record_takes_the_first_empty_slot_and_leaves_the_clip_playing_till_then() {
        let mut rig = two_clips();
        rig.looper.arm(1);
        assert!(matches!(
            rig.looper.clips()[1][2].state(),
            State::Armed { playing: false, .. }
        ));
        assert_eq!(rig.looper.clips()[1][0].state(), State::Ending);
        // Again: cancelled.
        rig.looper.arm(1);
        assert_eq!(rig.looper.clips()[1][2].state(), State::Empty);
    }

    #[test]
    fn overdubbing_adds_the_p6s_notes_to_the_loop_and_plays_them_live() {
        let mut rig = two_clips();
        rig.to(400);
        rig.looper.overdub(1, rig.now, &mut rig.out);
        rig.keys();
        // Tick 400 is 16 into the loop: heard live, and kept.
        rig.send(&[0x93, 64, 100]);
        let now = rig.now;
        assert_eq!(rig.keys(), [(now, [0x91, 64, 100])]);
        rig.to(410);
        rig.send(&[0x83, 64, 64]);
        rig.looper.overdub(1, rig.now, &mut rig.out);
        assert!(!rig.looper.clips()[1][0].overdub());
        rig.keys();
        // The next pass plays both: 60 at the top, 64 sixteen ticks in.
        rig.to(400 + 96 - 2);
        let notes: Vec<_> = rig.keys().into_iter().map(|(_, b)| b).collect();
        assert!(notes.contains(&[0x91, 60, 100]) && notes.contains(&[0x91, 64, 100]));
        assert_eq!(rig.looper.clips()[1][0].length(), 96, "its length kept");
    }

    #[test]
    fn recording_a_clip_with_a_loop_records_over_it() {
        let mut rig = two_clips();
        rig.looper.record(1, 0);
        assert!(matches!(
            rig.looper.clips()[1][0].state(),
            State::Armed { playing: true, .. }
        ));
        rig.looper.record(1, 0);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing);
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
            rig.looper.clips()[1][0].state(),
            State::Recording {
                start: 0,
                then_stop: false
            }
        );
        rig.to(96);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing);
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
        rig.looper.arm_only(Some(0), rig.now, &mut rig.out);
        rig.start();
        rig.to(10);
        rig.looper.arm(0);
        rig.send(&[0x93, 50, 100]);
        rig.send(&[0x83, 50, 0]);
        rig.to(96);
        rig.send(&[0x93, 52, 90]);
        rig.to(97);
        rig.send(&[0x83, 52, 0]);
        rig.looper.arm(0);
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
        // Recording again from the top, as long as it's let run.
        rig.looper.arm(1);
        rig.to(96);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Playing);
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
        rig.looper.clear(1, 0, rig.now, &mut rig.out);
        assert_eq!(rig.keys().len(), 1);
        assert_eq!(rig.looper.clips()[1][0].state(), State::Empty);
    }
}
