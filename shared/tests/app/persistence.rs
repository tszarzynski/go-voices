//! What survives a relaunch, and settings read leniently.

use crate::shell::*;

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
    shell.send(Event::SetControl {
        control: Control::ChorusSwitch,
        value: 0,
    });
    shell.send(Event::SetControl {
        control: Control::ReverbLevel,
        value: 80,
    });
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
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 70,
    });
    shell.send(Event::SetControl {
        control: Control::ReverbLevel,
        value: 100,
    });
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
fn an_older_saved_part_of_a_value_is_made_whole_on_connect() {
    let mut shell = layers_read();
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    let mut saved = shell.saved.clone().unwrap();
    saved.setup.parts[0]
        .layers
        .retain(|edit| (edit.block, edit.index) == (1, 0x2F));
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();
    // Not the part alone, which the keyboard ignores; the sound read, to
    // make it whole, with the editor closed.
    assert!(!sent_contains(&relaunched, &written(&[((1, 0x2F), 4)])));
    assert!(sent_contains(&relaunched, &go_keys::read_sound(1)));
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
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 90,
    });
    let saved = shell.saved.clone().unwrap();
    assert_eq!(saved.setup.parts[0].layers, []);
}

#[test]
fn a_field_of_the_wrong_kind_doesn_t_lose_the_rest() {
    let settings =
        Settings::from_json(r#"{"favourites":null,"parts":{},"presets":[{"id":1,"name":"Gig"}]}"#)
            .expect("the rest still reads");
    assert_eq!(settings.favourites, Vec::<String>::new());
    assert_eq!(settings.presets.len(), 1);
}

#[test]
fn settings_that_can_t_be_read_aren_t_saved_over() {
    let mut shell = Shell::start();
    let mut load = shell.load.take().unwrap();
    let effects = shell
        .core
        .resolve(&mut load, StoredSettings(Some("{not json".into())))
        .unwrap();
    shell.handle(effects);
    shell.send(Event::ToggleFavourite(0));
    assert!(
        shell.saved.is_none(),
        "what was kept stays for a later build to read"
    );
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
fn a_run_of_changes_is_written_once_a_moment_after_the_first() {
    let mut shell = Shell::with_settings(None);
    shell.saves_late = true;
    shell.saved = None;
    for value in [20, 30, 40] {
        shell.send(Event::SetControl {
            control: Control::Cutoff,
            value,
        });
    }
    assert!(shell.saved.is_none(), "not on every step");
    assert_eq!(shell.timers.len(), 1, "one wait, for the whole run");
    shell.pass_time();
    let saved = shell.saved.take().unwrap();
    assert_eq!(cutoff(&saved), Some(40));
    shell.pass_time();
    assert!(shell.saved.is_none(), "nothing new to write");

    // Quitting writes what waits at once; then there's nothing to write.
    shell.send(Event::SetControl {
        control: Control::Cutoff,
        value: 50,
    });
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
    shell.send(Event::SetControl {
        control: Control::Cutoff,
        value: 10,
    });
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
