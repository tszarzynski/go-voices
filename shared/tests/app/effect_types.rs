//! Every effect type on Effect 1, as the Effects sheet shows it, as it's
//! written to the keyboard and as it's kept, each setting moved to its top
//! in turn: one snapshot, so a change to how a type is described shows in
//! its diff, type by type.

use std::fmt::Write as _;

use crate::shell::*;

/// Effect 1's cards in the Effects sheet.
fn groups(shell: &mut Shell) -> Vec<GroupView> {
    shell.send(Event::ShowEffects(true));
    shell.send(Event::ShowEffectBlock(EffectBlock::Unit(Unit::One)));
    shell.view().effects_sheet.unwrap().groups
}

/// What was sent since the last clear, in hex.
fn sent(shell: &Shell) -> String {
    shell
        .sent
        .iter()
        .flat_map(|(_, bytes)| bytes)
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A setting as shown: its words, range and state, and its choices.
fn control(out: &mut String, control: &ControlView) {
    writeln!(
        out,
        "  {} = {} ({}) [{}..{}] {:?}{}{}",
        control.label,
        control.text,
        control.value,
        control.min,
        control.max,
        control.kind,
        if control.active { "" } else { " inactive" },
        if control.edited { " edited" } else { "" },
    )
    .unwrap();
    if !control.choices.is_empty() && control.label != "Type" {
        let choices: Vec<String> = control
            .choices
            .iter()
            .map(|choice| format!("{}={}", choice.value, choice.label))
            .collect();
        writeln!(out, "    choices: {}", choices.join(", ")).unwrap();
    }
}

/// The cards, as shown.
fn cards(out: &mut String, groups: &[GroupView]) {
    for group in groups {
        writeln!(out, " [{}] {}", group.title, group.note).unwrap();
        for shown in &group.controls {
            control(out, shown);
        }
        if !group.steps.is_empty() {
            writeln!(out, "  steps from {}:", group.steps_from).unwrap();
            for step in &group.steps {
                control(out, step);
            }
        }
    }
}

/// Effect 1's settings as kept, each with its value.
fn kept(shell: &Shell) -> String {
    let json: serde_json::Value =
        serde_json::from_str(&shell.saved.clone().unwrap().to_json()).unwrap();
    let mut found = Vec::new();
    collect(&json, &mut found);
    found.join(" ")
}

/// Every value kept for an effect-1 setting, found anywhere in `json`.
fn collect(json: &serde_json::Value, found: &mut Vec<String>) {
    match json {
        serde_json::Value::Object(map) => {
            let setting = map.get("setting").map(ToString::to_string);
            if let Some(setting) = setting.filter(|s| s.contains("effect-1")) {
                found.push(format!("{setting}={}", map["value"]));
            } else {
                map.values().for_each(|value| collect(value, found));
            }
        }
        serde_json::Value::Array(values) => values.iter().for_each(|value| collect(value, found)),
        _ => {}
    }
}

#[test]
fn every_effect_type_as_snapshotted() {
    let mut shell = Shell::connected();
    let menu = groups(&mut shell)[0].controls[0].choices.clone();
    let types: Vec<(i16, String)> = menu
        .iter()
        .filter(|choice| choice.value != 0)
        .map(|choice| (choice.value, choice.label.clone()))
        .collect();
    // The type menu, in its order, under its groups.
    let mut out = String::new();
    for choice in &menu {
        writeln!(
            out,
            "menu: {} | {} = {}",
            choice.group, choice.label, choice.value
        )
        .unwrap();
    }
    for (value, name) in types {
        shell.sent.clear();
        shell.send(Event::SetControl {
            control: Control::EffectType(Unit::One),
            value,
        });
        writeln!(out, "# {value} {name}\nsent: {}", sent(&shell)).unwrap();
        let shown = groups(&mut shell);
        cards(&mut out, &shown);
        writeln!(out, "kept: {}", kept(&shell)).unwrap();
        // Each of its own settings at its top, then back.
        let settings: Vec<ControlView> = shown
            .iter()
            .flat_map(|group| group.controls.iter().chain(&group.steps))
            .filter(|shown| {
                matches!(
                    shown.setting,
                    Setting::Part(Control::EffectSetting(Unit::One, _))
                )
            })
            .cloned()
            .collect();
        for setting in settings {
            let Setting::Part(control) = setting.setting else {
                unreachable!()
            };
            shell.sent.clear();
            shell.send(Event::SetControl {
                control,
                value: setting.max,
            });
            let after = groups(&mut shell);
            let text = after
                .iter()
                .flat_map(|group| group.controls.iter().chain(&group.steps))
                .find(|shown| shown.setting == setting.setting)
                .map(|shown| shown.text.clone())
                .unwrap_or_default();
            let inactive: Vec<&str> = after
                .iter()
                .flat_map(|group| group.controls.iter().chain(&group.steps))
                .filter(|shown| !shown.active)
                .map(|shown| shown.label.as_str())
                .collect();
            writeln!(
                out,
                " {} at {} ({text}): sent {}\n  kept: {}\n  inactive: {}",
                setting.label,
                setting.max,
                sent(&shell),
                kept(&shell),
                inactive.join(", ")
            )
            .unwrap();
            shell.send(Event::SetControl {
                control,
                value: setting.value,
            });
        }
    }
    insta::assert_snapshot!(out);
}

/// The types added in December 2026 (D-59): Ring mod, Step ring mod,
/// Gate, Lo-fi radio, Telephone, Phonograph, Step pitch shifter, Gated
/// reverb and Bit crusher.
const ADDED: [u8; 9] = [15, 16, 42, 58, 59, 60, 63, 65, 80];

/// Effect 1's settings as shown, with the steps, in order.
fn shown(shell: &mut Shell) -> Vec<(String, i16)> {
    groups(shell)
        .into_iter()
        .flat_map(|group| group.controls.into_iter().chain(group.steps))
        .map(|control| (control.label, control.value))
        .collect()
}

#[test]
fn a_preset_with_an_added_type_keeps_it_through_a_relaunch() {
    for number in ADDED {
        let kind = mfx::find(number).unwrap();
        let (mut shell, first) = with_a_preset();
        shell.send(Event::SetControl {
            control: Control::EffectType(Unit::One),
            value: i16::from(number),
        });
        // Every setting off its default, at its top.
        for param in kind.settings {
            shell.send(Event::SetControl {
                control: Control::EffectSetting(Unit::One, mfx::Slot(param.slot)),
                value: param.range().1,
            });
        }
        let set = shown(&mut shell);
        shell.send(Event::SavePreset {
            name: kind.name.into(),
        });
        let id = shell.view().loaded.unwrap().id;

        let mut relaunched = Shell::with_settings(shell.saved.clone());
        relaunched.connect_keyboard();
        relaunched.send(Event::RecallPreset(first));
        relaunched.send(Event::RecallPreset(id));
        assert_eq!(shown(&mut relaunched), set, "{}", kind.name);
    }
}
