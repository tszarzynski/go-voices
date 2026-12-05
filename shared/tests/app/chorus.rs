//! A part's chorus send, which needs the sound's layers to send to the
//! chorus: many sounds' don't (JUNO Piano 1's four send 0), and the part's
//! send only scales what they send (heard, 4 December 2026).

use crate::shell::*;

fn set(shell: &mut Shell, value: i16) {
    shell.send(Event::SetControl {
        control: Control::ChorusSend,
        value,
    });
}

#[test]
fn turning_the_chorus_up_opens_the_layers_to_it() {
    let mut shell = editing_piano();
    set(&mut shell, 40);
    let bytes = &shell.sent[0].1;
    assert!(bytes.starts_with(&go_keys::setting(Scope::Part(1), Control::ChorusSend, 40)));
    assert!(contains(bytes, &go_keys::layers_to_chorus(1, 1..=4)));

    // Turned further, the layers are open already: only the send.
    shell.sent.clear();
    set(&mut shell, 90);
    shell.assert_sent(go_keys::setting(Scope::Part(1), Control::ChorusSend, 90));

    // Back to none: the send alone, the layers left open (they send to
    // nothing the part passes on).
    shell.sent.clear();
    set(&mut shell, 0);
    shell.assert_sent(go_keys::setting(Scope::Part(1), Control::ChorusSend, 0));
}

#[test]
fn a_new_sound_with_the_chorus_up_has_its_layers_opened_after_it() {
    let mut shell = editing_piano();
    set(&mut shell, 40);
    shell.sent.clear();
    shell.send(Event::Next);
    let bytes = &shell.sent[0].1;
    let opened = go_keys::layers_to_chorus(1, 1..=4);
    let at = bytes
        .windows(opened.len())
        .position(|window| window == opened.as_slice())
        .expect("the layers opened");
    let send = go_keys::setting(Scope::Part(1), Control::ChorusSend, 40);
    let sent_at = bytes
        .windows(send.len())
        .position(|window| window == send.as_slice())
        .expect("the part's send");
    assert!(sent_at < at, "after the sound and its settings");
}

#[test]
fn with_no_chorus_a_sound_s_layers_are_left_as_made() {
    let mut shell = editing_piano();
    shell.send(Event::Next);
    assert!(!sent_contains(&shell, &go_keys::layers_to_chorus(1, 1..=4)));
}

#[test]
fn compare_plays_the_sound_as_made_and_ending_it_opens_the_layers_again() {
    let mut shell = editing_piano();
    set(&mut shell, 40);
    shell.sent.clear();
    shell.send(Event::Compare(true));
    assert!(!sent_contains(&shell, &go_keys::layers_to_chorus(1, 1..=4)));
    shell.sent.clear();
    shell.send(Event::Compare(false));
    assert!(sent_contains(&shell, &go_keys::layers_to_chorus(1, 1..=4)));
}

#[test]
fn the_chorus_types_are_named_for_what_they_are() {
    let mut shell = Shell::connected();
    let types = effect_settings(&mut shell, EffectBlock::Chorus)
        .into_iter()
        .flat_map(|group| group.controls)
        .find(|control| control.label == "Type")
        .unwrap();
    let labels: Vec<&str> = types.choices.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["GM2", "Juno", "Sound's"]);
    // Not off and on: a menu, not a switch.
    assert_eq!(types.kind, ControlKind::Choices);
}

/// The Juno chorus as written: filter off, cutoff 8, `pre_delay`, the rate
/// in Hz (its switch 0) at `rate`, its note unused, `depth`, phase 90,
/// feedback 0.
fn juno(pre_delay: i16, rate: i16, depth: i16) -> Vec<u8> {
    let data: Vec<u8> = [0, 8, pre_delay, 0, rate, 0, depth, 90, 0]
        .into_iter()
        .flat_map(|value: i16| {
            let raw = value.cast_unsigned() ^ 0x8000;
            [12, 8, 4, 0].map(|shift| u8::try_from((raw >> shift) & 0xF).unwrap())
        })
        .collect();
    let mut bytes = go_keys::dt1([0x10, 0x00, 0x04, 0x00], &[1]);
    bytes.extend(go_keys::dt1([0x10, 0x00, 0x04, 0x04], &data));
    bytes
}

