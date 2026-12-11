//! What the keyboard is sent for settings kept by a release: at launch,
//! and for each preset recalled. A change here changes how a saved sound
//! plays, so it's accepted on purpose, never by the way (invariant 30;
//! the commit says why: `Sounds-changed:`).

use std::fmt::Write as _;

use crate::shell::*;

const SETTINGS_1_2_0: &str = include_str!("../fixtures/settings-format-1-from-1.2.0.json");
const LAYERS_AND_KITS_1_2_0: &str =
    include_str!("../fixtures/settings-format-1-from-1.2.0-layers-and-kits.json");

/// Each message on a line of its own, in hex.
fn messages(sent: &[(String, Vec<u8>)]) -> String {
    let mut out = String::new();
    for byte in sent.iter().flat_map(|(_, bytes)| bytes) {
        if *byte >= 0x80 && *byte != 0xF7 && !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        write!(out, "{byte:02x} ").unwrap();
        if *byte == 0xF7 {
            out.push('\n');
        }
    }
    out.lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
}

/// At launch, then each preset recalled.
fn recalled(mut shell: Shell) -> String {
    shell.connect_keyboard();
    shell.pass_time();
    let mut out = format!("# launch\n{}\n", messages(&shell.sent));
    shell.send(Event::Open(Place::Presets));
    let presets = shell.view().presets.unwrap_or_default();
    assert_ne!(presets.len(), 0, "presets to recall");
    for preset in presets {
        shell.sent.clear();
        shell.send(Event::RecallPreset(preset.id));
        shell.send(Event::Unsaved(Answer::Discard));
        shell.pass_time();
        write!(out, "# {}\n{}\n", preset.name, messages(&shell.sent)).unwrap();
    }
    out
}

#[test]
fn settings_1_2_0_send_as_snapshotted() {
    insta::assert_snapshot!(recalled(Shell::with_legacy_json(SETTINGS_1_2_0)));
}

#[test]
fn the_classic_presets_send_as_snapshotted() {
    insta::assert_snapshot!(recalled(Shell::first_launch()));
}

#[test]
fn layer_and_kit_bytes_kept_by_1_2_0_send_as_snapshotted() {
    insta::assert_snapshot!(recalled(Shell::with_legacy_json(LAYERS_AND_KITS_1_2_0)));
}
