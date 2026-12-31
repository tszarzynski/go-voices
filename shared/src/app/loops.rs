//! The looper: a Roland P-6 on USB records its granular notes on its own
//! clock, and the loops play GO:KEYS parts 1–7 (see the `looper` crate and
//! `docs/p6-midi.md`).
//!
//! It needs the shell to stamp what the P-6 sends with when it arrived
//! (`Connection::Stamped`) and to send timed messages at their time: a
//! shell that doesn't leaves it idle. The P-6 connects by itself.

use crux_core::macros::Operation;
use crux_midi::wire::{Midi1Parser, split};
use looper::{
    Dest, Kept, Looper, Out, SCENES, TRACKS,
    clip::{Clip, Playback, State},
    status::CLOCK,
    transport::{TICKS_PER_BAR, TICKS_PER_BEAT},
};

use crate::settings::{ClipSong, Song, TrackSong};

use super::*;

/// How early loop notes go by default, for the Bluetooth delay: heard best
/// against the P-6 from a Mac (`docs/p6-midi.md`).
pub const LOOP_DELAY_MS: u8 = 10;

/// The longest delay allowed, in milliseconds: the looper gives notes only
/// two ticks ahead, 20 ms at 240 bpm.
pub const MOST_DELAY_MS: u8 = 20;

/// What the looper's controls do.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum LoopEvent {
    /// A track's arm button: armed, it's disarmed; else it's armed, with
    /// the others (`add`) or instead of those of its source. The P-6's
    /// notes play live on its armed tracks (switching its granular sound
    /// off), and an empty slot clicked records on an armed track.
    Arm {
        /// The track, from 0.
        track: u8,
        /// Whether the others stay armed.
        add: bool,
    },
    /// Name a clip with a loop; "" for none.
    NameClip {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
        /// Its name.
        name: String,
    },
    /// Switch the P-6's granular sound on (at its last level) or off.
    SetGranular(bool),
    /// The track's record button: cancel the clip it records, else record
    /// into its first empty slot from the next bar.
    Record(u8),
    /// Record into a clip slot from the next bar, over its loop if it has
    /// one; while the track records (in any slot), end or cancel that.
    RecordClip {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
    },
    /// A clip slot: its loop plays from the next bar, the track's other
    /// clip stopping then; empty, it records from the next bar; armed or
    /// recording, that's cancelled.
    Launch {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
    },
    /// Play each track's clip in this scene from the next bar, stopping
    /// tracks with none.
    LaunchScene(u8),
    /// Stop the track at the next bar.
    Stop(u8),
    /// Stop every track at the next bar.
    StopAll,
    /// Call a scene something ("" for its number).
    NameScene {
        /// The scene, from 0.
        scene: u8,
        /// Its name.
        name: String,
    },
    /// Launch quantise: what's asked happens at the next 2, 4 or 8 beats.
    SetQuantise(u8),
    /// Start or end overdubbing the track's playing clip, now: the P-6's
    /// notes are added on top of its loop, and heard live.
    Overdub(u8),
    /// Silence the track, or let it play again.
    Mute(u8),
    /// Make a clip a one-shot (it plays through once, then its track goes
    /// back to what it played), or a loop again.
    PlayOnce {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
    },
    /// Make a one-shot stop its track when it's played (an ending), or go
    /// back to what it played.
    ThenStop {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
    },
    /// Snap a clip's notes to sixteenths, or, quantised, put them back as
    /// played.
    Quantise {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
    },
    /// Make a clip's loop twice as long, its notes played twice.
    Double {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
    },
    /// Make a clip of what was just played on a track, in the slot if
    /// it's empty, else its first empty one; it plays at once, in time.
    Capture {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
    },
    /// Forget a clip's loop.
    Clear {
        /// The track, from 0.
        track: u8,
        /// The scene, from 0.
        scene: u8,
    },
    /// Send loop notes this many milliseconds early, for the Bluetooth
    /// delay, up to [`MOST_DELAY_MS`].
    SetDelay(u8),
    /// Record the track's part of the GO:KEYS instead of the P-6, or the
    /// P-6 again.
    FromKeys(u8),
    /// The length a track records from now on: 1, 2, 4 or 8 bars, or 0
    /// until Record is pressed again.
    SetLength {
        /// The track, from 0.
        track: u8,
        /// Its length in bars, or 0.
        bars: u8,
    },
    /// Record the GO:KEYS' notes this many milliseconds earlier than they
    /// come, for the Bluetooth delay, up to [`MOST_DELAY_MS`].
    SetInputDelay(u8),
    /// Start the app's own clock, at the keyboard's tempo, or stop it:
    /// with no P-6, which leads when it's there.
    Play(bool),
    /// Switch the click on or off: each beat on the Mac, while the app's
    /// own clock runs (no P-6), louder on a bar's first.
    Click(bool),
}

/// A click to play at `at_us`, on the clock of `Connection::Stamped`'s
/// times: the beat, while the app's own clock runs and the click is on.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(notify)]
pub struct PlayClick {
    /// When, in microseconds.
    pub at_us: u64,
    /// A bar's first beat: louder.
    pub accent: bool,
}

