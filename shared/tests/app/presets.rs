//! Presets: saving, recalling, stepping through them.

use std::sync::Arc;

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
    assert_eq!((loaded.id, loaded.edited), (id.clone(), false));

    // Something else entirely, then the preset again.
    one_part(&mut shell);
    shell.set(Control::Level, 100);
    shell.set(Control::Pan, 30);
    let preset = &shell.view().presets.unwrap()[0];
    assert!(preset.current && preset.edited, "still loaded, now changed");
    assert!(shell.view().loaded.unwrap().edited);
    shell.sent.clear();
    shell.send(Event::RecallPreset(id));
    shell.send(Event::Unsaved(Answer::Discard));

    let view = shell.view();
    assert_eq!(view.layout.zones.len(), 2);
    let mut sounds: Vec<&str> = view
        .layout
        .zones
        .iter()
        .map(|z| z.sound.as_deref().unwrap_or_default())
        .collect();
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
        id: mine(&id),
        name: "Sunday".into(),
    });
    let relaunched = Shell::with_settings(shell.saved.clone());
    let mut relaunched = relaunched;
    relaunched.send(Event::Open(Place::Group(PresetGroup::Yours)));
    assert_eq!(relaunched.view().presets.unwrap()[0].name, "Sunday");

    // Update: what's playing now replaces it.
    shell.send(Event::AddPart);
    shell.send(Event::UpdatePreset(mine(&id)));
    let preset = &shell.view().presets.unwrap()[0];
    assert!(preset.detail.starts_with("3 parts"), "{}", preset.detail);
    assert!(preset.current);

    shell.send(Event::DeletePreset(mine(&id)));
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
        id: mine(&id),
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
    shell.set(Control::ReverbType, 7);
    shell.set(Control::Tempo, 90);
    shell.send(Event::SavePreset { name: "A".into() });
    shell.set(Control::ReverbType, 0);
    shell.set(Control::Tempo, 120);
    shell.send(Event::SavePreset { name: "B".into() });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let presets = shell.view().presets.unwrap();
    let (a, b) = (presets[0].id.clone(), presets[1].id.clone());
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
    one_part(&mut shell);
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
    assert_eq!(presets[0].id.clone(), first);
    assert!(presets[0].current);
    shell.send(Event::Previous);
    assert!(shell.view().presets.unwrap()[1].current);
}

#[test]
fn save_updates_the_loaded_preset_and_save_new_adds_one() {
    let (mut shell, id) = with_a_preset();
    shell.set(Control::Pan, 30);
    shell.send(Event::UpdatePreset(mine(&id)));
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
    // Another deleted, the loaded one stays loaded.
    let other = shell
        .view()
        .presets
        .unwrap()
        .into_iter()
        .find(|preset| preset.id != loaded.id)
        .unwrap();
    shell.send(Event::DeletePreset(mine(&other.id)));
    assert_eq!(shell.view().loaded.unwrap().name, "Gig 2");
    shell.send(Event::DeletePreset(mine(&loaded.id)));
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
    shell.send(Event::Unsaved(Answer::Discard));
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
    split(&mut shell);
    shell.send(Event::SavePreset { name: "Gig".into() });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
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
    shell.set(Control::Pan, 30);
    assert!(shell.view().loaded.unwrap().edited);
    shell.send(Event::Save);
    let loaded = shell.view().loaded.unwrap();
    assert_eq!((loaded.id, loaded.edited), (id, false));
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    assert_eq!(shell.view().presets.unwrap().len(), 1, "updated, not added");
}

/// Every keyboard-wide setting at the keyboard's own, as a clean slate
/// writes them: not its playing preferences, which its menu sets.
fn keyboard_defaults() -> Vec<u8> {
    let defaults: Edits = Control::KEYBOARD_GROUPS
        .iter()
        .flat_map(|group| group.controls.iter().copied())
        .filter(|control| !control.is_preference())
        .map(|control| (control, control.default(Scope::Keyboard)))
        .collect();
    go_keys::settings(Scope::Keyboard, &defaults)
}

