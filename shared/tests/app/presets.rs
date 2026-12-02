//! Presets: saving, recalling, stepping through them.

use crate::shell::*;

#[test]
fn a_preset_brings_back_the_sounds_keys_and_settings() {
    let (mut shell, id) = with_a_preset();
    let preset = &shell.view().presets.unwrap()[0];
    assert_eq!(preset.name, "Gig");
    assert_eq!(preset.detail, "Split C4 · 88StageGrand / JUNO Piano 1");
    assert!(preset.current, "the one loaded");
    assert!(!preset.edited);
    let loaded = shell.view().loaded.unwrap();
    assert_eq!((loaded.id, loaded.edited), (id, false));

    // Something else entirely, then the preset again.
    shell.send(Event::StartLayout(Layout::One));
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 100,
    });
    shell.send(Event::SetControl {
        control: Control::Pan,
        value: 30,
    });
    let preset = &shell.view().presets.unwrap()[0];
    assert!(preset.current && preset.edited, "still loaded, now changed");
    assert!(shell.view().loaded.unwrap().edited);
    shell.sent.clear();
    shell.send(Event::RecallPreset(id));

    let view = shell.view();
    assert_eq!(view.layout.zones.len(), 2);
    let mut sounds: Vec<&str> = view.layout.zones.iter().map(|z| z.sound.as_str()).collect();
    sounds.sort_unstable();
    assert_eq!(sounds, ["88StageGrand", "JUNO Piano 1"]);
    assert!(!view.presets.unwrap()[0].edited);
    // Every setting is written, so the pan left from before goes back too.
    let bytes = &shell.sent[0].1;
    for expected in [
        go_keys::part_patch(1, &patch("JUNO Piano 1")),
        go_keys::part_patch(2, &patch("88StageGrand")),
        go_keys::setting(Scope::Part(1), Control::Level, 80),
        go_keys::setting(Scope::Part(1), Control::Pan, 64),
        go_keys::zone(
            2,
            Zone {
                high: 59,
                ..Zone::FULL
            },
        ),
    ] {
        assert!(
            bytes.windows(expected.len()).any(|w| w == expected) || sets(bytes, &expected),
            "{expected:02X?}"
        );
    }
}

#[test]
fn presets_are_kept_renamed_updated_and_deleted() {
    let (mut shell, id) = with_a_preset();
    shell.send(Event::RenamePreset {
        id,
        name: "Sunday".into(),
    });
    let relaunched = Shell::with_settings(shell.saved.clone());
    let mut relaunched = relaunched;
    relaunched.send(Event::Open(Place::Presets));
    assert_eq!(relaunched.view().presets.unwrap()[0].name, "Sunday");

    // Update: what's playing now replaces it.
    shell.send(Event::StartLayout(Layout::Layer));
    shell.send(Event::UpdatePreset(id));
    let preset = &shell.view().presets.unwrap()[0];
    assert!(preset.detail.starts_with("Layer"));
    assert!(preset.current);

    shell.send(Event::DeletePreset(id));
    let view = shell.view();
    assert_eq!(view.presets, Some(Vec::new()));
    assert_eq!(
        view.empty.as_deref(),
        Some("Save what you're playing to keep it here")
    );
}

#[test]
fn a_preset_is_never_left_without_a_name() {
    let (mut shell, id) = with_a_preset();
    let name = shell.view().presets.unwrap()[0].name.clone();
    shell.send(Event::RenamePreset {
        id,
        name: "  ".into(),
    });
    assert_eq!(shell.view().presets.unwrap()[0].name, name, "kept");

    // Saved without one: named as Save new suggests, after its sounds.
    let suggested = shell.view().preset_name;
    shell.send(Event::SavePreset {
        name: String::new(),
    });
    assert_eq!(shell.view().presets.unwrap()[1].name, suggested);
}

#[test]
fn a_preset_puts_the_keyboard_s_effects_back_to_their_own() {
    let mut shell = Shell::connected();
    // A: a delay at 90 BPM; B: the keyboard's own.
    shell.send(Event::SetControl {
        control: Control::ReverbType,
        value: 7,
    });
    shell.send(Event::SetControl {
        control: Control::Tempo,
        value: 90,
    });
    shell.send(Event::SavePreset { name: "A".into() });
    shell.send(Event::SetControl {
        control: Control::ReverbType,
        value: 0,
    });
    shell.send(Event::SetControl {
        control: Control::Tempo,
        value: 120,
    });
    shell.send(Event::SavePreset { name: "B".into() });
    shell.send(Event::Open(Place::Presets));
    let presets = shell.view().presets.unwrap();
    let (a, b) = (presets[0].id, presets[1].id);
    shell.send(Event::RecallPreset(a));
    shell.sent.clear();
    shell.send(Event::RecallPreset(b));
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    for own in [
        go_keys::settings(Scope::Keyboard, &Edits::from([(Control::ReverbType, 0)])),
        go_keys::settings(Scope::Keyboard, &Edits::from([(Control::Tempo, 120)])),
    ] {
        assert!(sets(&sent, &own), "{own:02X?}");
    }
}

#[test]
fn next_and_previous_step_through_the_presets() {
    let (mut shell, first) = with_a_preset();
    shell.send(Event::StartLayout(Layout::One));
    shell.send(Event::SavePreset {
        name: "Solo".into(),
    });
    let names: Vec<String> = shell
        .view()
        .presets
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(names, ["Gig", "Solo"]);

    shell.send(Event::Next); // after Solo: back to Gig
    let presets = shell.view().presets.unwrap();
    assert_eq!(presets[0].id, first);
    assert!(presets[0].current);
    shell.send(Event::Previous);
    assert!(shell.view().presets.unwrap()[1].current);
}