/// The clicks asked for and still to come dropped: the clock stopped, or
/// the click switched off.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(notify)]
pub struct DropClicks;

/// Whether the app's own clock runs: while it does, the shell keeps the
/// app from napping, so its timers come on time with the window hidden.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(notify)]
pub struct StayAwake(pub bool);

/// How far ahead clicks are asked for: past the clock's pace, so each is
/// asked before it's due, for the shell to play it on time.
const CLICK_AHEAD_US: u64 = 100_000;

/// Now, in microseconds on the clock of `Connection::Stamped`'s times:
/// for the app's own clock, so its ticks fall where the P-6's would.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(request, output = Micros)]
pub struct AskNow;

/// The answer to [`AskNow`].
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Micros(pub u64);

/// A step of the app's own clock's run `run`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockStep {
    /// A while has passed: ask the time.
    Paced(u32),
    /// The time, asked.
    Now(u32, u64),
}

/// The app's own clock while it runs: its ticks at the keyboard's tempo,
/// counted from where the tempo last changed, so they don't drift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnClock {
    run: u32,
    /// Where the count started, none till the first time comes.
    from_us: Option<u64>,
    /// Ticks given since `from_us`.
    ticks: u64,
    bpm: u64,
    /// Ticks given before `from_us`, since Start.
    before: u64,
    /// The next beat to click, in ticks since Start: none till the click
    /// is on.
    click: Option<u64>,
}

/// How often the own clock asks the time: well inside the two ticks the
/// looper gives notes ahead (20 ms at 240 bpm).
const CLOCK_PACE: core::time::Duration = core::time::Duration::from_millis(5);

/// How late the clock's timer can come before the ticks it missed are
/// skipped, not given at once (every note in the gap together): the loops
/// wait it out and go on from where they were.
const MOST_BEHIND_US: u64 = 50_000;

/// A tick's length, in microseconds, `ticks` of them at `bpm`: 24 to a
/// beat, so 2.5 s over the tempo each.
const fn ticks_us(ticks: u64, bpm: u64) -> u64 {
    ticks * 2_500_000 / bpm
}

/// Asks the shell the time, for run `run`.
fn ask_now(run: u32) -> Command<Effect, Event> {
    Command::request_from_shell(AskNow)
        .then_send(move |Micros(now)| Event::OwnClock(ClockStep::Now(run, now)))
}

/// Starts the app's own clock, or stops it; not while a P-6 leads.
fn play(model: &mut Model, on: bool) -> Command<Effect, Event> {
    if on {
        if model.own_clock.is_some() || model.p6.is_some() {
            return Command::done();
        }
        model.clock_runs = model.clock_runs.wrapping_add(1);
        model.own_clock = Some(OwnClock {
            run: model.clock_runs,
            from_us: None,
            ticks: 0,
            // Set as it starts.
            bpm: 0,
            before: 0,
            click: None,
        });
        return Command::notify_shell(StayAwake(true))
            .build()
            .and(ask_now(model.clock_runs));
    }
    stop_own_clock(model)
}

/// Stops the app's own clock, if it runs: every loop let go, as when the
/// P-6 stops.
fn stop_own_clock(model: &mut Model) -> Command<Effect, Event> {
    if model.own_clock.take().is_none() {
        return Command::done();
    }
    model.clock_runs = model.clock_runs.wrapping_add(1);
    let mut out = Vec::new();
    let playing = model.looper.playing();
    model.looper.clock_stop(0, &mut out);
    send_out(model, out)
        .and(silence_if_stopped(model, playing))
        .and(drop_clicks(true))
        .and(Command::notify_shell(StayAwake(false)).build())
        .and(render())
}

/// Every sound on the keyboard stopped, as Stop Sound does (in one go, as
/// it is), if the looper's clock was `playing` and has stopped: when the
/// looper let its notes go, after the last one sent ahead and before a new
/// run's.
fn silence_if_stopped(model: &Model, playing: bool) -> Command<Effect, Event> {
    if !playing || model.looper.playing() {
        return Command::done();
    }
    let (at_us, stop) = (model.looper.stopped_us(), go_keys::stop_all());
    Command::all(
        connected_where(model, is_go_keys)
            .iter()
            .map(|device| model.midi.send_at(device, [(at_us, &stop)])),
    )
}

/// The clicks asked for ahead dropped, if `drop`.
fn drop_clicks(drop: bool) -> Command<Effect, Event> {
    if drop {
        Command::notify_shell(DropClicks).build()
    } else {
        Command::done()
    }
}

