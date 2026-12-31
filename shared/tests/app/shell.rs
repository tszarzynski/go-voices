//! The fake shell the tests drive the core through, and their fixtures.

pub use std::collections::{BTreeMap, VecDeque};

pub use strum::IntoEnumIterator;

pub use crux_core::{Core, Request};
pub use shared::{
    Answer, Bank, BlockView, Category, Change, ControlKind, ControlView, EditorWindowView, Effect,
    EffectsView, Event, FlowStop, GoVoices, GroupView, Kept, KitView, LayersStatus, LayersView,
    Micros, PasteView, Place, Platform, PlayClick, PresetGroup, PresetId, PresetView, RouteView,
    RowView, Setting, ShowTexts, Tab, Uuid, ViewModel, ZoneView,
    codec::U7,
    go_keys::{self, Zone},
    kit::KeyControl,
    layer::{self, LayerControl, RoutePart, Section},
    mfx,
    midi::{ConnectMidi, Connection, MidiDevice, MidiDevices, Transport, WatchDevices},
    midi_wire::{Reassembler, WireData},
    part::{Control, Edits, EffectBlock, Scope, Unit},
    schema,
    settings::{KitEdit, LoadSettings, PartSetup, SaveSettings, Settings, Setup, StoredSettings},
};

/// When the fake shell checks what's shown against the keyboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Checks {
    /// After every step.
    EachStep,
    /// Only when the test asks.
    Asked,
}

