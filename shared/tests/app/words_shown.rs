//! Every setting's words as the app shows them: its name, its tooltip
//! (with Roland's name), its choices, and how its value reads across its
//! range. One snapshot, so a word changed shows in its diff, setting by
//! setting.

use std::fmt::Write as _;

use crate::shell::*;

/// The values a setting's text is shown at: every one of a short range;
/// else its ends and the steps next to them, every sixteenth, 0, and
/// each pair of values either side of where its words change shape (a
/// pan's centre, a rate turning to note values, Off).
fn samples((low, high): (i16, i16), text: &impl Fn(i16) -> String) -> Vec<i16> {
    if high - low <= 40 {
        return (low..=high).collect();
    }
    let shape = |value: i16| -> String {
        text(value)
            .chars()
            .filter(|c| !c.is_ascii_digit())
            .collect()
    };
    let span = i32::from(high) - i32::from(low);
    let at = |part: i32| i16::try_from(i32::from(low) + span * part / 16).unwrap();
    let mut values: Vec<i16> = (0..=16).map(at).collect();
    values.extend([low + 1, high - 1]);
    if low < 0 && 0 < high {
        values.push(0);
    }
    for value in low + 1..=high {
        if shape(value) != shape(value - 1) {
            values.extend([value - 1, value]);
        }
    }
    values.sort_unstable();
    values.dedup();
    values
}

/// A menu's or switch's choices, `value=name` in the order offered, on
/// their own line; nothing for a knob.
fn choices(out: &mut String, choices: shared::codec::Choices) {
    if !choices.is_empty() {
        let each: Vec<String> = choices
            .iter()
            .map(|(value, name)| format!("{value}={name}"))
            .collect();
        writeln!(out, "  choices: {}", each.join(" · ")).unwrap();
    }
}

/// `value=text` for each sample, on one line.
fn texts(range: (i16, i16), text: impl Fn(i16) -> String) -> String {
    samples(range, &text)
        .into_iter()
        .map(|value| format!("{value}={}", text(value)))
        .collect::<Vec<_>>()
        .join(" · ")
}

#[test]
fn every_setting_s_words_as_snapshotted() {
    let shell = Shell::start();
    let mut out = String::new();

    writeln!(out, "# Tooltips").unwrap();
    let shown = shell.texts.unwrap();
    for text in &shown.settings {
        writeln!(
            out,
            "{:?}: {}",
            text.setting,
            text.help.replace('\n', " / ")
        )
        .unwrap();
    }
    for block in &shown.blocks {
        writeln!(
            out,
            "block {}: {}",
            block.section.title(),
            block.what.replace('\n', " / ")
        )
        .unwrap();
    }

    writeln!(out, "\n# Part and keyboard settings").unwrap();
    for control in Control::every() {
        let range = control.range();
        writeln!(
            out,
            "{control:?} \"{}\" {}..{}: {}",
            control.name(),
            range.0,
            range.1,
            texts(range, |value| control.text(value))
        )
        .unwrap();
    }

    writeln!(out, "\n# Layer settings").unwrap();
    for control in LayerControl::iter() {
        let range = control.range();
        writeln!(
            out,
            "{control:?} \"{}\" {}..{}: {}",
            control.label(),
            range.0,
            range.1,
            texts(range, |value| control.text(value))
        )
        .unwrap();
        choices(&mut out, control.choices());
        let short = texts(range, |value| control.short_text(value));
        if short != texts(range, |value| control.text(value)) {
            writeln!(out, "  short: {short}").unwrap();
        }
    }
    for section in Section::iter() {
        writeln!(out, "section {section:?}: {}", section.what()).unwrap();
    }
    let sources: Vec<String> = (0..=109)
        .map(|n| format!("{n}={}", layer::source_name(n)))
        .collect();
    writeln!(out, "route sources: {}", sources.join(" · ")).unwrap();

    writeln!(out, "\n# Drum key settings").unwrap();
    for control in KeyControl::iter() {
        let range = control.range();
        writeln!(
            out,
            "{control:?} \"{}\" {}..{}: {}",
            control.label(),
            range.0,
            range.1,
            texts(range, |value| control.text(value))
        )
        .unwrap();
        choices(&mut out, control.choices());
    }

    writeln!(out, "\n# Effect settings, by type").unwrap();
    for kind in &mfx::TYPES {
        writeln!(out, "{} {}", kind.number, kind.name).unwrap();
        for param in kind.settings {
            let range = param.range();
            writeln!(
                out,
                "  {} (slot {}): {}",
                param.label,
                param.slot.0,
                texts(range, |value| param.text(value))
            )
            .unwrap();
        }
    }

    insta::assert_snapshot!(out);
}