/// A step of the app's own clock: the time asked, the ticks due by then
/// given to the looper at their own times, then a wait; a step from a run
/// stopped since is dropped.
pub(super) fn own_clock(model: &mut Model, step: ClockStep) -> Command<Effect, Event> {
    let Some(mut clock) = model.own_clock else {
        return Command::done();
    };
    match step {
        ClockStep::Paced(run) if run == clock.run => ask_now(run),
        ClockStep::Now(run, now_us) if run == clock.run => {
            let before = seen(model);
            let revision = model.looper.revision();
            let mut out = Vec::new();
            let bpm = u64::from(bpm(model.value(Control::Tempo)));
            let mut from_us = clock.from_us.unwrap_or_else(|| {
                model.looper.clock_start(now_us, &mut out);
                clock.bpm = bpm;
                now_us
            });
            // The tempo changed: counted on from the last tick given.
            if bpm != clock.bpm && clock.ticks > 0 {
                from_us += ticks_us(clock.ticks - 1, clock.bpm);
                clock.before += clock.ticks - 1;
                clock.ticks = 1;
                clock.bpm = bpm;
            }
            let next_us = from_us + ticks_us(clock.ticks, clock.bpm);
            if now_us > next_us + MOST_BEHIND_US {
                from_us += now_us - next_us;
            }
            loop {
                let at_us = from_us + ticks_us(clock.ticks, clock.bpm);
                if at_us > now_us {
                    break;
                }
                model.looper.clock_tick(at_us, &mut out);
                clock.ticks += 1;
            }
            clock.from_us = Some(from_us);
            let clicks = clicks(&mut clock, from_us, now_us, model.loop_click);
            model.own_clock = Some(clock);
            let (timer, _) = crux_time::clock::Time::notify_after(CLOCK_PACE);
            let mut command = send_out(model, out)
                .and(Command::all(
                    clicks
                        .into_iter()
                        .map(|click| Command::notify_shell(click).build()),
                ))
                .and(timer.then_send(move |_| Event::OwnClock(ClockStep::Paced(run))));
            if model.looper.revision() != revision {
                command = command.and(keep(model));
            }
            if seen(model) != before {
                command = command.and(render());
            }
            command
        }
        ClockStep::Paced(_) | ClockStep::Now(..) => Command::done(),
    }
}

/// The clicks due by a little after `now_us`, if the click's on: each
/// beat from the next one not yet asked for.
fn clicks(clock: &mut OwnClock, from_us: u64, now_us: u64, on: bool) -> Vec<PlayClick> {
    if !on {
        clock.click = None;
        return Vec::new();
    }
    // The last tick given, at `now_us` or just before.
    let last = (clock.before + clock.ticks).saturating_sub(1);
    let beat = u64::from(TICKS_PER_BEAT);
    // Switched on, from that tick's beat (Start's first), else the next.
    let mut next = clock.click.unwrap_or_else(|| last.div_ceil(beat) * beat);
    let mut clicks = Vec::new();
    loop {
        let at_us = from_us + ticks_us(next.saturating_sub(clock.before), clock.bpm);
        if at_us > now_us + CLICK_AHEAD_US {
            break;
        }
        clicks.push(PlayClick {
            at_us,
            accent: next.is_multiple_of(u64::from(TICKS_PER_BAR)),
        });
        next += beat;
    }
    clock.click = Some(next);
    clicks
}

/// The P-6 connected, as `device_id`, or gone (`None`). Connected, it
/// leads: the app's own clock stops, and tracks record what each is set
/// to. Gone, it's as if it stopped, every loop let go; every track records
/// the GO:KEYS, and the keyboard's tempo goes back to the app's own.
pub(super) fn set_p6(model: &mut Model, device_id: Option<String>) -> Command<Effect, Event> {
    let zones = parts::zones(model);
    let gone = device_id.is_none();
    model.p6 = device_id;
    model.looper.set_keys_only(gone);
    let zones = changed_zones(model, &zones);
    let led = if gone {
        model.p6_tempo = None;
        let revision = model.looper.revision();
        let mut out = Vec::new();
        let playing = model.looper.playing();
        model.looper.clock_stop(0, &mut out);
        let silenced = silence_if_stopped(model, playing);
        let kept = if model.looper.revision() == revision {
            Command::done()
        } else {
            keep(model)
        };
        send_out(model, out)
            .and(silenced)
            .and(kept)
            .and(follow_tempo(model))
    } else {
        stop_own_clock(model)
    };
    led.and(send(model, &zones))
}

/// The parts' zones and the effects' control channels, if the zones have
/// changed from `before`: a track armed for
/// the keys, or no longer, takes them or gives them back.
fn changed_zones(model: &Model, before: &[u8]) -> Vec<u8> {
    let zones = parts::zones(model);
    if zones == before {
        Vec::new()
    } else {
        outgoing::keys(model)
    }
}

/// What a clip, or a track, is doing.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum TrackState {
    /// Nothing recorded.
    Empty,
    /// A loop, not playing.
    Stopped,
    /// A loop, playing from the next bar.
    Queued,
    /// Recording from the next bar.
    Armed,
    /// Recording.
    Recording,
    /// Playing its loop.
    Playing,
    /// Playing its loop until the next bar.
    Ending,
}

/// What a clip does when it's launched, as the view shows it.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum ClipPlayback {
    /// Plays round and round.
    #[default]
    Loops,
    /// Plays once, then its track goes back to what played: a fill.
    GoesBack,
    /// Plays once, then its track stops: an ending.
    Stops,
}

impl From<Playback> for ClipPlayback {
    fn from(playback: Playback) -> Self {
        match playback {
            Playback::Loops => Self::Loops,
            Playback::GoesBack => Self::GoesBack,
            Playback::Stops => Self::Stops,
        }
    }
}