std::thread_local! {
    /// The launches this test has made: each its own seed, the same each
    /// run, as each test runs on a thread of its own.
    static LAUNCHES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// A shell that keeps every open request and records what was sent.
pub struct Shell {
    pub core: Core<GoVoices>,
    pub load: Option<Request<LoadSettings>>,
    pub watch: Option<Request<WatchDevices>>,
    pub connects: BTreeMap<String, Request<ConnectMidi>>,
    /// What was transmitted: device and bytes, a run for each device per
    /// event, its timers run at once.
    pub sent: Vec<(String, Vec<u8>)>,
    /// Each device's UMP turned back into bytes.
    pub wires: BTreeMap<String, Reassembler>,
    /// Everything transmitted, as `sent`, which tests clear: never
    /// cleared, for what a keyboard has been sent since it connected.
    pub log: Vec<(String, Vec<u8>)>,
    /// The last `SaveSettings` under `schema::KEY`, read back.
    pub saved: Option<Settings>,
    /// How many times the settings were written.
    pub saves: usize,
    /// Everything `SaveSettings` kept, by key, as the shell stores it.
    pub kept: BTreeMap<String, String>,
    /// The tooltips, from `ShowTexts`.
    pub texts: Option<ShowTexts>,
    /// Timers longer than a pacing gap, waiting for `pass_time`.
    pub timers: Vec<Request<crux_time::operation::NotifyAfter>>,
    /// The wait after a sound is sent runs out only with `pass_time`, as
    /// when sounds come faster than it; otherwise at once.
    pub sounds_fast: bool,
    /// The settings are written only once `pass_time` lets their delay run
    /// out; otherwise at once.
    pub saves_late: bool,
    /// How many 10 ms gaps the core waited between messages to a keyboard.
    pub gaps: usize,
    /// How many times Undo took a step back, as a test counts them.
    pub undone: usize,
    /// Timed sends, apart from `sent`: device, time, bytes.
    pub timed: Vec<(String, u64, Vec<u8>)>,
    /// The keyboard as what was sent and what it answered left it: what
    /// the Layers tab shows is checked against it after every step.
    pub keyboard: crate::sim::Keyboard,
    /// When that's checked: a long run of changes checks it now and then
    /// itself.
    pub checks: Checks,
    /// How many times the core asked to redraw.
    pub renders: usize,
    /// Bluetooth scans asked of the shell, and times it opened the
    /// system's Bluetooth settings instead.
    pub scans: usize,
    pub bluetooth_settings: usize,
    /// Now, on the clock of the stamps: the answer to `AskNow`.
    pub now_us: u64,
    /// How many times the core asked what time it is.
    pub asked_now: usize,
    /// The clicks asked for: when, and whether it's a bar's first beat.
    pub clicks: Vec<(u64, bool)>,
    /// Whether the app's asked to be kept awake, for its clock.
    pub awake: bool,
    /// How often the clicks asked for, still to come, were dropped.
    pub clicks_dropped: usize,
}

impl Shell {
    /// The person's presets, as the Yours list shows them (which it opens).
    pub fn yours(&mut self) -> Vec<PresetView> {
        self.send(Event::Open(Place::Group(PresetGroup::Yours)));
        self.view().presets.unwrap()
    }

    pub fn start() -> Self {
        Self::start_on(Platform::Ios)
    }

    /// Starts on `platform`, nothing answered.
    pub fn start_on(platform: Platform) -> Self {
        let mut shell = Self {
            core: Core::new(),
            load: None,
            kept: BTreeMap::new(),
            watch: None,
            connects: BTreeMap::new(),
            sent: Vec::new(),
            now_us: 1_000_000,
            asked_now: 0,
            clicks: Vec::new(),
            awake: false,
            clicks_dropped: 0,
            wires: BTreeMap::new(),
            saved: None,
            saves: 0,
            texts: None,
            timers: Vec::new(),
            sounds_fast: false,
            saves_late: false,
            gaps: 0,
            log: Vec::new(),
            undone: 0,
            timed: Vec::new(),
            renders: 0,
            scans: 0,
            bluetooth_settings: 0,
            keyboard: crate::sim::Keyboard::default(),
            checks: Checks::EachStep,
        };
        // Each launch of a test its own seed: a run makes the same UUIDs
        // each time, and a relaunch new ones, as the app's random seed does.
        let launch = LAUNCHES.replace(LAUNCHES.get() + 1);
        let mut seed = [0; 32];
        seed[..4].copy_from_slice(&launch.to_le_bytes());
        shell.send(Event::Start {
            platform,
            seed: seed.to_vec(),
        });
        assert!(shell.texts.is_some(), "ShowTexts sent at start");
        assert!(shell.load.is_some(), "LoadSettings requested at start");
        assert!(shell.watch.is_some(), "WatchDevices requested at start");
        shell
    }

    /// Starts, and answers the settings request with `stored`; with none,
    /// settings that keep nothing yet.
    pub fn with_settings(stored: Option<Settings>) -> Self {
        Self::answered(Some(stored.unwrap_or_default()))
    }

    fn answered(stored: Option<Settings>) -> Self {
        Self::with_json(stored.map(|s| s.to_json()))
    }

    /// Started with this text as the settings kept, whatever it holds.
    pub fn with_json(json: Option<String>) -> Self {
        Self::with_stored([(schema::KEY, json)])
    }

    /// Launched again on the same Mac: everything this one kept, kept.
    pub fn relaunched(&self) -> Self {
        let mut shell = Self::start();
        shell.kept.clone_from(&self.kept);
        shell.answer_loads();
        shell
    }

    /// Started with these texts kept under these keys: each load the core
    /// asks for answered from them, nothing under any other key.
    pub fn with_stored<const N: usize>(stored: [(&str, Option<String>); N]) -> Self {
        let mut shell = Self::start();
        for (key, json) in stored {
            if let Some(json) = json {
                shell.kept.insert(key.into(), json);
            }
        }
        shell.answer_loads();
        shell
    }

    /// Answers each settings load the core asks for from what's kept.
    pub fn answer_loads(&mut self) {
        while let Some(mut load) = self.load.take() {
            let json = self.kept.get(&load.operation.key).cloned();
            let effects = self.core.resolve(&mut load, StoredSettings(json)).unwrap();
            self.handle(effects);
        }
    }

    /// Starts with no settings kept, and has the GO:KEYS connect.
    pub fn connected() -> Self {
        let mut shell = Self::with_settings(None);
        shell.connect_keyboard();
        shell
    }

    /// Sets a part's or the keyboard's `control` to `value`, as a knob does.
    pub fn set(&mut self, control: Control, value: i16) {
        self.send(Event::SetControl { control, value });
    }

    pub fn send(&mut self, event: Event) {
        let effects = self.core.process_event(event);
        self.handle(effects);
        self.step_checked();
    }

    fn step_checked(&self) {
        if self.checks == Checks::EachStep {
            self.assert_shown_is_held();
        }
    }

    /// Once nothing waits to be sent, each Layers tab setting shown is
    /// what the keyboard holds: one shown changed but not written, or
    /// written but not shown, fails whichever test it happens in.
    #[track_caller]
    pub fn assert_shown_is_held(&self) {
        // A sound waiting to be sent: not yet.
        if self.timers.iter().any(paces_a_sound) {
            return;
        }
        let view = self.core.view();
        // Compare held plays the sound as made, its changes still shown.
        if view
            .editor
            .as_ref()
            .is_some_and(|editor| editor.compare.held)
        {
            return;
        }
        self.assert_kit_shown_is_held(&view);
        let Some(layers) = view
            .editor
            .as_ref()
            .and_then(|editor| editor.layers.clone())
        else {
            return;
        };
        let editing = view.layout.zones.iter().position(|zone| zone.editing);
        let chosen = layers.cards.iter().position(|card| card.chosen);
        let (Some(editing), Some(layer), None) = (editing, chosen, layers.status) else {
            return;
        };
        let part = u8::try_from(editing + 1).unwrap();
        let layer = u8::try_from(layer).unwrap();
        for shown in layers.groups.iter().flat_map(|group| &group.controls) {
            let Setting::Layer(control) = shown.setting else {
                continue;
            };
            let unknown = core::cell::Cell::new(false);
            let held = control.value(layer, |(block, index)| {
                let address = go_keys::sound_byte(part, block, usize::from(index));
                self.keyboard
                    .get(crate::sim::linear(address))
                    .unwrap_or_else(|| {
                        unknown.set(true);
                        0
                    })
            });
            if !unknown.get() {
                assert_eq!(
                    shown.value,
                    held,
                    "{control:?} on layer {} of part {part}: shown, but the keyboard holds",
                    layer + 1
                );
            }
        }
    }

    /// The same for the kit's key shown, on the Kit tab.
    #[track_caller]
    fn assert_kit_shown_is_held(&self, view: &ViewModel) {
        let Some(tab) = view
            .editor
            .as_ref()
            .and_then(|editor| editor.drum_kit.as_ref())
        else {
            return;
        };
        let editing = view.layout.zones.iter().position(|zone| zone.editing);
        let (Some(kit), None, Some(editing)) = (&tab.kit, tab.status, editing) else {
            return;
        };
        let Some(key) = kit.pads.iter().find(|pad| pad.selected).map(|pad| pad.key) else {
            return;
        };
        let part = u8::try_from(editing + 1).unwrap();
        for shown in kit.groups.iter().flat_map(|group| &group.controls) {
            let Setting::Key { wave, control } = shown.setting else {
                continue;
            };
            let held = control.value(key, wave, |(block, index)| {
                let address = go_keys::kit_byte(part, block, usize::from(index));
                self.keyboard.get(crate::sim::linear(address))
            });
            if let Some(held) = held {
                assert_eq!(
                    shown.value,
                    held,
                    "{control:?} (wave {}) on key {key} of part {part}: shown, but the keyboard holds",
                    wave + 1
                );
            }
        }
    }

    /// Lets every timer waiting run out.
    /// Time passing as the app's timers run: its timers come every few
    /// milliseconds, as the app's clock's do, till `us` have passed.
    pub fn run_for(&mut self, us: u64) {
        let end = self.now_us + us;
        while self.now_us < end {
            self.now_us = (self.now_us + 5_000).min(end);
            self.pass_time();
        }
    }

    /// Lets only the waits this long run out, the others still waiting.
    pub fn pass_waits_of(&mut self, long: core::time::Duration) {
        let (due, rest) = core::mem::take(&mut self.timers)
            .into_iter()
            .partition(|timer| core::time::Duration::from(timer.operation.duration) == long);
        self.timers = rest;
        for mut request in due {
            let id = request.operation.id;
            let effects = self.core.resolve(&mut request, id).unwrap();
            self.handle(effects);
        }
        self.step_checked();
    }

    pub fn pass_time(&mut self) {
        for mut request in core::mem::take(&mut self.timers) {
            let id = request.operation.id;
            let effects = self.core.resolve(&mut request, id).unwrap();
            self.handle(effects);
        }
        self.step_checked();
    }

    /// Takes the core's effects. Its sends, a message each, are kept as
    /// one run of bytes for each device per event, as the core wrote them.
    pub fn handle(&mut self, effects: Vec<Effect>) {
        let mut sent: Vec<(String, Vec<u8>)> = Vec::new();
        let mut effects: VecDeque<Effect> = effects.into();
        while let Some(effect) = effects.pop_front() {
            match effect {
                Effect::LoadSettings(request) => self.load = Some(request),
                Effect::SaveSettings(request) => {
                    let SaveSettings { key, value } = request.operation;
                    if key == schema::KEY {
                        self.saved = Settings::from_json(&value);
                        self.saves += 1;
                    }
                    self.kept.insert(key, value);
                }
                Effect::ForgetSettings(request) => {
                    self.kept.remove(&request.operation.key);
                }
                Effect::WatchDevices(request) => self.watch = Some(request),
                Effect::ShowTexts(request) => self.texts = Some(request.operation),
                Effect::ConnectMidi(request) => {
                    self.connects
                        .insert(request.operation.device_id.clone(), request);
                }
                Effect::TransmitMidi(request) => {
                    let op = request.operation;
                    if let Some(at_us) = op.at_us {
                        let WireData::Midi1(bytes) = op.data else {
                            panic!("timed sends are tested on a MIDI 1.0 wire");
                        };
                        self.timed.push((op.device_id, at_us, bytes));
                        continue;
                    }
                    let bytes = match op.data {
                        WireData::Midi1(bytes) => bytes,
                        WireData::Ump(words) => self
                            .wires
                            .entry(op.device_id.clone())
                            .or_default()
                            .feed(&words),
                    };
                    assert_writes_allowed(&bytes);
                    match sent.iter_mut().find(|(device, _)| *device == op.device_id) {
                        Some((_, sent)) => sent.extend(bytes),
                        None => sent.push((op.device_id, bytes)),
                    }
                }
                // Paced sending: each gap passes at once. Longer waits (a
                // kit read's check) wait for `pass_time`.
                Effect::NotifyAfter(mut request) => {
                    let gap = request.operation.duration == crux_time::Duration::from_millis(10);
                    self.gaps += usize::from(gap);
                    let pace = paces_a_sound(&request);
                    // The core's SAVE_DELAY: written at once, unless a test
                    // watches the wait.
                    let save = request.operation.duration == crux_time::Duration::from_millis(500);
                    if gap || pace && !self.sounds_fast || save && !self.saves_late {
                        let id = request.operation.id;
                        effects.extend(self.core.resolve(&mut request, id).unwrap());
                    } else {
                        self.timers.push(request);
                    }
                }
                Effect::ClearTimer(mut request) => {
                    let id = request.operation.id;
                    self.timers.retain(|timer| timer.operation.id != id);
                    effects.extend(self.core.resolve(&mut request, id).unwrap());
                }
                Effect::Render(_) => self.renders += 1,
                Effect::PlayClick(request) => {
                    let PlayClick { at_us, accent } = request.operation;
                    self.clicks.push((at_us, accent));
                }
                Effect::DropClicks(_) => self.clicks_dropped += 1,
                Effect::StayAwake(request) => self.awake = request.operation.0,
                Effect::AskNow(mut request) => {
                    self.asked_now += 1;
                    let now = Micros(self.now_us);
                    effects.extend(self.core.resolve(&mut request, now).unwrap());
                }
                Effect::DisconnectMidi(_)
                | Effect::ForgetDevice(_)
                | Effect::StopBluetoothScan(_) => {}
                Effect::ScanBluetooth(_) => self.scans += 1,
                Effect::OpenBluetoothSettings(_) => self.bluetooth_settings += 1,
            }
        }
        for (_, bytes) in &sent {
            self.keyboard.feed(bytes);
        }
        self.log.extend(sent.iter().cloned());
        self.sent.extend(sent);
    }

    pub fn view(&self) -> ViewModel {
        self.core.view()
    }

    /// Lists the GO:KEYS and has it connect.
    pub fn connect_keyboard(&mut self) {
        self.connect_keyboards(&["go"]);
    }

    /// Lists GO:KEYS links by these ids (one keyboard over Bluetooth and
    /// USB, say) and has each connect.
    pub fn connect_keyboards(&mut self, ids: &[&str]) {
        let mut watch = self.watch.take().unwrap();
        let keyboards = ids
            .iter()
            .map(|&id| MidiDevice {
                id: id.into(),
                name: "GO:KEYS MIDI".into(),
                transport: Transport::Bluetooth,
            })
            .collect();
        let effects = self
            .core
            .resolve(&mut watch, MidiDevices(keyboards))
            .unwrap();
        self.watch = Some(watch);
        self.handle(effects);
        for &id in ids {
            let mut connect = self.connects.remove(id).expect("connects by itself");
            let effects = self
                .core
                .resolve(&mut connect, Connection::Connected)
                .unwrap();
            self.connects.insert(id.into(), connect);
            self.handle(effects);
        }
    }

    /// The keyboard's link drops, and the app connects it again.
    pub fn reconnect_keyboard(&mut self) {
        let mut connect = self.connects.remove("go").expect("connected");
        let effects = self.core.resolve(&mut connect, Connection::Lost).unwrap();
        self.handle(effects);
        let mut connect = self.connects.remove("go").expect("reconnects");
        let effects = self
            .core
            .resolve(&mut connect, Connection::Connected)
            .unwrap();
        self.connects.insert("go".into(), connect);
        self.handle(effects);
    }

    /// The keyboard answers each read of its panel's tempo asked for, one
    /// answer a read, as it is after the presses sent before it; the app's
    /// next presses and reads answered in turn, till it asks no more.
    pub fn answer_panel(&mut self) {
        for _ in 0..40 {
            if self.keyboard.panel_answered >= self.keyboard.panel_reads {
                return;
            }
            self.answer_one_read();
        }
        panic!("still reading the panel's tempo");
    }

    /// The keyboard answers its oldest read still out, with its tempo now.
    pub fn answer_one_read(&mut self) {
        self.keyboard.panel_answered += 1;
        let tempo = self.keyboard.panel_tempo;
        self.receive(panel_answer(tempo));
    }

    /// The keyboard sends these bytes.
    pub fn receive(&mut self, bytes: Vec<u8>) {
        self.receive_from("go", bytes);
    }

    /// The keyboard sends these bytes over link `id`.
    pub fn receive_from(&mut self, id: &str, bytes: Vec<u8>) {
        // What it answers is what it holds.
        self.keyboard.feed_answers(&bytes);
        let mut connect = self.connects.remove(id).expect("connected");
        let effects = self
            .core
            .resolve(&mut connect, Connection::Bytes(bytes))
            .unwrap();
        self.connects.insert(id.into(), connect);
        self.handle(effects);
        self.step_checked();
    }

    /// Asserts that only these bytes went, all to the GO:KEYS.
    #[track_caller]
    pub fn assert_sent(&self, bytes: Vec<u8>) {
        assert_eq!(self.sent, [("go".to_string(), bytes)]);
    }

    /// The ids listed, in order.
    pub fn listed(&self) -> Vec<u32> {
        self.view()
            .sections
            .iter()
            .flat_map(|s| s.rows.iter().map(|r| r.id))
            .collect()
    }

    pub fn id_of(&self, name: &str) -> u32 {
        self.view()
            .sections
            .iter()
            .flat_map(|s| &s.rows)
            .find(|r| r.name == name)
            .unwrap_or_else(|| panic!("{name} listed"))
            .id
    }
}

/// `JUNO Piano 1` is JUNO-DS 87·64·004.
pub const JUNO_PIANO_ON_1: [u8; 8] = [0xB0, 0, 87, 0xB0, 32, 64, 0xC0, 3];

/// Parts `from` to 8 switched off, the app's own (to 7) silenced.
pub fn off_from(from: u8) -> Vec<u8> {
    (from..=8)
        .flat_map(|part| {
            let mut bytes = go_keys::zone(part, Zone::OFF);
            if part <= 7 {
                bytes.extend(go_keys::setting(Scope::Part(part), Control::Level, 0));
            }
            bytes
        })
        .collect()
}

/// The catalogue's patch with this name, for building expected bytes.
pub fn patch(name: &str) -> catalogue::Patch {
    catalogue::Catalogue::builtin()
        .patches()
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("{name} in the catalogue"))
        .clone()
}

