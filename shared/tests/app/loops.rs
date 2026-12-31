//! The looper: a P-6 on USB, stamped by the shell, plays GO:KEYS parts.

use looper::clip::Playback;
use shared::{
    Answer, ClipPlayback, DeviceState, LoopEvent, TrackState,
    settings::{ClipSong, TrackSong},
};

use crate::{shell::*, sim::Dice};

/// A tick's length at 120 bpm, in microseconds.
const TICK: u64 = 20_833;

/// An Android shell with a GO:KEYS ("go") and a P-6 ("p6") listed, both
/// connected by themselves.
fn rig() -> Shell {
    rig_of(&["go", "p6"])
}

/// The devices listed: "go" a GO:KEYS on Bluetooth, "p6" a P-6 on USB.
fn listed(ids: &[&str]) -> Vec<MidiDevice> {
    let device = |id: &str, name: &str, transport| MidiDevice {
        id: id.into(),
        name: name.into(),
        transport,
    };
    ids.iter()
        .map(|&id| match id {
            "go" => device("go", "GO:KEYS MIDI", Transport::Bluetooth),
            _ => device(id, "P-6", Transport::Usb),
        })
        .collect()
}

/// An Android shell with these devices ([`listed`]), each connected by
/// itself.
fn rig_of(ids: &[&str]) -> Shell {
    rig_with(ids, true)
}

/// These devices connected, a P-6 allowed to lead or not.
fn rig_with(ids: &[&str], external: bool) -> Shell {
    let mut shell = Shell::start_on(Platform::Android);
    shell.answer_loads();
    if external {
        shell.send(Event::SwitchExternalMidi(true));
    }
    shell.list(ids);
    for &id in ids {
        shell.link_made(id);
    }
    shell.sent.clear();
    shell
}

impl Shell {
    /// Lists these devices ([`listed`]), as plugged in or out.
    fn list(&mut self, ids: &[&str]) {
        let mut watch = self.watch.take().unwrap();
        let effects = self
            .core
            .resolve(&mut watch, MidiDevices(listed(ids)))
            .unwrap();
        self.watch = Some(watch);
        self.handle(effects);
    }

    /// The connection asked for to this device is made.
    fn link_made(&mut self, id: &str) {
        let mut connect = self.connects.remove(id).expect("connects");
        let effects = self
            .core
            .resolve(&mut connect, Connection::Connected)
            .unwrap();
        self.connects.insert(id.into(), connect);
        self.handle(effects);
    }

    /// The P-6 sends these bytes, arrived at `at_us`.
    fn p6_sends(&mut self, at_us: u64, bytes: &[u8]) {
        self.device_sends("p6", at_us, bytes);
    }

    /// A device sends these bytes, arrived at `at_us`.
    fn device_sends(&mut self, id: &str, at_us: u64, bytes: &[u8]) {
        let mut connect = self.connects.remove(id).expect("connected");
        let item = Connection::Stamped {
            at_us,
            data: WireData::Midi1(bytes.to_vec()),
        };
        let effects = self.core.resolve(&mut connect, item).unwrap();
        self.connects.insert(id.into(), connect);
        self.handle(effects);
    }

    /// The P-6's clock, ticks `from..=to` from Start, a tick at `TICK`s.
    fn ticks(&mut self, from: u32, to: u32) {
        for position in from..=to {
            self.p6_sends(at(position), &[0xF8]);
        }
    }
}

/// When the tick at `position` comes.
fn at(position: u32) -> u64 {
    1_000_000 + u64::from(position) * TICK
}

#[test]
fn the_p6_connects_by_itself_and_gets_none_of_the_keyboards_bytes() {
    let mut shell = rig();
    assert!(shell.view().looper.connected);
    assert_eq!(
        shell.view().connection.label,
        "GO:KEYS MIDI",
        "not a keyboard"
    );
    let id = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(id));
    assert_ne!(shell.sent, []);
    assert!(shell.sent.iter().all(|(device, _)| device == "go"));
}

#[test]
fn a_loop_from_the_p6_plays_its_part_on_time() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 1,
        add: false,
    }));
    shell.send(Event::Loop(LoopEvent::Record(1)));
    // The granular sound silenced, at once.
    assert_eq!(shell.timed, [("p6".into(), 0, vec![0xB3, 7, 0])]);
    shell.timed.clear();

    shell.p6_sends(at(0) - 100, &[0xFA]);
    shell.ticks(0, 0);
    // Ended as it starts: a bar long.
    shell.send(Event::Loop(LoopEvent::Record(1)));
    assert_eq!(shell.view().looper.tracks[1].state, TrackState::Recording);
    // A note on the first tick: played live on part 2.
    shell.p6_sends(at(0) + 50, &[0x93, 60, 100]);
    shell.p6_sends(at(12), &[0x83, 60, 64]);
    assert_eq!(
        shell.timed,
        [
            ("go".into(), at(0) + 50, vec![0x91, 60, 100]),
            ("go".into(), at(12), vec![0x81, 60, 0]),
        ]
    );
    shell.timed.clear();

    // Played back from the next bar, 10 ms early for Bluetooth.
    shell.ticks(1, 96);
    assert_eq!(
        shell.timed,
        [("go".into(), at(96) - 10_000, vec![0x91, 60, 100])]
    );
    assert_eq!(shell.view().looper.tracks[1].state, TrackState::Playing);
    // Untimed, only the keyboard's tempo set to the P-6's, once.
    let tempo = dt1([0x10, 0x00, 0x60, 0x54], &[0x7, 0x8]);
    assert_eq!(shell.sent, [("go".into(), tempo)]);
    // A bar's loop, counted from Start.
    let clip = &shell.view().looper.tracks[1].clips[0];
    assert_eq!((clip.from, clip.length), (Some(0), 96));
}

#[test]
fn the_clock_redraws_once_a_bar_not_a_tick() {
    let mut shell = rig();
    shell.p6_sends(at(0) - 100, &[0xFA]);
    shell.ticks(0, 0);
    let renders = shell.renders;
    shell.ticks(1, 200);
    // Bars start at ticks 96 and 192.
    assert_eq!(shell.renders - renders, 2);
    let clock = shell.view().looper.clock.unwrap();
    assert_eq!(
        (clock.position, clock.at_us, clock.tick_us),
        (192, at(192), 20_833)
    );
    assert!(shell.view().looper.playing);
    assert_eq!(shell.view().looper.bpm, 120);
}

#[test]
fn untimed_p6_bytes_leave_the_looper_idle() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 0,
        add: false,
    }));
    shell.timed.clear();
    let mut connect = shell.connects.remove("p6").unwrap();
    for bytes in [vec![0xFA], vec![0xF8], vec![0x93, 60, 100]] {
        let effects = shell
            .core
            .resolve(&mut connect, Connection::Bytes(bytes))
            .unwrap();
        shell.handle(effects);
    }
    assert!(!shell.view().looper.playing);
    assert!(shell.timed.is_empty() && shell.sent.is_empty());
}

#[test]
fn disarming_leaves_the_granular_sound_off_until_switched_on() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 0,
        add: false,
    }));
    // Again: disarmed.
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 0,
        add: false,
    }));
    assert!(!shell.view().looper.granular);
    shell.send(Event::Loop(LoopEvent::SetGranular(true)));
    assert!(shell.view().looper.granular);
    let levels: Vec<_> = shell
        .timed
        .iter()
        .map(|(d, _, b)| (d.as_str(), b.clone()))
        .collect();
    assert_eq!(
        levels,
        [("p6", vec![0xB3, 7, 0]), ("p6", vec![0xB3, 7, 100])]
    );
}