/// A clip slot.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent things a slot shows and offers: overdub, one-shot, quantised, what can be done"
)]
pub struct ClipView {
    /// What it's doing.
    pub state: TrackState,
    /// Its name, "" for none.
    pub name: String,
    /// Its length, in bars.
    pub bars: u8,
    /// Whether it's playing and taking the P-6's notes on top.
    pub overdub: bool,
    /// Where its loop counts from, in ticks since Start, while it plays or
    /// records: it's at `(position − from) % length`.
    pub from: Option<u32>,
    /// Its length, in ticks (24 a beat).
    pub length: u32,
    /// Armed while the clock runs: from the tick it was asked at to the
    /// one it records from.
    pub count_in: Option<CountIn>,
    /// Whether it can be doubled: a loop, shorter than the longest.
    pub can_double: bool,
    /// Whether, launched, it loops, or plays through once and then its
    /// track goes back or stops.
    pub playback: ClipPlayback,
    /// Whether it's a loop that can be changed: not empty, armed or
    /// recording.
    pub editable: bool,
    /// Whether it's quantised, and quantising again puts its notes back.
    pub quantised: bool,
}

/// A clip's count-in, in ticks since Start.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountIn {
    /// Where Record was pressed.
    pub from: u32,
    /// Where it records from.
    pub to: u32,
}

/// A track of the looper: part `n + 1`'s clips.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct TrackView {
    /// What it's doing: what its busiest clip does.
    pub state: TrackState,
    /// Whether it's armed: the P-6 plays it live if it's its source, and
    /// an empty slot clicked records.
    pub armed: bool,
    /// Whether it's muted.
    pub muted: bool,
    /// Whether it records its part of the GO:KEYS, not the P-6.
    pub from_keys: bool,
    /// The length it records, in bars; 0 until Record is pressed again.
    pub length: u8,
    /// Its clips, scene 1's first.
    pub clips: Vec<ClipView>,
}

/// Where the clock is, the P-6's or the app's own, for a screen to count
/// on from by itself: given once a bar, so the core redraws once a bar, not every tick.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ClockView {
    /// The bar's first tick, in ticks since Start.
    pub position: u32,
    /// When it came, in microseconds on the shell's clock.
    pub at_us: u64,
    /// A tick's length then, in microseconds.
    pub tick_us: u32,
    /// Ticks to a beat.
    pub ticks_per_beat: u8,
    /// Ticks to a bar.
    pub ticks_per_bar: u32,
    /// Launch quantise, in ticks: what's asked starts at a multiple.
    pub quantum: u32,
}

/// The looper, for its screen.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent things the header shows: a P-6 allowed to lead, its window open, a P-6 connected, playing, its granular sound, the click"
)]
pub struct LooperView {
    /// Whether a P-6 can lead it (switched on in About): off, nothing's
    /// shown for one.
    pub external: bool,
    /// Whether its window is open, or to be opened: a preset with loops was
    /// picked.
    pub open: bool,
    /// Whether a P-6 is connected.
    pub connected: bool,
    /// Whether the clock runs: the P-6's, or the app's own.
    pub playing: bool,
    /// The tempo, in beats a minute: the P-6's, or with none the
    /// keyboard's, which the app's own clock runs at.
    pub bpm: u32,
    /// The keyboard's slowest and fastest tempos, for setting it here.
    pub slowest: u32,
    pub fastest: u32,
    /// Where the clock is, while it runs.
    pub clock: Option<ClockView>,
    /// Launch quantise, in beats: one of `quantises`.
    pub quantise: u8,
    /// The launch quantise there is, in beats.
    pub quantises: Vec<u8>,
    /// The lengths a track can record, in bars, besides 0: until it's
    /// ended.
    pub lengths: Vec<u8>,

    /// The scenes' names, scene 1's first; "" for none.
    pub scenes: Vec<String>,
    /// Whether the P-6's granular sound is on.
    pub granular: bool,
    /// How early loop notes go, in milliseconds.
    pub delay_ms: u8,
    /// Whether the click sounds each beat, with no P-6.
    pub click: bool,
    /// How late the GO:KEYS' notes come, in milliseconds: they're
    /// recorded that much earlier.
    pub input_delay_ms: u8,
    /// The most either delay goes up to: [`MOST_DELAY_MS`].
    pub most_delay_ms: u8,
    /// The tracks, part 1's first.
    pub tracks: Vec<TrackView>,
}

/// Whether a MIDI device is a Roland P-6 (`P-6 MIDI OUT` on a Mac).
pub(super) fn is_p6(device: &MidiDevice) -> bool {
    is_p6_name(&device.name)
}

/// Whether a MIDI device's name is a Roland P-6's: "P-6" as a word
/// ("P-6", "P-6 MIDI OUT"), not inside another (XP-60, SP-606).
pub fn is_p6_name(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    name.match_indices("P-6").any(|(at, found)| {
        !word(name[..at].chars().next_back()) && !word(name[at + found.len()..].chars().next())
    })
}

/// The connected devices for which `wanted` holds.
fn connected_where(model: &Model, wanted: fn(&MidiDevice) -> bool) -> Vec<String> {
    let devices = model.midi.devices();
    model
        .midi
        .connected()
        .filter(|id| devices.iter().any(|d| d.id == *id && wanted(d)))
        .map(String::from)
        .collect()
}

