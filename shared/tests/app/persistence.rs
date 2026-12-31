//! What survives a relaunch, and settings read leniently.

use crate::shell::*;
use shared::{Look, TextSize};

#[test]
fn settings_survive_a_relaunch() {
    let mut shell = Shell::with_settings(None);
    let piano = shell.id_of("JUNO Piano 1");
    let grand = shell.id_of("88StageGrand");
    shell.send(Event::ToggleFavourite(grand));
    shell.send(Event::Select(piano));
    shell.send(Event::SetChannel(3));
    let saved = shell.saved.clone().unwrap();
    assert_eq!(saved.favourites, ["87.64.1"]);
    assert_eq!(saved.recents, ["87.64.4"]);
    assert_eq!(saved.channel, 3);

    let mut relaunched = Shell::with_settings(Some(saved));
    assert_eq!(relaunched.view().channel, 3);
    relaunched.send(Event::Open(Place::Favourites));
    assert_eq!(relaunched.listed(), [grand]);
    relaunched.send(Event::Open(Place::Recent));
    assert_eq!(relaunched.listed(), [piano]);

    // The sound playing comes back, and goes to the keyboard when it
    // connects.
    assert_eq!(
        editing(&relaunched.view()).sound.as_deref(),
        Some("JUNO Piano 1")
    );
    relaunched.connect_keyboard();
    assert_eq!(relaunched.sent.len(), 1);
    assert!(
        relaunched.sent[0]
            .1
            .starts_with(&on_connect(go_keys::part_patch(1, &patch("JUNO Piano 1"))))
    );
}

#[test]
fn settings_that_load_after_a_keyboard_connects_are_sent_to_it() {
    let mut shell = Shell::start();
    shell.connect_keyboard(); // before the settings have loaded
    shell.sent.clear();
    let mut load = shell.load.take().unwrap();
    let settings = Settings {
        channel: 1,
        setup: Setup {
            parts: vec![PartSetup {
                sound: Some("87.64.4".into()), // JUNO Piano 1
                ..PartSetup::default()
            }],
            ..Setup::default()
        },
        ..Settings::default()
    };
    let effects = shell
        .core
        .resolve(&mut load, StoredSettings(Some(settings.to_json())))
        .unwrap();
    shell.handle(effects);
    assert_eq!(shell.sent.len(), 1);
    assert!(
        shell.sent[0]
            .1
            .starts_with(&on_connect(go_keys::part_patch(1, &patch("JUNO Piano 1"))))
    );
}

#[test]
fn keyboard_settings_are_shared_and_sent_when_it_connects() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::ToggleEditor);
    shell.set(Control::ChorusSwitch, 0);
    shell.set(Control::ReverbLevel, 80);
    // Only built while the sheet is open.
    assert!(shell.view().keyboard.is_none());
    shell.send(Event::ShowKeyboard(true));
    let keyboard = shell.view().keyboard.unwrap();
    let titles: Vec<&str> = keyboard.iter().map(|g| g.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Tempo", "Keys"],
        "the effects have their own sheet"
    );
    // Nor the Effects sheet, until it's open.
    assert!(shell.view().effects_sheet.is_none());
    let chorus = effect_text(&mut shell, EffectBlock::Chorus, Control::ChorusSwitch);
    assert_eq!(chorus, "Off");
    let level = effect_text(&mut shell, EffectBlock::Reverb, Control::ReverbLevel);
    assert_eq!(level, "80");

    // The same whichever part is being edited.
    split(&mut shell);
    shell.send(Event::EditPart(1));
    let level = effect_text(&mut shell, EffectBlock::Reverb, Control::ReverbLevel);
    assert_eq!(level, "80");

    shell.sent.clear();
    shell.connect_keyboard();
    let sent: Vec<u8> = shell
        .sent
        .iter()
        .flat_map(|(_, bytes)| bytes.clone())
        .collect();
    for setting in [
        go_keys::setting(Scope::Keyboard, Control::ChorusSwitch, 0),
        go_keys::setting(Scope::Keyboard, Control::ReverbLevel, 80),
    ] {
        assert!(sets(&sent, &setting), "{setting:02X?}");
    }
}