#[test]
fn the_delay_is_kept_within_two_ticks_at_the_fastest() {
    let mut shell = rig();
    assert_eq!(shell.view().looper.delay_ms, 10);
    shell.send(Event::Loop(LoopEvent::SetDelay(90)));
    assert_eq!(shell.view().looper.delay_ms, 20);
}

#[test]
fn the_p6_lost_lets_every_loop_go() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 0,
        add: false,
    }));
    shell.send(Event::Loop(LoopEvent::Record(0)));
    shell.p6_sends(at(0) - 100, &[0xFA]);
    shell.ticks(0, 0);
    // Ended as it starts: a bar long.
    shell.send(Event::Loop(LoopEvent::Record(0)));
    shell.p6_sends(at(0), &[0x93, 60, 100]);
    shell.ticks(1, 96);
    shell.timed.clear();
    let mut connect = shell.connects.remove("p6").unwrap();
    let effects = shell.core.resolve(&mut connect, Connection::Lost).unwrap();
    shell.handle(effects);
    let offs: Vec<_> = shell
        .timed
        .iter()
        .map(|(d, _, b)| (d.as_str(), b.clone()))
        .collect();
    assert_eq!(offs, let_go_then_stop_all(&[0x80, 60, 0]));
}

/// What the keyboard gets when the looper stops: its notes let go, then
/// every sound stopped, in one go, as Stop Sound does.
fn let_go_then_stop_all(off: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
    vec![("go", off.to_vec()), ("go", shared::go_keys::stop_all())]
}

/// When every sound was stopped on the keyboard, if it was: once.
fn stopped_at(shell: &Shell) -> Option<u64> {
    let stop = shared::go_keys::stop_all();
    let mut stops = shell
        .timed
        .iter()
        .filter(|(d, _, b)| d == "go" && *b == stop);
    let (_, at, _) = stops.next()?;
    assert!(stops.next().is_none(), "stopped twice: {:?}", shell.timed);
    Some(*at)
}

/// The times of the notes, on or off, sent to the keyboard.
fn note_times(shell: &Shell) -> impl Iterator<Item = u64> + '_ {
    shell
        .timed
        .iter()
        .filter(|(d, _, b)| d == "go" && b.len() == 3 && b[0] & 0xE0 == 0x80)
        .map(|(_, at, _)| *at)
}

/// Whether every sound was stopped on the keyboard, after every note sent
/// to it.
fn stopped_all_last(shell: &Shell) -> bool {
    stopped_at(shell).is_some_and(|stop| note_times(shell).all(|at| at <= stop))
}

#[test]
fn the_looper_stopped_stops_every_sound_after_its_last_note() {
    // The P-6's Stop.
    let mut shell = rig();
    shell.record_a_bar();
    shell.timed.clear();
    shell.p6_sends(at(100), &[0xFC]);
    assert!(stopped_all_last(&shell), "{:?}", shell.timed);
    // The app's own clock stopped.
    let mut shell = rig_of(&["go"]);
    shell.send(Event::Loop(LoopEvent::Play(true)));
    shell.run_for(tick_at_120(96));
    shell.timed.clear();
    shell.send(Event::Loop(LoopEvent::Play(false)));
    assert!(stopped_all_last(&shell), "{:?}", shell.timed);
}

#[test]
fn the_looper_stopped_late_stops_every_sound_after_its_notes_let_go() {
    // The P-6's Stop later than the furthest note given (its last tick
    // late, the delay at its longest): the notes it lets go are sent at the
    // Stop, and so is every sound stopped, never before.
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::SetDelay(20)));
    shell.record_a_bar();
    shell.timed.clear();
    shell.p6_sends(at(100) + 30_000, &[0xFC]);
    assert!(stopped_all_last(&shell), "{:?}", shell.timed);
}

#[test]
fn external_midi_switched_off_while_the_p6_plays_stops_every_sound() {
    let mut shell = rig();
    shell.record_a_bar();
    shell.timed.clear();
    shell.send(Event::SwitchExternalMidi(false));
    assert!(stopped_all_last(&shell), "{:?}", shell.timed);
}

#[test]
fn a_run_started_just_after_a_stop_plays_after_every_sound_is_stopped() {
    let mut shell = rig();
    shell.record_a_bar();
    shell.timed.clear();
    shell.p6_sends(at(100) + 100, &[0xFC]);
    let stop = stopped_at(&shell).expect("every sound stopped");
    shell.timed.clear();
    shell.p6_sends(at(100) + 1_000, &[0xFA]);
    shell.p6_sends(at(100) + 2_000, &[0xF8]);
    let mut notes = note_times(&shell).peekable();
    assert!(notes.peek().is_some(), "the loop plays again");
    assert!(notes.all(|at| at > stop), "{stop}: {:?}", shell.timed);
}

#[test]
fn a_looper_not_playing_stops_no_sound() {
    let mut shell = rig();
    shell.timed.clear();
    shell.list(&["go"]);
    assert!(!stopped_all_last(&shell), "the P-6 gone while stopped");
}

impl Shell {
    /// Track 2 records a bar of note 60 (ticks 0–12) from Start; the
    /// clock left at tick 100.
    fn record_a_bar(&mut self) {
        self.send(Event::Loop(LoopEvent::Arm {
            track: 1,
            add: false,
        }));
        self.send(Event::Loop(LoopEvent::Record(1)));
        self.p6_sends(at(0) - 100, &[0xFA]);
        self.ticks(0, 0);
        // Ended as it starts: a bar long.
        self.send(Event::Loop(LoopEvent::Record(1)));
        self.p6_sends(at(0) + 50, &[0x93, 60, 100]);
        self.p6_sends(at(12), &[0x83, 60, 64]);
        self.ticks(1, 100);
    }
}

#[test]
fn a_recording_is_kept_and_a_preset_brings_its_loops_back() {
    let mut shell = rig();
    shell.record_a_bar();
    let kept = shell.saved.clone().expect("kept as it ended").setup.song;
    assert_eq!(
        triples(&kept.tracks[1].clips[0]),
        [(0, 60, 100), (12, 60, 0)]
    );
    assert_eq!(kept.tracks[0], TrackSong::default(), "an untouched track");

    shell.send(Event::SavePreset {
        name: "Song".into(),
    });
    let saved = shell.saved.clone().unwrap();
    let id = saved
        .presets
        .iter()
        .find(|p| p.name == "Song")
        .unwrap()
        .id
        .clone();
    let edited = |shell: &Shell| shell.view().loaded.is_some_and(|l| l.edited);
    assert!(!edited(&shell));
    shell.send(Event::Loop(LoopEvent::Clear { track: 1, scene: 0 }));
    assert!(edited(&shell), "a cleared loop is a change");

    shell.send(Event::RecallPreset(id));
    assert!(shell.view().unsaved, "asked first");
    shell.send(Event::Unsaved(Answer::Discard));
    let clip = &shell.view().looper.tracks[1].clips[0];
    assert_eq!((clip.state, clip.bars), (TrackState::Stopped, 1));
    assert!(!edited(&shell));
}

#[test]
fn a_preset_recalled_disarms_every_track_so_the_p6_plays_none_of_its_parts() {
    let mut shell = rig();
    shell.send(Event::SavePreset {
        name: "Song".into(),
    });
    let id = shell.saved.clone().unwrap().presets[0].id.clone();
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 1,
        add: false,
    }));
    assert!(shell.view().looper.tracks[1].armed);

    shell.send(Event::RecallPreset(id));
    if shell.view().unsaved {
        shell.send(Event::Unsaved(Answer::Discard));
    }
    let tracks = shell.view().looper.tracks;
    assert!(tracks.iter().all(|track| !track.armed), "none armed");
    shell.timed.clear();
    shell.p6_sends(at(0), &[0x93, 60, 100]);
    assert!(
        shell.timed.iter().all(|(device, ..)| device != "go"),
        "the P-6's note plays no part: {:?}",
        shell.timed
    );
}