/// Whether the device `id` is a P-6: one listed now, or the one that
/// connected last (no longer listed once it's unplugged).
pub(super) fn from_p6(model: &Model, id: &str) -> bool {
    model.p6.as_deref() == Some(id) || model.midi.devices().iter().any(|d| d.id == id && is_p6(d))
}

/// What a GO:KEYS sent, arrived at `at_us`: notes played on a part whose
/// track records the keyboard.
pub(super) fn from_keys(model: &mut Model, bytes: &[u8], at_us: u64) {
    for message in split(bytes) {
        model.looper.receive_keys(&message, at_us);
    }
}

/// Sends what the looper gave, each at its time.
fn send_out(model: &Model, out: Vec<Out>) -> Command<Effect, Event> {
    if out.is_empty() {
        return Command::done();
    }
    let keys = connected_where(model, is_go_keys);
    let p6: Vec<String> = model.p6.iter().cloned().collect();
    Command::all(out.into_iter().flat_map(|o| {
        let devices = match o.dest {
            // Writes outside its temporary memory refused (invariant 16).
            Dest::GoKeys if !go_keys::may_send(&o.bytes) => &[][..],
            Dest::GoKeys => &keys,
            Dest::P6 => &p6,
        };
        devices
            .iter()
            .map(move |d| model.midi.send_at(d, [(o.at_us, o.bytes)]))
    }))
}

/// A looper with the default delay.
pub(super) fn new_looper() -> Looper {
    let mut looper = Looper::new();
    // No P-6 till one connects.
    looper.set_keys_only(true);
    looper.set_latency_us(u64::from(LOOP_DELAY_MS) * 1_000);
    looper.set_input_delay_us(u64::from(LOOP_DELAY_MS) * 1_000);
    looper
}

/// The looper set to the model's delays, each set once by ear and kept.
pub fn set_delays(model: &mut Model) {
    model
        .looper
        .set_latency_us(u64::from(model.loop_delay_ms) * 1_000);
    model
        .looper
        .set_input_delay_us(u64::from(model.loop_input_delay_ms) * 1_000);
}

/// What the P-6 sent, arrived at `at_us`: what to send, and whether the
/// looper's screen changed (once a bar, not every tick). At each bar's
/// start the keyboard's tempo follows the P-6's, for effects set to note
/// values.
pub(super) fn receive(
    model: &mut Model,
    bytes: &[u8],
    at_us: u64,
) -> (Command<Effect, Event>, bool) {
    let before = seen(model);
    let (bar, revision) = (model.looper.bar(), model.looper.revision());
    let playing = model.looper.playing();
    let mut out = Vec::new();
    if let [CLOCK] = bytes {
        // A clock tick, nearly everything the P-6 sends.
        model.looper.receive(bytes, at_us, &mut out);
    } else {
        // Whole messages, as they came: clock, Start and Stop with the rest.
        for message in Midi1Parser::default().feed(bytes) {
            model.looper.receive(&message, at_us, &mut out);
        }
    }
    let silenced = silence_if_stopped(model, playing);
    if bytes.contains(&CLOCK) {
        model.p6_tempo = Some(held_tempo(model.p6_tempo, model.looper.bpm_tenths()));
    }
    let mut command = send_out(model, out).and(silenced);
    if model.looper.bar() != bar && model.looper.bar().is_some() {
        command = command.and(follow_tempo(model));
    }
    if model.looper.revision() != revision {
        command = command.and(keep(model));
    }
    (command, seen(model) != before)
}

/// The tempo shown and followed, from the P-6's in tenths of a beat a
/// minute: it moves only once the P-6's is most of a beat a minute away,
/// so one between two whole numbers doesn't flip between them.
fn held_tempo(held: Option<i16>, tenths: u32) -> i16 {
    let tenths = i32::try_from(tenths).unwrap_or(i32::MAX);
    match held {
        Some(held) if (tenths - i32::from(held) * 10).abs() < 8 => held,
        _ => i16::try_from((tenths + 5) / 10).unwrap_or(i16::MAX),
    }
}

/// The keyboard's tempo set to the P-6's, for effects set to note values,
/// if it's moved. Not an edit: nothing's kept, and no preset is changed.
pub(super) fn follow_tempo(model: &mut Model) -> Command<Effect, Event> {
    let tempo = model.value(Control::Tempo);
    if model.tempo_sent == Some(tempo) {
        return Command::done();
    }
    model.tempo_sent = Some(tempo);
    let bytes = go_keys::setting(model.target(Control::Tempo), Control::Tempo, tempo);
    send(model, &bytes)
}

/// Arms a track to record on, if it isn't, as its source's only one; not
/// when the press ends or cancels a recording, so an arm moved since
/// stays where it was moved.
fn arm_for_record(looper: &mut Looper, track: usize, out: &mut Vec<Out>) {
    if !looper.armed(track) && !recording(looper, track) {
        looper.set_armed(track, false, 0, out);
    }
}