/// Every part setting at part `own`'s value, written to `part`; not the
/// octave, which goes with the keys.
pub fn part_defaults(part: u8, own: u8) -> Vec<u8> {
    let every: Edits = Control::part_controls()
        .filter(|&control| control != Control::Octave)
        .map(|control| (control, control.default(Scope::Part(own))))
        .collect();
    go_keys::settings(Scope::Part(part), &every)
}

/// The upper part from `split` (part 1), the lower below it (part 2).
pub fn split_zones(split: u8) -> Vec<u8> {
    let mut bytes = go_keys::zone(
        1,
        Zone {
            low: split,
            ..Zone::FULL
        },
    );
    bytes.extend(go_keys::zone(
        2,
        Zone {
            high: split - 1,
            ..Zone::FULL
        },
    ));
    bytes
}

/// What a keyboard is sent first when it connects, Patch Remain switched
/// on, then `bytes`.
pub fn on_connect(bytes: Vec<u8>) -> Vec<u8> {
    let mut sent = go_keys::patch_remain();
    sent.extend(bytes);
    sent
}

pub fn contains(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|w| w == part)
}

/// A split of 88StageGrand below JUNO Piano 1, the upper level at 80, saved
/// as "Gig".
pub fn with_a_preset() -> (Shell, PresetId) {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    split(&mut shell);
    let grand = shell.id_of("88StageGrand");
    shell.send(Event::Select(grand));
    shell.send(Event::EditPart(0));
    shell.set(Control::Level, 80);
    assert_eq!(shell.view().preset_name, "88StageGrand / JUNO Piano 1");
    shell.send(Event::SavePreset { name: "Gig".into() });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let presets = shell.view().presets.unwrap();
    assert_eq!(presets.len(), 1);
    let id = presets[0].id.clone();
    (shell, id)
}

