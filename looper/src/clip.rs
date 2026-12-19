//! One clip: a loop of notes recorded from the P-6, played on one GO:KEYS
//! part. Whatever it's asked to do (play, stop, record) happens at the
//! next bar.

use alloc::{string::String, sync::Arc, vec::Vec};

use crate::transport::{TICKS_PER_BAR, TICKS_PER_BEAT};

/// How many ticks before a recording starts a note played is still taken,
/// on its first tick: a downbeat played a touch early. Recording starts
/// as its first tick is given, this many ahead.
const EARLY: u32 = 2;

/// What [`Clip::quantise`] snaps notes to: a sixteenth.
pub const GRID: u32 = TICKS_PER_BEAT / 4;

/// The longest a clip can be, in bars: a recording not ended sooner ends
/// there.
pub const MOST_BARS: u8 = 8;

/// Ticks into a bar that a recording ended late ends at its line: a
/// beat.
pub const LATE: u32 = TICKS_PER_BAR / 4;

/// What a [`Clip`] is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Nothing recorded.
    Empty,
    /// A loop, not playing.
    Stopped,
    /// A loop, playing from the next bar.
    Queued,
    /// Recording from the next launch point, once its count-in's done
    /// ([`count_in_end`]).
    Armed {
        /// Whether its old loop plays until then.
        playing: bool,
        /// The position it was asked at, if the clock ran: none, it
        /// starts at the first launch point.
        asked: Option<u32>,
        /// Its length in bars, or 0 to record until it's ended.
        bars: u8,
    },
    /// Recording, from the tick at `start`.
    Recording {
        /// The position recording started at, a bar's start.
        start: u32,
        /// Whether it stops once its loop is recorded, instead of playing.
        then_stop: bool,
    },
    /// Playing its loop.
    Playing,
    /// Playing its loop until the next bar, then stopped.
    Ending,
}

/// Where a recording asked for at `asked` (the last tick) starts.
///
/// With launch quantise `quantum` ticks: the first launch point not yet given,
/// or, if that's less than half a launch quantise away, the one after,
/// for a count-in to play along to.
#[must_use]
pub const fn count_in_end(asked: u32, quantum: u32) -> u32 {
    let quantum = if quantum == 0 { 1 } else { quantum };
    let next = (asked + EARLY) / quantum * quantum + quantum;
    if next - asked < quantum / 2 {
        next + quantum
    } else {
        next
    }
}

/// What playing a tick did, besides the notes it gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Played {
    /// Nothing else.
    Notes,
    /// It started recording: its old loop is gone.
    Recording,
    /// A one-shot clip played through, and stopped.
    Done,
}

/// Ends each note no later than the next of its pitch starts, as moving
/// notes can leave one's off after the next one's on, cutting it short:
/// in tick order, offs before ons at a tick.
fn offs_before_next_ons(events: &mut [Note]) {
    let mut sounding = [0_u8; 128];
    for at in 0..events.len() {
        let Note {
            tick,
            note,
            velocity,
        } = events[at];
        let count = &mut sounding[usize::from(note)];
        if velocity == 0 {
            *count = count.saturating_sub(1);
            continue;
        }
        if *count > 0
            && let Some(off) = events[at + 1..]
                .iter_mut()
                .find(|e| e.note == note && e.velocity == 0)
        {
            off.tick = tick;
        }
        *count = count.saturating_add(1);
    }
    events.sort_by_key(|e| (e.tick, e.velocity > 0));
}

/// A note in the loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    /// Ticks from the loop's start.
    pub tick: u32,
    /// The MIDI note.
    pub note: u8,
    /// 0 for a note off.
    pub velocity: u8,
}

/// A clip's notes, by tick: shared, so a song kept or a step to undo
/// holds the same notes as the clip, not a copy. A clip changing them
/// copies them first if anything else holds them.
pub type Notes = Arc<Vec<Note>>;

/// What a clip does when it's launched: loops, or plays once and then its
/// track goes back or stops.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Playback {
    /// Plays round and round.
    #[default]
    Loops,
    /// Plays once, then its track goes back to what played: a fill.
    GoesBack,
    /// Plays once, then its track stops: an ending.
    Stops,
}

