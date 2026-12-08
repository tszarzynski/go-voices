//! Try the looper on the Mac before it goes into an app: the P-6 on USB in,
//! the GO:KEYS on Bluetooth out, driven from the terminal.
//!
//! ```text
//! cargo run -p loop-test --release
//! ```
//!
//! Keys: 1–7 select a track (its part on the GO:KEYS; again for none),
//! r record the selected track from the next bar (again to cancel),
//! b its length (1, 2, 4, 8 bars), m mute, c clear, `[` and `]` the Bluetooth
//! delay, q quit.

use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    io::{Write, stdout},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal,
};
use looper::{
    Dest, Looper, Out, TRACKS,
    track::{BARS, State},
};
use midir::{Ignore, MidiInput, MidiOutput, MidiOutputConnection};

/// Microseconds since `origin`: the clock every time here is on.
fn micros(origin: Instant) -> u64 {
    u64::try_from(origin.elapsed().as_micros()).unwrap_or(u64::MAX)
}

/// The output port whose name contains `hint`.
fn output(hint: &str) -> Result<MidiOutputConnection> {
    let midi = MidiOutput::new("loop-test")?;
    let port = midi
        .ports()
        .into_iter()
        .find(|p| midi.port_name(p).is_ok_and(|n| n.contains(hint)))
        .with_context(|| format!("no MIDI output with '{hint}' in its name"))?;
    midi.connect(&port, hint).map_err(|e| anyhow!("{e}"))
}

/// A message waiting to be sent (time, arrival, to the GO:KEYS, bytes): by
/// time, then by arrival, so an off given before an on at the same time
/// goes first.
type Queued = Reverse<(u64, u64, bool, [u8; 3])>;

/// Sends each message when it's due, until the looper hangs up; then sends
/// what's left at once.
fn send_on_time(
    messages: &Receiver<Out>,
    mut keys: MidiOutputConnection,
    mut p6: MidiOutputConnection,
    origin: Instant,
) {
    let mut queue = BinaryHeap::<Queued>::new();
    let mut count = 0_u64;
    let mut send = |Reverse((.., to_keys, bytes)): Queued| {
        let port = if to_keys { &mut keys } else { &mut p6 };
        _ = port.send(&bytes);
    };
    loop {
        let wait = queue
            .peek()
            .map(|Reverse((at, ..))| at.saturating_sub(micros(origin)));
        if wait == Some(0) {
            queue.pop().map(&mut send);
            continue;
        }
        match messages.recv_timeout(Duration::from_micros(wait.unwrap_or(100_000))) {
            Ok(out) => {
                count += 1;
                queue.push(Reverse((
                    out.at_us,
                    count,
                    out.dest == Dest::GoKeys,
                    out.bytes,
                )));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    while let Some(queued) = queue.pop() {
        send(queued);
    }
}

/// A track in a few letters.
fn describe(looper: &Looper, track: usize) -> String {
    let t = &looper.tracks()[track];
    let state = match t.state() {
        State::Empty => "empty",
        State::Armed => "ARMED",
        State::Recording { .. } => "REC",
        State::Playing if t.muted() => "muted",
        State::Playing => "plays",
    };
    let mark = if looper.selected() == Some(track) {
        ">"
    } else {
        " "
    };
    format!("{mark}{} {state} {}b", track + 1, t.bars())
}

/// The status line.
fn status(looper: &Looper, latency_ms: u64) -> String {
    let transport = if looper.playing() { "PLAY" } else { "stop" };
    let tracks: Vec<_> = (0..TRACKS).map(|t| describe(looper, t)).collect();
    format!(
        "{transport} {:3} bpm  delay {latency_ms:2} ms |{}",
        looper.bpm(),
        tracks.join("|")
    )
}

fn main() -> Result<()> {
    let origin = Instant::now();
    let looper = Arc::new(Mutex::new(Looper::new()));
    let (tx, rx) = mpsc::channel::<Out>();

    let keys = output("GO:KEYS")?;
    let p6 = output("P-6")?;
    let sender = thread::spawn(move || send_on_time(&rx, keys, p6, origin));

    let mut midi = MidiInput::new("loop-test")?;
    midi.ignore(Ignore::ActiveSense);
    let port = midi
        .ports()
        .into_iter()
        .find(|p| midi.port_name(p).is_ok_and(|n| n.contains("P-6")))
        .context("no MIDI input with 'P-6' in its name")?;
    let input = {
        let (looper, tx) = (Arc::clone(&looper), tx.clone());
        midi.connect(
            &port,
            "P-6",
            move |_, bytes, ()| {
                let now = micros(origin);
                let mut out = Vec::new();
                if let Ok(mut looper) = looper.lock() {
                    looper.receive(bytes, now, &mut out);
                }
                for o in out {
                    _ = tx.send(o);
                }
            },
            (),
        )
        .map_err(|e| anyhow!("{e}"))?
    };

    terminal::enable_raw_mode()?;
    let result = run(&looper, &tx, origin);
    terminal::disable_raw_mode()?;
    println!();

    // Let go of everything and give the P-6 its granular sound back.
    drop(input);
    if let Ok(mut looper) = looper.lock() {
        let (now, mut out) = (micros(origin), Vec::new());
        looper.select(None, now, &mut out);
        (0..TRACKS).for_each(|t| looper.set_muted(t, true, now, &mut out));
        for o in out {
            _ = tx.send(o);
        }
    }
    drop(tx);
    _ = sender.join();
    result
}

/// Reads keys and shows the status until q.
fn run(looper: &Mutex<Looper>, tx: &Sender<Out>, origin: Instant) -> Result<()> {
    let lock = || looper.lock().map_err(|_| anyhow!("looper poisoned"));
    let mut latency_ms = 0_u64;
    loop {
        let line = status(&*lock()?, latency_ms);
        print!("\r\x1b[2K{line}");
        stdout().flush()?;
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        let ctrl_c =
            key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
        if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) || ctrl_c {
            return Ok(());
        }
        if key.kind != KeyEventKind::Press {
            continue;
        }
        let mut out = Vec::new();
        press(
            &mut *lock()?,
            key.code,
            &mut latency_ms,
            micros(origin),
            &mut out,
        );
        for o in out {
            _ = tx.send(o);
        }
    }
}

/// What a key does.
fn press(looper: &mut Looper, code: KeyCode, latency_ms: &mut u64, now: u64, out: &mut Vec<Out>) {
    let selected = looper.selected();
    match code {
        KeyCode::Char(c @ '1'..='7') => {
            let track = (c as usize) - ('1' as usize);
            let pick = (selected != Some(track)).then_some(track);
            looper.select(pick, now, out);
        }
        KeyCode::Char('[') => *latency_ms = latency_ms.saturating_sub(1),
        KeyCode::Char(']') => *latency_ms = (*latency_ms + 1).min(40),
        KeyCode::Char(c) => {
            let Some(track) = selected else { return };
            let t = &looper.tracks()[track];
            match c {
                'r' => looper.arm(track),
                'm' => {
                    let muted = !t.muted();
                    looper.set_muted(track, muted, now, out);
                }
                'c' => looper.clear(track, now, out),
                'b' => {
                    let next = BARS
                        .iter()
                        .position(|&b| b == t.bars())
                        .map_or(BARS[0], |i| BARS[(i + 1) % BARS.len()]);
                    looper.set_bars(track, next);
                }
                _ => {}
            }
        }
        _ => {}
    }
    looper.set_latency_us(*latency_ms * 1_000);
}
