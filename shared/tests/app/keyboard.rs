//! Keyboards: connecting, channels, and the whole keyboard's settings.

use crate::shell::*;

#[test]
fn selecting_sends_bank_select_and_program_change() {
    let mut shell = Shell::connected();
    assert_eq!(shell.view().connection.label, "GO:KEYS MIDI");
    shell.sent.clear();

    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.assert_sent(JUNO_PIANO_ON_1.to_vec());
    let view = shell.view();
    assert_eq!(view.current.as_ref().unwrap().id, piano);
    let zone = editing(&view);
    assert_eq!(
        (
            zone.sound.as_deref().unwrap_or_default(),
            zone.category.as_str()
        ),
        ("JUNO Piano 1", "Acoustic piano")
    );
}

#[test]
fn sends_on_the_chosen_channel_and_resends_when_it_changes() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.sent.clear();

    shell.send(Event::SetChannel(4));
    shell.assert_sent(vec![0xB3, 0, 87, 0xB3, 32, 64, 0xC3, 3]);
    assert_eq!(shell.view().channel, 4);

    shell.sent.clear();
    shell.send(Event::SetChannel(17));
    shell.send(Event::SetChannel(4));
    assert_eq!(shell.sent, [], "invalid or unchanged channel");
}

#[test]
fn a_pick_made_while_disconnected_is_sent_once_a_keyboard_connects() {
    let mut shell = Shell::with_settings(None);
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    assert_eq!(shell.sent, []);

    shell.connect_keyboard();
    assert_eq!(shell.sent.len(), 1);
    assert!(
        shell.sent[0]
            .1
            .starts_with(&on_connect(go_keys::part_patch(1, &patch("JUNO Piano 1")))),
        "written to part 1 directly, whatever the channel"
    );
}

#[test]
fn a_keyboard_that_connects_with_one_sound_is_put_back_to_one_sound() {
    let shell = Shell::connected();
    let state = &shell.sent[0].1;
    let mut keys = go_keys::zone(1, Zone::FULL);
    keys.extend(off_from(2));
    assert!(
        contains(state, &keys),
        "every other part's keys off, in case it was left split"
    );
}

#[test]
fn only_the_go_keys_and_a_p6_connect_by_themselves() {
    let mut shell = Shell::with_settings(None);
    let mut watch = shell.watch.take().unwrap();
    let devices = vec![
        MidiDevice {
            id: "p6".into(),
            name: "P-6 MIDI OUT".into(),
            transport: Transport::Usb,
        },
        MidiDevice {
            id: "iac".into(),
            name: "IAC Driver Bus 1".into(),
            transport: Transport::Virtual,
        },
        MidiDevice {
            id: "go".into(),
            name: "GO:KEYS MIDI Bluetooth".into(),
            transport: Transport::Bluetooth,
        },
    ];
    let effects = shell
        .core
        .resolve(&mut watch, MidiDevices(devices))
        .unwrap();
    shell.handle(effects);
    // The P-6 for the looper.
    assert_eq!(shell.connects.keys().collect::<Vec<_>>(), ["go", "p6"]);
    assert_eq!(shell.view().devices.len(), 3, "the other is listed");
}