/// Whether a track has a clip armed to record or recording.
fn recording(looper: &Looper, track: usize) -> bool {
    looper.clips().get(track).is_some_and(|clips| {
        clips
            .iter()
            .any(|c| matches!(c.state(), State::Armed { .. } | State::Recording { .. }))
    })
}

/// What the P-6's messages can change on the looper's screen: compared
/// before and after, cheaply, every tick.
#[derive(PartialEq, Eq)]
struct Seen {
    clock: Option<(u32, u64, u64)>,
    playing: bool,
    tempo: Option<i16>,
    granular: bool,
    revision: u32,
    clips: [[(State, bool, Option<u32>); SCENES]; TRACKS],
}

fn seen(model: &Model) -> Seen {
    let looper = &model.looper;
    Seen {
        clock: looper.bar(),
        playing: looper.playing(),
        tempo: model.p6_tempo,
        granular: looper.granular(),
        revision: looper.revision(),
        clips: looper.clips().each_ref().map(|clips| {
            clips
                .each_ref()
                .map(|c| (c.state(), c.overdub(), c.loop_from()))
        }),
    }
}

/// A MIDI device leading the Looper switched on or off. On, a P-6 connected
/// leads. Off, it's let go.
pub(super) fn switch_external(model: &mut Model, on: bool) -> Command<Effect, Event> {
    if model.external_midi == on {
        return Command::done();
    }
    model.external_midi = on;
    let led = if on {
        next_p6(model)
    } else {
        let_go_of_p6(model)
    };
    led.and(keep(model)).and(render())
}

/// With none leading, a P-6 connected leads, if one may.
pub(super) fn next_p6(model: &mut Model) -> Command<Effect, Event> {
    if !model.external_midi || model.p6.is_some() {
        return Command::done();
    }
    let p6 = model
        .midi
        .connected()
        .find(|id| from_p6(model, id))
        .map(String::from);
    p6.map_or_else(Command::done, |id| set_p6(model, Some(id)))
}

/// The P-6 leading let go at the user's word: as if unplugged, and the
/// tracks set to it are disarmed and their recordings cancelled, so none
/// takes the keys instead.
pub(super) fn let_go_of_p6(model: &mut Model) -> Command<Effect, Event> {
    if model.p6.is_none() {
        return Command::done();
    }
    let mut out = Vec::new();
    let from_p6 =
        core::array::from_fn::<_, { looper::TRACKS }, _>(|t| !model.looper.records_keys(t));
    let tracks = || (0..looper::TRACKS).filter(|&t| from_p6[t]);
    for track in tracks() {
        if model.looper.armed(track) {
            model.looper.set_armed(track, true, 0, &mut out);
        }
    }
    let let_go = send_out(model, out).and(set_p6(model, None));
    // Stopped, a recording under way waits to start again: that too.
    tracks().for_each(|track| model.looper.cancel_armed(track));
    let_go
}

/// Turns a clip's setting (`is`, set by `set`) the other way.
fn flip(
    looper: &mut Looper,
    track: u8,
    scene: u8,
    is: fn(&Clip) -> bool,
    set: fn(&mut Looper, usize, usize, bool),
) {
    let (track, scene) = (usize::from(track), usize::from(scene));
    let on = looper
        .clips()
        .get(track)
        .and_then(|clips| clips.get(scene))
        .is_some_and(is);
    set(looper, track, scene, !on);
}