/// A made-up sound, as part `part` would send it back: four layers on, each
/// at level 100 with cutoff 40, waves 1·291 … 1·294 ("Fng.EB1 …"); its
/// modulation routes as the GO:KEYS's own sounds have them (see
/// [`sound_replies_with`]).
pub fn sound_replies(part: u8) -> Vec<u8> {
    sound_replies_with(part, [98, 99, 100, 101])
}

/// The same, with these 4 route sources. Route 1 moves vibrato (+10), and
/// each layer follows it there.
pub fn sound_replies_with(part: u8, sources: [u8; 4]) -> Vec<u8> {
    sound_replies_tweaked(part, sources, |_, _| {})
}

/// The same, with each layer's tone changed by `tweak` (its layer from 0).
pub fn sound_replies_tweaked(
    part: u8,
    sources: [u8; 4],
    tweak: impl Fn(u8, &mut [u8; 154]),
) -> Vec<u8> {
    sound_replies_routed(part, sources, tweak, |_| {})
}

/// The same, with the common settings changed by `routes` too (the
/// routes' targets and amounts).
pub fn sound_replies_routed(
    part: u8,
    sources: [u8; 4],
    tweak: impl Fn(u8, &mut [u8; 154]),
    routes: impl Fn(&mut [u8; 0x50]),
) -> Vec<u8> {
    let base = [0x11 + (part - 1) / 4, ((part - 1) % 4) * 0x20];
    let mut mix = [0u8; 0x29];
    for layer in 0..4 {
        // On, every key, every velocity.
        mix[5 + 9 * layer..10 + 9 * layer].copy_from_slice(&[1, 0, 127, 0, 0]);
        mix[10 + 9 * layer..12 + 9 * layer].copy_from_slice(&[1, 127]);
    }
    let mut bytes = dt1([base[0], base[1], 0x10, 0], &mix);
    for layer in 0..4u8 {
        let mut tone = [64u8; 154];
        tone[0x00] = 100;
        tone[0x27] = 0;
        let wave = 291 + u16::from(layer);
        tone[0x28..0x34].copy_from_slice(&[
            0,
            0,
            0,
            1,
            0,
            (wave >> 8) as u8,
            (wave >> 4 & 15) as u8,
            (wave & 15) as u8,
            0,
            0,
            0,
            0,
        ]);
        tone[0x49] = 40;
        tone[0x17..0x27].fill(0);
        tone[0x17] = 1;
        tweak(layer, &mut tone);
        bytes.extend(dt1([base[0], base[1], 0x20 + 2 * layer, 0], &tone));
    }
    let mut common = [0u8; 0x50];
    common[..12].copy_from_slice(b"Test Sound  ");
    for (route, source) in sources.into_iter().enumerate() {
        let at = 0x2B + 9 * route;
        common[at] = source;
        // Each target off, at +0.
        for n in 0..4 {
            common[at + 2 + 2 * n] = 64;
        }
    }
    common[0x2C..0x2E].copy_from_slice(&[9, 74]);
    routes(&mut common);
    bytes.extend(dt1([base[0], base[1], 0x00, 0], &common));
    bytes
}