#[test]
fn the_reverb_can_be_a_delay_and_the_tempo_set() {
    let mut shell = Shell::connected();
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::ReverbType,
        value: 7,
    });
    // REVERB (type 1), then its parameters from 03: Delay (6), time 64,
    // HF damp 13, feedback 40, each 4 nibbles of value + 32768.
    let param = |v: u16| {
        let raw = v + 32768;
        [raw >> 12, raw >> 8 & 15, raw >> 4 & 15, raw & 15].map(|n| u8::try_from(n).unwrap())
    };
    let mut expected = dt1([0x10, 0x00, 0x06, 0x00], &[1]);
    let data: Vec<u8> = [6, 64, 13, 40].into_iter().flat_map(param).collect();
    expected.extend(dt1([0x10, 0x00, 0x06, 0x03], &data));
    // Its own, not a sound's.
    expected.extend(go_keys::shared_sources(None, None));
    shell.assert_sent(expected);

    // Its feedback rewrites them together.
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::ReverbFeedback,
        value: 90,
    });
    assert!(contains(
        &shell.sent[0].1,
        &dt1([0x10, 0x00, 0x06, 0x00], &[1])
    ));

    // The keyboard's own again: SRV HALL (3) and its settings.
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::ReverbType,
        value: 0,
    });
    assert!(contains(
        &shell.sent[0].1,
        &dt1([0x10, 0x00, 0x06, 0x00], &[3])
    ));

    // The tempo: two 4-bit bytes at 10 00 60 54; then the panel's own
    // tempo read, to be brought there (D-71).
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::Tempo,
        value: 90,
    });
    let mut expected = dt1([0x10, 0x00, 0x60, 0x54], &[5, 10]);
    expected.extend(go_keys::read_panel_tempo());
    shell.assert_sent(expected);

    // The chorus's depth: GM2 CHORUS (3) and its 7 parameters in Roland's
    // GS/GM2 order (pre-LPF, level, feedback, pre-delay, rate, depth, send
    // to reverb), each 4 nibbles of value + 32768.
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::ChorusDepth,
        value: 100,
    });
    let mut expected = dt1([0x10, 0x00, 0x04, 0x00], &[3]);
    let data: Vec<u8> = [0, 64, 8, 80, 3, 100, 0]
        .into_iter()
        .flat_map(param)
        .collect();
    expected.extend(dt1([0x10, 0x00, 0x04, 0x04], &data));
    shell.assert_sent(expected);

    // The JUNO-DS's CHORUS, as heard: filter off, cutoff, pre-delay 2 ms,
    // the rate in Hz (a switch before it, heard 4 December 2026) at 0.5 Hz,
    // its note unused, depth 127, phase 90, feedback 0.
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::ChorusType,
        value: 1,
    });
    let mut expected = dt1([0x10, 0x00, 0x04, 0x00], &[1]);
    let data: Vec<u8> = [0, 8, 20, 0, 10, 0, 127, 90, 0]
        .into_iter()
        .flat_map(param)
        .collect();
    expected.extend(dt1([0x10, 0x00, 0x04, 0x04], &data));
    expected.extend(go_keys::shared_sources(None, None));
    shell.assert_sent(expected);

    // Sent again when the keyboard reconnects.
    shell.send(Event::SetControl {
        control: Control::ReverbType,
        value: 8,
    });
    shell.sent.clear();
    shell.reconnect_keyboard();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(contains(&sent, &dt1([0x10, 0x00, 0x60, 0x54], &[5, 10])));
    assert!(contains(&sent, &dt1([0x10, 0x00, 0x06, 0x00], &[1])));
}

#[test]
fn a_reconnect_puts_back_an_effect_set_to_its_own_while_away() {
    let mut shell = Shell::connected();
    shell.send(Event::SetControl {
        control: Control::ReverbType,
        value: 7,
    });
    shell.send(Event::SetControl {
        control: Control::ReverbType,
        value: 0,
    });
    shell.sent.clear();
    shell.reconnect_keyboard();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let own = go_keys::settings(Scope::Keyboard, &Edits::from([(Control::ReverbType, 0)]));
    assert!(sets(&sent, &own));
}

#[test]
fn a_keyboard_that_reconnects_gets_every_edit_again() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 90,
    });
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::AnalogFeel,
        value: 100,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget2,
        value: 2,
    });
    shell.send(Event::ShowTab(Tab::Part));
    shell.send(Event::SetControl {
        control: Control::Pan,
        value: 30,
    });
    shell.send(Event::MutePart(0));
    shell.sent.clear();
    shell.reconnect_keyboard();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    for part in [
        written(&[((1, 0x49), 90)]),
        written(&[
            ((1, 0x2C), 0),
            ((1, 0x2D), 1),
            ((1, 0x2E), 2),
            ((1, 0x2F), 4),
        ]),
        written(&[((layer::COMMON, 0x15), 100)]),
        written(&[((layer::COMMON, 0x2E), 2)]),
        go_keys::setting(Scope::Part(1), Control::Pan, 30),
        go_keys::setting(Scope::Part(1), Control::Level, 0),
    ] {
        assert!(sets(&sent, &part), "{part:02X?} not sent again");
    }
}