fn chorus_card(shell: &mut Shell) -> Vec<ControlView> {
    effect_settings(shell, EffectBlock::Chorus)
        .into_iter()
        .flat_map(|group| group.controls)
        .collect()
}

fn set_control(shell: &mut Shell, control: Control, value: i16) {
    shell.send(Event::SetControl { control, value });
}

#[test]
fn the_juno_chorus_has_its_own_depth_rate_and_pre_delay() {
    let mut shell = Shell::connected();
    // GM2: its own three.
    let labels = |card: &[ControlView]| -> Vec<String> {
        card.iter().map(|control| control.label.clone()).collect()
    };
    let gm2 = chorus_card(&mut shell);
    assert_eq!(
        labels(&gm2),
        ["Switch", "Type", "Level", "Depth", "Rate", "Feedback"]
    );

    // Juno: as heard (2 ms, 0.5 Hz, full depth), each its own setting.
    shell.sent.clear();
    set_control(&mut shell, Control::ChorusType, 1);
    let mut expected = juno(20, 10, 127);
    expected.extend(go_keys::shared_sources(None, None));
    shell.assert_sent(expected);
    let card = chorus_card(&mut shell);
    assert_eq!(
        labels(&card),
        ["Switch", "Type", "Level", "Depth", "Rate", "Pre-delay"]
    );
    let text = |card: &[ControlView], label: &str| {
        card.iter()
            .find(|control| control.label == label)
            .unwrap()
            .text
            .clone()
    };
    assert_eq!(text(&card, "Rate"), "0.50 Hz");
    assert_eq!(text(&card, "Pre-delay"), "2.0 ms");
    assert_eq!(text(&card, "Depth"), "127");

    shell.sent.clear();
    set_control(&mut shell, Control::JunoDepth, 60);
    shell.assert_sent(juno(20, 10, 60));
    shell.sent.clear();
    set_control(&mut shell, Control::JunoRate, 40);
    shell.assert_sent(juno(20, 40, 60));
    shell.sent.clear();
    set_control(&mut shell, Control::JunoPreDelay, 60);
    shell.assert_sent(juno(60, 40, 60));
    assert_eq!(text(&chorus_card(&mut shell), "Pre-delay"), "10.0 ms");

    // Kept: a relaunch writes them again.
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    relaunched.connect_keyboard();
    assert!(sent_contains(&relaunched, &juno(60, 40, 60)));
}

/// Layers read, each tone's sends as given (dry, chorus, reverb).
fn read_with_sends(sends: [[u8; 3]; 4]) -> Shell {
    let mut shell = editing_piano();
    shell.send(Event::ShowTab(Tab::Layers));
    shell.receive(sound_replies_tweaked(
        1,
        [98, 99, 100, 101],
        |layer, tone| {
            tone[0x0C..0x0F].copy_from_slice(&sends[usize::from(layer)]);
        },
    ));
    shell.send(Event::ShowSection(Section::Amp));
    shell.sent.clear();
    shell
}

fn layer_value(shell: &mut Shell, layer: u8, control: LayerControl) -> i16 {
    shell.send(Event::SelectLayer(layer));
    layer_control(shell, control).value
}