#[test]
fn loops_playing_dont_keep_the_settings_on_every_tick() {
    let mut shell = rig();
    shell.record_a_bar();
    shell.saved = None;
    shell.ticks(101, 400);
    assert!(shell.saved.is_none());
}

#[test]
fn scene_names_and_launch_quantise_are_kept_with_the_loops() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::NameScene {
        scene: 1,
        name: " Verse ".into(),
    }));
    shell.send(Event::Loop(LoopEvent::SetQuantise(8)));
    let looper = shell.view().looper;
    assert_eq!(&looper.scenes[..3], ["", "Verse", ""]);
    assert_eq!(looper.quantise, 8);
    let song = shell.saved.clone().unwrap().setup.song;
    assert_eq!(
        (song.scenes, song.quantise),
        (vec![String::new(), "Verse".into()], 8)
    );
}

#[test]
fn a_kept_launch_quantise_the_app_doesn_t_offer_is_a_bar() {
    // Two bars set; a preset kept with 3 beats, none of the app's,
    // recalled: a bar, not the two bars left from before.
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::SetQuantise(8)));
    shell.send(Event::SavePreset { name: "Odd".into() });
    let mut saved = shell.saved.clone().unwrap();
    std::sync::Arc::make_mut(&mut saved.presets)[0]
        .setup
        .song
        .quantise = 3;
    let mut relaunched = Shell::with_settings(Some(saved));
    assert_eq!(relaunched.view().looper.quantise, 8);
    let odd = relaunched.yours()[0].id.clone();
    relaunched.send(Event::RecallPreset(odd));
    // What's playing (two bars) differs from it: not saved first.
    relaunched.send(Event::Unsaved(Answer::Discard));
    assert_eq!(relaunched.view().looper.quantise, 4);
    assert!(!relaunched.view().loaded.unwrap().edited, "as recalled");
}

#[test]
fn a_setup_without_loops_keeps_no_song() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::SetQuantise(4)));
    let json = shell.saved.clone().unwrap().to_json();
    // What plays; the app's own songs among the presets keep theirs.
    let setup = &serde_json::from_str::<serde_json::Value>(&json).unwrap()["setup"];
    assert!(setup.get("song").is_none(), "{setup}");
}

#[test]
fn the_p6_unplugged_lets_every_loop_go() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 0,
        add: false,
    }));
    shell.send(Event::Loop(LoopEvent::Record(0)));
    shell.p6_sends(at(0) - 100, &[0xFA]);
    shell.ticks(0, 0);
    // Ended as it starts: a bar long.
    shell.send(Event::Loop(LoopEvent::Record(0)));
    shell.p6_sends(at(0), &[0x93, 60, 100]);
    shell.ticks(1, 96);
    shell.timed.clear();
    shell.list(&["go"]);
    let offs: Vec<_> = shell
        .timed
        .iter()
        .map(|(d, _, b)| (d.as_str(), b.clone()))
        .collect();
    assert_eq!(offs, let_go_then_stop_all(&[0x80, 60, 0]));
    assert!(!shell.view().looper.playing);
}

#[test]
fn stop_all_goes_to_the_keyboard_not_the_p6() {
    let mut shell = rig();
    shell.send(Event::StopAll);
    assert_ne!(shell.sent, []);
    assert!(shell.sent.iter().all(|(device, _)| device == "go"));
}

#[test]
fn with_only_a_p6_the_layers_tab_says_not_connected() {
    let mut shell = rig_of(&["p6"]);
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    assert_eq!(layers(&shell).status, Some(LayersStatus::NotConnected));
}

#[test]
fn following_the_p6s_tempo_changes_no_preset_and_doesnt_flip() {
    let mut shell = rig();
    shell.send(Event::SavePreset {
        name: "Song".into(),
    });
    let saved = shell.saved.clone();
    shell.p6_sends(1_000_000, &[0xFA]);
    // 90 bpm for two bars, then 90.6 for two: nearer 91, but not by
    // enough to move.
    let mut now = 1_000_000;
    for i in 0..=384 {
        now += if i < 192 { 27_778 } else { 27_594 };
        shell.p6_sends(now, &[0xF8]);
    }
    let tempo = |n: u8| dt1([0x10, 0x00, 0x60, 0x54], &[n >> 4, n & 0xF]);
    let sends = |n| {
        shell
            .sent
            .iter()
            .filter(|(_, b)| contains(b, &tempo(n)))
            .count()
    };
    assert_eq!((sends(90), sends(91)), (1, 0));
    assert!(shell.sent.iter().all(|(d, _)| d == "go"), "not to the P-6");
    assert_eq!(shell.view().looper.bpm, 90);
    assert!(!shell.view().loaded.unwrap().edited);
    assert_eq!(shell.saved, saved, "nothing kept");
    shell.send(Event::ShowKeyboard(true));
    let notes: Vec<_> = shell
        .view()
        .keyboard
        .unwrap()
        .into_iter()
        .map(|g| g.note)
        .collect();
    assert!(
        notes.iter().any(|n| n.starts_with("The P-6 sets it")),
        "{notes:?}"
    );
}

#[test]
fn a_one_shot_is_kept_with_the_song() {
    let mut shell = rig();
    shell.record_a_bar();
    // The app's own presets have one-shots (their fills): counted first.
    let onces = |shell: &Shell| {
        shell
            .saved
            .clone()
            .unwrap()
            .to_json()
            .matches("\"once\"")
            .count()
    };
    let before = onces(&shell);
    shell.send(Event::Loop(LoopEvent::PlayOnce { track: 1, scene: 0 }));
    assert_eq!(
        shell.view().looper.tracks[1].clips[0].playback,
        ClipPlayback::GoesBack
    );
    let song = shell.saved.clone().unwrap().setup.song;
    assert_eq!(song.tracks[1].clips[0].playback, Playback::GoesBack);
    shell.send(Event::Loop(LoopEvent::PlayOnce { track: 1, scene: 0 }));
    assert_eq!(onces(&shell), before, "left out unless set");
}

#[test]
fn a_one_shot_that_stops_is_kept_with_the_song_read_back_and_undone() {
    let mut shell = rig();
    shell.record_a_bar();
    let stops = |shell: &Shell| {
        shell
            .saved
            .clone()
            .unwrap()
            .to_json()
            .matches("\"stops\"")
            .count()
    };
    let before = stops(&shell);
    shell.send(Event::Loop(LoopEvent::ThenStop { track: 1, scene: 0 }));
    assert_eq!(
        shell.view().looper.tracks[1].clips[0].playback,
        ClipPlayback::Loops,
        "only a one-shot"
    );
    shell.send(Event::Loop(LoopEvent::PlayOnce { track: 1, scene: 0 }));
    shell.send(Event::Loop(LoopEvent::ThenStop { track: 1, scene: 0 }));
    assert_eq!(
        shell.view().looper.tracks[1].clips[0].playback,
        ClipPlayback::Stops
    );
    assert_eq!(shell.view().undo.as_deref(), Some("Then Stop"));
    let saved = shell.saved.clone().unwrap();
    assert_eq!(
        saved.setup.song.tracks[1].clips[0].playback,
        Playback::Stops
    );
    assert_eq!(stops(&shell), before + 1);
    let read = Settings::from_json(&saved.to_json()).unwrap();
    assert_eq!(
        read.setup.song.tracks[1].clips[0].playback,
        Playback::Stops,
        "read back"
    );
    shell.send(Event::Undo);
    assert_eq!(
        shell.view().looper.tracks[1].clips[0].playback,
        ClipPlayback::GoesBack
    );
    shell.send(Event::Redo);
    assert_eq!(
        shell.view().looper.tracks[1].clips[0].playback,
        ClipPlayback::Stops
    );
    // A loop again: no longer stops, and left out.
    shell.send(Event::Loop(LoopEvent::PlayOnce { track: 1, scene: 0 }));
    assert_eq!(
        shell.view().looper.tracks[1].clips[0].playback,
        ClipPlayback::Loops
    );
    assert_eq!(stops(&shell), before, "left out unless set");
}