#[test]
fn edits_survive_a_relaunch() {
    let mut shell = Shell::with_settings(None);
    shell.set(Control::Level, 70);
    shell.set(Control::ReverbLevel, 100);
    let saved = shell.saved.clone().unwrap();
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.send(Event::ToggleEditor);
    let view = relaunched.view();
    assert_eq!(view.editor.unwrap().groups[0].controls[0].text, "70");
    let level = effect_text(&mut relaunched, EffectBlock::Reverb, Control::ReverbLevel);
    assert_eq!(level, "100");
}

#[test]
fn settings_loading_after_a_connect_still_have_parts_of_values_made_whole() {
    let mut shell = layers_read();
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    let mut saved = shell.saved.clone().unwrap();
    saved.setup.parts[0]
        .layers
        .retain(|edit| (edit.block, edit.index) == (1, 0x2F));
    // The keyboard connects before the settings have loaded.
    let mut relaunched = Shell::start();
    relaunched.connect_keyboard();
    relaunched.sent.clear();
    let mut load = relaunched.load.take().unwrap();
    let effects = relaunched
        .core
        .resolve(&mut load, StoredSettings(Some(saved.to_json())))
        .unwrap();
    relaunched.handle(effects);
    assert!(sent_contains(&relaunched, &go_keys::read_sound(1)));
}

#[test]
fn saved_layer_edits_out_of_range_are_dropped() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 90,
    });
    let mut saved = shell.saved.clone().unwrap();
    // A corrupt value, and a place past its block.
    for edit in &mut saved.setup.parts[0].layers {
        edit.value = 200;
    }
    let mut extra = saved.setup.parts[0].layers[0];
    extra.index = 200;
    extra.value = 1;
    saved.setup.parts[0].layers.push(extra);
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();
    let sent: Vec<u8> = relaunched
        .sent
        .iter()
        .flat_map(|(_, b)| b.clone())
        .collect();
    assert!(
        sent.iter()
            .skip_while(|&&b| b != 0xF0)
            .all(|&b| b < 0x80 || b == 0xF0 || b == 0xF7)
    );
}

#[test]
fn key_follow_and_velocity_are_layer_settings() {
    let mut shell = layers_read();
    shell.send(Event::SelectLayer(1));
    shell.send(Event::SetLayerControl {
        control: LayerControl::CutoffKeyfollow,
        value: 10,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::AmpVelocity,
        value: 20,
    });
    assert_eq!(
        shell.sent,
        [
            (
                "go".to_string(),
                go_keys::sound_bytes(1, &BTreeMap::from([((2, 0x4A), 74)]))
            ),
            (
                "go".to_string(),
                go_keys::sound_bytes(1, &BTreeMap::from([((2, 0x62), 84)]))
            ),
        ]
    );
    let keyfollow = layer_control(&mut shell, LayerControl::CutoffKeyfollow);
    assert_eq!((keyfollow.text.as_str(), keyfollow.edited), ("+100", true));
    assert!(layers(&shell).cards[1].edited);
}

#[test]
fn an_older_saved_change_of_part_of_a_value_is_made_whole_once_read() {
    let mut shell = layers_read();
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    // As settings saved before values were kept whole: only the changed
    // byte of the wave number.
    let mut saved = shell.saved.clone().unwrap();
    saved.setup.parts[0]
        .layers
        .retain(|edit| (edit.block, edit.index) == (1, 0x2F));
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();
    relaunched.send(Event::ToggleEditor);
    relaunched.send(Event::ShowTab(Tab::Layers));
    relaunched.sent.clear();
    relaunched.receive(sound_replies(1));
    let whole = written(&[
        ((1, 0x2C), 0),
        ((1, 0x2D), 1),
        ((1, 0x2E), 2),
        ((1, 0x2F), 4),
    ]);
    assert!(
        sent_contains(&relaunched, &whole),
        "{:02X?}",
        relaunched.sent
    );
}