#[test]
fn each_layer_shows_and_sets_its_dry_chorus_and_reverb() {
    let mut shell = read_with_sends([[127, 0, 40], [100, 24, 60], [127, 0, 0], [127, 0, 0]]);
    let sends = layers(&shell)
        .groups
        .into_iter()
        .find(|group| group.title == "Sends")
        .expect("a Sends card in Amp");
    let labels: Vec<&str> = sends.controls.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Dry", "Chorus", "Reverb"]);
    assert_eq!(layer_value(&mut shell, 1, LayerControl::DryLevel), 100);
    assert_eq!(layer_value(&mut shell, 1, LayerControl::ChorusLevel), 24);
    assert_eq!(layer_value(&mut shell, 1, LayerControl::ReverbLevel), 60);

    // Layer 2's reverb: its tone's reverb send (to the MFX, 0E).
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::ReverbLevel,
        value: 90,
    });
    assert!(sent_contains(
        &shell,
        &go_keys::dt1([0x11, 0x00, 0x22, 0x0E], &[90])
    ));
}

#[test]
fn the_part_s_chorus_leaves_a_layer_s_own_chorus_as_set() {
    let mut shell = read_with_sends([[127, 0, 0]; 4]);
    shell.send(Event::SelectLayer(1));
    shell.send(Event::SetLayerControl {
        control: LayerControl::ChorusLevel,
        value: 30,
    });
    shell.sent.clear();
    set(&mut shell, 40);
    // Layers 1, 3 and 4 opened; layer 2 kept at 30.
    assert!(sent_contains(
        &shell,
        &go_keys::layers_to_chorus(1, [1, 3, 4])
    ));
    assert!(!sent_contains(
        &shell,
        &go_keys::dt1([0x11, 0x00, 0x22, 0x0D], &[127])
    ));
    // And shown as the keyboard has them now.
    assert_eq!(layer_value(&mut shell, 0, LayerControl::ChorusLevel), 127);
    assert_eq!(layer_value(&mut shell, 1, LayerControl::ChorusLevel), 30);
}

#[test]
fn sound_s_chorus_and_reverb_are_the_first_part_s_sound_s_own() {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));

    // Sound's: the source is part 1, and no type or settings of its own.
    shell.sent.clear();
    set_control(&mut shell, Control::ReverbType, 9);
    shell.assert_sent(go_keys::shared_sources(None, Some(1)));
    assert!(
        !effect_settings(&mut shell, EffectBlock::Reverb)
            .into_iter()
            .flat_map(|group| group.controls)
            .any(|control| control.label == "Time")
    );

    shell.sent.clear();
    set_control(&mut shell, Control::ChorusType, 2);
    shell.assert_sent(go_keys::shared_sources(Some(1), Some(1)));
    // Their levels the sounds' own: dimmed (heard, 5 December 2026).
    for block in [EffectBlock::Reverb, EffectBlock::Chorus] {
        let level = effect_settings(&mut shell, block)
            .into_iter()
            .flat_map(|group| group.controls)
            .find(|control| control.label == "Level")
            .unwrap();
        assert!(!level.active, "{block:?}");
    }

    // Kept on a reconnect.
    shell.sent.clear();
    shell.reconnect_keyboard();
    assert!(sent_contains(
        &shell,
        &go_keys::shared_sources(Some(1), Some(1))
    ));

    // A hall again: its own, written, and the source back to the
    // performance's.
    shell.sent.clear();
    set_control(&mut shell, Control::ReverbType, 5);
    let bytes = &shell.sent[0].1;
    assert!(contains(
        bytes,
        &go_keys::dt1([0x10, 0x00, 0x06, 0x00], &[1])
    ));
    assert!(contains(bytes, &go_keys::shared_sources(Some(1), None)));
}

#[test]
fn sound_s_reverb_follows_the_first_part_to_its_spare() {
    let mut shell = seamless();
    set_control(&mut shell, Control::ReverbType, 9);
    shell.sent.clear();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    assert!(sent_contains(
        &shell,
        &go_keys::shared_sources(None, Some(5))
    ));
}

#[test]
fn the_shared_sources_are_left_alone_until_a_type_is_set() {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    assert!(!sent_contains(&shell, &go_keys::shared_sources(None, None)));
}