#[test]
fn a_track_from_the_keys_records_its_part_and_keeps_that_with_the_song() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::FromKeys(1)));
    shell.send(Event::Loop(LoopEvent::Record(1)));
    assert!(shell.view().looper.tracks[1].from_keys);
    assert_eq!(shell.view().looper.input_delay_ms, 10);
    shell.p6_sends(at(0) - 100, &[0xFA]);
    shell.ticks(0, 0);
    // Ended as it starts: a bar long.
    shell.send(Event::Loop(LoopEvent::Record(1)));
    // Played on part 2 at tick 12, come 10 ms late.
    shell.device_sends("go", at(12) + 10_000, &[0x91, 64, 90]);
    shell.device_sends("go", at(24) + 10_000, &[0x81, 64, 0]);
    shell.timed.clear();
    // Played back from tick 96: its note at 108.
    shell.ticks(1, 110);
    let song = shell.saved.clone().unwrap().setup.song;
    assert!(song.tracks[1].from_keys);
    assert_eq!(
        triples(&song.tracks[1].clips[0]),
        [(12, 64, 90), (24, 64, 0)]
    );
    // Played back on part 2, as any loop.
    assert!(
        shell
            .timed
            .iter()
            .any(|(d, _, b)| d == "go" && b == &vec![0x91, 64, 90])
    );
}

#[test]
fn a_part_removed_takes_its_track_and_the_tracks_after_move_down_with_their_parts() {
    let mut shell = rig();
    while shell.view().layout.zones.len() < 3 {
        shell.send(Event::AddPart);
    }
    shell.send(Event::Loop(LoopEvent::Mute(2)));
    shell.send(Event::RemovePart(1));
    let tracks = &shell.view().looper.tracks;
    assert!(tracks[1].muted && !tracks[2].muted);
    let song = shell.saved.clone().unwrap().setup.song;
    assert!(song.tracks[1].muted);
}

/// The keyboard's tempo set to `bpm`, as the app writes it.
fn tempo_bytes(bpm: u8) -> Vec<u8> {
    dt1([0x10, 0x00, 0x60, 0x54], &[bpm >> 4, bpm & 0xF])
}

/// The P-6 started at 90 bpm and run two bars: the keyboard follows it.
fn at_ninety(shell: &mut Shell) {
    shell.p6_sends(1_000_000, &[0xFA]);
    for i in 0..=192 {
        shell.p6_sends(1_000_000 + i * 27_778, &[0xF8]);
    }
}

#[test]
fn the_keyboard_s_own_tempo_follows_the_p6_s_and_goes_back_without_it() {
    let mut shell = rig();
    shell.keyboard.panel_tempo = 120;
    at_ninety(&mut shell);
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 90, "the P-6's");
    shell.list(&["go"]);
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120, "the app's own again");
}

#[test]
fn an_effect_s_note_value_follows_the_p6_s_tempo() {
    let mut shell = rig();
    crate::tempo::delay(&mut shell, crate::tempo::QUARTER);
    assert_eq!(crate::tempo::effect_1(&shell, 1), 500, "at 120");
    at_ninety(&mut shell);
    assert_eq!(crate::tempo::effect_1(&shell, 1), 667, "a quarter at 90");
    shell.list(&["go"]);
    assert_eq!(
        crate::tempo::effect_1(&shell, 1),
        500,
        "the app's own again"
    );
}

#[test]
fn the_keyboard_follows_the_p6_s_tempo_only_at_bar_lines() {
    let mut shell = rig();
    crate::tempo::delay(&mut shell, crate::tempo::QUARTER);
    shell.keyboard.panel_tempo = 120;
    shell.sent.clear();
    // Its tempo settles from 120 to 90 over the first ticks: whole
    // numbers passed on its way aren't followed.
    at_ninety(&mut shell);
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let times = go_keys::writes(&sent)
        .iter()
        .filter(|(address, _)| *address == [0x10, 0x00, 0x02, 0x11])
        .count();
    assert!(times <= 2, "the delay rewritten {times} times in two bars");
    assert!(
        shell.keyboard.panel_reads <= 2,
        "the panel aimed {} times",
        shell.keyboard.panel_reads
    );
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 90);
}

#[test]
fn the_p6_unplugged_gives_the_keyboard_its_own_tempo_back() {
    let mut shell = rig();
    at_ninety(&mut shell);
    shell.sent.clear();
    shell.list(&["go"]);
    assert!(
        shell
            .sent
            .iter()
            .any(|(d, b)| d == "go" && contains(b, &tempo_bytes(120)))
    );
}

#[test]
fn a_p6_back_sets_its_tempo_though_the_last_it_set_was_the_same() {
    let mut shell = rig();
    let at_120 = |shell: &mut Shell| {
        shell.p6_sends(1_000_000, &[0xFA]);
        for i in 0..=192 {
            shell.p6_sends(1_000_000 + i * 20_833, &[0xF8]);
        }
    };
    at_120(&mut shell);
    shell.list(&["go"]);
    // Set here while it was gone.
    shell.set(Control::Tempo, 100);
    shell.list(&["go", "p6"]);
    shell.link_made("p6");
    shell.sent.clear();
    at_120(&mut shell);
    assert!(
        shell
            .sent
            .iter()
            .any(|(d, b)| d == "go" && contains(b, &tempo_bytes(120)))
    );
}

#[test]
fn while_the_p6_leads_the_tempo_isnt_set_here() {
    let mut shell = rig();
    at_ninety(&mut shell);
    shell.send(Event::ShowKeyboard(true));
    shell.sent.clear();
    shell.set(Control::Tempo, 100);
    assert!(
        !shell
            .sent
            .iter()
            .any(|(_, b)| contains(b, &tempo_bytes(100)))
    );
    let tempo = find_control(
        shell.view().keyboard.unwrap(),
        Setting::Part(Control::Tempo),
    );
    assert_eq!(tempo.value, 90);
    assert!(!tempo.active);
}

#[test]
fn the_loop_delays_are_kept() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::SetDelay(14)));
    shell.send(Event::Loop(LoopEvent::SetInputDelay(12)));
    let relaunched = Shell::with_settings(shell.saved.clone());
    let looper = relaunched.view().looper;
    assert_eq!((looper.delay_ms, looper.input_delay_ms), (14, 12));
}

#[test]
fn record_on_a_selected_track_ends_its_recording_wherever_the_cursor_is() {
    let mut shell = rig();
    shell.record_a_bar();
    // Scene 2 records from the next bar.
    shell.send(Event::Loop(LoopEvent::Record(1)));
    shell.ticks(101, 200);
    assert_eq!(
        shell.view().looper.tracks[1].clips[1].state,
        TrackState::Recording
    );
    // Record with the cursor on scene 1: scene 2's recording ends.
    shell.send(Event::Loop(LoopEvent::RecordClip { track: 1, scene: 0 }));
    shell.ticks(201, 300);
    let clips = &shell.view().looper.tracks[1].clips;
    assert_eq!(clips[1].state, TrackState::Playing);
    assert_eq!(clips[0].state, TrackState::Stopped, "not recorded over");
}