/// A looper control. What it sends goes now: a time of 0 is past.
pub(super) fn handle(model: &mut Model, event: LoopEvent) -> Command<Effect, Event> {
    let revision = model.looper.revision();
    let zones = parts::zones(model);
    let looper = &mut model.looper;
    let mut out = Vec::new();
    let mut kept = false;
    // Clicks asked for ahead, dropped as the click's switched off.
    let mut dropped = false;
    match event {
        LoopEvent::SetGranular(on) => looper.set_granular(on, 0, &mut out),
        // Recording arms its track, if it isn't.
        LoopEvent::Record(track) => {
            arm_for_record(looper, track.into(), &mut out);
            looper.arm(track.into());
        }
        // A recording under way, in whichever slot, ends or is cancelled
        // first, not recorded over from the cursor's.
        LoopEvent::RecordClip { track, .. } if recording(looper, track.into()) => {
            looper.arm(track.into());
        }
        LoopEvent::RecordClip { track, scene } => {
            arm_for_record(looper, track.into(), &mut out);
            looper.record(track.into(), scene.into());
        }
        LoopEvent::Arm { track, add } => looper.set_armed(track.into(), add, 0, &mut out),
        LoopEvent::NameClip { track, scene, name } => {
            looper.name(track.into(), scene.into(), &name);
        }
        LoopEvent::Launch { track, scene } => looper.launch(track.into(), scene.into()),
        LoopEvent::LaunchScene(scene) => looper.launch_scene(scene.into()),
        LoopEvent::Stop(track) => looper.stop(track.into()),
        LoopEvent::Overdub(track) => looper.overdub(track.into(), 0, &mut out),
        LoopEvent::StopAll => looper.stop_all(),
        LoopEvent::NameScene { scene, name } => {
            let scene = usize::from(scene);
            if scene < SCENES {
                if model.scene_names.len() <= scene {
                    model.scene_names.resize(scene + 1, String::new());
                }
                model.scene_names[scene] = name.trim().into();
                kept = true;
            }
        }
        LoopEvent::SetQuantise(beats) => {
            looper.set_quantum(quantum(beats));
            kept = true;
        }
        LoopEvent::Mute(track) => {
            let track = usize::from(track);
            looper.set_muted(track, !looper.muted(track), 0, &mut out);
        }
        LoopEvent::Double { track, scene } => looper.double(track.into(), scene.into()),
        LoopEvent::Quantise { track, scene } => looper.quantise(track.into(), scene.into()),
        LoopEvent::PlayOnce { track, scene } => {
            flip(looper, track, scene, Clip::once, Looper::set_once);
        }
        LoopEvent::ThenStop { track, scene } => {
            flip(looper, track, scene, Clip::stops, Looper::set_stops);
        }
        LoopEvent::Capture { track, scene } => {
            looper.capture(track.into(), scene.into(), 0, &mut out);
        }
        LoopEvent::Clear { track, scene } => {
            looper.clear(track.into(), scene.into(), 0, &mut out);
        }
        LoopEvent::SetDelay(ms) => {
            model.loop_delay_ms = ms.min(MOST_DELAY_MS);
            set_delays(model);
            kept = true;
        }
        LoopEvent::FromKeys(track) => {
            let track = usize::from(track);
            looper.set_from_keys(track, !looper.from_keys(track), 0, &mut out);
        }
        LoopEvent::SetLength { track, bars } => looper.set_length(track.into(), bars),
        LoopEvent::SetInputDelay(ms) => {
            model.loop_input_delay_ms = ms.min(MOST_DELAY_MS);
            set_delays(model);
            kept = true;
        }
        LoopEvent::Play(on) => return play(model, on),
        LoopEvent::Click(on) => {
            model.loop_click = on;
            kept = true;
            dropped = !on && model.own_clock.is_some();
        }
    }
    let zones = changed_zones(model, &zones);
    let keep = if kept || model.looper.revision() != revision {
        keep(model)
    } else {
        Command::done()
    };
    send_out(model, out)
        .and(send(model, &zones))
        .and(drop_clicks(dropped))
        .and(keep)
        .and(render())
}

/// The looper's session, to keep: trailing tracks as new, clips empty and
/// scenes unnamed are left out, so a setup without loops has none.
pub fn song(model: &Model) -> Song {
    let looper = &model.looper;
    let mut tracks: Vec<TrackSong> = looper
        .clips()
        .iter()
        .enumerate()
        .map(|(track, clips)| {
            let mut clips: Vec<ClipSong> = clips
                .iter()
                .map(|c| ClipSong {
                    name: c.name().into(),
                    playback: c.playback(),
                    bars: c.bars(),
                    notes: c.shared_notes(),
                })
                .map(|c| {
                    if c.notes.is_empty() {
                        ClipSong::default()
                    } else {
                        c
                    }
                })
                .collect();
            trim(&mut clips);
            TrackSong {
                muted: looper.muted(track),
                from_keys: looper.from_keys(track),
                length: looper.length(track),
                clips,
            }
        })
        .collect();
    trim(&mut tracks);
    let mut scenes = model.scene_names.clone();
    trim(&mut scenes);
    let quantise = beats(looper.quantum());
    Song {
        quantise: if quantise == 4 { 0 } else { quantise },
        scenes,
        tracks,
    }
}

/// Launch quantise in ticks, as beats.
fn beats(quantum: u32) -> u8 {
    u8::try_from(quantum / TICKS_PER_BEAT).unwrap_or(u8::MAX)
}

/// Launch quantise in beats, as ticks.
fn quantum(beats: u8) -> u32 {
    u32::from(beats) * TICKS_PER_BEAT
}

/// Without its trailing defaults.
fn trim<T: Default + PartialEq>(list: &mut Vec<T>) {
    while list.last().is_some_and(|last| *last == T::default()) {
        list.pop();
    }
}

/// Puts a kept session in the looper in place of its own; what played is
/// let go, sent with the change ([`flush`]).
pub fn load(model: &mut Model, song: &Song) {
    put(model, song, |looper, kept, out| {
        looper.load(kept, 0, out);
    });
}

/// Puts a kept session back as [`load`] does, but only the clips that
/// differ: the rest play on (Undo).
pub(super) fn restore(model: &mut Model, song: &Song) {
    put(model, song, |looper, kept, out| {
        looper.restore(kept, 0, out);
    });
}

/// Puts a kept session in the looper with `put` ([`Looper::load`] or
/// [`Looper::restore`]): what it lets go sent with the change ([`flush`]);
/// its launch quantise and scene names with it.
fn put(model: &mut Model, song: &Song, put: impl FnOnce(&mut Looper, Vec<Kept>, &mut Vec<Out>)) {
    let mut out = core::mem::take(&mut model.loop_out);
    put(&mut model.looper, kept_tracks(song), &mut out);
    model.loop_out = out;
    set_song_settings(model, song);
}