#[test]
fn an_older_saved_change_of_part_of_a_value_waits_and_the_others_are_written() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Level,
        value: 50,
    });
    let level: Vec<_> = shell.saved.clone().unwrap().setup.parts[0].layers.clone();
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    // The level whole, and only the changed byte of the wave number.
    let mut saved = shell.saved.clone().unwrap();
    saved.setup.parts[0]
        .layers
        .retain(|edit| level.contains(edit) || (edit.block, edit.index) == (1, 0x2F));
    let [level] = level.as_slice() else {
        panic!("{level:?}");
    };
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();
    let level = written(&[((level.block, level.index), level.value)]);
    assert!(
        sent_contains(&relaunched, &level),
        "{:02X?}",
        relaunched.sent
    );
    let part = written(&[((1, 0x2F), 4)]);
    assert!(
        !sent_contains(&relaunched, &part),
        "{:02X?}",
        relaunched.sent
    );
}

#[test]
fn a_sound_using_every_route_has_no_modulation_settings() {
    let mut shell = modulation_read_with([99, 100, 101, 103]);
    let group = modulation_group(&shell);
    assert_eq!(group.controls, []);
    assert!(group.note.contains("all four"), "{}", group.note);
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget1,
        value: 2,
    });
    assert_eq!(shell.sent, []);
}

#[test]
fn a_sound_picked_while_settings_load_drops_the_kept_sound_s_layers() {
    let mut shell = Shell::start();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    let mut load = shell.load.take().unwrap();
    let settings = Settings {
        setup: Setup {
            parts: vec![PartSetup {
                sound: Some("87.64.1".into()),
                layers: vec![shared::settings::LayerEdit {
                    block: 1,
                    index: 0x49,
                    value: 110,
                    was: 40,
                }],
                ..PartSetup::default()
            }],
            ..Setup::default()
        },
        ..Settings::default()
    };
    let effects = shell
        .core
        .resolve(&mut load, StoredSettings(Some(settings.to_json())))
        .unwrap();
    shell.handle(effects);
    assert_eq!(
        editing(&shell.view()).sound.as_deref(),
        Some("JUNO Piano 1")
    );
    shell.set(Control::Level, 90);
    let saved = shell.saved.clone().unwrap();
    assert_eq!(saved.setup.parts[0].layers, []);
}

#[test]
fn a_field_of_the_wrong_kind_doesn_t_lose_the_rest() {
    let settings = Settings::from_json(
        r#"{"format":"2","favourites":null,"setup":{"parts":{}},"presets":[{"id":1,"name":"Gig"}]}"#,
    )
    .expect("the rest still reads");
    assert_eq!(settings.favourites, Vec::<String>::new());
    assert_eq!(settings.presets.len(), 1);
}

#[test]
fn nothing_is_saved_before_the_settings_have_loaded() {
    let mut shell = Shell::start();
    shell.send(Event::ToggleFavourite(0));
    assert!(shell.saved.is_none());
}

#[test]
fn a_kept_sound_since_removed_comes_back_as_the_default_muted() {
    // A layer edited, then the sound kept as one since removed (silent on
    // the GO:KEYS: 87.72.59, NylonGtr E4).
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 90,
    });
    let mut saved = shell.saved.clone().unwrap();
    saved.setup.parts[0].sound = Some("87.72.59".into());
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();

    // A sound the keyboard is told, so it doesn't keep the last one's; muted,
    // as silent as it was; the removed sound's layer edits left out.
    let zone = relaunched.view().layout.zones[0].clone();
    assert_eq!(zone.sound.as_deref(), Some("88StageGrand"));
    assert!(zone.muted);
    assert!(sent_contains(
        &relaunched,
        &go_keys::part_patch(1, &patch("88StageGrand"))
    ));
    relaunched.send(Event::ToggleEditor);
    relaunched.send(Event::ShowTab(Tab::Layers));
    assert!(!layers(&relaunched).cards.iter().any(|card| card.edited));
}