#[test]
fn ending_a_recording_leaves_the_arm_where_it_was_moved() {
    let mut shell = rig();
    shell.record_a_bar();
    shell.send(Event::Loop(LoopEvent::Record(1)));
    shell.ticks(101, 200);
    // Track 3 armed instead, to play the P-6 live on it.
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 2,
        add: false,
    }));
    shell.send(Event::Loop(LoopEvent::Record(1)));
    let tracks = &shell.view().looper.tracks;
    assert!(tracks[2].armed);
    assert!(!tracks[1].armed);
}

/// A tick's length at 120 bpm, exactly: 2.5 s over 120.
const fn tick_at_120(ticks: u64) -> u64 {
    ticks * 2_500_000 / 120
}

#[test]
fn with_no_p6_the_looper_runs_its_own_clock_at_the_keyboards_tempo() {
    let mut shell = rig_of(&["go"]);
    assert!(!shell.view().looper.connected);
    assert!(!shell.view().looper.playing);
    shell.send(Event::Loop(LoopEvent::Play(true)));
    assert!(shell.view().looper.playing);
    // A bar on, at the keyboard's 120 bpm.
    shell.run_for(tick_at_120(96));
    let clock = shell.view().looper.clock.expect("running");
    assert_eq!(clock.position, 96);
    assert_eq!(clock.at_us, 1_000_000 + tick_at_120(96));
    shell.send(Event::Loop(LoopEvent::Play(false)));
    assert!(!shell.view().looper.playing);
    // Stopped: no more asking the time.
    let asked = shell.asked_now;
    shell.pass_time();
    assert_eq!(shell.asked_now, asked);
}

#[test]
fn with_no_p6_every_track_records_the_keys_and_its_own_choice_is_kept() {
    let mut shell = rig_of(&["go"]);
    assert!(shell.view().looper.tracks.iter().all(|t| t.from_keys));
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 1,
        add: false,
    }));
    shell.send(Event::Loop(LoopEvent::Record(1)));
    shell.send(Event::Loop(LoopEvent::Play(true)));
    // Ended as it starts: a bar long.
    shell.send(Event::Loop(LoopEvent::Record(1)));
    // Played on part 2 (channel 2) at tick 12, come 10 ms late.
    shell.device_sends("go", 1_000_000 + tick_at_120(12) + 10_000, &[0x91, 64, 90]);
    shell.device_sends("go", 1_000_000 + tick_at_120(24) + 10_000, &[0x81, 64, 0]);
    shell.run_for(tick_at_120(100));
    assert_eq!(
        shell.view().looper.tracks[1].clips[0].state,
        TrackState::Playing
    );
    let song = shell.saved.clone().unwrap().setup.song;
    assert_eq!(
        triples(&song.tracks[1].clips[0]),
        [(12, 64, 90), (24, 64, 0)]
    );
    assert!(song.tracks.iter().all(|t| !t.from_keys), "a P-6's, kept");
}

#[test]
fn a_p6_connecting_stops_the_apps_own_clock_and_leads() {
    let mut shell = rig_of(&["go"]);
    shell.send(Event::Loop(LoopEvent::Play(true)));
    shell.list(&["go", "p6"]);
    let mut connect = shell.connects.remove("p6").expect("connects by itself");
    let effects = shell
        .core
        .resolve(&mut connect, Connection::Connected)
        .unwrap();
    shell.connects.insert("p6".into(), connect);
    shell.handle(effects);
    let looper = shell.view().looper;
    assert!(looper.connected);
    assert!(!looper.playing, "until the P-6 starts");
    assert!(looper.tracks.iter().all(|t| !t.from_keys));
    let asked = shell.asked_now;
    shell.pass_time();
    assert_eq!(shell.asked_now, asked);
    // Play does nothing while the P-6 leads.
    shell.send(Event::Loop(LoopEvent::Play(true)));
    assert!(!shell.view().looper.playing);
}

/// What went to a device, every run joined.
fn sent_to(shell: &Shell, id: &str) -> Vec<u8> {
    shell
        .sent
        .iter()
        .filter(|(device, _)| device == id)
        .flat_map(|(_, bytes)| bytes.clone())
        .collect()
}

/// Whether each part is played only from MIDI, as Parts shows it.
fn midi_only(shell: &Shell) -> Vec<bool> {
    let zones = shell.view().layout.zones;
    zones.iter().map(|zone| zone.midi_only).collect()
}

/// A second part, played only from MIDI.
fn with_a_midi_only_part(ids: &[&str]) -> Shell {
    let mut shell = rig_of(ids);
    shell.send(Event::AddPart);
    shell.send(Event::MidiOnlyPart(1));
    assert_eq!(midi_only(&shell), [false, true]);
    shell
}

fn arm(shell: &mut Shell, track: u8) {
    shell.send(Event::Loop(LoopEvent::Arm { track, add: false }));
}

/// Over note 0 alone, which no key reaches.
const OFF_THE_KEYS: Zone = Zone {
    low: 0,
    high: 0,
    ..Zone::FULL
};

/// Whether these zones went to the GO:KEYS, part 1's first.
fn zones_sent(shell: &Shell, zones: &[Zone]) -> bool {
    let bytes: Vec<u8> = (1..)
        .zip(zones)
        .flat_map(|(part, &zone)| go_keys::zone(part, zone))
        .collect();
    contains(&sent_to(shell, "go"), &bytes)
}

#[test]
fn a_track_armed_for_the_keys_has_them_to_itself_till_its_disarmed() {
    let mut shell = with_a_midi_only_part(&["go"]);
    shell.sent.clear();
    arm(&mut shell, 1);
    assert!(
        zones_sent(&shell, &[OFF_THE_KEYS, Zone::FULL]),
        "part 2 alone"
    );
    assert_eq!(midi_only(&shell), [false, true], "MIDI only as it was");
    let zones = shell.view().layout.zones;
    assert!(zones[0].off_the_keys && !zones[0].armed, "for the tooltip");
    assert!(zones[1].armed && !zones[1].off_the_keys);

    shell.sent.clear();
    arm(&mut shell, 1);
    assert!(zones_sent(&shell, &[Zone::FULL, OFF_THE_KEYS]), "as before");
    let zones = shell.view().layout.zones;
    assert!(zones.iter().all(|zone| !zone.armed && !zone.off_the_keys));
}

#[test]
fn arming_a_part_the_keys_play_takes_the_others_off_them() {
    let mut shell = rig_of(&["go"]);
    shell.send(Event::AddPart);
    shell.sent.clear();
    arm(&mut shell, 0);
    assert!(zones_sent(&shell, &[Zone::FULL, OFF_THE_KEYS]));
    // Armed already: nothing more to send.
    shell.sent.clear();
    shell.send(Event::Loop(LoopEvent::Record(0)));
    assert!(!contains(
        &sent_to(&shell, "go"),
        &go_keys::zone(1, Zone::FULL)
    ));
}

#[test]
fn midi_only_set_while_armed_waits_for_the_arm_to_end() {
    let mut shell = with_a_midi_only_part(&["go"]);
    arm(&mut shell, 1);
    shell.send(Event::MidiOnlyPart(1));
    shell.send(Event::MidiOnlyPart(0));
    assert_eq!(midi_only(&shell), [true, false]);
    shell.sent.clear();
    shell.send(Event::MidiOnlyPart(0));
    shell.send(Event::MidiOnlyPart(0));
    assert!(
        zones_sent(&shell, &[OFF_THE_KEYS, Zone::FULL]),
        "still armed"
    );
    shell.sent.clear();
    arm(&mut shell, 1);
    // As set already: nothing to send.
    assert!(!contains(
        &sent_to(&shell, "go"),
        &go_keys::zone(1, Zone::FULL)
    ));
    assert_eq!(midi_only(&shell), [true, false]);
}