/// The one part a clean slate has, on part 1, written after `patch` (its
/// sound, if any): every setting at its own, every key, the rest off; then
/// the keyboard's settings.
fn clean_slate(patch: Vec<u8>, type_set: bool) -> Vec<u8> {
    let mut bytes = patch;
    bytes.extend(part_defaults(1, 1));
    // Effect 1 plays the sound's own, from part 1.
    bytes.extend(go_keys::effect_source(Unit::One, 1));
    // Effect 2: no part through it.
    bytes.extend(go_keys::effect_thru(Unit::Two));
    // The reverb and chorus their own: with the parts, once a type was set
    // since launch; else after them, as the last setup's may be on the
    // keyboard.
    if type_set {
        bytes.extend(go_keys::shared_sources(None, None));
    }
    bytes.extend(go_keys::zone(1, Zone::FULL));
    bytes.extend(off_from(2));
    if !type_set {
        bytes.extend(go_keys::shared_sources(None, None));
    }
    bytes.extend(keyboard_defaults());
    // Every effect the keyboard's own: Effect 1 and 2 the sounds', the
    // keyboard effect off.
    // (Effect 1's source again, merged with the one waiting.) None
    // listening to the pads.
    for unit in Unit::ALL {
        bytes.extend(go_keys::effect(unit, None));
        bytes.extend(go_keys::effect_channel(unit, None));
    }
    bytes
}

/// What New keeps as playing: one part, the first sound (88StageGrand,
/// 87·64·1), no edits.
fn fresh() -> Setup {
    Setup {
        parts: Vec::from([PartSetup {
            sound: Some("87.64.1".into()),
            ..PartSetup::default()
        }]),
        ..Setup::default()
    }
}

/// The first sound, as New writes it to part 1.
fn grand_on_1() -> Vec<u8> {
    go_keys::part_patch(1, &patch("88StageGrand"))
}

#[test]
fn new_starts_from_a_clean_slate() {
    let (mut shell, _) = with_a_preset();
    shell.set(Control::ReverbType, 7);
    shell.send(Event::MutePart(1));
    shell.send(Event::UpdatePreset(mine(&shell.view().loaded.unwrap().id)));
    let presets = shell.saved.clone().unwrap().presets;
    shell.sent.clear();
    shell.send(Event::NewPreset(None));

    let view = shell.view();
    assert!(!view.unsaved, "saved: nothing to ask");
    assert_eq!(view.loaded, None, "Not saved");
    let zones = &view.layout.zones;
    assert_eq!(zones.len(), 1);
    let zone = &zones[0];
    assert_eq!((zone.part, zone.low, zone.high), (0, 0, 127));
    assert_eq!(
        zone.sound.as_deref(),
        Some("88StageGrand"),
        "the first sound"
    );
    assert!(zone.editing && !zone.muted);
    let saved = shell.saved.clone().unwrap();
    assert_eq!(saved.setup, fresh(), "no settings or layers");
    assert_eq!(saved.loaded, None);
    assert_eq!(saved.presets, presets, "the presets as they were");
    // The first sound, then every setting at the keyboard's own.
    shell.assert_sent(clean_slate(grand_on_1(), true));
}

#[test]
fn new_with_a_sound_plays_it_on_every_key() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.sent.clear();
    shell.send(Event::NewPreset(Some(piano)));
    let view = shell.view();
    assert!(!view.unsaved, "a fresh start: nothing to ask");
    assert_eq!(view.loaded, None);
    let zones = &view.layout.zones;
    assert_eq!(zones.len(), 1);
    assert_eq!(
        (
            zones[0].sound.as_deref().unwrap_or_default(),
            zones[0].low,
            zones[0].high
        ),
        ("JUNO Piano 1", 0, 127)
    );
    let setup = shell.saved.clone().unwrap().setup;
    assert_eq!(setup.parts[0].sound.as_deref(), Some("87.64.4"));
    assert_eq!(
        Setup {
            parts: Vec::from([PartSetup {
                sound: Some("87.64.1".into()),
                ..setup.parts[0].clone()
            }]),
            ..setup
        },
        fresh(),
        "the clean slate, but for its sound"
    );
    shell.assert_sent(clean_slate(
        go_keys::part_patch(1, &patch("JUNO Piano 1")),
        false,
    ));
}