#[test]
fn a_run_of_changes_is_written_once_a_moment_after_the_last() {
    let mut shell = Shell::with_settings(None);
    shell.saves_late = true;
    shell.saved = None;
    let writes = shell.saves;
    for value in [20, 30, 40] {
        shell.set(Control::Cutoff, value);
    }
    assert!(shell.saved.is_none(), "not on every step");
    // Each change waits anew, the last one's wait cleared: the last one's
    // writes the run, once.
    shell.pass_waits_of(core::time::Duration::from_millis(500));
    assert_eq!(
        shell.saves,
        writes + 1,
        "once for the whole run, a knob turn's"
    );
    let saved = shell.saved.take().unwrap();
    assert_eq!(cutoff(&saved), Some(40));
    shell.pass_time();
    assert!(shell.saved.is_none(), "nothing new to write");

    // Quitting writes what waits at once; then there's nothing to write.
    shell.set(Control::Cutoff, 50);
    shell.send(Event::SaveNow);
    let saved = shell.saved.take().unwrap();
    assert_eq!(cutoff(&saved), Some(50));
    shell.pass_time();
    assert!(shell.saved.is_none(), "written already");
}

#[test]
fn the_save_s_wait_running_out_doesn_t_end_a_compare() {
    let mut shell = editing_piano();
    shell.saves_late = true;
    shell.set(Control::Cutoff, 10);
    shell.send(Event::Compare(true));
    shell.pass_time();
    assert!(shell.saved.is_some());
    assert!(shell.view().editor.unwrap().compare.held);
}

/// Part 1's cutoff, as kept.
fn cutoff(saved: &Settings) -> Option<i16> {
    saved.setup.parts[0]
        .edits
        .iter()
        .find(|edit| edit.control == Control::Cutoff)
        .map(|edit| edit.value)
}

#[test]
fn a_preset_saved_before_a_first_launch_s_settings_load_is_kept() {
    let mut shell = Shell::start();
    shell.send(Event::SavePreset {
        name: "Early".into(),
    });
    let mut load = shell.load.take().unwrap();
    let effects = shell.core.resolve(&mut load, StoredSettings(None)).unwrap();
    shell.handle(effects);
    let saved = shell.saved.clone().expect("saved at once");
    assert_eq!(saved.presets[0].name, "Early");
}

#[test]
fn a_save_reuses_the_presets_written_until_they_change() {
    // Each save checks (in a debug build) that reusing the presets gives
    // the very text writing them all again would: here, through saves
    // with them unchanged, then changed, then unchanged again.
    let mut shell = Shell::with_settings(None);
    shell.send(Event::SavePreset {
        name: "Mine".into(),
    });
    for value in [20, 30] {
        shell.set(Control::Cutoff, value);
    }
    let saved = shell.saved.clone().unwrap();
    assert_eq!(saved.presets[0].name, "Mine");
    assert_eq!(cutoff(&saved), Some(30));
    let id = saved.presets[0].id.clone();
    shell.send(Event::RenamePreset {
        id: id.mine().unwrap().clone(),
        name: "Renamed".into(),
    });
    assert_eq!(
        shell.saved.clone().unwrap().presets[0].name,
        "Renamed",
        "written again once changed"
    );
    shell.set(Control::Cutoff, 40);
    let saved = shell.saved.clone().unwrap();
    assert_eq!(saved.presets[0].name, "Renamed", "and reused as changed");
    assert_eq!(cutoff(&saved), Some(40));
}

#[test]
fn older_builds_settings_are_forgotten_at_launch() {
    // 1.2.0's copy and the first build's, at the user's word (30 Dec,
    // "Delete both"): read by nothing, forgotten whatever this build's
    // settings are; this build's and its backups stay.
    let mut shell = Shell::start();
    for key in ["settings.json", "settings"] {
        shell.kept.insert(key.into(), "{}".into());
    }
    let mut load = shell.load.take().unwrap();
    let effects = shell.core.resolve(&mut load, StoredSettings(None)).unwrap();
    shell.handle(effects);
    assert!(
        !shell.kept.contains_key("settings.json"),
        "1.2.0's forgotten"
    );
    assert!(
        !shell.kept.contains_key("settings"),
        "the first build's forgotten"
    );
    assert!(shell.kept.contains_key(schema::KEY), "this build's kept");
}