#[test]
fn a_track_with_no_part_or_armed_for_the_p6_leaves_the_keys_as_they_are() {
    let mut shell = with_a_midi_only_part(&["go", "p6"]);
    shell.sent.clear();
    arm(&mut shell, 1);
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 5,
        add: true,
    }));
    assert!(!zones_sent(&shell, &[OFF_THE_KEYS, Zone::FULL]));
    // The P-6 gone, track 2 records the keys: they're its.
    shell.list(&["go"]);
    assert!(zones_sent(&shell, &[OFF_THE_KEYS, Zone::FULL]));
}

/// A beat at 120 bpm, in microseconds.
const BEAT: u64 = 500_000;

#[test]
fn with_no_p6_a_timer_come_late_skips_the_ticks_missed_not_plays_them_at_once() {
    let mut shell = rig_of(&["go"]);
    shell.send(Event::Loop(LoopEvent::Play(true)));
    shell.run_for(100_000);
    // Held up, as App Nap might, past a bar.
    shell.now_us += tick_at_120(120);
    shell.pass_time();
    let clock = shell.view().looper.clock.expect("running");
    assert_eq!(clock.position, 0, "the loops wait out the gap");
    // And go on at its pace from there.
    shell.run_for(tick_at_120(96));
    assert_eq!(shell.view().looper.clock.expect("running").position, 96);
}

#[test]
fn the_apps_clock_keeps_it_awake_and_stopping_drops_the_clicks_to_come() {
    let mut shell = rig_of(&["go"]);
    shell.send(Event::Loop(LoopEvent::Click(true)));
    shell.send(Event::Loop(LoopEvent::Play(true)));
    assert!(shell.awake);
    shell.run_for(BEAT);
    // Off while playing: those asked for ahead don't sound.
    shell.send(Event::Loop(LoopEvent::Click(false)));
    assert_eq!(shell.clicks_dropped, 1);
    assert!(shell.awake);
    shell.send(Event::Loop(LoopEvent::Play(false)));
    assert!(!shell.awake);
    assert_eq!(shell.clicks_dropped, 2);
}

#[test]
fn with_no_p6_the_click_sounds_each_beat_louder_on_a_bars_first() {
    let mut shell = rig_of(&["go"]);
    assert!(!shell.view().looper.click, "off till asked");
    shell.send(Event::Loop(LoopEvent::Click(true)));
    assert!(shell.view().looper.click);
    shell.send(Event::Loop(LoopEvent::Play(true)));
    assert_eq!(shell.clicks, [(1_000_000, true)], "the first, at once");
    // Each a little ahead of its time, for the Mac to play it on time.
    shell.run_for(4 * BEAT - 60_000);
    let at = |beat: u64| 1_000_000 + beat * BEAT;
    assert_eq!(
        shell.clicks,
        [
            (at(0), true),
            (at(1), false),
            (at(2), false),
            (at(3), false),
            (at(4), true),
        ]
    );
    // Off: no more; kept.
    shell.send(Event::Loop(LoopEvent::Click(false)));
    shell.run_for(2 * BEAT);
    assert_eq!(shell.clicks.len(), 5);
    // Off is its default: kept as none, so a later default reaches it.
    assert_eq!(shell.saved.clone().unwrap().loop_click, None);
}

#[test]
fn the_click_switched_on_while_playing_starts_on_the_next_beat() {
    let mut shell = rig_of(&["go"]);
    shell.send(Event::Loop(LoopEvent::Play(true)));
    shell.run_for(BEAT + 200_000);
    shell.send(Event::Loop(LoopEvent::Click(true)));
    // A step later: nothing due yet, then the next beat, a little ahead.
    shell.pass_time();
    assert_eq!(shell.clicks, []);
    shell.run_for(1_000_000 + 2 * BEAT - 50_000 - shell.now_us);
    assert_eq!(shell.clicks, [(1_000_000 + 2 * BEAT, false)]);
    // Kept on, from launch to launch.
    let relaunched = Shell::with_settings(shell.saved.clone());
    assert!(relaunched.view().looper.click);
}

#[test]
fn a_p6_is_left_alone_till_external_midi_is_switched_on() {
    let mut shell = rig_with(&["go", "p6"], false);
    let looper = &shell.view().looper;
    assert!(!looper.external && !looper.connected);
    // Its clock leads nothing: the keyboard's tempo is the app's.
    at_ninety(&mut shell);
    assert!(
        !shell
            .sent
            .iter()
            .any(|(_, b)| contains(b, &tempo_bytes(90)))
    );
    assert_eq!(shell.view().looper.bpm, 120);
    // The Looper works without it, on the app's own clock.
    shell.send(Event::Loop(LoopEvent::Mute(1)));
    assert!(shell.view().looper.tracks[1].muted);
    shell.send(Event::Loop(LoopEvent::Play(true)));
    assert!(shell.view().looper.playing);
    // Switched on, the P-6 plugged in leads.
    shell.send(Event::SwitchExternalMidi(true));
    let looper = &shell.view().looper;
    assert!(looper.external && looper.connected && !looper.playing);
    assert_eq!(shell.saved.clone().unwrap().external_midi, Some(true));
    assert_eq!(shell.view().undo.as_deref(), Some("Mute Track"), "no step");
}

#[test]
fn a_p6_is_never_listed_among_the_keyboards() {
    for external in [false, true] {
        let mut shell = rig_with(&["go", "p6"], external);
        let ids = |shell: &Shell| -> Vec<String> {
            shell.view().devices.into_iter().map(|d| d.id).collect()
        };
        assert_eq!(ids(&shell), ["go"]);
        // Alone, no keyboard's listed: the sheet says how to connect one.
        shell.list(&["p6"]);
        assert_eq!(ids(&shell), [""; 0]);
        assert_eq!(shell.view().looper.connected, external);
    }
}

#[test]
fn a_p6_is_disconnected_and_connected_from_its_card() {
    let state = |shell: &Shell| shell.view().p6.map(|p6| p6.state);
    let toggle = |shell: &mut Shell| {
        shell.send(Event::ToggleDevice {
            device_id: "p6".into(),
        });
    };
    assert_eq!(state(&rig_with(&["go", "p6"], false)), None, "switched off");
    assert_eq!(state(&rig_with(&["go"], true)), None, "none plugged in");
    let mut shell = rig();
    assert_eq!(state(&shell), Some(DeviceState::Connected));
    // Disconnected, what was to record from it isn't left for the keys.
    shell.send(Event::Loop(LoopEvent::RecordClip { track: 1, scene: 0 }));
    toggle(&mut shell);
    assert_eq!(state(&shell), Some(DeviceState::Disconnected));
    let looper = shell.view().looper;
    assert!(!looper.connected && !looper.tracks[1].armed);
    assert_eq!(looper.tracks[1].clips[0].state, TrackState::Empty);
    // Connected again, it leads.
    toggle(&mut shell);
    assert_eq!(state(&shell), Some(DeviceState::Connecting));
    shell.link_made("p6");
    assert_eq!(state(&shell), Some(DeviceState::Connected));
    assert!(shell.view().looper.connected);
}

