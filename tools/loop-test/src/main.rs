//! Try the core's looper on the Mac: a shell like the Android app's will
//! be, the P-6 on USB in, the GO:KEYS on Bluetooth out, from the terminal.
//!
//! ```text
//! cargo run -p loop-test --release
//! ```
//!
//! It does what a shell must for the looper: lists the MIDI ports, connects
//! what the core asks, stamps what arrives with its time
//! (`Connection::Stamped`) and sends timed messages at their time. It runs
//! the core as Android (MIDI 1.0 bytes, the P-6 connected by itself), with
//! the Mac app's saved settings, which the GO:KEYS is sent on connecting,
//! as when Go:Voices starts. It saves nothing.
//!
//! Keys: 1–7 select a track (its part on the GO:KEYS; again for none),
//! r record the selected track from the next bar (again to cancel),
//! b its length (1, 2, 4, 8 bars), m mute, c clear, `[` and `]` the
//! Bluetooth delay, q quit.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    io::{Write, stdout},
    process::Command,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow};
use crossterm::{
    event::{self, Event as Key, KeyCode, KeyEventKind, KeyModifiers},
    terminal,
};
use crux_core::{Core, Request};
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use shared::{
    Effect, Event, GoVoices, LoopEvent, LooperView, MOST_DELAY_MS, Platform, TrackState,
    midi::{ConnectMidi, Connection, MidiDevice, MidiDevices, MidiError, Transport},
    midi_wire::WireData,
    settings::StoredSettings,
};

/// The loop lengths, in bars, as `b` steps through them.
const BARS: [u8; 4] = [1, 2, 4, 8];

/// Locks, whatever a panicking thread left.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A message to send at a time: (time, arrival, device, bytes), by time
/// then arrival, so an off given before an on at the same time goes first.
type Queued = Reverse<(u64, u64, String, Vec<u8>)>;

/// The shell: the core, the MIDI ports, and the requests it answers later.
struct Shell {
    core: Core<GoVoices>,
    origin: Instant,
    /// Each connected device's output, by the device's id.
    outputs: Mutex<HashMap<String, MidiOutputConnection>>,
    /// Each connected device's input, kept open.
    inputs: Mutex<HashMap<String, MidiInputConnection<()>>>,
    /// Each connection's stream, answered as MIDI arrives.
    connects: Mutex<HashMap<String, Request<ConnectMidi>>>,
    /// Timed messages, to the sending thread.
    timed: Mutex<Sender<(u64, String, Vec<u8>)>>,
}