/// Connected, JUNO Piano 1 playing, the Edit panel open and nothing sent
/// yet.
pub fn editing_piano() -> Shell {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    shell.send(Event::ToggleEditor);
    shell.sent.clear();
    shell
}

/// Connected, JUNO Piano 1 playing, the Layers tab open and read.
pub fn layers_read() -> Shell {
    let mut shell = editing_piano();
    shell.send(Event::ShowTab(Tab::Layers));
    shell.assert_sent(go_keys::read_sound(1));
    let layers = shell.view().editor.unwrap().layers.unwrap();
    assert_eq!(layers.status, Some(LayersStatus::Reading));
    shell.receive(sound_replies(1));
    shell.sent.clear();
    shell
}

pub fn layers(shell: &Shell) -> LayersView {
    shell.view().editor.unwrap().layers.unwrap()
}

/// The tab showing.
pub fn tab(shell: &Shell) -> Tab {
    shell
        .view()
        .editor
        .unwrap()
        .tabs
        .into_iter()
        .find(|tab| tab.selected)
        .unwrap()
        .tab
}

/// The part of the layer `control` is shown in.
/// The part of the Layers tab's diagram that shows `control`, if one does.
pub fn section_in(control: LayerControl) -> Option<Section> {
    Section::iter().find(|section| {
        section
            .groups()
            .iter()
            .any(|(_, controls)| controls.contains(&control))
    })
}

