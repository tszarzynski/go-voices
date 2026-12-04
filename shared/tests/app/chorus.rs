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
    assert!(contains(bytes, &go_keys::layers_to_chorus(1)));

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
    let opened = go_keys::layers_to_chorus(1);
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
    assert!(!sent_contains(&shell, &go_keys::layers_to_chorus(1)));
}

#[test]
fn compare_plays_the_sound_as_made_and_ending_it_opens_the_layers_again() {
    let mut shell = editing_piano();
    set(&mut shell, 40);
    shell.sent.clear();
    shell.send(Event::Compare(true));
    assert!(!sent_contains(&shell, &go_keys::layers_to_chorus(1)));
    shell.sent.clear();
    shell.send(Event::Compare(false));
    assert!(sent_contains(&shell, &go_keys::layers_to_chorus(1)));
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
    assert_eq!(labels, ["GM2", "Juno"]);
    // Two types, not off and on: a menu, not a switch.
    assert_eq!(types.kind, ControlKind::Choices);
}