#[test]
fn new_asks_nothing_when_nothing_has_changed() {
    // A fresh start, with no sound picked: written at once.
    let mut shell = Shell::connected();
    shell.sent.clear();
    shell.send(Event::NewPreset(None));
    assert!(!shell.view().unsaved);
    shell.assert_sent(clean_slate(grand_on_1(), false));
    // New again, unchanged: nothing to ask either.
    shell.send(Event::NewPreset(None));
    assert!(!shell.view().unsaved);

    // A preset loaded, unchanged.
    let (mut shell, _) = with_a_preset();
    shell.send(Event::NewPreset(None));
    let view = shell.view();
    assert!(!view.unsaved);
    assert_eq!((view.loaded, view.layout.zones.len()), (None, 1));
}

/// A preset loaded, then its pan changed, then New asked for: nothing
/// sent yet.
fn edited_then_new() -> Shell {
    let (mut shell, _) = with_a_preset();
    shell.set(Control::Pan, 30);
    shell.sent.clear();
    shell.send(Event::NewPreset(None));
    assert!(shell.view().unsaved, "asked");
    assert_eq!(shell.sent, [], "nothing yet");
    shell
}

#[test]
fn new_on_an_edited_preset_asks_first() {
    // Cancel: everything as it was.
    let mut shell = edited_then_new();
    let saved = shell.saved.clone();
    shell.send(Event::Unsaved(Answer::Cancel));
    let view = shell.view();
    assert!(!view.unsaved);
    assert_eq!(view.layout.zones.len(), 2);
    assert!(view.loaded.unwrap().edited, "still changed");
    assert_eq!((shell.sent.len(), &shell.saved), (0, &saved));

    // Don't Save: the clean slate, the preset as it was.
    shell.send(Event::NewPreset(None));
    shell.send(Event::Unsaved(Answer::Discard));
    let view = shell.view();
    assert!(!view.unsaved);
    assert_eq!((view.loaded, view.layout.zones.len()), (None, 1));
    assert_eq!(
        shell.saved.clone().unwrap().presets,
        saved.unwrap().presets,
        "not updated"
    );
    assert_ne!(shell.sent, []);

    // Save: the preset updated, then the clean slate.
    let mut shell = edited_then_new();
    shell.send(Event::Unsaved(Answer::Save));
    let view = shell.view();
    assert!(!view.unsaved && !view.naming);
    assert_eq!((view.loaded, view.layout.zones.len()), (None, 1));
    let saved = shell.saved.clone().unwrap();
    assert_eq!(saved.setup, fresh());
    let pan = saved.presets[0]
        .setup
        .parts
        .iter()
        .flat_map(|part| &part.edits)
        .any(|edit| edit.control == Control::Pan && edit.value == 30);
    assert!(pan, "the preset has the change");
    assert_eq!(saved.presets.len(), 1);
}

