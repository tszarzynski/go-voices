//! The settings' format: kept with every value and named by what doesn't
//! change, read leniently, a newer build's never saved over and an
//! unreadable one put aside (`shared/src/schema`, D-54).

use crate::shell::*;

/// Settings in this build's format, made from 1.2.0's own. **Never edit a
/// fixture:** add a new one.
const SETTINGS: &str = include_str!("../fixtures/settings-format-2.json");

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
fn a_newer_build_s_settings_are_never_saved_over_and_the_app_says_so() {
    let newer = format!(
        r#"{{"format":"{}","setup":{{"parts":[{{"voice":"something new"}}]}}}}"#,
        schema::FORMAT + 1
    );
    let mut shell = Shell::with_json(Some(newer.clone()));
    assert_eq!(shell.view().kept, Kept::ByNewerBuild);
    shell.set(Control::Level, 70);
    shell.pass_time();
    assert_eq!(shell.kept[schema::KEY], newer, "never saved over");
    assert_eq!(shell.kept.len(), 1);
    assert_eq!(Shell::with_settings(None).view().kept, Kept::Saved);
}

#[test]
fn every_setting_is_kept_with_its_value_defaults_too() {
    let shell = Shell::with_json(Some(SETTINGS.into()));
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
    let shell = Shell::with_json(Some(SETTINGS.into()));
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

/// A change saved that changes nothing: a favourite added and taken away.
fn saved_unchanged(mut shell: Shell) -> serde_json::Value {
    shell.send(Event::ToggleFavourite(0));
    shell.send(Event::ToggleFavourite(0));
    shell.pass_time();
    kept(&shell, schema::KEY)
}

#[test]
fn the_settings_read_are_kept_as_they_were() {
    // Read and saved, the file is as it was, but for what's meant to
    // change: the launches counted, this build's format, the Looper's
    // settings at their defaults kept as none (D-77), and Text Size and
    // Theme kept with their values (invariant 30).
    let once = saved_unchanged(Shell::with_json(Some(SETTINGS.into())));
    let mut was: serde_json::Value = serde_json::from_str(SETTINGS).unwrap();
    was["launches"] = 1.into();
    was["format"] = schema::FORMAT.to_string().into();
    for default in [
        "loop_click",
        "loop_delay_ms",
        "loop_input_delay_ms",
        "looper_on",
        "external_midi",
    ] {
        was[default] = serde_json::Value::Null;
    }
    was["text_size"] = "comfortable".into();
    was["look"] = "red".into();
    assert_eq!(once, was);
    // And the next launch keeps it so.
    let mut again = saved_unchanged(Shell::with_json(Some(once.to_string())));
    assert_eq!(again["launches"], 2);
    again["launches"] = 1.into();
    assert_eq!(again, once);
}

#[test]
fn the_format_on_disk_is_as_snapshotted() {
    // A change to what the file looks like shows here.
    let shell = Shell::with_json(Some(SETTINGS.into()));
    let pretty = serde_json::to_string_pretty(&kept_again(shell)).unwrap();
    insta::assert_snapshot!(pretty);
}

/// The backups kept, as JSON text, by key.
fn backups(shell: &Shell) -> Vec<(&str, &str)> {
    shell
        .kept
        .iter()
        .filter(|(key, _)| key.starts_with("go-voices.settings.backup."))
        .map(|(key, text)| (key.as_str(), text.as_str()))
        .collect()
}

#[test]
fn each_launch_keeps_what_it_read_the_last_three_kept() {
    let mut shell = Shell::with_json(Some(SETTINGS.into()));
    assert_eq!(backups(&shell), [("go-voices.settings.backup.0", SETTINGS)]);
    let mut read = Vec::new();
    for level in [70, 71, 72, 73] {
        shell.set(Control::Level, level);
        shell.pass_time();
        read.push(shell.kept[schema::KEY].clone());
        shell = shell.relaunched();
    }
    // Each launch that saved moved to the next slot: the last three
    // saved are kept, the oldest replaced.
    let kept: Vec<&str> = backups(&shell).into_iter().map(|(_, text)| text).collect();
    assert_eq!(kept.len(), 3);
    for text in &read[1..] {
        assert!(
            kept.contains(&text.as_str()),
            "the last three launches' settings kept"
        );
    }
}

/// What's kept for good as unreadable.
fn unreadable(shell: &Shell) -> Vec<&str> {
    shell
        .kept
        .iter()
        .filter(|(key, _)| key.starts_with("go-voices.settings.unreadable."))
        .map(|(_, text)| text.as_str())
        .collect()
}

#[test]
fn settings_that_can_t_be_read_are_kept_and_the_app_says_so() {
    for text in [
        "{\"favourites\": [",
        r#"{"favourites": []}"#,
        r#"{"format": "2", "presets": {}}"#,
        r#"{"format": "1"}"#,
    ] {
        let mut shell = Shell::with_json(Some(text.into()));
        assert_eq!(unreadable(&shell), [text]);
        assert_eq!(
            kept(&shell, schema::KEY)["format"],
            schema::FORMAT.to_string(),
            "saved afresh"
        );
        assert_eq!(shell.view().kept, Kept::PutAside);
        // Changes made since are kept.
        shell.set(Control::Level, 70);
        shell.pass_time();
        assert_eq!(
            kept(&shell, schema::KEY)["setup"],
            kept_again(Shell::with_settings(None))["setup"]
        );
    }
}

#[test]
fn an_unreadable_file_is_kept_for_good_and_the_backups_go_on() {
    // Four launches that saved, the newest copy not in the first slot,
    // then the file is damaged.
    let mut shell = Shell::with_json(Some(SETTINGS.into()));
    for level in [70, 71, 72, 73] {
        shell.set(Control::Level, level);
        shell.pass_time();
        shell = shell.relaunched();
    }
    let good: Vec<String> = backups(&shell)
        .iter()
        .map(|(_, text)| (*text).into())
        .collect();
    shell.kept.insert(schema::KEY.into(), "{damaged".into());
    // Damaged at the next launch, then three more that save.
    shell = shell.relaunched();
    for level in [80, 81] {
        shell.set(Control::Level, level);
        shell.pass_time();
        shell = shell.relaunched();
    }
    assert_eq!(unreadable(&shell), ["{damaged"], "kept for good");
    // Counting on from the newest backup: the oldest good ones replaced
    // first, the newest still there.
    let newest_good = good
        .iter()
        .max_by_key(|text| schema::launches(text))
        .unwrap();
    assert!(
        backups(&shell).iter().any(|(_, text)| text == newest_good),
        "the newest good copy kept"
    );
}

#[test]
fn a_launch_count_that_can_t_go_higher_stays_so() {
    let json = SETTINGS.replace("\"launches\"", "\"was\"").replacen(
        '{',
        r#"{"launches": 4294967295, "#,
        1,
    );
    let shell = Shell::with_json(Some(json));
    assert_eq!(shell.view().kept, Kept::Saved, "read, no crash");
}

#[test]
fn a_later_format_or_one_this_build_can_t_make_out_is_a_newer_build_s() {
    for tag in ["\"10\"", "\"3.0\"", "3", "\"3-beta\""] {
        let newer = SETTINGS.replace("\"format\": \"2\"", &format!("\"format\": {tag}"));
        assert_ne!(newer, SETTINGS);
        let mut shell = Shell::with_json(Some(newer.clone()));
        assert_eq!(shell.view().kept, Kept::ByNewerBuild, "{tag}");
        shell.set(Control::Level, 70);
        shell.pass_time();
        assert_eq!(shell.kept[schema::KEY], newer, "{tag}: never saved over");
    }
}
/// [`SETTINGS`] changed by `change`, then loaded.
fn loaded_with(change: impl FnOnce(&mut serde_json::Value)) -> Shell {
    let mut now: serde_json::Value = serde_json::from_str(SETTINGS).unwrap();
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

#[test]
fn a_launch_that_keeps_presets_saved_meanwhile_saves_once() {
    let older = SETTINGS.to_string();
    let mut shell = Shell::start();
    shell.send(Event::SavePreset {
        name: "Early".into(),
    });
    let mut load = shell.load.take().unwrap();
    let effects = shell
        .core
        .resolve(&mut load, StoredSettings(Some(older)))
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
    assert_eq!(saves, ["go-voices.settings.backup.0", schema::KEY]);
    shell.handle(effects);
    let now = kept(&shell, schema::KEY);
    assert_eq!(now["format"], schema::FORMAT.to_string());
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
        assert!(!uuid.is_nil(), "{id}");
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
fn ids_given_to_presets_kept_without_their_own_are_saved_at_once() {
    let mut shell = Shell::start();
    let json = serde_json::json!({
        "format": "2",
        "presets": [{"id": "not a uuid", "name": "Gig", "setup": {}}]
    });
    let mut load = shell.load.take().unwrap();
    let effects = shell
        .core
        .resolve(&mut load, StoredSettings(Some(json.to_string())))
        .unwrap();
    shell.handle(effects);
    let given = shell.yours()[0].id.clone();
    let now = kept(&shell, schema::KEY);
    assert_eq!(
        now["presets"][0]["id"],
        mine(&given).to_string(),
        "saved, so it stays"
    );
}

#[test]
fn unreadable_settings_start_from_the_newest_backup_that_reads() {
    // At the user's word, 31 Dec ("From a backup"): a favourite and a
    // level kept over two launches, then the file damaged.
    let mut shell = Shell::with_json(Some(SETTINGS.into()));
    shell.send(Event::ToggleFavourite(0));
    shell.set(Control::Level, 70);
    shell.pass_time();
    shell = shell.relaunched();
    shell.set(Control::Level, 71);
    shell.pass_time();
    shell = shell.relaunched();
    let newest = backups(&shell)
        .iter()
        .map(|(_, text)| (*text).to_owned())
        .max_by_key(|text| schema::launches(text))
        .unwrap();
    shell.kept.insert(schema::KEY.into(), "{damaged".into());
    let shell = shell.relaunched();
    assert_eq!(shell.view().kept, Kept::FromBackup, "and says so");
    assert_eq!(unreadable(&shell), ["{damaged"], "kept for good");
    let from: serde_json::Value = serde_json::from_str(&newest).unwrap();
    let now = kept(&shell, schema::KEY);
    assert_eq!(now["favourites"], from["favourites"], "started from it");
    assert_eq!(now["setup"], from["setup"]);
    assert_eq!(
        now["launches"],
        schema::launches(&newest) + 1,
        "counting on"
    );
}

#[test]
fn started_from_an_older_backup_its_launches_count_on_from_the_newest() {
    // The newest backup a newer build's, which this one can't read: the
    // older one opened, the count going on from the newest, so the
    // newest is replaced last.
    let mut older: serde_json::Value = serde_json::from_str(SETTINGS).unwrap();
    older["launches"] = 6.into();
    let newer = format!(r#"{{"format":"{}","launches":8}}"#, schema::FORMAT + 1);
    let shell = Shell::with_stored([
        (schema::KEY, Some("{damaged".into())),
        (&schema::backup_key(6), Some(older.to_string())),
        (&schema::backup_key(8), Some(newer.clone())),
    ]);
    assert_eq!(shell.view().kept, Kept::FromBackup);
    assert_eq!(kept(&shell, schema::KEY)["launches"], 9);
    assert_eq!(shell.kept[&schema::backup_key(8)], newer, "the newest kept");
}

#[test]
fn the_mac_app_s_text_size_and_theme_read_by_every_name_it_kept() {
    // Every value the Mac app wrote, defaults included: a missing one
    // would only look right while it's the default.
    use shared::{Look, TextSize, schema};
    assert_eq!(
        schema::shell_text_size("comfortable"),
        Some(TextSize::Comfortable)
    );
    assert_eq!(schema::shell_text_size("compact"), Some(TextSize::Compact));
    assert_eq!(schema::shell_look("red"), Some(Look::Red));
    assert_eq!(schema::shell_look("dark"), Some(Look::Dark));
    assert_eq!(schema::shell_text_size("large"), None);
    assert_eq!(schema::shell_look("blue"), None);
}
