//! The keyboard's multi-effects: Effect 1 and 2, which parts pick between,
//! and the keyboard effect after them.

use crate::shell::*;

/// The keyboard sheet's card for `unit`.
fn card(shell: &mut Shell, unit: Unit) -> GroupView {
    shell.send(Event::ShowKeyboard(true));
    shell
        .view()
        .keyboard
        .unwrap()
        .into_iter()
        .find(|group| group.title == unit.title())
        .unwrap()
}

/// The value that picks the type called `name` for `unit`.
fn type_value(shell: &mut Shell, unit: Unit, name: &str) -> i16 {
    card(shell, unit).controls[0]
        .choices
        .iter()
        .find(|choice| choice.label == name)
        .unwrap()
        .value
}

fn set(shell: &mut Shell, control: Control, value: i16) {
    shell.send(Event::SetControl { control, value });
}

/// `unit` set to Distortion, its card's settings at their defaults.
fn distortion(shell: &mut Shell, unit: Unit) {
    let value = type_value(shell, unit, "Distortion");
    set(shell, Control::EffectType(unit), value);
}

/// Distortion's parameters as the app writes them at its defaults.
fn distortion_defaults() -> [i16; mfx::PARAMETERS] {
    let kind = mfx::find(36).unwrap();
    kind.parameters(|n| kind.settings[n].default)
}

#[test]
fn an_effect_is_left_to_the_sound_until_a_type_is_picked() {
    let mut shell = Shell::connected();
    let effect = card(&mut shell, Unit::One);
    assert_eq!(effect.controls.len(), 1, "a type, nothing else");
    assert_eq!(effect.controls[0].text, "Sound's");
    assert_eq!(card(&mut shell, Unit::Keyboard).controls[0].text, "Off");

    shell.sent.clear();
    distortion(&mut shell, Unit::One);
    // On, its own settings, Distortion and every parameter.
    shell.assert_sent(go_keys::effect(
        Unit::One,
        Some((36, &distortion_defaults())),
    ));
    let effect = card(&mut shell, Unit::One);
    let labels: Vec<&str> = effect.controls.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Type",
            "Drive",
            "Amp",
            "Low gain",
            "High gain",
            "Pan",
            "Level"
        ]
    );
    assert_eq!(effect.controls[2].text, "Built-in");
    assert_eq!(effect.controls[3].text, "0 dB");
}

#[test]
fn a_setting_writes_its_effect_whole_and_a_new_type_starts_afresh() {
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::Two);
    shell.sent.clear();
    set(&mut shell, Control::EffectSetting(Unit::Two, 0), 120);
    let mut parameters = distortion_defaults();
    parameters[0] = 120;
    shell.assert_sent(go_keys::effect(Unit::Two, Some((36, &parameters))));
    let drive = &card(&mut shell, Unit::Two).controls[1];
    assert!(drive.edited);
    assert_eq!((drive.min, drive.max), (0, 127));

    // Kept within the type's own range.
    set(&mut shell, Control::EffectSetting(Unit::Two, 1), 9);
    assert_eq!(card(&mut shell, Unit::Two).controls[2].text, "3-stack");

    // Overdrive: the same settings, but its own, at its defaults.
    let overdrive = type_value(&mut shell, Unit::Two, "Overdrive");
    set(&mut shell, Control::EffectType(Unit::Two), overdrive);
    let drive = &card(&mut shell, Unit::Two).controls[1];
    assert!(!drive.edited, "not the distortion's 120");
}

#[test]
fn a_part_picks_its_effect_and_the_sound_s_own_follows() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.sent.clear();

    // Part 1 through Effect 2: routed there, and Effect 2, left to the
    // sound, plays part 1's sound's own.
    set(&mut shell, Control::Effect, 1);
    let mut expected = go_keys::setting(Scope::Part(1), Control::Effect, 1);
    expected.extend(go_keys::effect_source(Unit::Two, 1));
    shell.assert_sent(expected);
    assert_eq!(
        go_keys::setting(Scope::Part(1), Control::Effect, 1),
        go_keys::dt1([0x10, 0x00, 0x20, 0x20], &[1]),
        "Output MFX Select"
    );

    // With a type of its own, Effect 2 no longer takes a part's.
    distortion(&mut shell, Unit::Two);
    shell.sent.clear();
    set(&mut shell, Control::Effect, 2);
    shell.assert_sent(go_keys::setting(Scope::Part(1), Control::Effect, 2));
}

#[test]
fn seamless_switching_moves_the_sound_s_own_effect_to_the_spare() {
    let mut shell = seamless();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    assert!(sent_contains(&shell, &go_keys::effect_source(Unit::One, 5)));
    shell.sent.clear();
    shell.send(Event::Next);
    assert!(sent_contains(&shell, &go_keys::effect_source(Unit::One, 1)));

    // A type picked: the spare's sound doesn't change it.
    distortion(&mut shell, Unit::One);
    shell.sent.clear();
    shell.send(Event::Next);
    assert!(!sent_contains(&shell, &[0x10, 0x00, 0x00, 0x30]));
}

#[test]
fn effects_are_kept_and_written_again() {
    let mut shell = Shell::with_settings(None);
    shell.connect_keyboard();
    distortion(&mut shell, Unit::Keyboard);
    // A setting at 0, not its type's default: kept as set.
    set(&mut shell, Control::EffectSetting(Unit::Keyboard, 0), 0);

    let relaunched = Shell::with_settings(shell.saved.clone());
    let mut relaunched = relaunched;
    let drive = &card(&mut relaunched, Unit::Keyboard).controls[1];
    assert_eq!(drive.value, 0, "kept through a relaunch");

    // A keyboard that connects gets it: switched on, written whole.
    shell.sent.clear();
    shell.reconnect_keyboard();
    let mut parameters = distortion_defaults();
    parameters[0] = 0;
    assert!(sent_contains(
        &shell,
        &go_keys::effect(Unit::Keyboard, Some((36, &parameters)))
    ));
}

#[test]
fn a_preset_brings_its_effects_back() {
    let (mut shell, id) = with_a_preset();
    distortion(&mut shell, Unit::One);
    shell.send(Event::SavePreset {
        name: "Dirty".into(),
    });
    let dirty = shell.view().loaded.unwrap().id;

    shell.send(Event::RecallPreset(id));
    // The first preset's: Effect 1 back to the sound's own.
    assert!(sent_contains(&shell, &go_keys::effect(Unit::One, None)));
    assert_eq!(card(&mut shell, Unit::One).controls[0].text, "Sound's");

    shell.sent.clear();
    shell.send(Event::RecallPreset(dirty));
    assert!(sent_contains(
        &shell,
        &go_keys::effect(Unit::One, Some((36, &distortion_defaults())))
    ));
}