/// A layer setting as shown, in its part of the Layers tab (shown for the
/// look, then the tab put back).
pub fn layer_control(shell: &mut Shell, control: LayerControl) -> ControlView {
    let was = tab(shell);
    let wanted = Tab::Layers;
    if was != wanted {
        shell.send(Event::ShowTab(wanted));
    }
    if let Some(section) = section_in(control) {
        shell.send(Event::ShowSection(section));
    }
    let layers = shell.view().editor.unwrap().layers;
    let found = find_control(
        layers.into_iter().flat_map(|layers| layers.groups),
        Setting::Layer(control),
    );
    if was != wanted {
        shell.send(Event::ShowTab(was));
    }
    found
}

/// The setting shown among these groups.
#[track_caller]
pub fn find_control(groups: impl IntoIterator<Item = GroupView>, setting: Setting) -> ControlView {
    control(&groups.into_iter().collect::<Vec<_>>(), setting).clone()
}

/// The control shown for `setting`, found by what it changes rather than
/// its words.
#[track_caller]
pub fn control(groups: &[GroupView], setting: Setting) -> &ControlView {
    groups
        .iter()
        .flat_map(|group| &group.controls)
        .find(|control| control.setting == setting)
        .unwrap_or_else(|| panic!("no control for {setting:?}"))
}

/// The card holding `setting`, among its controls or its steps, found by
/// what it changes rather than its title.
#[track_caller]
pub fn group_with(groups: &[GroupView], setting: Setting) -> &GroupView {
    groups
        .iter()
        .find(|group| {
            group
                .controls
                .iter()
                .chain(&group.steps)
                .any(|control| control.setting == setting)
        })
        .unwrap_or_else(|| panic!("no card with {setting:?}"))
}

/// The card drawn as steps, the one a pattern shows.
#[track_caller]
pub fn steps_group(groups: &[GroupView]) -> &GroupView {
    groups
        .iter()
        .find(|group| !group.steps.is_empty())
        .expect("a card of steps")
}

/// The card drawn as an envelope.
#[track_caller]
pub fn envelope_group(groups: &[GroupView]) -> &GroupView {
    groups
        .iter()
        .find(|group| !group.envelope.is_empty())
        .expect("a card with an envelope")
}

/// The Effects sheet's settings for `block`, picked: a part's makes it
/// the part edited.
pub fn effect_settings(shell: &mut Shell, block: EffectBlock) -> Vec<GroupView> {
    shell.send(Event::ShowEffects(true));
    shell.send(Event::ShowEffectBlock(block));
    shell.view().effects_sheet.unwrap().groups
}

/// The text of a keyboard effect setting, as its block in the Effects
/// sheet shows it.
pub fn effect_text(shell: &mut Shell, block: EffectBlock, control: Control) -> String {
    find_control(effect_settings(shell, block), Setting::Part(control)).text
}

/// Connected, JUNO Piano 1 playing, the Modulation tab open, the sound
/// read from it, with these 4 modulation route sources.
pub fn modulation_read_with(sources: [u8; 4]) -> Shell {
    let mut shell = editing_piano();
    show_red_pad(&mut shell);
    shell.assert_sent(go_keys::read_sound(1));
    shell.receive(sound_replies_with(1, sources));
    shell.sent.clear();
    shell
}

/// The Layers tab, showing the red pad.
pub fn show_red_pad(shell: &mut Shell) {
    shell.send(Event::ShowTab(Tab::Layers));
    shell.send(Event::ShowSection(Section::Modulation));
}

pub fn modulation(shell: &Shell) -> LayersView {
    shell.view().editor.unwrap().layers.unwrap()
}

pub fn modulation_group(shell: &Shell) -> GroupView {
    // By its title: with every route used it has no controls to find it by.
    modulation(shell)
        .groups
        .into_iter()
        .find(|group| group.title == "Moves")
        .unwrap()
}

pub fn follows(shell: &Shell) -> Vec<bool> {
    modulation(shell).follows.iter().map(|f| f.on).collect()
}

/// Whether `sent` writes every byte the data sets in `expected` write,
/// however they're split into messages.
pub fn sets(sent: &[u8], expected: &[u8]) -> bool {
    let written: BTreeMap<[u8; 4], u8> = go_keys::writes(sent)
        .into_iter()
        .flat_map(|(address, data)| bytes_at(address, &data))
        .collect();
    let wanted = go_keys::writes(expected);
    !wanted.is_empty()
        && wanted
            .into_iter()
            .flat_map(|(address, data)| bytes_at(address, &data))
            .all(|(address, byte)| written.get(&address) == Some(&byte))
}

/// Each byte of a write, by its own address.
pub fn bytes_at(address: [u8; 4], data: &[u8]) -> Vec<([u8; 4], u8)> {
    let [a, b, c, d] = address;
    let start = usize::from(c) * 128 + usize::from(d);
    data.iter()
        .enumerate()
        .map(|(i, &byte)| {
            let at = start + i;
            let byte_of = |n: usize| u8::try_from(n).unwrap();
            ([a, b, byte_of(at / 128), byte_of(at % 128)], byte)
        })
        .collect()
}