#[test]
fn new_on_an_unsaved_setup_saves_it_under_a_name_first() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    let grand = shell.id_of("88StageGrand");
    shell.send(Event::Select(piano));
    shell.send(Event::NewPreset(Some(grand)));
    let view = shell.view();
    assert!(view.unsaved && view.loaded.is_none(), "asked to save it");

    // Save: a name asked for, then the new one.
    shell.send(Event::Unsaved(Answer::Save));
    let view = shell.view();
    assert!(view.naming && !view.unsaved, "naming, not asking");
    assert_eq!(
        view.layout.zones[0].sound.as_deref(),
        Some("JUNO Piano 1"),
        "not yet"
    );
    shell.send(Event::SavePreset {
        name: "Mine".into(),
    });
    let view = shell.view();
    assert!(!view.naming && !view.unsaved);
    assert_eq!(view.loaded, None);
    assert_eq!(view.layout.zones[0].sound.as_deref(), Some("88StageGrand"));
    let presets = shell.saved.clone().unwrap().presets;
    assert_eq!(presets.len(), 1);
    assert_eq!(presets[0].name, "Mine");
    assert_eq!(
        presets[0].setup.parts[0].sound.as_deref(),
        Some("87.64.4"),
        "with the piano"
    );

    // The name let go: New is let go too.
    shell.send(Event::Select(piano));
    shell.send(Event::NewPreset(None));
    shell.send(Event::Unsaved(Answer::Save));
    shell.send(Event::NamePreset(false));
    let view = shell.view();
    assert!(!view.naming && !view.unsaved);
    assert_eq!(
        view.layout.zones[0].sound.as_deref(),
        Some("JUNO Piano 1"),
        "still"
    );
    assert_eq!(shell.saved.clone().unwrap().presets.len(), 1);
    // A later save is only a save.
    shell.send(Event::SavePreset {
        name: "Grand".into(),
    });
    assert_eq!(shell.view().loaded.unwrap().name, "Grand");
}

#[test]
fn recalling_another_preset_asks_first() {
    let (mut shell, id) = with_a_preset();
    one_part(&mut shell);
    shell.send(Event::SavePreset {
        name: "Solo".into(),
    });
    shell.set(Control::Pan, 30);
    shell.sent.clear();
    shell.send(Event::RecallPreset(id.clone()));
    assert!(shell.view().unsaved);
    assert_eq!(shell.sent, []);
    shell.send(Event::Unsaved(Answer::Cancel));

    // Stepping through them, too.
    shell.send(Event::Next);
    assert!(shell.view().unsaved);
    shell.send(Event::Unsaved(Answer::Discard));
    let view = shell.view();
    let loaded = view.loaded.unwrap();
    assert_eq!((loaded.id, loaded.edited), (id, false));
    assert_eq!(view.layout.zones.len(), 2);
    assert_ne!(shell.sent, []);
}

#[test]
fn revert_goes_back_to_the_preset_as_saved() {
    let (mut shell, id) = with_a_preset();
    let saved = shell.saved.clone().unwrap();
    one_part(&mut shell);
    shell.sent.clear();
    shell.send(Event::Revert);
    let view = shell.view();
    assert!(!view.unsaved, "not asked: discarding is the point");
    let loaded = view.loaded.unwrap();
    assert_eq!((loaded.id, loaded.edited), (id, false));
    assert_eq!(view.layout.zones.len(), 2);
    assert_eq!(shell.saved.clone().unwrap().setup, saved.setup);
    let bytes = &shell.sent[0].1;
    for expected in [
        go_keys::part_patch(1, &patch("JUNO Piano 1")),
        go_keys::part_patch(2, &patch("88StageGrand")),
    ] {
        assert!(contains(bytes, &expected), "{expected:02X?}");
    }

    // Unchanged, or nothing loaded: nothing to go back to.
    shell.sent.clear();
    shell.send(Event::Revert);
    assert_eq!(shell.sent, []);
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.sent.clear();
    shell.send(Event::Revert);
    assert_eq!(shell.sent, []);
    assert_eq!(
        shell.view().layout.zones[0].sound.as_deref(),
        Some("JUNO Piano 1")
    );
}

