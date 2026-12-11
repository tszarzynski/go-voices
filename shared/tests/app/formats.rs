//! The settings' formats: 1.2.0's read and converted once, the newest kept
//! with every value and named by what doesn't change, a newer build's never
//! saved over (`shared/src/schema`, D-54).

use crate::shell::*;

/// Settings as Go:Voices 1.2.0 saved them, written by that build's own
/// code. **Never edit a fixture:** add a new one.
const SETTINGS_1_2_0: &str = include_str!("../fixtures/settings-format-1-from-1.2.0.json");

/// Effect `unit`'s type, as its card names it.
fn effect_type(shell: &mut Shell, unit: Unit) -> String {
    shell.send(Event::ShowEffects(true));
    shell.send(Event::ShowEffectBlock(EffectBlock::Unit(unit)));
    shell.view().effects_sheet.unwrap().groups[0].controls[0]
        .text
        .clone()
}

/// The settings kept under `key`, as JSON.
fn kept(shell: &Shell, key: &str) -> serde_json::Value {
    serde_json::from_str(&shell.kept[key]).unwrap()
}

/// The value kept for `setting` among `values`.
fn value_of(values: &serde_json::Value, setting: &serde_json::Value) -> Option<i64> {
    values
        .as_array()?
        .iter()
        .find(|value| &value["setting"] == setting)
        .and_then(|value| value["value"].as_i64())
}

#[test]
fn settings_1_2_0_kept_are_converted_once_and_their_copy_left_alone() {
    let shell = Shell::with_legacy_json(SETTINGS_1_2_0);
    let now = kept(&shell, schema::KEY);
    assert_eq!(now["format"], "2");
    // 1.2.0's copy is left as it was: those builds still read it, and it's
    // the backup. Nothing else is kept.
    assert_eq!(shell.kept[schema::LEGACY_KEY], SETTINGS_1_2_0);
    assert_eq!(shell.kept.len(), 2, "{:?}", shell.kept.keys());

    // A second launch finds nothing to convert, and keeps nothing new.
    let again = Shell::with_stored([
        (schema::KEY, Some(shell.kept[schema::KEY].clone())),
        (schema::LEGACY_KEY, Some(SETTINGS_1_2_0.into())),
    ]);
    assert_eq!(again.saved, None, "nothing converted, nothing saved");
    assert_eq!(again.kept.len(), 2);
}

#[test]
fn settings_1_2_0_kept_play_the_same() {
    let mut shell = Shell::with_legacy_json(SETTINGS_1_2_0);
    // Effect 1 was the 24th type in 1.2.0's list, Effect 2 the 10th.
    assert_eq!(effect_type(&mut shell, Unit::One), "Lo-fi compress");
    assert_eq!(effect_type(&mut shell, Unit::Two), "Distortion");
    let now = kept(&shell, schema::KEY);
    let keyboard = &now["setup"]["keyboard"];
    let effect_1 = serde_json::json!({"effect-type": {"unit": "effect-1"}});
    assert_eq!(value_of(keyboard, &effect_1), Some(57), "LOFI-COMPRESS");
    // Its settings by Roland's slot: Lo-fi 7 and the cutoff 16 as set,
    // the rest at 1.2.0's defaults.
    let slot = |slot: u8| serde_json::json!({"effect-setting": {"unit": "effect-1", "slot": slot}});
    assert_eq!(value_of(keyboard, &slot(1)), Some(7));
    assert_eq!(value_of(keyboard, &slot(3)), Some(16));
    assert_eq!(
        value_of(keyboard, &slot(0)),
        Some(5),
        "the pre-filter's default"
    );
    // The preset's too.
    let gig = &now["presets"][0]["setup"]["keyboard"];
    let effect_2 = serde_json::json!({"effect-type": {"unit": "effect-2"}});
    assert_eq!(value_of(gig, &effect_2), Some(36), "DISTORTION");
    // The app's own presets recorded added by id, not name.
    assert_eq!(now["added"].as_array().unwrap().len(), 48);
    assert!(
        now["added"]
            .as_array()
            .unwrap()
            .contains(&"lo-fi-kit".into())
    );
}

#[test]
fn settings_of_an_older_format_where_the_newest_is_kept_are_backed_up_first() {
    // As a later format's conversion will find a format-2 file: here, a
    // format-1 one under the newest's key.
    let shell = Shell::with_json(Some(SETTINGS_1_2_0.into()));
    assert_eq!(shell.kept[&schema::backup_key("1")], SETTINGS_1_2_0);
    assert_eq!(kept(&shell, schema::KEY)["format"], "2");
}

#[test]
fn a_newer_build_s_settings_are_never_saved_over_and_the_app_says_so() {
    let newer = r#"{"format":"3","setup":{"parts":[{"voice":"something new"}]}}"#;
    let mut shell = Shell::with_json(Some(newer.into()));
    assert_eq!(shell.view().kept, Kept::ByNewerBuild);
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 70,
    });
    shell.pass_time();
    assert_eq!(shell.kept[schema::KEY], newer, "never saved over");
    assert_eq!(shell.kept.len(), 1);
    assert_eq!(Shell::with_settings(None).view().kept, Kept::Saved);
}

#[test]
fn every_setting_is_kept_with_its_value_defaults_too() {
    let shell = Shell::with_legacy_json(SETTINGS_1_2_0);
    let now = kept(&shell, schema::KEY);
    let part = &now["setup"]["parts"][0]["values"];
    let count = Control::part_controls().count();
    assert_eq!(part.as_array().unwrap().len(), count, "each part setting");
    assert_eq!(value_of(part, &"level".into()), Some(100), "at its default");
}

#[test]
fn a_value_kept_wins_over_a_default_changed_since() {
    // A file kept when the Juno chorus's rate had another default: its
    // value is kept, not today's default.
    let shell = Shell::with_legacy_json(SETTINGS_1_2_0);
    let mut now = kept(&shell, schema::KEY);
    let today = Control::JunoRate.default(Scope::Keyboard);
    for value in now["setup"]["keyboard"].as_array_mut().unwrap() {
        if value["setting"] == "juno-rate" {
            value["value"] = (today + 3).into();
        }
    }
    let saved = Settings::from_json(&now.to_string()).unwrap();
    let rate = saved
        .setup
        .system_edits
        .iter()
        .find(|edit| edit.control == Control::JunoRate)
        .map(|edit| edit.value);
    assert_eq!(rate, Some(today + 3));
}

#[test]
fn the_newest_format_on_disk_is_as_snapshotted() {
    // Format 2 frozen: a change to what it looks like on disk shows here.
    // Once released, never accept a change to this snapshot: add a format.
    let shell = Shell::with_legacy_json(SETTINGS_1_2_0);
    let pretty = serde_json::to_string_pretty(&kept(&shell, schema::KEY)).unwrap();
    insta::assert_snapshot!(pretty);
}
