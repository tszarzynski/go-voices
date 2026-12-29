//! The settings' formats: 1.2.0's read and converted once, the newest kept
//! with every value and named by what doesn't change, a newer build's never
//! saved over (`shared/src/schema`, D-54).

use crate::shell::*;

/// Settings as Go:Voices 1.2.0 saved them, written by that build's own
/// code. **Never edit a fixture:** add a new one.
const SETTINGS_1_2_0: &str = include_str!("../fixtures/settings-format-1-from-1.2.0.json");

/// As [`SETTINGS_1_2_0`], with layer bytes in each block and kit bytes in
/// the common block and a key's, in part 1 and the first preset's part 1:
/// written by 1.2.0's own code. **Never edit a fixture.**
const LAYERS_AND_KITS_1_2_0: &str =
    include_str!("../fixtures/settings-format-1-from-1.2.0-layers-and-kits.json");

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
    // Every preset kept is the person's: the app's come with it (D-76).
    assert!(now.get("added").is_none());
    assert!(
        now["presets"]
            .as_array()
            .unwrap()
            .iter()
            .all(|preset| preset.get("factory").is_none())
    );
}

#[test]
fn settings_of_an_older_format_where_the_newest_is_kept_are_backed_up_first() {
    // As a later format's conversion will find a format-2 file: here, a
    // format-1 one under the newest's key.
    let shell = Shell::with_json(Some(SETTINGS_1_2_0.into()));
    // The backup's key is itself kept data: named here, not worked out.
    assert_eq!(shell.kept["go-voices.settings.format-1"], SETTINGS_1_2_0);
    assert_eq!(kept(&shell, schema::KEY)["format"], "2");
}