impl Shell {
    /// Microseconds since the shell started: the clock every time is on.
    fn now(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_micros()).unwrap_or(u64::MAX)
    }

    fn send(self: &Arc<Self>, event: Event) {
        let effects = self.core.process_event(event);
        self.handle(effects);
    }

    /// Sends `bytes` to `device_id` now.
    fn transmit(&self, device_id: &str, bytes: &[u8]) {
        if let Some(output) = lock(&self.outputs).get_mut(device_id) {
            _ = output.send(bytes);
        }
    }

    fn handle(self: &Arc<Self>, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::LoadSettings(mut request) => {
                    let effects = self
                        .core
                        .resolve(&mut request, StoredSettings(mac_settings()));
                    self.handle(effects.unwrap_or_default());
                }
                Effect::WatchDevices(mut request) => {
                    let effects = self.core.resolve(&mut request, MidiDevices(devices()));
                    self.handle(effects.unwrap_or_default());
                }
                Effect::ConnectMidi(request) => self.connect(request),
                Effect::TransmitMidi(request) => {
                    let op = request.operation;
                    let WireData::Midi1(bytes) = op.data else {
                        continue;
                    };
                    match op.at_us {
                        Some(at_us) => _ = lock(&self.timed).send((at_us, op.device_id, bytes)),
                        None => self.transmit(&op.device_id, &bytes),
                    }
                }
                Effect::NotifyAfter(mut request) => {
                    let shell = Arc::clone(self);
                    let wait = Duration::from(request.operation.duration);
                    thread::spawn(move || {
                        thread::sleep(wait);
                        let id = request.operation.id;
                        let effects = shell.core.resolve(&mut request, id);
                        shell.handle(effects.unwrap_or_default());
                    });
                }
                Effect::ClearTimer(mut request) => {
                    let id = request.operation.id;
                    let effects = self.core.resolve(&mut request, id);
                    self.handle(effects.unwrap_or_default());
                }
                // The status line reads the view as it's drawn; saving would
                // overwrite the Mac app's settings.
                Effect::Render(_)
                | Effect::SaveSettings(_)
                | Effect::DisconnectMidi(_)
                | Effect::ForgetDevice(_)
                | Effect::ScanBluetooth(_)
                | Effect::StopBluetoothScan(_)
                | Effect::OpenBluetoothSettings(_)
                | Effect::ShowTexts(_) => {}
            }
        }
    }

    /// Opens a device's input and output, and answers as MIDI arrives.
    fn connect(self: &Arc<Self>, mut request: Request<ConnectMidi>) {
        let id = request.operation.device_id.clone();
        let item = match self.open(&id) {
            Ok(()) => Connection::Connected,
            Err(error) => Connection::Failed(MidiError::Other(error.to_string())),
        };
        let effects = self.core.resolve(&mut request, item);
        lock(&self.connects).insert(id, request);
        self.handle(effects.unwrap_or_default());
    }

    fn open(self: &Arc<Self>, id: &str) -> Result<()> {
        let output = MidiOutput::new("loop-test")?;
        let port = output
            .ports()
            .into_iter()
            .find(|p| output.port_name(p).is_ok_and(|n| same_device(id, &n)))
            .with_context(|| format!("no output for {id}"))?;
        let output = output.connect(&port, id).map_err(|e| anyhow!("{e}"))?;
        lock(&self.outputs).insert(id.to_string(), output);

        let mut input = MidiInput::new("loop-test")?;
        input.ignore(Ignore::ActiveSense);
        let port = input
            .ports()
            .into_iter()
            .find(|p| input.port_name(p).is_ok_and(|n| n == id))
            .with_context(|| format!("no input {id}"))?;
        let shell = Arc::clone(self);
        let device = id.to_string();
        let input = input
            .connect(
                &port,
                id,
                move |_, bytes, ()| shell.arrived(&device, bytes),
                (),
            )
            .map_err(|e| anyhow!("{e}"))?;
        lock(&self.inputs).insert(id.to_string(), input);
        Ok(())
    }

    /// MIDI from a device: to the core, stamped.
    fn arrived(self: &Arc<Self>, device_id: &str, bytes: &[u8]) {
        let item = Connection::Stamped {
            at_us: self.now(),
            data: WireData::Midi1(bytes.to_vec()),
        };
        let mut connects = lock(&self.connects);
        let Some(request) = connects.get_mut(device_id) else {
            return;
        };
        let effects = self.core.resolve(request, item);
        drop(connects);
        self.handle(effects.unwrap_or_default());
    }
}

/// Whether output port `name` belongs to the device with input `id`: the
/// same name, or the same first word (`P-6 MIDI OUT`, `P-6 MIDI IN`).
fn same_device(id: &str, name: &str) -> bool {
    name == id || id.split_whitespace().next() == name.split_whitespace().next()
}

/// The MIDI inputs, as devices.
fn devices() -> Vec<MidiDevice> {
    let Ok(input) = MidiInput::new("loop-test") else {
        return Vec::new();
    };
    input
        .ports()
        .iter()
        .filter_map(|p| input.port_name(p).ok())
        .map(|name| MidiDevice {
            id: name.clone(),
            transport: if name.contains("Bluetooth") {
                Transport::Bluetooth
            } else {
                Transport::Usb
            },
            name,
        })
        .collect()
}