/// A clip: a loop of notes on one part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    bars: u8,
    /// The length its recording under way was asked for, 0 for free:
    /// kept to arm it again if the P-6 starts over.
    bars_asked: u8,
    state: State,
    muted: bool,
    /// Whether, playing, it takes the P-6's notes on top of its loop.
    overdub: bool,
    /// Whether, launched, it loops or plays through once.
    playback: Playback,
    /// Its notes as played, while it's quantised and they haven't changed
    /// since: [`Clip::quantise`] again puts them back.
    unquantised: Option<Notes>,
    /// Where its loop started, in ticks since Start: it's at
    /// `(position − from) % length`.
    from: u32,
    /// Sorted by tick; at one tick, in the order they came.
    events: Notes,
    /// Notes recorded on whose note off hasn't come, a bit each.
    held: u128,
    /// Notes this clip has played and not yet let go, a bit each.
    sounding: u128,
    /// Its name, "" for none: gone with its notes.
    name: String,
}

impl Default for Clip {
    fn default() -> Self {
        Self::new()
    }
}

/// A note's bit in a set of notes.
pub(crate) const fn bit(note: u8) -> u128 {
    1 << (note & 0x7F)
}

/// The notes in a set, lowest first.
fn notes(set: u128) -> impl Iterator<Item = u8> {
    (0..128).filter(move |&note| set & bit(note) != 0)
}

impl Clip {
    /// Empty, a bar long.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bars: 1,
            bars_asked: 0,
            state: State::Empty,
            muted: false,
            overdub: false,
            playback: Playback::Loops,
            unquantised: None,
            from: 0,
            events: Notes::default(),
            held: 0,
            sounding: 0,
            name: String::new(),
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

    /// Starts or ends overdubbing, playing; ended at `position` (the last
    /// tick), notes still held are let go there.
    pub fn set_overdub(&mut self, on: bool, position: Option<u32>) {
        if on {
            self.overdub = self.state == State::Playing;
        } else {
            self.end_overdub(position);
        }
    }

    /// Ends overdubbing: notes still held are let go at `position`.
    fn end_overdub(&mut self, position: Option<u32>) {
        if self.overdub() {
            let tick = position.map_or(0, |p| p.saturating_sub(self.from) % self.length());
            self.let_go_held(tick);
        }
        self.overdub = false;
    }

    /// Notes recorded and still held get their note off at `tick`.
    fn let_go_held(&mut self, tick: u32) {
        for note in notes(core::mem::take(&mut self.held)) {
            self.insert(Note {
                tick,
                note,
                velocity: 0,
            });
        }
    }

    /// Drops notes past its end, as a recording ended late leaves, and
    /// holds what's still held at its end.
    fn cut(&mut self) {
        let length = self.length();
        if self.events.iter().any(|e| e.tick >= length) {
            Arc::make_mut(&mut self.events).retain(|e| e.tick < length);
        }
        self.held = self.events.iter().fold(0, |held, e| {
            if e.velocity > 0 {
                held | bit(e.note)
            } else {
                held & !bit(e.note)
            }
        });
    }

    /// Adds a note in its place: after those at its tick.
    fn insert(&mut self, event: Note) {
        self.unquantised = None;
        let at = self.events.partition_point(|e| e.tick <= event.tick);
        Arc::make_mut(&mut self.events).insert(at, event);
    }

    /// The notes at `tick`.
    fn at(&self, tick: u32) -> &[Note] {
        let from = self.events.partition_point(|e| e.tick < tick);
        let to = self.events.partition_point(|e| e.tick <= tick);
        &self.events[from..to]
    }

    /// Its length, in ticks.
    #[must_use]
    pub const fn length(&self) -> u32 {
        self.bars as u32 * TICKS_PER_BAR
    }

    /// A stopped clip of `bars` bars playing these notes, as (tick from
    /// its start, note, velocity, 0 for a note off): what [`Clip::notes`]
    /// gave. Notes past its end are left out; with none, it's empty.
    #[must_use]
    pub fn with_notes(bars: u8, notes: impl IntoIterator<Item = (u32, u8, u8)>) -> Self {
        let mut clip = Self::new();
        clip.bars = bars.clamp(1, MOST_BARS);
        let length = clip.length();
        let mut events: Vec<Note> = notes
            .into_iter()
            .filter(|&(tick, ..)| tick < length)
            .map(|(tick, note, velocity)| Note {
                tick,
                note: note & 0x7F,
                velocity: velocity & 0x7F,
            })
            .collect();
        events.sort_by_key(|e| e.tick);
        clip.events = Arc::new(events);
        clip.state = clip.idle();
        clip
    }

