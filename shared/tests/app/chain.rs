//! The effects in a chain (Effect 1 → 2 → 3) or side by side (Split, the
//! keyboard's own).

use crate::shell::*;

/// The structure byte: TYPE08 side by side, TYPE11 in a row.
const STRUCTURE: [u8; 4] = [0x10, 0x00, 0x00, 0x37];
const SPLIT: i16 = 7;
const CHAIN: i16 = 10;

fn sheet(shell: &mut Shell) -> EffectsView {
    shell.send(Event::ShowEffects(true));
    shell.view().effects_sheet.unwrap()
}

fn labels(control: &ControlView) -> Vec<&str> {
    control
        .choices
        .iter()
        .map(|choice| choice.label.as_str())
        .collect()
}

#[test]
fn chain_writes_the_effects_in_a_row_and_split_puts_them_back() {
    let mut shell = Shell::connected();
    let wiring = sheet(&mut shell).chain;
    assert_eq!(wiring.text, "Split");
    assert_eq!(labels(&wiring), ["Split", "Chain"]);

    shell.set(Control::EffectChain, CHAIN);
    assert!(sent_contains(&shell, &dt1(STRUCTURE, &[10])));
    shell.sent.clear();
    shell.set(Control::EffectChain, SPLIT);
    assert!(sent_contains(&shell, &dt1(STRUCTURE, &[7])));

    // Only the two: a value between is taken as the nearer.
    shell.set(Control::EffectChain, 9);
    assert_eq!(sheet(&mut shell).chain.value, CHAIN);
    assert!(sheet(&mut shell).chained, "the window draws a chain");
}

#[test]
fn a_chain_is_kept_and_written_again_on_connect() {
    let mut shell = Shell::connected();
    shell.set(Control::EffectChain, CHAIN);
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    relaunched.connect_keyboard();
    assert!(sent_contains(&relaunched, &dt1(STRUCTURE, &[10])));
    assert_eq!(sheet(&mut relaunched).chain.value, CHAIN);
}

#[test]
fn in_a_chain_a_part_s_effect_is_where_it_joins() {
    let mut shell = Shell::connected();
    shell.set(Control::EffectChain, CHAIN);
    let view = sheet(&mut shell);
    assert_eq!(view.keyboard.name, "Effect 3");
    assert_eq!(view.flow, "Part 1 through Effect 1, 2 and 3");
    // Effect 2, left to the sound: reached from Effect 1, joined by none.
    assert!(view.units[1].on);
    assert_eq!(view.units[1].detail, "No part joins here");

    shell.send(Event::ShowEffectBlock(EffectBlock::Part(0)));
    let effect = sheet(&mut shell)
        .groups
        .into_iter()
        .flat_map(|group| group.controls)
        .find(|control| control.setting == Setting::Part(Control::Effect))
        .unwrap();
    assert_eq!(labels(&effect), ["Effect 1", "Effect 2", "Effect 3 only"]);

    // The same bytes as side by side: only what they mean changes.
    shell.sent.clear();
    shell.set(Control::Effect, 1);
    assert!(sent_contains(&shell, &[0x20, 0x01]), "Output MFX Select 1");
    assert_eq!(sheet(&mut shell).flow, "Part 1 through Effect 2 and 3");
    shell.set(Control::Effect, 2);
    assert_eq!(sheet(&mut shell).flow, "Part 1 through Effect 3 only");
    let effect_text = |shell: &mut Shell| {
        sheet(shell)
            .groups
            .into_iter()
            .flat_map(|group| group.controls)
            .find(|control| control.setting == Setting::Part(Control::Effect))
            .unwrap()
            .text
    };
    assert_eq!(effect_text(&mut shell), "Effect 3 only");

    // Side by side again: still Effect 3, the keyboard's own, and no
    // effect.
    shell.set(Control::EffectChain, SPLIT);
    let view = sheet(&mut shell);
    assert_eq!(view.keyboard.name, "Effect 3");
    assert_eq!(view.keyboard.detail, "Set on the keyboard");
    assert_eq!(view.flow, "Part 1 straight to Effect 3");
    assert_eq!(effect_text(&mut shell), "None");
}

#[test]
fn in_a_chain_effect_2_s_controls_hear_the_parts_that_join_before_it() {
    // Part 1 into Effect 1: in a chain it reaches Effect 2 too, so Effect
    // 2's controls listen on its channel; side by side, on none.
    let mut shell = Shell::connected();
    shell.send(Event::ShowEffectBlock(EffectBlock::Unit(Unit::Two)));
    let rotary = sheet(&mut shell).groups[0].controls[0]
        .choices
        .iter()
        .find(|choice| choice.label == "Rotary")
        .unwrap()
        .value;
    shell.set(Control::EffectType(Unit::Two), rotary);
    assert!(sent_contains(
        &shell,
        &go_keys::effect_channel(Unit::Two, None)
    ));
    shell.sent.clear();
    shell.set(Control::EffectChain, CHAIN);
    assert!(sent_contains(
        &shell,
        &go_keys::effect_channel(Unit::Two, Some(1))
    ));
}