#[test]
fn save_updates_the_loaded_preset_and_save_new_adds_one() {
    let (mut shell, id) = with_a_preset();
    shell.send(Event::SetControl {
        control: Control::Pan,
        value: 30,
    });
    shell.send(Event::UpdatePreset(id));
    assert!(!shell.view().loaded.unwrap().edited, "saved");

    shell.send(Event::SavePreset {
        name: "Gig 2".into(),
    });
    let view = shell.view();
    let loaded = view.loaded.unwrap();
    assert_eq!(loaded.name, "Gig 2", "the new one is loaded");
    assert_ne!(loaded.id, id);
    assert_eq!(view.presets.unwrap().len(), 2);

    // Kept across launches; gone when deleted.
    let relaunched = Shell::with_settings(shell.saved.clone());
    assert_eq!(relaunched.view().loaded.unwrap().name, "Gig 2");
    shell.send(Event::DeletePreset(loaded.id));
    assert_eq!(shell.view().loaded, None);
}

#[test]
fn presets_and_relaunches_keep_layer_changes() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 110,
    });
    shell.send(Event::SavePreset {
        name: "Bright".into(),
    });
    let id = shell.view().loaded.unwrap().id;
    let change = go_keys::sound_bytes(1, &BTreeMap::from([((1, 0x49), 110)]));

    // Another sound, then the preset: its sound, then the change.
    shell.send(Event::Next);
    shell.sent.clear();
    shell.send(Event::RecallPreset(id));
    let bytes = &shell.sent[0].1;
    assert!(bytes.windows(change.len()).any(|w| w == change));

    // A relaunch: sent again when the keyboard connects.
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    relaunched.connect_keyboard();
    let bytes = &relaunched.sent[0].1;
    assert!(bytes.windows(change.len()).any(|w| w == change));
}

#[test]
fn presets_and_relaunches_keep_modulation_changes() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget2,
        value: 2,
    });
    shell.send(Event::SavePreset { name: "Wah".into() });
    let change = go_keys::sound_bytes(1, &BTreeMap::from([((layer::COMMON, 0x2E), 2)]));
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    relaunched.connect_keyboard();
    let bytes = &relaunched.sent[0].1;
    assert!(bytes.windows(change.len()).any(|w| w == change));
}

#[test]
fn a_preset_recalled_with_seamless_switching_goes_to_the_idle_part() {
    let mut shell = seamless();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano)); // now on part 5
    shell.send(Event::SavePreset { name: "P".into() });
    shell.sent.clear();
    shell.send(Event::RecallPreset(shell.view().loaded.unwrap().id));
    let bytes = &shell.sent[0].1;
    assert!(
        bytes.starts_with(&go_keys::part_patch(1, &patch("JUNO Piano 1"))),
        "part 1, not part 5 that's sounding"
    );
    assert!(contains(bytes, &go_keys::zone(5, Zone::OFF)));
}

#[test]
fn a_preset_recalled_ends_a_solo() {
    let mut shell = layers_read();
    shell.send(Event::SoloLayer(Some(1)));
    shell.send(Event::SavePreset { name: "P".into() });
    shell.send(Event::RecallPreset(shell.view().loaded.unwrap().id));
    shell.receive(sound_replies(1));
    assert!(layers(&shell).cards.iter().all(|card| !card.soloed));
    shell.sent.clear();
    shell.send(Event::ShowTab(Tab::Part));
    assert_eq!(shell.sent, [], "no layer switches written off");
}

#[test]
fn a_preset_lists_its_parts_keys() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::StartLayout(Layout::Split));
    shell.send(Event::SavePreset { name: "Gig".into() });
    shell.send(Event::Open(Place::Presets));
    let presets = shell.view().presets.unwrap();
    let keys: Vec<(u8, u8)> = presets[0].zones.iter().map(|z| (z.low, z.high)).collect();
    assert_eq!(keys, [(60, 127), (0, 59)]);
}

#[test]
fn save_updates_the_preset_loaded_or_asks_for_a_name() {
    // Nothing loaded: a name is asked for, until saved or let go.
    let mut shell = Shell::connected();
    shell.send(Event::Save);
    assert!(shell.view().naming);
    shell.send(Event::NamePreset(false));
    assert!(!shell.view().naming);
    shell.send(Event::Save);
    shell.send(Event::SavePreset { name: "Gig".into() });
    let view = shell.view();
    assert!(!view.naming, "saved: no longer asked");
    let id = view.loaded.unwrap().id;

    // Loaded and unchanged: nothing to save.
    shell.saved = None;
    shell.send(Event::Save);
    assert!(!shell.view().naming);
    assert_eq!(shell.saved, None, "nothing kept");

    // Changed: the preset updated.
    shell.send(Event::SetControl {
        control: Control::Pan,
        value: 30,
    });
    assert!(shell.view().loaded.unwrap().edited);
    shell.send(Event::Save);
    let loaded = shell.view().loaded.unwrap();
    assert_eq!((loaded.id, loaded.edited), (id, false));
    shell.send(Event::Open(Place::Presets));
    assert_eq!(shell.view().presets.unwrap().len(), 1, "updated, not added");
}