#[test]
fn a_preset_after_one_with_sound_s_chorus_takes_its_own_again() {
    // A: the chorus left to the first part's sound; B: the keyboard's own.
    let mut shell = Shell::connected();
    shell.set(Control::ChorusType, 2);
    shell.send(Event::SavePreset { name: "A".into() });
    shell.set(Control::ChorusType, 0);
    shell.send(Event::SavePreset { name: "B".into() });
    // A relaunch: no type set since, only recalled.
    let mut shell = Shell::with_settings(shell.saved.clone());
    shell.connect_keyboard();
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let presets = shell.view().presets.unwrap();
    let (a, b) = (presets[0].id.clone(), presets[1].id.clone());
    shell.send(Event::RecallPreset(a));
    shell.sent.clear();
    shell.send(Event::RecallPreset(b));
    assert!(sent_contains(&shell, &go_keys::shared_sources(None, None)));
}

#[test]
fn a_preset_holding_part_of_a_value_stays_unchanged_once_made_whole() {
    let mut shell = layers_read();
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    shell.send(Event::SavePreset {
        name: "Wave".into(),
    });
    // As saved before values were kept whole: only the changed byte.
    let mut saved = shell.saved.clone().unwrap();
    for setup in [
        &mut saved.setup,
        &mut Arc::make_mut(&mut saved.presets)[0].setup,
    ] {
        setup.parts[0]
            .layers
            .retain(|edit| (edit.block, edit.index) == (1, 0x2F));
    }
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();
    relaunched.receive(sound_replies(1));
    let loaded = relaunched.view().loaded.unwrap();
    assert!(!loaded.edited, "made whole, not changed");
    // Kept whole in the preset too.
    let preset = &relaunched.saved.clone().unwrap().presets[0];
    assert_eq!(preset.setup.parts[0].layers.len(), 4);
}

#[test]
fn a_preset_kept_by_an_older_build_isn_t_changed_by_loading() {
    let (shell, id) = with_a_preset();
    let mut saved = shell.saved.unwrap();
    // An older build kept a setting at its default, which this one leaves
    // out.
    for setup in [
        &mut saved.setup,
        &mut Arc::make_mut(&mut saved.presets)[0].setup,
    ] {
        setup.parts[0].edits.push(shared::part::Edit {
            control: Control::Pan,
            value: 64,
        });
    }
    let mut relaunched = Shell::with_settings(Some(saved));
    assert!(!relaunched.view().loaded.unwrap().edited, "at launch");
    one_part(&mut relaunched);
    relaunched.send(Event::Revert);
    let loaded = relaunched.view().loaded.unwrap();
    assert_eq!((loaded.id, loaded.edited), (id, false), "recalled");
}

#[test]
fn new_with_a_sound_then_new_again_asks_nothing() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::NewPreset(Some(piano)));
    shell.send(Event::NewPreset(None));
    assert!(!shell.view().unsaved, "nothing changed since New");
    assert_eq!(
        shell.view().layout.zones[0].sound.as_deref(),
        Some("88StageGrand")
    );
}

#[test]
fn saving_before_a_preset_gone_meanwhile_still_keeps_the_save() {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    // A preset no longer there: asked about the changes first.
    shell.send(Event::RecallPreset(PresetId::Mine(Uuid::default())));
    shell.send(Event::Unsaved(Answer::Save));
    shell.saved = None;
    shell.send(Event::SavePreset {
        name: "Mine".into(),
    });
    let saved = shell.saved.clone().expect("kept");
    assert_eq!(saved.presets[0].name, "Mine");
    assert!(!shell.view().loaded.unwrap().edited);
}

#[test]
fn presets_kept_without_ids_get_their_own() {
    let (mut shell, _) = with_a_preset();
    shell.send(Event::SavePreset { name: "Two".into() });
    let mut saved = shell.saved.clone().unwrap();
    // Both by the same.
    let same = saved.presets[0].id.clone();
    for preset in Arc::make_mut(&mut saved.presets) {
        preset.id = same.clone();
    }
    saved.loaded = None;
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let presets = relaunched.view().presets.unwrap();
    assert_ne!(presets[0].id.clone(), presets[1].id.clone());
    relaunched.send(Event::DeletePreset(mine(&presets[0].id)));
    let left = relaunched.view().presets.unwrap();
    assert_eq!(left.len(), 1, "only the one deleted");
    assert_eq!(left[0].name, "Two");
}