#[test]
fn a_p6_connected_before_the_settings_have_loaded_leads() {
    let kept = rig().kept;
    let mut shell = Shell::start_on(Platform::Android);
    shell.kept = kept;
    shell.list(&["go", "p6"]);
    shell.link_made("go");
    shell.link_made("p6");
    assert!(!shell.view().looper.connected, "not known to be on yet");
    shell.answer_loads();
    assert!(shell.view().looper.connected);
    shell.p6_sends(at(0), &[0xFA]);
    assert!(shell.view().looper.playing);
}

#[test]
fn of_two_p6s_one_leads_and_the_other_takes_over() {
    let mut shell = rig_with(&["go", "p6", "p6-2"], true);
    let card = |shell: &Shell| shell.view().p6.map(|p6| (p6.id, p6.state));
    let connected = |id: &str| Some((id.to_owned(), DeviceState::Connected));
    assert_eq!(card(&shell), connected("p6-2"), "the last to connect");
    // Only the one leading starts the loops.
    shell.device_sends("p6", at(0), &[0xFA]);
    assert!(!shell.view().looper.playing);
    shell.device_sends("p6-2", at(1), &[0xFA]);
    assert!(shell.view().looper.playing);
    // Disconnected, the other leads, as its card says.
    shell.send(Event::ToggleDevice {
        device_id: "p6-2".into(),
    });
    assert_eq!(card(&shell), connected("p6"));
    let looper = shell.view().looper;
    assert!(looper.connected && !looper.playing);
    shell.device_sends("p6", at(2), &[0xFA]);
    assert!(shell.view().looper.playing);
    // The one not leading unplugged, the other leads on.
    let mut shell = rig_with(&["go", "p6", "p6-2"], true);
    shell.list(&["go", "p6-2"]);
    assert_eq!(card(&shell), connected("p6-2"));
    assert!(shell.view().looper.connected);
}

#[test]
fn external_midi_switched_off_the_p6_is_let_go_and_the_looper_goes_on() {
    let mut shell = rig();
    shell.record_a_bar();
    shell.send(Event::SwitchExternalMidi(false));
    let looper = &shell.view().looper;
    assert!(!looper.external && !looper.connected && !looper.playing);
    assert_eq!(looper.tracks[1].clips[0].bars, 1, "its loop kept");
    // What it sends now does nothing; the app's own clock plays.
    shell.p6_sends(at(200), &[0xFA]);
    assert!(!shell.view().looper.playing);
    shell.send(Event::Loop(LoopEvent::Play(true)));
    assert!(shell.view().looper.playing);
    // Kept off, from launch to launch.
    let relaunched = Shell::with_settings(shell.saved.clone());
    assert!(!relaunched.view().looper.external);
}

#[test]
fn external_midi_switched_off_a_track_armed_for_the_p6_doesnt_take_the_keys() {
    let mut shell = with_a_midi_only_part(&["go", "p6"]);
    arm(&mut shell, 1);
    shell.sent.clear();
    shell.send(Event::SwitchExternalMidi(false));
    let looper = &shell.view().looper;
    assert!(looper.tracks.iter().all(|track| !track.armed));
    assert!(!zones_sent(&shell, &[OFF_THE_KEYS, Zone::FULL]));
    // One armed for the keys stays so.
    let mut shell = with_a_midi_only_part(&["go", "p6"]);
    shell.send(Event::Loop(LoopEvent::FromKeys(1)));
    arm(&mut shell, 1);
    shell.send(Event::SwitchExternalMidi(false));
    assert!(shell.view().looper.tracks[1].armed);
}

#[test]
fn external_midi_switched_off_a_recording_from_the_p6_is_cancelled() {
    let switched_off = |shell: &mut Shell| {
        shell.send(Event::SwitchExternalMidi(false));
        let clips = &shell.view().looper.tracks[1].clips;
        (clips[0].state, clips[1].state)
    };
    // Waiting for the P-6 to start.
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::RecordClip { track: 1, scene: 0 }));
    assert_eq!(
        shell.view().looper.tracks[1].clips[0].state,
        TrackState::Armed
    );
    assert_eq!(
        switched_off(&mut shell),
        (TrackState::Empty, TrackState::Empty)
    );
    // Under way, beside a loop: that's kept.
    let mut shell = rig();
    shell.record_a_bar();
    shell.send(Event::Loop(LoopEvent::RecordClip { track: 1, scene: 1 }));
    shell.ticks(101, 200);
    assert_eq!(
        shell.view().looper.tracks[1].clips[1].state,
        TrackState::Recording
    );
    let (kept, cancelled) = switched_off(&mut shell);
    assert_ne!(kept, TrackState::Empty);
    assert_eq!(cancelled, TrackState::Empty);
    // One from the keys still waits.
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::FromKeys(1)));
    shell.send(Event::Loop(LoopEvent::RecordClip { track: 1, scene: 0 }));
    assert_eq!(switched_off(&mut shell).0, TrackState::Armed);
}

#[test]
fn the_tempos_note_names_the_p6_only_while_one_may_lead() {
    let tempo_note = |shell: &mut Shell| {
        shell.send(Event::ShowKeyboard(true));
        let groups = shell.view().keyboard.unwrap();
        group_with(&groups, Setting::Part(Control::Tempo))
            .note
            .clone()
    };
    let mut shell = rig_with(&["go"], false);
    let note = tempo_note(&mut shell);
    assert!(note.contains("Looper") && !note.contains("P-6"), "{note}");
    shell.send(Event::SwitchExternalMidi(true));
    assert!(tempo_note(&mut shell).contains("P-6"));
}

/// A kept clip's notes, as [tick, note, velocity].
fn triples(clip: &ClipSong) -> Vec<(u32, u8, u8)> {
    clip.notes
        .iter()
        .map(|n| (n.tick, n.note, n.velocity))
        .collect()
}

#[test]
fn undo_puts_a_clip_back_as_it_plays_and_waits_while_one_records() {
    let mut shell = rig();
    shell.record_a_bar();
    shell.ticks(101, 150);
    assert_eq!(shell.view().undo.as_deref(), Some("Record"));
    let clip = |shell: &Shell| shell.view().looper.tracks[1].clips[0].clone();
    assert_eq!(
        (clip(&shell).state, clip(&shell).bars),
        (TrackState::Playing, 1)
    );

    // Doubled as it plays, then undone: a bar again, still playing, in
    // time; nothing sent to the keyboard but its notes.
    shell.send(Event::Loop(LoopEvent::Double { track: 1, scene: 0 }));
    assert_eq!(clip(&shell).bars, 2);
    assert_eq!(shell.view().undo.as_deref(), Some("Double"));
    shell.sent.clear();
    shell.send(Event::Undo);
    assert_eq!(
        (clip(&shell).state, clip(&shell).bars),
        (TrackState::Playing, 1)
    );
    assert_eq!(shell.sent, [], "only the looper's notes change");
    assert_eq!(shell.view().redo.as_deref(), Some("Double"));
    shell.timed.clear();
    shell.ticks(151, 192);
    assert_eq!(
        shell.timed,
        [("go".into(), at(192) - 10_000, vec![0x91, 60, 100])],
        "its next loop, on the bar"
    );

    // Redo, and undo the recording itself: the slot's empty again.
    shell.send(Event::Redo);
    assert_eq!(clip(&shell).bars, 2);
    shell.send(Event::Undo);
    shell.send(Event::Undo);
    assert_eq!(clip(&shell).state, TrackState::Empty);
    assert_eq!(shell.view().undo, None);

    // While a recording's under way, neither goes.
    shell.send(Event::Redo);
    shell.send(Event::Loop(LoopEvent::RecordClip { track: 1, scene: 1 }));
    shell.ticks(193, 300);
    assert_eq!(
        shell.view().looper.tracks[1].clips[1].state,
        TrackState::Recording
    );
    assert_eq!((shell.view().undo, shell.view().redo), (None, None));
    let before = shell.view().looper.tracks[1].clips.clone();
    shell.send(Event::Undo);
    assert_eq!(shell.view().looper.tracks[1].clips, before);
}