    /// As [`Clip::with_notes`], holding these notes themselves when
    /// they're as a clip keeps them (what [`Clip::shared_notes`] gave):
    /// none past its end, in order. Otherwise from a copy, made so.
    #[must_use]
    pub fn with_shared(bars: u8, notes: &Notes) -> Self {
        let mut clip = Self::new();
        clip.bars = bars.clamp(1, MOST_BARS);
        let length = clip.length();
        let kept = notes.is_sorted_by_key(|e| e.tick)
            && notes
                .iter()
                .all(|e| e.tick < length && e.note < 0x80 && e.velocity < 0x80);
        if !kept {
            let notes = notes.iter().map(|e| (e.tick, e.note, e.velocity));
            return Self::with_notes(bars, notes);
        }
        clip.events = Arc::clone(notes);
        clip.state = clip.idle();
        clip
    }

    /// Whether it's as `other` is kept: its notes, length, name and
    /// one-shot. Notes shared are the same without being compared.
    #[must_use]
    pub fn same_kept(&self, other: &Self) -> bool {
        self.bars == other.bars
            && self.playback == other.playback
            && self.name == other.name
            && self.shared_notes() == other.shared_notes()
    }

    /// Takes `old`'s place as it plays (playing, about to, or ending),
    /// in time with it, if this has a loop to play: what Undo puts back
    /// in a slot plays on as the clip it replaces did. `old` lets go of
    /// what it played (returned).
    pub fn take_place_of(&mut self, old: &mut Self) -> u128 {
        if self.has_loop() && matches!(old.state, State::Playing | State::Queued | State::Ending) {
            self.state = old.state;
            self.from = old.from;
        }
        old.silence()
    }

    /// Its notes themselves, shared: for keeping, without a copy. None
    /// while it has no loop to play (one recording, say).
    #[must_use]
    pub fn shared_notes(&self) -> Notes {
        if self.has_loop() {
            Arc::clone(&self.events)
        } else {
            Notes::default()
        }
    }