#[test]
fn text_size_and_theme_survive_a_relaunch() {
    let mut shell = Shell::with_settings(None);
    assert_eq!(shell.view().text_size, TextSize::Comfortable);
    assert_eq!(shell.view().look, Look::Red);
    shell.send(Event::SetTextSize(TextSize::Compact));
    shell.send(Event::SetLook(Look::Dark));
    shell.send(Event::SaveNow);
    let relaunched = shell.relaunched();
    assert_eq!(relaunched.view().text_size, TextSize::Compact);
    assert_eq!(relaunched.view().look, Look::Dark);
}

#[test]
fn text_size_and_theme_the_mac_app_kept_are_carried_over_once() {
    // As the Mac app kept them itself before the core did (31 Dec,
    // "carry them over"): read once, saved, then forgotten.
    let shell = Shell::with_stored([
        (schema::KEY, Some(Settings::default().to_json())),
        ("textSize", Some("compact".into())),
        ("look", Some("dark".into())),
    ]);
    assert_eq!(shell.view().text_size, TextSize::Compact);
    assert_eq!(shell.view().look, Look::Dark);
    assert!(
        !shell.kept.contains_key("textSize"),
        "forgotten once carried"
    );
    assert!(!shell.kept.contains_key("look"), "forgotten once carried");
    let relaunched = shell.relaunched();
    assert_eq!(
        relaunched.view().text_size,
        TextSize::Compact,
        "kept as the core's"
    );
    assert_eq!(relaunched.view().look, Look::Dark, "kept as the core's");
}

#[test]
fn the_mac_app_s_text_size_and_theme_stay_while_a_newer_build_s_settings_are_kept() {
    // Opened without saving: carrying them over would lose them.
    let newer = r#"{"format":"99"}"#.to_owned();
    let shell = Shell::with_stored([
        (schema::KEY, Some(newer)),
        ("textSize", Some("compact".into())),
    ]);
    assert_eq!(
        shell.kept.get("textSize").map(String::as_str),
        Some("compact")
    );
}

#[test]
fn a_knob_turned_writes_the_settings_once_and_nothing_else() {
    // What a save costs is held here: a run of turns writes one key,
    // once, and the settings with no presets of the person's stay small.
    let mut shell = Shell::with_settings(None);
    shell.saves_late = true;
    let before = shell.kept.clone();
    let writes = shell.saves;
    for value in [20, 30, 40] {
        shell.set(Control::Cutoff, value);
    }
    shell.pass_time();
    assert_eq!(shell.saves, writes + 1, "once");
    let changed: Vec<_> = shell
        .kept
        .iter()
        .filter(|&(key, value)| before.get(key) != Some(value))
        .map(|(key, _)| key.as_str())
        .collect();
    assert_eq!(changed, [schema::KEY], "and nothing else");
    let size = shell.kept[schema::KEY].len();
    assert!(size < 50_000, "{size} bytes");
}

#[test]
fn a_long_run_of_changes_is_written_two_seconds_after_its_first() {
    // The Looper recording, or a long sweep, changes more often than the
    // wait: written at the latest 2 s in, and each change clears the last
    // one's wait rather than adding one.
    let mut shell = Shell::with_settings(None);
    shell.saves_late = true;
    let writes = shell.saves;
    for value in [20, 30, 40] {
        shell.set(Control::Cutoff, value);
    }
    let waiting = |shell: &Shell, long| {
        shell
            .timers
            .iter()
            .filter(|timer| core::time::Duration::from(timer.operation.duration) == long)
            .count()
    };
    let wait = core::time::Duration::from_millis(500);
    let latest = core::time::Duration::from_secs(2);
    assert_eq!(waiting(&shell, wait), 1, "one wait, the last change's");
    assert_eq!(waiting(&shell, latest), 1, "and the run's latest");
    shell.pass_waits_of(latest);
    assert_eq!(shell.saves, writes + 1, "written while the run goes on");
    assert_eq!(cutoff(&shell.saved.clone().unwrap()), Some(40));
}