#[test]
fn a_preset_saved_while_settings_load_is_kept() {
    let (kept, _) = with_a_preset();
    let stored = kept.saved.unwrap();
    let mut shell = Shell::start();
    shell.send(Event::SavePreset {
        name: "Early".into(),
    });
    let mut load = shell.load.take().unwrap();
    let effects = shell
        .core
        .resolve(&mut load, StoredSettings(Some(stored.to_json())))
        .unwrap();
    shell.handle(effects);
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let names: Vec<String> = shell
        .view()
        .presets
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(names, ["Gig", "Early"]);
    let saved = shell.saved.clone().expect("kept");
    assert_eq!(saved.presets.len(), 2);
    assert_ne!(saved.presets[0].id.clone(), saved.presets[1].id.clone());
}

#[test]
fn a_split_from_a_soloed_part_gives_the_new_part_no_solo_or_mute() {
    let mut shell = Shell::connected();
    shell.send(Event::MutePart(0));
    shell.send(Event::SoloPart(0));
    split(&mut shell);
    let zones = shell.view().layout.zones;
    assert_eq!(zones.len(), 2);
    let flags: Vec<(bool, bool)> = zones.iter().map(|z| (z.muted, z.soloed)).collect();
    // The soloed part plays, shown unmuted; the new one neither.
    assert_eq!(flags.iter().filter(|(_, soloed)| *soloed).count(), 1);
    assert!(flags.iter().all(|(muted, _)| !muted));
}

#[test]
fn next_and_previous_step_through_the_presets_listed() {
    let (mut shell, _) = with_a_preset();
    shell.send(Event::SavePreset {
        name: "Gig 2".into(),
    });
    shell.send(Event::SavePreset {
        name: "Gig 3".into(),
    });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let presets = shell.view().presets.unwrap();
    let ids: Vec<PresetId> = presets.iter().map(|preset| preset.id.clone()).collect();
    assert_eq!(ids.len(), 3);
    shell.send(Event::RecallPreset(ids[1].clone()));
    let loaded = |shell: &Shell| shell.view().loaded.unwrap().id;
    shell.send(Event::Next);
    assert_eq!(loaded(&shell), ids[2]);
    shell.send(Event::Previous);
    shell.send(Event::Previous);
    assert_eq!(loaded(&shell), ids[0]);
}

#[test]
fn an_app_s_preset_made_whole_by_a_read_isn_t_edited() {
    // 80s Ballad EP keeps part of a layer's value of several bytes: the
    // keyboard's read makes it whole, no change of the person's (D-76).
    let mut shell = Shell::connected();
    shell.send(Event::RecallPreset(app_preset("80s-ballad-ep").unwrap()));
    let parts = u8::try_from(shell.view().layout.zones.len()).unwrap();
    for part in 1..=parts {
        shell.receive(sound_replies(part));
    }
    let loaded = shell.view().loaded.unwrap();
    assert_eq!(loaded.id, app_preset("80s-ballad-ep").unwrap());
    assert!(!loaded.edited, "made whole, not changed");
    // Nothing of the app's kept.
    assert_eq!(shell.saved.clone().unwrap().presets.len(), 0);
}

#[test]
fn a_preset_saved_after_a_relaunch_from_the_same_seed_has_an_id_of_its_own() {
    // Each test launch starts from the same seed: the first UUID made
    // again is already in use, so another is drawn.
    let (shell, first) = with_a_preset();
    let mut relaunched = Shell::with_settings(shell.saved);
    relaunched.send(Event::SavePreset {
        name: "Second".into(),
    });
    let ids: Vec<PresetId> = relaunched.yours().into_iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0], first);
    assert_ne!(ids[1], first);
}