/// A setting of the sound as written to the keyboard: the bytes of these
/// places, as one write each run.
pub fn written(places: &[((u8, u8), u8)]) -> Vec<u8> {
    go_keys::sound_bytes(1, &places.iter().copied().collect())
}

pub fn sent_contains(shell: &Shell, part: &[u8]) -> bool {
    shell.sent.iter().any(|(_, bytes)| contains(bytes, part))
}

/// The part playing `sound`, selected.
pub fn zone_for(shell: &mut Shell, sound: &str) -> ZoneView {
    let part = shell
        .view()
        .layout
        .zones
        .iter()
        .find(|zone| zone.sound.as_deref() == Some(sound))
        .map(|zone| zone.part)
        .expect("a part plays it");
    shell.send(Event::EditPart(part));
    editing(&shell.view())
}

/// The selected part's lane.
pub fn editing(view: &ViewModel) -> ZoneView {
    view.layout
        .zones
        .iter()
        .find(|zone| zone.editing)
        .cloned()
        .expect("a part is selected")
}

/// The selected part's octave, as the Edit panel shows it.
pub fn octave(shell: &mut Shell) -> String {
    let part = editing(&shell.view()).part;
    shell.send(Event::OpenEditor(part));
    find_control(
        shell.view().editor.unwrap().groups,
        Setting::Part(Control::Octave),
    )
    .text
}

/// Whether `timer` is the wait after a sound is sent: the core's
/// [`SOUND_PACE`](shared::SOUND_PACE).
pub fn paces_a_sound(timer: &Request<crux_time::operation::NotifyAfter>) -> bool {
    timer.operation.duration == shared::SOUND_PACE.into()
}

/// Fails unless each item comes once, wherever its repeat stands (a
/// `dedup` on an unsorted list misses one that isn't next to it).
#[track_caller]
pub fn assert_unique<T: Eq + std::hash::Hash + std::fmt::Debug>(
    items: impl IntoIterator<Item = T>,
    what: &str,
) {
    let items: Vec<T> = items.into_iter().collect();
    let unique: std::collections::HashSet<&T> = items.iter().collect();
    assert_eq!(unique.len(), items.len(), "{what}: {items:?}");
}

/// The UUID of one of the person's presets, `id`, for the events that
/// change one.
pub fn mine(id: &PresetId) -> Uuid {
    id.mine().cloned().expect("one of the person's")
}

/// The app's preset `id` (`hoover`), by its id, never by name, if the app
/// comes with it (D-76).
pub fn app_preset(id: &str) -> Option<PresetId> {
    classics()
        .iter()
        .any(|classic| classic.id == id)
        .then(|| PresetId::App(id.into()))
}

/// One of the app's own presets, as `classics.json` lists it.
pub struct Classic {
    /// Its id, the mark it's kept with (`hoover`).
    pub id: String,
    pub name: String,
    /// The release it first came with; empty for a draft.
    pub published: String,
}

/// `classics.json` as written, parsed once.
pub fn classics_json() -> &'static serde_json::Value {
    static JSON: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    JSON.get_or_init(|| serde_json::from_str(include_str!("../../data/classics.json")).unwrap())
}

/// The app's own presets in the file's order, read once, as nearly every
/// shell launched asks.
pub fn classics() -> &'static [Classic] {
    static CLASSICS: std::sync::OnceLock<Vec<Classic>> = std::sync::OnceLock::new();
    CLASSICS.get_or_init(|| {
        let mut value = classics_json().clone();
        value.as_object_mut().unwrap().remove("format");
        let file: schema::v2::Classics = serde_json::from_value(value).unwrap();
        file.presets
            .into_iter()
            .map(|classic| Classic {
                id: classic.id,
                name: classic.name,
                published: classic.published,
            })
            .collect()
    })
}

/// Two parts side by side: a copy of the part edited added, the first
/// from C4 up and the copy below, edited next.
pub fn split(shell: &mut Shell) {
    // The part edited, twice: Add Part starts afresh (31 Dec 2026).
    let zones = shell.view().layout.zones;
    let editing = zones.iter().find(|zone| zone.editing).unwrap().part;
    shell.send(Event::DuplicatePart(editing));
    let last = u8::try_from(shell.view().layout.zones.len() - 1).unwrap();
    shell.send(Event::SetKeys {
        part: 0,
        low: 60,
        high: Zone::FULL.high,
    });
    shell.send(Event::SetKeys {
        part: last,
        low: Zone::FULL.low,
        high: 59,
    });
}

/// Only the part edited left: every other removed.
pub fn one_part(shell: &mut Shell) {
    while let Some(other) = shell
        .view()
        .layout
        .zones
        .iter()
        .rposition(|zone| !zone.editing)
        .filter(|_| shell.view().layout.zones.len() > 1)
    {
        shell.send(Event::RemovePart(u8::try_from(other).unwrap()));
    }
}

/// Answers the kit reads the app sends, as the keyboard would, until it
/// asks for no more: part `part`'s kit, its name, then 88 keys, each named
/// for its note.
pub fn answer_kit(shell: &mut Shell, part: u8, name: &[u8; 12]) {
    answer_kit_tweaked(shell, part, name, |_, _| {});
}