#[test]
fn an_overdub_is_a_step_of_its_own_after_a_change_made_meanwhile() {
    let mut shell = rig();
    shell.record_a_bar();
    shell.ticks(101, 110);
    shell.send(Event::Loop(LoopEvent::Overdub(1)));
    shell.set(Control::Cutoff, 10);
    shell.p6_sends(at(150), &[0x93, 67, 100]);
    shell.p6_sends(at(160), &[0x83, 67, 64]);
    shell.ticks(111, 170);
    shell.send(Event::Loop(LoopEvent::Overdub(1)));
    shell.ticks(171, 200);
    assert_eq!(shell.view().undo.as_deref(), Some("Overdub"));
    shell.send(Event::Undo);
    assert_eq!(shell.view().undo.as_deref(), Some("Change Cutoff"));
}

/// Which of a shell's Looper clips play, by track and scene.
fn playing(shell: &Shell) -> Vec<(usize, usize)> {
    shell
        .view()
        .looper
        .tracks
        .iter()
        .enumerate()
        .flat_map(|(track, t)| {
            t.clips
                .iter()
                .enumerate()
                .filter(|(_, c)| c.state == TrackState::Playing)
                .map(move |(scene, _)| (track, scene))
        })
        .collect()
}

#[test]
fn each_backing_track_s_fill_plays_over_the_band_and_its_ending_stops_it() {
    let mut shell = rig_of(&["go"]);
    // The app's backing tracks, as it comes with them (D-76).
    let presets = shared::schema::classics(include_str!("../../data/classics.json"), true);
    let backing: Vec<_> = presets
        .iter()
        .filter(|p| p.setup.song.scenes.last().is_some_and(|s| s == "Ending"))
        .collect();
    assert!(backing.len() > 20, "{}", backing.len());
    for preset in backing {
        let scenes = &preset.setup.song.scenes;
        let (fill, ending) = (scenes.len() - 2, scenes.len() - 1);
        assert_eq!(scenes[fill], "Fill", "{}", preset.name);
        shell.send(Event::RecallPreset(preset.id.clone()));
        shell.send(Event::Loop(LoopEvent::Play(true)));
        shell.send(Event::Loop(LoopEvent::LaunchScene(1)));
        // A bar at 60 bpm is 4 s.
        shell.run_for(5_000_000);
        let band = playing(&shell);
        assert!(band.len() >= 2, "{}: {band:?}", preset.name);
        shell.send(Event::Loop(LoopEvent::LaunchScene(
            u8::try_from(fill).unwrap(),
        )));
        // Every 50 ms till the fill's played: the rest of the band all along.
        let mut heard = false;
        for _ in 0..200 {
            shell.run_for(50_000);
            let now = playing(&shell);
            for &(track, scene) in band.iter().filter(|(track, _)| *track > 0) {
                assert!(
                    now.contains(&(track, scene)),
                    "{}: track {track} plays on",
                    preset.name
                );
            }
            heard |= now.contains(&(0, fill));
            if heard && now == band {
                break;
            }
        }
        assert!(heard, "{}: the fill", preset.name);
        assert_eq!(playing(&shell), band, "{}: all back", preset.name);
        shell.send(Event::Loop(LoopEvent::LaunchScene(
            u8::try_from(ending).unwrap(),
        )));
        shell.run_for(10_000_000);
        assert_eq!(playing(&shell), [], "{}: ended", preset.name);
        shell.send(Event::Loop(LoopEvent::Play(false)));
    }
}

#[test]
fn the_keyboard_unplugged_leaves_the_p6_leading() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 0,
        add: false,
    }));
    shell.send(Event::Loop(LoopEvent::Record(0)));
    shell.p6_sends(at(0) - 100, &[0xFA]);
    shell.ticks(0, 0);
    shell.send(Event::Loop(LoopEvent::Record(0)));
    shell.p6_sends(at(0), &[0x93, 60, 100]);
    shell.ticks(1, 96);
    assert!(shell.view().looper.playing);
    shell.list(&["p6"]);
    assert!(shell.view().looper.playing, "still on the P-6's clock");
}

/// Whether the one preset of the person's is marked as having loops.
fn marked(shell: &mut Shell) -> bool {
    shell.yours()[0].loops
}

#[test]
fn a_preset_with_loops_is_marked_and_opens_the_looper_when_picked() {
    let mut shell = rig();
    shell.record_a_bar();
    shell.send(Event::SavePreset {
        name: "Song".into(),
    });
    assert!(marked(&mut shell));
    let id = shell.view().loaded.unwrap().id;
    assert!(!shell.view().looper.open, "saving opens nothing");
    shell.send(Event::RecallPreset(id.clone()));
    assert!(shell.view().looper.open);
    // Closed, it stays so for a revert and an undo; not for another pick.
    shell.send(Event::ShowLooper(false));
    shell.set(Control::Level, 80);
    shell.send(Event::Revert);
    shell.send(Event::Undo);
    assert!(!shell.view().looper.open);
    shell.send(Event::Revert);
    shell.send(Event::RecallPreset(id));
    assert!(shell.view().looper.open);
}

#[test]
fn a_preset_with_scene_names_alone_has_no_loops() {
    let mut shell = rig();
    shell.send(Event::Loop(LoopEvent::NameScene {
        scene: 0,
        name: "Intro".into(),
    }));
    shell.send(Event::SavePreset {
        name: "Named".into(),
    });
    assert!(!marked(&mut shell));
    let id = shell.view().loaded.unwrap().id;
    shell.send(Event::RecallPreset(id));
    assert!(!shell.view().looper.open);
}

/// Clock ticks at `bpm`, `ticks` of them after `from`, each up to 0.6 ms
/// early or late, as the P-6's reach a Mac (`docs/p6-midi.md`).
/// Returns the tempos shown after each, and when the last was due.
fn unsteady_ticks(shell: &mut Shell, from: u64, bpm: u64, ticks: u64) -> (Vec<u32>, u64) {
    let mut dice = Dice::new(bpm);
    let due = |tick: u64| from + tick * 2_500_000 / bpm;
    let shown = (1..=ticks)
        .map(|tick| {
            let late = u64::try_from(dice.below(1_201)).unwrap();
            shell.p6_sends(due(tick) - 600 + late, &[0xF8]);
            shell.view().looper.bpm
        })
        .collect();
    (shown, due(ticks))
}

#[test]
fn the_p6s_tempo_stays_put_though_its_ticks_come_early_and_late() {
    let mut shell = rig();
    shell.p6_sends(1_000_000, &[0xFA]);
    // Two beats to settle, then 16 bars.
    let (_, now) = unsteady_ticks(&mut shell, 1_000_000, 166, 48);
    let (shown, now) = unsteady_ticks(&mut shell, now, 166, 16 * 96);
    assert!(shown.iter().all(|&bpm| bpm == 166), "{shown:?}");
    // Changed on the P-6: followed within two beats, and steady again.
    let (shown, _) = unsteady_ticks(&mut shell, now, 120, 4 * 96);
    assert!(shown[48..].iter().all(|&bpm| bpm == 120), "{shown:?}");
}

#[test]
fn with_no_p6_every_track_records_the_keys_from_launch() {
    let shell = rig_with(&["go"], false);
    assert!(shell.view().looper.tracks.iter().all(|t| t.from_keys));
}