/// A kept session's tracks, for the looper.
fn kept_tracks(song: &Song) -> Vec<Kept> {
    song.tracks
        .iter()
        .map(|t| Kept {
            muted: t.muted,
            from_keys: t.from_keys,
            length: t.length,
            clips: t
                .clips
                .iter()
                .map(|c| {
                    let mut clip = Clip::with_shared(c.bars, &c.notes);
                    clip.set_playback(c.playback);
                    clip.set_name(&c.name);
                    clip
                })
                .collect(),
        })
        .collect()
}

/// A kept session's launch quantise and scene names: a quantise none of
/// the app's ([`looper::QUANTA`]), or none, is a bar.
fn set_song_settings(model: &mut Model, song: &Song) {
    let ticks = quantum(song.quantise);
    let ticks = if looper::QUANTA.contains(&ticks) {
        ticks
    } else {
        TICKS_PER_BAR
    };
    model.looper.set_quantum(ticks);
    model.scene_names.clone_from(&song.scenes);
}

/// Sends what the looper gave when a song was loaded.
pub(super) fn flush(model: &mut Model) -> Command<Effect, Event> {
    let out = core::mem::take(&mut model.loop_out);
    send_out(model, out)
}

/// A track's states, busiest first: what a track shows is its busiest
/// clip's.
const BUSIEST: [TrackState; 6] = [
    TrackState::Recording,
    TrackState::Armed,
    TrackState::Playing,
    TrackState::Ending,
    TrackState::Queued,
    TrackState::Stopped,
];

/// A clip's state, for the screen.
const fn clip_state(state: State) -> TrackState {
    match state {
        State::Empty => TrackState::Empty,
        State::Stopped => TrackState::Stopped,
        State::Queued => TrackState::Queued,
        State::Armed { .. } => TrackState::Armed,
        State::Recording { .. } => TrackState::Recording,
        State::Playing => TrackState::Playing,
        State::Ending => TrackState::Ending,
    }
}

/// A tempo, in beats a minute, as a count.
fn bpm(tempo: i16) -> u32 {
    u32::from(tempo.max(1).unsigned_abs())
}

/// The looper's screen.
pub fn view(model: &Model) -> LooperView {
    let looper = &model.looper;
    let tracks = looper
        .clips()
        .iter()
        .enumerate()
        .map(|(track, clips)| {
            let clips: Vec<_> = clips
                .iter()
                .map(|c| ClipView {
                    state: clip_state(c.state()),
                    name: c.name().into(),
                    bars: c.bars(),
                    overdub: c.overdub(),
                    from: c.loop_from(),
                    length: c.length(),
                    count_in: c
                        .count_in(looper.quantum())
                        .map(|(from, to)| CountIn { from, to }),
                    can_double: c.can_double(),
                    playback: c.playback().into(),
                    editable: c.can_quantise(),
                    quantised: c.quantised(),
                })
                .collect();
            TrackView {
                state: BUSIEST
                    .into_iter()
                    .find(|&s| clips.iter().any(|c| c.state == s))
                    .unwrap_or(TrackState::Empty),
                armed: looper.armed(track),
                muted: looper.muted(track),
                from_keys: looper.records_keys(track),
                length: looper.length(track),
                clips,
            }
        })
        .collect();
    LooperView {
        external: model.external_midi,
        open: model.looper_window,
        connected: model.p6.is_some(),
        playing: looper.playing(),
        bpm: bpm(model.value(Control::Tempo)),
        slowest: bpm(Control::Tempo.range().0),
        fastest: bpm(Control::Tempo.range().1),
        clock: looper.bar().map(|(position, at_us, tick_us)| ClockView {
            position,
            at_us,
            tick_us: u32::try_from(tick_us).unwrap_or(u32::MAX),
            ticks_per_beat: u8::try_from(TICKS_PER_BEAT).unwrap_or(u8::MAX),
            ticks_per_bar: TICKS_PER_BAR,
            quantum: looper.quantum(),
        }),
        quantise: beats(looper.quantum()),
        quantises: looper::QUANTA.map(beats).to_vec(),
        lengths: [1, 2, 4, 8].to_vec(),

        scenes: (0..SCENES)
            .map(|scene| model.scene_names.get(scene).cloned().unwrap_or_default())
            .collect(),
        granular: looper.granular(),
        delay_ms: model.loop_delay_ms,
        input_delay_ms: model.loop_input_delay_ms,
        click: model.loop_click,
        most_delay_ms: MOST_DELAY_MS,
        tracks,
    }
}

#[cfg(test)]
mod tests {
    use super::{held_tempo, is_p6_name};

    #[test]
    fn the_tempo_followed_moves_only_once_the_p6_s_is_most_of_a_beat_away() {
        assert_eq!(held_tempo(None, 906), 91, "none held: the nearest");
        for (tenths, bpm) in [(892, 89), (893, 90), (900, 90), (907, 90), (908, 91)] {
            assert_eq!(held_tempo(Some(90), tenths), bpm, "{tenths} tenths");
        }
    }

    #[test]
    fn only_a_p6_is_taken_for_one() {
        assert!(is_p6_name("P-6"));
        assert!(is_p6_name("P-6 MIDI OUT"));
        assert!(is_p6_name("Roland p-6"));
        assert!(!is_p6_name("XP-60"));
        assert!(!is_p6_name("SP-606"));
    }
}