#[test]
fn a_newer_build_s_settings_are_never_saved_over_and_the_app_says_so() {
    let newer = r#"{"format":"3","setup":{"parts":[{"voice":"something new"}]}}"#;
    let mut shell = Shell::with_json(Some(newer.into()));
    assert_eq!(shell.view().kept, Kept::ByNewerBuild);
    shell.set(Control::Level, 70);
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

/// 1.2.0's settings as this build keeps them, changed by `change`, then
/// loaded.
fn loaded_with(change: impl FnOnce(&mut serde_json::Value)) -> Shell {
    let mut now = kept(&Shell::with_legacy_json(SETTINGS_1_2_0), schema::KEY);
    change(&mut now);
    Shell::with_json(Some(now.to_string()))
}

#[test]
fn a_preset_keeps_its_own_looper_song_when_the_settings_load() {
    let mut shell = loaded_with(|now| {
        now["presets"][0]["setup"]["song"] = serde_json::json!({"scenes": ["Verse"]});
        now["setup"]["song"] = serde_json::json!({"scenes": ["Playing now"]});
    });
    // Something kept, so the settings are saved again.
    shell.set(Control::Level, 70);
    shell.pass_time();
    let now = kept(&shell, schema::KEY);
    assert_eq!(now["presets"][0]["setup"]["song"]["scenes"][0], "Verse");
    assert_eq!(now["setup"]["song"]["scenes"][0], "Playing now");
}

#[test]
fn a_preset_kept_with_a_byte_the_app_drops_is_unchanged_once_recalled() {
    let mut shell = loaded_with(|now| {
        let kit = &mut now["presets"][0]["setup"]["parts"][0]["kit"];
        let corrupt = serde_json::json!({"block": {"key": 36}, "index": 250, "value": 1, "was": 0});
        kit.as_array_mut().unwrap().push(corrupt);
    });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let id = shell.view().presets.unwrap()[0].id.clone();
    shell.send(Event::RecallPreset(id));
    // What's playing at launch isn't a preset: asked, it's let go.
    shell.send(Event::Unsaved(Answer::Discard));
    shell.pass_time();
    let loaded = shell.view().loaded.unwrap();
    assert!(
        !loaded.edited,
        "nothing to save: the byte was never playable"
    );
}

/// Kept again after a change, as JSON.
fn kept_again(mut shell: Shell) -> serde_json::Value {
    shell.set(Control::Level, 70);
    shell.pass_time();
    kept(&shell, schema::KEY)
}

#[test]
fn presets_kept_without_an_id_or_with_one_taken_get_their_own() {
    let now = kept_again(loaded_with(|now| {
        let preset = now["presets"][0].clone();
        let presets = now["presets"].as_array_mut().unwrap();
        presets.push(preset.clone()); // the same id twice
        let mut unreadable = preset;
        unreadable["id"] = "not a uuid".into();
        presets.push(unreadable);
    }));
    let ids: Vec<String> = now["presets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap().into())
        .collect();
    assert_eq!(ids.len(), 3);
    assert!(
        ids.iter().all(|id| shared::Uuid::parse(id).is_some()),
        "{ids:?}"
    );
    assert_unique(&ids, "each its own");
}

#[test]
fn a_part_kept_with_keys_that_cant_be_plays_the_whole_keyboard() {
    for (low, high) in [(80, 40), (0, 200)] {
        let now = kept_again(loaded_with(|now| {
            now["presets"][0]["setup"]["parts"][0]["low"] = low.into();
            now["presets"][0]["setup"]["parts"][0]["high"] = high.into();
        }));
        let part = &now["presets"][0]["setup"]["parts"][0];
        assert_eq!(
            (part["low"].as_i64(), part["high"].as_i64()),
            (Some(0), Some(127)),
            "{low}..{high}"
        );
    }
}

#[test]
fn layer_and_kit_bytes_kept_by_1_2_0_are_converted_each_to_its_block() {
    let now = kept(&Shell::with_legacy_json(LAYERS_AND_KITS_1_2_0), schema::KEY);
    let byte = |block: serde_json::Value, value: i64, was: i64| serde_json::json!({"block": block, "index": 2, "value": value, "was": was});
    let layers = serde_json::json!([
        byte("mix".into(), 10, 0),
        byte("tone-1".into(), 11, 0),
        byte("tone-2".into(), 12, 0),
        byte("tone-3".into(), 13, 0),
        byte("tone-4".into(), 14, 0),
        byte("common".into(), 15, 0),
    ]);
    let kit = serde_json::json!([
        byte("common".into(), 90, 100),
        {"block": {"key": 36}, "index": 14, "value": 100, "was": 127},
    ]);
    for setup in [&now["setup"], &now["presets"][0]["setup"]] {
        assert_eq!(setup["parts"][0]["layers"], layers);
        assert_eq!(setup["parts"][0]["kit"], kit);
    }
}

#[test]
fn a_kit_byte_kept_for_key_0_is_dropped_not_read_as_the_common_settings() {
    let now = kept_again(loaded_with(|now| {
        let kit = &mut now["presets"][0]["setup"]["parts"][0]["kit"];
        let key_0 = serde_json::json!({"block": {"key": 0}, "index": 2, "value": 1, "was": 0});
        kit.as_array_mut().unwrap().push(key_0);
    }));
    assert_eq!(
        now["presets"][0]["setup"]["parts"][0]["kit"],
        serde_json::json!([])
    );
}

/// Halves (an upper and a lower sound), as builds before parts kept them:
/// none was released (v0.1.0 kept parts), so this is by hand, as 1.2.0
/// reads them.
const HALVES: &str = r#"{"mode":"Split","upper":"87.64.1","lower":"87.64.2",
    "upper_layers":[{"block":1,"index":2,"value":11,"was":0}],
    "lower_layers":[{"block":5,"index":2,"value":15,"was":0}]}"#;

#[test]
fn halves_kept_before_parts_are_read_as_the_parts_they_were() {
    let now = kept(&Shell::with_legacy_json(HALVES), schema::KEY);
    let parts = now["setup"]["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 2, "upper and lower");
    assert_eq!(parts[0]["layers"][0]["block"], "tone-1", "the upper's");
    assert_eq!(parts[1]["layers"][0]["block"], "common", "the lower's");
}

#[test]
fn settings_kept_with_neither_parts_nor_halves_play_one_sound() {
    let now = kept(&Shell::with_legacy_json(r#"{"channel":1}"#), schema::KEY);
    assert_eq!(now["setup"]["parts"].as_array().unwrap().len(), 1);
}

#[test]
fn parts_kept_win_over_halves_left_in_the_same_file() {
    let json = r#"{"parts":[{"sound":"87.64.3","low":0,"high":127}],
        "mode":"Split","upper":"87.64.1","lower":"87.64.2"}"#;
    let now = kept(&Shell::with_legacy_json(json), schema::KEY);
    let parts = now["setup"]["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 1, "{parts:?}");
    assert_eq!(parts[0]["sound"], "87.64.3");
}

#[test]
fn settings_1_2_0_kept_leave_out_the_presets_it_says_the_app_added() {
    // 1.2.0 kept copies of the app's presets with the person's, and a list
    // of the ones it added: those are the app's, left out (29 Dec, "yes
    // leave them out"); the rest are the person's, a copy renamed too.
    let mut older: serde_json::Value = serde_json::from_str(SETTINGS_1_2_0).unwrap();
    let presets = older["presets"].as_array_mut().unwrap();
    let gig = presets[0].clone();
    for (id, name) in [(2, "Hoover"), (3, "Hoover 2")] {
        let mut copy = gig.clone();
        copy["id"] = id.into();
        copy["name"] = name.into();
        presets.push(copy);
    }
    older["added"] = serde_json::json!(["Hoover", "Rave Stab"]);
    older["loaded"] = 2.into();
    let mut shell = Shell::with_legacy_json(&older.to_string());
    let yours: Vec<(PresetId, String)> = shell
        .yours()
        .into_iter()
        .map(|preset| (preset.id, preset.name))
        .collect();
    assert_eq!(
        yours,
        [
            (PresetId::Mine(Uuid::numbered(1)), "Gig".into()),
            (PresetId::Mine(Uuid::numbered(3)), "Hoover 2".into()),
        ]
    );
    // The one loaded was the app's: none of the person's loaded.
    assert_eq!(shell.view().loaded, None);
}

#[test]
fn a_launch_that_converts_and_keeps_presets_saved_meanwhile_saves_once() {
    // An older format under the newest's key, and a preset saved while
    // they load: two reasons to save.
    let older = SETTINGS_1_2_0.to_string();
    let mut shell = Shell::start();
    shell.send(Event::SavePreset {
        name: "Early".into(),
    });
    let mut load = shell.load.take().unwrap();
    let effects = shell
        .core
        .resolve(&mut load, StoredSettings(Some(older.clone())))
        .unwrap();
    let saves: Vec<String> = effects
        .iter()
        .filter_map(|effect| {
            let Effect::SaveSettings(request) = effect else {
                return None;
            };
            Some(request.operation.key.clone())
        })
        .collect();
    assert_eq!(saves, ["go-voices.settings.format-1", schema::KEY]);
    shell.handle(effects);
    // The backup is the text read, as it was.
    assert_eq!(shell.kept["go-voices.settings.format-1"], older);
    let now = kept(&shell, schema::KEY);
    assert_eq!(now["format"], "2");
    let names: Vec<&str> = now["presets"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|preset| preset["name"].as_str())
        .collect();
    assert!(names.contains(&"Early"), "{names:?}");
}

#[test]
fn a_preset_saved_gets_a_random_uuid_it_keeps_through_a_relaunch() {
    let (mut shell, first) = with_a_preset();
    shell.send(Event::SavePreset { name: "Two".into() });
    let json = shell.saved.clone().unwrap().to_json();
    let kept: serde_json::Value = serde_json::from_str(&json).unwrap();
    let ids: Vec<&str> = kept["presets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_unique(&ids, "each its own");
    for id in &ids {
        let uuid = Uuid::parse(id).unwrap_or_else(|| panic!("{id}: a UUID"));
        assert!(
            (0..1000).all(|n| uuid != Uuid::numbered(n)),
            "{id}: random, not a number's"
        );
    }
    assert_eq!(kept["loaded"]["mine"], ids[1]);
    let mut relaunched = Shell::with_json(Some(json));
    let yours: Vec<PresetId> = relaunched.yours().into_iter().map(|p| p.id).collect();
    assert_eq!(yours[0], first);
    assert_eq!(
        yours,
        ids.iter()
            .map(|id| PresetId::Mine(Uuid::parse(id).unwrap()))
            .collect::<Vec<_>>()
    );
    assert_eq!(relaunched.view().loaded.unwrap().id, yours[1]);
}

#[test]
fn ids_kept_as_numbers_and_the_one_loaded_as_before_read_as_ever() {
    for (loaded, expected) in [
        (serde_json::json!(4), PresetId::Mine(Uuid::numbered(4))),
        (
            serde_json::json!("femme-rhodes"),
            PresetId::App("femme-rhodes".into()),
        ),
        (
            serde_json::json!({"app": "femme-rhodes"}),
            PresetId::App("femme-rhodes".into()),
        ),
    ] {
        let json = serde_json::json!({
            "format": "2",
            "presets": [{"id": 4, "name": "Gig", "setup": {}}],
            "loaded": loaded
        });
        let mut shell = Shell::with_json(Some(json.to_string()));
        let yours: Vec<PresetId> = shell.yours().into_iter().map(|p| p.id).collect();
        assert_eq!(yours, [PresetId::Mine(Uuid::numbered(4))]);
        assert_eq!(shell.view().loaded.unwrap().id, expected, "{loaded}");
    }
}