#[test]
fn a_reconnect_leaves_the_keyboard_s_tempo_and_effects_unless_changed() {
    let shell = Shell::connected();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(!contains(&sent, &[0x10, 0x00, 0x60, 0x54]), "no tempo");
    assert!(
        !contains(&sent, &[0x10, 0x00, 0x06, 0x00]),
        "no reverb type"
    );
    assert!(
        !contains(&sent, &[0x10, 0x00, 0x04, 0x00]),
        "no chorus type"
    );
    // The levels and switches still go, as before.
    assert!(contains(
        &sent,
        &go_keys::setting(Scope::Keyboard, Control::ReverbLevel, 24)
    ));
}

#[test]
fn a_keyboard_that_connects_again_is_asked_for_the_sound_again() {
    let mut shell = Shell::connected();
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers)); // asked for, no reply
    shell.sent.clear();
    shell.connect_keyboard();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(sent.ends_with(&go_keys::read_sound(1)));
}

#[test]
fn a_keyboard_that_connects_gets_every_setting_even_back_at_default() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::SetControl {
        control: Control::ReverbSwitch,
        value: 0,
    });
    shell.send(Event::ResetControl(Control::ReverbSwitch));
    shell.connect_keyboard();
    let bytes = &shell.sent[0].1;
    for setting in [
        go_keys::setting(Scope::Keyboard, Control::ReverbSwitch, 1),
        go_keys::setting(Scope::Part(1), Control::Level, 100),
    ] {
        assert!(sets(bytes, &setting), "{setting:02X?}");
    }
}

#[test]
fn a_keyboard_that_connects_keeps_held_notes_across_picks() {
    // Patch Remain on first: held notes keep their sound when their part
    // gets a new one (heard, 5 December 2026).
    let mut shell = Shell::with_settings(None);
    shell.connect_keyboard();
    assert!(shell.sent[0].1.starts_with(&go_keys::patch_remain()));

    // A pick goes to the part's own keyboard part, nothing to a spare.
    shell.send(Event::AddPart);
    shell.sent.clear();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    let bytes = &shell.sent[0].1;
    assert!(bytes.starts_with(&go_keys::part_patch(2, &patch("JUNO Piano 1"))));
    assert!(!contains(bytes, &go_keys::zone(6, Zone::FULL)));
}

#[test]
fn messages_to_a_keyboard_go_one_every_10_ms() {
    // A GO:KEYS loses SysEx sent faster over Bluetooth (docs/go-keys-midi.md).
    let mut shell = Shell::with_settings(None);
    shell.sent.clear();
    shell.gaps = 0;
    shell.connect_keyboard();
    let messages = go_keys::messages(&shell.sent[0].1).len();
    assert!(messages > 20, "a connect sends the whole state: {messages}");
    assert!(
        shell.gaps >= messages - 1,
        "{} gaps for {messages} messages",
        shell.gaps
    );
}

#[test]
#[should_panic(expected = "outside the keyboard's temporary memory")]
fn a_write_to_the_keyboard_s_stored_memory_is_caught() {
    // A user patch (40 00 00 00): the tests' shell refuses it.
    assert_writes_allowed(&dt1([0x40, 0x00, 0x00, 0x00], &[0]));
}

#[test]
fn on_the_mac_a_scan_opens_the_system_s_bluetooth_settings() {
    // macOS pairs Bluetooth MIDI in its own settings; only Android scans
    // in the app.
    let mut mac = Shell::start_on(Platform::Mac);
    mac.send(Event::StartBluetoothScan);
    assert_eq!((mac.scans, mac.bluetooth_settings), (0, 1));
    let mut android = Shell::start_on(Platform::Android);
    android.send(Event::StartBluetoothScan);
    assert_eq!((android.scans, android.bluetooth_settings), (1, 0));
}