/// The Mac app's settings, as it saved them.
fn mac_settings() -> Option<String> {
    let out = Command::new("defaults")
        .args(["read", "com.tszarzynski.govoices", "settings.json"])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Sends each timed message when it's due, until the shell hangs up.
fn send_on_time(messages: &Receiver<(u64, String, Vec<u8>)>, shell: &Shell) {
    let mut queue = BinaryHeap::<Queued>::new();
    let mut count = 0_u64;
    loop {
        let wait = queue
            .peek()
            .map(|Reverse((at, ..))| at.saturating_sub(shell.now()));
        if wait == Some(0) {
            if let Some(Reverse((_, _, device, bytes))) = queue.pop() {
                shell.transmit(&device, &bytes);
            }
            continue;
        }
        match messages.recv_timeout(Duration::from_micros(wait.unwrap_or(100_000))) {
            Ok((at, device, bytes)) => {
                count += 1;
                queue.push(Reverse((at, count, device, bytes)));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

/// The status line.
fn status(looper: &LooperView) -> String {
    let transport = match (looper.connected, looper.playing) {
        (false, _) => "no P-6",
        (true, true) => "PLAY",
        (true, false) => "stop",
    };
    let tracks: Vec<_> = looper
        .tracks
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let state = match t.state {
                TrackState::Empty => "empty",
                TrackState::Stopped => "stopped",
                TrackState::Queued => "queued",
                TrackState::Ending => "ending",
                TrackState::Armed => "ARMED",
                TrackState::Recording => "REC",
                TrackState::Playing if t.muted => "muted",
                TrackState::Playing => "plays",
            };
            let selected = looper.selected.map(usize::from) == Some(i);
            let mark = if selected { ">" } else { " " };
            format!("{mark}{} {state} {}b", i + 1, t.bars)
        })
        .collect();
    format!(
        "{transport} {:3} bpm  delay {:2} ms |{}",
        looper.bpm,
        looper.delay_ms,
        tracks.join("|")
    )
}

/// The looper control a key stands for, if any.
fn control(code: KeyCode, looper: &LooperView) -> Option<LoopEvent> {
    let selected = looper.selected;
    match code {
        KeyCode::Char(c @ '1'..='7') => {
            let track = u8::try_from(c).ok()? - b'1';
            Some(LoopEvent::Select(
                (selected != Some(track)).then_some(track),
            ))
        }
        KeyCode::Char('[') => Some(LoopEvent::SetDelay(looper.delay_ms.saturating_sub(1))),
        KeyCode::Char(']') => Some(LoopEvent::SetDelay(
            (looper.delay_ms + 1).min(MOST_DELAY_MS),
        )),
        KeyCode::Char('r') => selected.map(LoopEvent::Record),
        KeyCode::Char('m') => selected.map(LoopEvent::Mute),
        KeyCode::Char('c') => selected.map(|track| LoopEvent::Clear { track, scene: 0 }),
        KeyCode::Char('b') => {
            let track = selected?;
            let bars = looper.tracks.get(usize::from(track))?.bars;
            let next = BARS
                .iter()
                .position(|&b| b == bars)
                .map_or(BARS[0], |i| BARS[(i + 1) % BARS.len()]);
            Some(LoopEvent::SetBars { track, bars: next })
        }
        _ => None,
    }
}

fn main() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let shell = Arc::new(Shell {
        core: Core::new(),
        origin: Instant::now(),
        outputs: Mutex::default(),
        inputs: Mutex::default(),
        connects: Mutex::default(),
        timed: Mutex::new(tx),
    });
    if mac_settings().is_none() {
        eprintln!("No Go:Voices settings on this Mac: the GO:KEYS gets the defaults.");
    }
    {
        let shell = Arc::clone(&shell);
        thread::spawn(move || send_on_time(&rx, &shell));
    }
    shell.send(Event::Start {
        platform: Platform::Android,
    });

    terminal::enable_raw_mode()?;
    let result = run(&shell);
    terminal::disable_raw_mode()?;
    println!();

    // Every loop let go and the P-6's granular sound back, given time to
    // go out.
    shell.send(Event::Loop(LoopEvent::Select(None)));
    for track in 0..7 {
        for scene in 0..8 {
            shell.send(Event::Loop(LoopEvent::Clear { track, scene }));
        }
    }
    thread::sleep(Duration::from_millis(200));
    lock(&shell.inputs).clear();
    result
}

/// Reads keys and shows the status until q.
fn run(shell: &Arc<Shell>) -> Result<()> {
    loop {
        let looper = shell.core.view().looper;
        print!("\r\x1b[2K{}", status(&looper));
        stdout().flush()?;
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        let Key::Key(key) = event::read()? else {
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
        if let Some(event) = control(key.code, &looper) {
            shell.send(Event::Loop(event));
        }
    }
}