    /// Its notes, as (tick from its start, note, velocity, 0 for a note
    /// off), by tick.
    pub fn notes(&self) -> impl Iterator<Item = (u32, u8, u8)> + '_ {
        self.events.iter().map(|e| (e.tick, e.note, e.velocity))
    }

    /// Whether it has a loop to play.
    #[must_use]
    pub fn has_loop(&self) -> bool {
        match self.state {
            State::Stopped | State::Queued | State::Playing | State::Ending => true,
            State::Armed { .. } => !self.events.is_empty(),
            State::Empty | State::Recording { .. } => false,
        }
    }

    /// Whether, launched, it plays through once and stops: a fill.
    #[must_use]
    pub const fn once(&self) -> bool {
        !matches!(self.playback, Playback::Loops)
    }

    /// Makes it play once when launched, or loop; only a loop can. False
    /// if nothing changed.
    pub fn set_once(&mut self, once: bool) -> bool {
        let was = self.once();
        // Already one, it's left as it is: an ending stays one.
        if once != was {
            self.playback = if once && self.has_loop() {
                Playback::GoesBack
            } else {
                Playback::Loops
            };
        }
        self.once() != was
    }

    /// What it does when it's launched.
    #[must_use]
    pub const fn playback(&self) -> Playback {
        self.playback
    }

    /// Makes it loop, or play once and then go back or stop; only a loop
    /// can play once. False if nothing changed.
    pub fn set_playback(&mut self, playback: Playback) -> bool {
        let was = self.playback;
        self.playback = if self.has_loop() {
            playback
        } else {
            Playback::Loops
        };
        self.playback != was
    }

    /// Whether, a one-shot, its track stops when it's played, instead of
    /// going back: an ending.
    #[must_use]
    pub const fn stops(&self) -> bool {
        matches!(self.playback, Playback::Stops)
    }

    /// Makes a one-shot stop its track when it's played, or go back; only
    /// a one-shot can. False if nothing changed.
    pub fn set_stops(&mut self, stops: bool) -> bool {
        let was = self.playback;
        if self.once() {
            self.playback = if stops {
                Playback::Stops
            } else {
                Playback::GoesBack
            };
        }
        self.playback != was
    }

    /// Plays its loop from its top at `position`, now: a one-shot's part
    /// going back to it.
    pub fn start(&mut self, position: u32) {
        if self.has_loop() {
            self.from = position;
            self.state = State::Playing;
        }
    }

    /// Whether it can be doubled: a loop, not armed or recording, shorter
    /// than the longest length.
    #[must_use]
    pub const fn can_double(&self) -> bool {
        matches!(
            self.state,
            State::Stopped | State::Queued | State::Playing | State::Ending
        ) && self.bars * 2 <= MOST_BARS
    }

    /// Twice as long, its notes played twice: the second half can then be
    /// overdubbed or changed. Playing, it plays on as it did. False if it
    /// [can't](Self::can_double).
    pub fn double(&mut self) -> bool {
        if !self.can_double() {
            return false;
        }
        let length = self.length();
        let again: Vec<Note> = self
            .events
            .iter()
            .map(|&e| Note {
                tick: e.tick + length,
                ..e
            })
            .collect();
        Arc::make_mut(&mut self.events).extend(again);
        self.unquantised = None;
        self.bars *= 2;
        true
    }

    /// Whether its notes can be quantised: it's a loop, not armed or
    /// recording.
    #[must_use]
    pub const fn can_quantise(&self) -> bool {
        matches!(
            self.state,
            State::Stopped | State::Queued | State::Playing | State::Ending
        )
    }

    /// Whether it's quantised, and [`Clip::quantise`] would put back the
    /// notes as played.
    #[must_use]
    pub const fn quantised(&self) -> bool {
        self.unquantised.is_some()
    }

    /// Snaps each note to the nearest sixteenth ([`GRID`]), its note off
    /// moved with it so it's as long; quantised, puts back the notes as
    /// played instead. False if it [can't](Self::can_quantise).
    pub fn quantise(&mut self) -> bool {
        if !self.can_quantise() {
            return false;
        }
        if let Some(played) = self.unquantised.take() {
            self.events = played;
            return true;
        }
        let length = i64::from(self.length());
        let shift = |tick: u32, by: i64| {
            u32::try_from((i64::from(tick) + by).rem_euclid(length)).unwrap_or(0)
        };
        // Each note's move, by note: its note off, later, moves as much.
        // One held over the loop's end has its off first: the last
        // note on's move, then.
        let mut moved = [None; 128];
        for e in self.events.iter().filter(|e| e.velocity > 0) {
            moved[usize::from(e.note)] = Some(snap(e.tick) - i64::from(e.tick));
        }
        let played = Arc::clone(&self.events);
        let events = Arc::make_mut(&mut self.events);
        for e in &mut *events {
            let note = usize::from(e.note);
            if e.velocity > 0 {
                let by = snap(e.tick) - i64::from(e.tick);
                moved[note] = Some(by);
                e.tick = shift(e.tick, by);
            } else if let Some(by) = moved[note] {
                e.tick = shift(e.tick, by);
            }
        }
        events.sort_by_key(|e| e.tick);
        offs_before_next_ons(events);
        self.unquantised = Some(played);
        true
    }

    /// Whether it plays, will at the next bar, or records.
    #[must_use]
    pub const fn active(&self) -> bool {
        !matches!(self.state, State::Empty | State::Stopped)
    }

    /// The record button, at `position` (the last tick): arms it (its old
    /// loop playing until the next bar if it plays), cancels that, or,
    /// recording, ends the recording at the next bar line, to play.
    /// A recording loops: arming it makes it no longer a one-shot. It
    /// records `bars` bars, or with 0 until it's ended.
    pub fn arm(&mut self, position: Option<u32>, bars: u8) {
        self.end_overdub(position);
        self.playback = Playback::Loops;
        let armed = |playing| State::Armed {
            playing,
            asked: position,
            bars: bars.min(MOST_BARS),
        };
        self.state = match self.state {
            State::Playing | State::Ending => armed(true),
            State::Empty | State::Stopped | State::Queued => armed(false),
            State::Armed { playing: true, .. } => State::Playing,
            State::Armed { .. } => self.idle(),
            State::Recording { start, .. } => self.ended(start, position, false),
        };
    }

    /// A recording asked to end at `position` (the last tick): it ends at
    /// the next bar line not yet given, as many bars long as that makes,
    /// and then plays or (`then_stop`) stops. Asked under [`LATE`] past a
    /// bar line after its first bar, it ends at that line instead: what
    /// came after is dropped.
    fn ended(&mut self, start: u32, position: Option<u32>, then_stop: bool) -> State {
        // Ticks up to this many ahead have been given already.
        let given = position.map_or(start, |p| p + EARLY);
        let into = position.map_or(0, |p| p.saturating_sub(start));
        let bars = if into >= TICKS_PER_BAR && into % TICKS_PER_BAR < LATE {
            into / TICKS_PER_BAR
        } else {
            (given + 1 - start.min(given)).div_ceil(TICKS_PER_BAR)
        };
        self.bars = u8::try_from(bars).unwrap_or(MOST_BARS).clamp(1, MOST_BARS);
        State::Recording { start, then_stop }
    }

    /// Plays its loop from the next bar; an ending one keeps playing.
    pub const fn queue(&mut self) {
        match self.state {
            State::Ending => self.state = State::Playing,
            State::Stopped => self.state = State::Queued,
            _ => {}
        }
    }

    /// Stops it at the next launch point, asked at `position` (the last
    /// tick); a recording ends at the next bar line, kept, and stops.
    pub fn stop(&mut self, position: Option<u32>) {
        self.end_overdub(position);
        self.state = match self.state {
            State::Playing | State::Armed { playing: true, .. } => State::Ending,
            State::Queued => State::Stopped,
            State::Armed { .. } => self.idle(),
            State::Recording { start, .. } => self.ended(start, position, true),
            state => state,
        };
    }

    /// A recording under way thrown away: its old loop went as it started,
    /// so it's empty.
    fn thrown_away(&mut self) -> State {
        self.events = Notes::default();
        self.unquantised = None;
        self.held = 0;
        State::Empty
    }

    /// Stopped if it has notes, else empty.
    fn idle(&self) -> State {
        if self.events.is_empty() {
            State::Empty
        } else {
            State::Stopped
        }
    }

    /// The P-6 started from the top, or stopped, after `position`: a
    /// recording under way is thrown away and waits for the next bar
    /// again, and loops count from the top.
    pub fn restart(&mut self, position: Option<u32>) {
        self.end_overdub(position);
        self.from = 0;
        match self.state {
            State::Recording { .. } => {
                self.thrown_away();
                self.state = State::Armed {
                    playing: false,
                    asked: None,
                    bars: self.bars_asked,
                };
            }
            // Its count-in was from the old run's position: from the next
            // bar of the new one instead.
            State::Armed { playing, bars, .. } => {
                self.state = State::Armed {
                    playing,
                    asked: None,
                    bars,
                };
            }
            _ => {}
        }
    }

    /// What was just played made a clip, as (position, note, velocity), in
    /// order: recording, from `start` for `bars` bars, as if Record had
    /// been pressed then. If that end has passed, it plays from the next
    /// tick; till then, it records on.
    pub fn capture(
        &mut self,
        start: u32,
        bars: u8,
        notes: impl IntoIterator<Item = (u32, u8, u8)>,
    ) {
        self.clear();
        self.playback = Playback::Loops;
        self.bars = bars.clamp(1, MOST_BARS);
        self.bars_asked = self.bars;
        self.state = State::Recording {
            start,
            then_stop: false,
        };
        for (position, note, velocity) in notes {
            self.record(position, note, velocity);
        }
    }

    /// Stops it now, at `position`, not at a launch point, a recording
    /// under way thrown away: lets go of what it plays, and an overdub's
    /// held notes there.
    pub fn stop_now(&mut self, position: u32) -> u128 {
        self.end_overdub(Some(position));
        self.state = match self.state {
            State::Recording { .. } => self.thrown_away(),
            State::Empty | State::Stopped => self.state,
            _ => self.idle(),
        };
        self.silence()
    }

    /// Mutes or unmutes it; muting lets go of what it plays.
    pub fn set_muted(&mut self, muted: bool) -> u128 {
        self.muted = muted;
        if muted { self.silence() } else { 0 }
    }

    /// Forgets the loop; lets go of what it plays.
    pub fn clear(&mut self) -> u128 {
        self.name.clear();
        self.state = State::Empty;
        self.overdub = false;
        self.events = Notes::default();
        self.unquantised = None;
        self.held = 0;
        self.silence()
    }

    /// Where its loop counts from, in ticks since Start, while it plays or
    /// records: it's at `(position − from) % length`.
    #[must_use]
    pub const fn loop_from(&self) -> Option<u32> {
        match self.state {
            State::Playing | State::Ending | State::Armed { playing: true, .. } => Some(self.from),
            State::Recording { start, .. } => Some(start),
            _ => None,
        }
    }

    /// Its name, "" for none.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Names it; a name on an empty clip isn't kept. Spaces around it
    /// are trimmed.
    pub fn set_name(&mut self, name: &str) -> bool {
        let name = name.trim();
        if !self.has_loop() || self.name == name {
            return false;
        }
        self.name = String::from(name);
        true
    }

    /// Its count-in, armed while the clock runs, with launch quantise
    /// `quantum` ticks: from where it was asked to where it records.
    #[must_use]
    pub const fn count_in(&self, quantum: u32) -> Option<(u32, u32)> {
        match self.state {
            State::Armed {
                asked: Some(asked), ..
            } => Some((asked, count_in_end(asked, quantum))),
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
            // Played a moment before it started: on its first tick.
            State::Recording { start, .. }
                if (start.saturating_sub(EARLY)..start + length).contains(&position) =>
            {
                position.saturating_sub(start)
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
            if self
                .at(tick)
                .iter()
                .any(|e| e.note == note && e.velocity > 0)
            {
                tick = (tick + 1) % length;
            }
        } else {
            self.held |= bit(note);
        }
        self.insert(Note {
            tick,
            note,
            velocity,
        });
    }

    /// The clock reached `position`: a recording that's a loop long ends,
    /// with a note off at the loop's start for each note still held, and
    /// plays on. True if it ended.
    pub fn reached(&mut self, position: u32) -> bool {
        let State::Recording { start, then_stop } = self.state else {
            return false;
        };
        if position < start + self.length() {
            return false;
        }
        self.cut();
        self.let_go_held(0);
        self.from = start;
        self.state = if then_stop {
            State::Stopped
        } else {
            State::Playing
        };
        true
    }

    /// What to play at `position`, a tick that's about to come, as (note,
    /// velocity). Where `position` is a multiple of `quantum` (launch
    /// quantise, in ticks) what was asked happens: an armed clip starts
    /// recording, a queued one playing, and an ending one stops. A
    /// one-shot stops as it comes round to its top.
    pub fn play(&mut self, position: u32, quantum: u32, out: &mut Vec<(u8, u8)>) -> Played {
        let bar = position.is_multiple_of(quantum.max(1));
        match self.state {
            State::Ending if bar => {
                out.extend(offs(self.silence()));
                self.state = State::Stopped;
                self.end_overdub(Some(position));
                return Played::Notes;
            }
            // At its next top, not its first pass's end: made a one-shot
            // as it loops, it plays out the pass it's in.
            State::Playing
                if self.once()
                    && position > self.from
                    && (position - self.from).is_multiple_of(self.length().max(1)) =>
            {
                out.extend(offs(self.silence()));
                self.end_overdub(Some(position));
                self.state = State::Stopped;
                return Played::Done;
            }
            State::Armed { asked, bars, .. }
                if bar && asked.is_none_or(|a| position >= count_in_end(a, quantum)) =>
            {
                out.extend(offs(self.silence()));
                self.events = Notes::default();
                self.unquantised = None;
                self.held = 0;
                self.name.clear();
                // A new recording loops, whatever its slot's last clip did.
                self.playback = Playback::Loops;
                // Free: as long as it's let run, till it's ended.
                self.bars_asked = bars;
                self.bars = if bars == 0 { MOST_BARS } else { bars };
                self.state = State::Recording {
                    start: position,
                    then_stop: false,
                };
                return Played::Recording;
            }
            State::Queued if bar => {
                self.from = position;
                self.state = State::Playing;
            }
            State::Armed { playing: true, .. } | State::Playing | State::Ending => {}
            State::Recording {
                start,
                then_stop: false,
            } if position >= start + self.length() => {
                self.from = start;
            }
            _ => return Played::Notes,
        }
        if self.muted {
            return Played::Notes;
        }
        let tick = position.saturating_sub(self.from) % self.length();
        let due = self.at(tick);
        // Note offs first, so a note let go and played again sounds.
        let (mut ons, mut offs) = (0, 0);
        for e in due {
            if e.velocity == 0 {
                offs |= bit(e.note);
                out.push((e.note, 0));
            } else {
                ons |= bit(e.note);
            }
        }
        out.extend(
            due.iter()
                .filter(|e| e.velocity > 0)
                .map(|e| (e.note, e.velocity)),
        );
        self.sounding = (self.sounding & !offs) | ons;
        Played::Notes
    }
}