/// The same, each key's tone changed by `tweak` (its MIDI note).
pub fn answer_kit_tweaked(
    shell: &mut Shell,
    part: u8,
    name: &[u8; 12],
    tweak: impl Fn(u32, &mut [u8; 195]),
) {
    // With what the app's presets say the kit had: a reset sends that.
    let made = shell.keyboard.kit_made(part);
    let replies = kit_replies(part, name, |key, tone| {
        for (&(_, index), &value) in made.iter().filter(|((k, _), _)| u32::from(*k) == key) {
            tone[usize::from(index)] = value;
        }
        tweak(key, tone);
    });
    loop {
        let asked: Vec<Vec<u8>> = shell
            .sent
            .drain(..)
            .flat_map(|(_, bytes)| {
                bytes
                    .split_inclusive(|&byte| byte == 0xF7)
                    .map(<[u8]>::to_vec)
                    .collect::<Vec<_>>()
            })
            .collect();
        let answers: Vec<u8> = asked
            .iter()
            .filter_map(|request| replies.get(request))
            .flatten()
            .copied()
            .collect();
        if answers.is_empty() {
            return;
        }
        shell.receive(answers);
    }
}

/// Part `part`'s kit as the keyboard sends it back, by the request each
/// block answers.
pub fn kit_replies(
    part: u8,
    name: &[u8; 12],
    tweak: impl Fn(u32, &mut [u8; 195]),
) -> BTreeMap<Vec<u8>, Vec<u8>> {
    let start =
        u32::from(0x11 + (part - 1) / 4) << 21 | u32::from((part - 1) % 4 * 0x20 + 0x10) << 14;
    let address = |n: u32| [21, 14, 7, 0].map(|shift| (n >> shift & 0x7F) as u8);
    let mut common = [0u8; 0x12];
    common[..12].copy_from_slice(name);
    let mut replies = BTreeMap::from([(
        go_keys::read_kit_block(part, 0),
        dt1(address(start), &common),
    )]);
    for key in 21..=108u32 {
        let mut tone = [0u8; 195];
        tone[..12].copy_from_slice(format!("Key {key:<8}").as_bytes());
        tweak(key, &mut tone);
        let at = start + ((0x10 + 2 * (key - 21)) << 7);
        // In two replies, as a long block may come.
        let mut bytes = dt1(address(at), &tone[..128]);
        bytes.extend(dt1(address(at + 128), &tone[128..]));
        replies.insert(
            go_keys::read_kit_block(part, u8::try_from(key).unwrap()),
            bytes,
        );
    }
    replies
}

/// Where the app may write on a GO:KEYS: the temporary performance, each
/// part's temporary sound and kit, the effect switches in Setup, and the
/// System settings it sets (the Keys settings, Patch Remain). Never the
/// keyboard's stored memory (its user patches, kits and performances).
const WRITABLE: [([u8; 4], [u8; 4]); 5] = [
    ([0x01, 0x00, 0x00, 0x0A], [0x01, 0x00, 0x00, 0x0E]),
    ([0x02, 0x00, 0x00, 0x00], [0x02, 0x00, 0x00, 0x07]),
    ([0x02, 0x00, 0x40, 0x02], [0x02, 0x00, 0x40, 0x03]),
    ([0x10, 0x00, 0x00, 0x00], [0x10, 0x7F, 0x7F, 0x7F]),
    ([0x11, 0x00, 0x00, 0x00], [0x14, 0x7F, 0x7F, 0x7F]),
];

/// A DT1 of these bytes, each checked 7-bit: as the keyboard would send
/// it, or the app should.
pub fn dt1(address: [u8; 4], data: &[u8]) -> Vec<u8> {
    let at = U7::all(&address).expect("a 7-bit address");
    go_keys::dt1(
        [at[0], at[1], at[2], at[3]],
        &U7::all(data).expect("7-bit data"),
    )
}

/// Panics if any data set in `bytes` writes outside [`WRITABLE`]
/// (invariant: the app never writes the keyboard's stored memory).
pub fn assert_writes_allowed(bytes: &[u8]) {
    let linear = crate::sim::linear;
    // Under the panel's model ID (00 00 00 28), only a press of a tempo
    // button, 01 00 05 03 or 04 written 0 (D-71).
    for message in go_keys::messages(bytes) {
        if let Some(body) = message
            .bytes
            .strip_prefix(&[0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x28, 0x12])
        {
            assert!(
                matches!(body, [0x01, 0x00, 0x05, 0x03 | 0x04, 0x00, _, 0xF7]),
                "a write under the panel's model ID other than a tempo button: {:02X?}",
                message.bytes
            );
        }
    }
    for (address, data) in go_keys::writes(bytes) {
        let first = linear(address);
        let last = first + u32::try_from(data.len()).unwrap() - 1;
        assert!(
            WRITABLE
                .iter()
                .any(|&(low, high)| linear(low) <= first && last <= linear(high)),
            "a write outside the keyboard's temporary memory: {address:02X?}, {} bytes",
            data.len()
        );
    }
}

/// The GO:KEYS's answer to a read of its panel's tempo: `tempo`, as two
/// 7-bit bytes under its second model ID.
pub fn panel_answer(tempo: i16) -> Vec<u8> {
    let [high, low] = [
        u8::try_from(tempo >> 7).unwrap(),
        u8::try_from(tempo & 0x7F).unwrap(),
    ];
    let body = [0x01, 0x00, 0x01, 0x08, high, low];
    let sum = (128 - body.iter().map(|&b| u32::from(b)).sum::<u32>() % 128) % 128;
    let mut bytes = vec![0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x28, 0x12];
    bytes.extend(body);
    bytes.extend([u8::try_from(sum).unwrap(), 0xF7]);
    bytes
}