/// `tick` on the nearest sixteenth ([`GRID`]).
fn snap(tick: u32) -> i64 {
    i64::from((tick + GRID / 2) / GRID * GRID)
}

/// The notes in a set, as note offs.
pub fn offs(set: u128) -> impl Iterator<Item = (u8, u8)> {
    notes(set).map(|note| (note, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_kept_are_the_clip_s_own_till_it_changes_them() {
        let mut clip = Clip::with_notes(1, [(2, 60, 100), (10, 60, 0)]);
        let kept = clip.shared_notes();
        assert!(Arc::ptr_eq(&kept, &clip.shared_notes()), "not a copy");

        // A clip from them holds them too.
        let again = Clip::with_shared(1, &kept);
        assert!(Arc::ptr_eq(&kept, &again.shared_notes()));

        // Changed, the clip has its own; what was kept stays as it was.
        assert!(clip.quantise());
        assert!(!Arc::ptr_eq(&kept, &clip.shared_notes()));
        assert_eq!(kept[0].tick, 2);
        assert_eq!(clip.shared_notes()[0].tick, 0, "on the sixteenth");
    }

    #[test]
    fn a_clip_is_kept_the_same_only_if_its_bars_playback_name_and_notes_are() {
        let clip = || Clip::with_notes(1, [(0, 60, 100), (10, 60, 0)]);
        assert!(clip().same_kept(&clip()));

        assert!(!Clip::with_notes(2, clip().notes()).same_kept(&clip()));
        let mut fill = clip();
        fill.set_playback(Playback::GoesBack);
        assert!(!fill.same_kept(&clip()));
        let mut named = clip();
        named.set_name("Verse");
        assert!(!named.same_kept(&clip()));
        assert!(!Clip::with_notes(1, [(0, 62, 100)]).same_kept(&clip()));
    }

    #[test]
    fn playback_set_says_whether_it_changed_and_only_a_loop_plays_once() {
        let mut clip = Clip::with_notes(1, [(0, 60, 100)]);
        assert!(clip.set_playback(Playback::Stops));
        assert!(!clip.set_playback(Playback::Stops), "already");
        assert!(clip.set_playback(Playback::Loops));

        let mut empty = Clip::default();
        assert!(!empty.set_playback(Playback::GoesBack));
        assert_eq!(empty.playback(), Playback::Loops);
    }

    #[test]
    fn stops_set_says_whether_it_changed_and_only_a_one_shot_stops() {
        let mut clip = Clip::with_notes(1, [(0, 60, 100)]);
        assert!(!clip.set_stops(true), "a loop doesn't");
        clip.set_once(true);
        assert!(clip.set_stops(true));
        assert!(!clip.set_stops(true), "already");
        assert!(clip.set_stops(false));
        assert_eq!(clip.playback(), Playback::GoesBack);
    }

    #[test]
    fn notes_not_as_a_clip_keeps_them_are_made_so() {
        // Out of order, one past a bar's end.
        let notes: Notes = Arc::new(Vec::from([
            Note {
                tick: 10,
                note: 60,
                velocity: 0,
            },
            Note {
                tick: 3,
                note: 60,
                velocity: 100,
            },
            Note {
                tick: TICKS_PER_BAR,
                note: 62,
                velocity: 100,
            },
        ]));
        let clip = Clip::with_shared(1, &notes);
        let ticks: Vec<u32> = clip.shared_notes().iter().map(|n| n.tick).collect();
        assert_eq!(ticks, [3, 10]);
    }
}
