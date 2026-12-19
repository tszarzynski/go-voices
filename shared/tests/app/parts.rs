//! Parts: splits, layers of parts, keys, octaves, mute and part settings.

use crate::shell::*;

#[test]
fn a_split_picks_for_the_lower_part_then_the_upper_one() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    split(&mut shell);
    shell.sent.clear();
    let view = shell.view();
    let zones = &view.layout.zones;
    assert_eq!(
        zones
            .iter()
            .map(|z| (z.keys.as_str(), z.editing))
            .collect::<Vec<_>>(),
        [("From C4", false), ("Up to B3", true)],
        "the lower part is next"
    );
    let lower = editing(&view);
    assert_eq!(lower.part, 1, "the part being edited");
    assert_eq!(lower.category, "Acoustic piano");

    // A pick now changes the lower part only, written to part 2.
    shell.sent.clear();
    shell.send(Event::Open(Place::All));
    let bass = shell.id_of("88StageGrand");
    shell.send(Event::Select(bass));
    // Its sound first; the copy's settings (its effect, Effect 1 as its
    // original's) after.
    assert!(
        shell.sent[0]
            .1
            .starts_with(&go_keys::part_patch(2, &patch("88StageGrand")))
    );
    let view = shell.view();
    let lower = editing(&view);
    assert_eq!(
        (
            lower.sound.as_deref().unwrap_or_default(),
            lower.keys.as_str()
        ),
        ("88StageGrand", "Up to B3")
    );
    let upper = zone_for(&mut shell, "JUNO Piano 1");
    assert_eq!(upper.keys, "From C4");

    // Part 1 again: a program change on the channel, and part 1.
    shell.sent.clear();
    shell.send(Event::EditPart(0));
    let grand = shell.id_of("88StgGrand 2");
    shell.send(Event::Select(grand));
    let mut expected = patch("88StgGrand 2").select_bytes(1);
    expected.extend(go_keys::part_patch(1, &patch("88StgGrand 2")));
    shell.assert_sent(expected);
}

#[test]
fn each_part_s_keys_move_on_their_own_and_octave_resends_them() {
    let mut shell = Shell::connected();
    split(&mut shell);
    shell.sent.clear();

    // The lower part up to F#3: only its zone is written.
    shell.send(Event::SetKeys {
        part: 1,
        low: 0,
        high: 54,
    });
    shell.send(Event::SetControl {
        control: Control::Octave,
        value: -1,
    }); // the lower part, being edited
    let mut keys = go_keys::zone(
        1,
        Zone {
            low: 60,
            ..Zone::FULL
        },
    );
    keys.extend(go_keys::zone(
        2,
        Zone {
            high: 54,
            ..Zone::FULL
        },
    ));
    assert_eq!(
        shell.sent,
        [
            ("go".to_string(), keys),
            (
                "go".to_string(),
                go_keys::setting(Scope::Part(2), Control::Octave, -1)
            ),
        ]
    );
    let view = shell.view();
    assert_eq!(editing(&view).keys, "Up to F#3");
    assert_eq!(octave(&mut shell), "−1");
    assert_eq!(view.layout.zones[0].keys, "From C4");

    // The upper part down to C3: layered with the lower one from C3 to
    // F#3; the lower part stays as it was.
    shell.send(Event::SetKeys {
        part: 0,
        low: 48,
        high: 127,
    });
    let zones = shell.view().layout.zones;
    assert_eq!((zones[0].low, zones[1].high), (48, 54));
    assert_eq!(zones[0].keys, "From C3");

    // The keyboard's lowest key takes in every key below.
    shell.send(Event::SetKeys {
        part: 0,
        low: 36,
        high: 127,
    });
    assert_eq!(shell.view().layout.zones[0].keys, "All keys");
}

#[test]
fn a_keyboard_that_connects_gets_the_split() {
    let mut shell = Shell::with_settings(None);
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    split(&mut shell);
    assert_eq!(shell.sent, [], "nothing connected");

    shell.connect_keyboard();
    let bytes = &shell.sent[0].1;
    assert!(bytes.starts_with(&on_connect(go_keys::part_patch(1, &patch("JUNO Piano 1")))));
    let mut keys = split_zones(60);
    keys.extend(off_from(3));
    assert!(contains(bytes, &keys));
}

#[test]
fn the_split_survives_a_relaunch() {
    let mut shell = Shell::with_settings(None);
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    split(&mut shell);
    let grand = shell.id_of("88StageGrand");
    shell.send(Event::Select(grand));
    shell.send(Event::SetKeys {
        part: 1,
        low: 0,
        high: 47,
    });
    shell.send(Event::SetControl {
        control: Control::Octave,
        value: 1,
    });
    let saved = shell.saved.clone().unwrap();

    let mut relaunched = Shell::with_settings(Some(saved));
    let lower = zone_for(&mut relaunched, "88StageGrand");
    assert_eq!(lower.keys, "Up to B2");
    assert_eq!(octave(&mut relaunched), "+1");
    let upper = zone_for(&mut relaunched, "JUNO Piano 1");
    assert_eq!(upper.keys, "From C4", "its own keys, as they were");
    assert_eq!(octave(&mut relaunched), "0");
}

#[test]
fn octave_shifts_one_sound_too_and_stays_through_a_split() {
    let mut shell = Shell::connected();
    shell.sent.clear();
    shell.send(Event::ToggleEditor);
    shell.send(Event::SetControl {
        control: Control::Octave,
        value: -1,
    });
    shell.assert_sent(go_keys::setting(Scope::Part(1), Control::Octave, -1));
    assert_eq!(shell.view().layout.zones[0].octave, -1);
    assert_eq!(octave(&mut shell), "−1");

    // Splitting keeps it on the part.
    split(&mut shell);
    let upper = Zone {
        low: 60,
        octave: -1,
        ..Zone::FULL
    };
    let split = shell.sent.last().unwrap().1.clone();
    assert!(contains(&split, &go_keys::zone(1, upper)), "{split:02X?}");
    let zones = shell.view().layout.zones;
    // The copy takes it too.
    assert_eq!((zones[0].octave, zones[1].octave), (-1, -1));
}

#[test]
fn a_setting_is_sent_to_the_part_being_edited_and_kept_with_new_sounds() {
    let mut shell = Shell::connected();
    shell.sent.clear();
    shell.send(Event::ToggleEditor);
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 80,
    });
    shell.assert_sent(go_keys::setting(Scope::Part(1), Control::Level, 80));
    let editor = shell.view().editor.unwrap();
    assert_eq!(editor.groups[0].title, "Level & pan");
    let level = &editor.groups[0].controls[0];
    assert_eq!((level.text.as_str(), level.edited), ("80", true));

    // A new sound: its program change, then the level again.
    shell.sent.clear();
    shell.send(Event::Open(Place::All));
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    let mut expected = JUNO_PIANO_ON_1.to_vec();
    expected.extend(go_keys::setting(Scope::Part(1), Control::Level, 80));
    shell.assert_sent(expected);
}

#[test]
fn each_part_has_its_own_settings() {
    let mut shell = Shell::connected();
    split(&mut shell); // editing the lower part
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::Pan,
        value: 44,
    });
    shell.send(Event::SetControl {
        control: Control::Mono,
        value: 0,
    });
    assert_eq!(
        shell.sent,
        [
            (
                "go".to_string(),
                go_keys::setting(Scope::Part(2), Control::Pan, 44)
            ),
            (
                "go".to_string(),
                go_keys::setting(Scope::Part(2), Control::Mono, 0)
            ),
        ]
    );
    shell.send(Event::ToggleEditor);
    let editor = shell.view().editor.unwrap();
    assert!(editor.title.starts_with("Part · Part 2"));
    assert_eq!(editor.groups[0].controls[1].text, "L20");

    shell.send(Event::EditPart(0));
    let editor = shell.view().editor.unwrap();
    assert_eq!(editor.groups[0].controls[1].text, "C", "part 1's own");
    assert!(!editor.edited);
}

#[test]
fn reset_puts_the_part_back() {
    let mut shell = Shell::connected();
    shell.send(Event::SetControl {
        control: Control::ReverbSend,
        value: 20,
    });
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 90,
    });
    shell.sent.clear();

    shell.send(Event::ResetControl(Control::Level));
    shell.send(Event::ResetEditor);
    assert_eq!(
        shell.sent,
        [
            (
                "go".to_string(),
                go_keys::setting(Scope::Part(1), Control::Level, 100)
            ),
            (
                "go".to_string(),
                go_keys::setting(Scope::Part(1), Control::ReverbSend, 50)
            ),
        ],
        "back to the keyboard's own: part 1's reverb is 50"
    );
    shell.send(Event::ToggleEditor);
    assert!(!shell.view().editor.unwrap().edited);
}

#[test]
fn each_part_resets_to_its_own_reverb() {
    let mut shell = Shell::connected();
    split(&mut shell); // editing part 2
    shell.send(Event::ToggleEditor);
    let reverb = |shell: &mut Shell, part| {
        find_control(
            effect_settings(shell, EffectBlock::Part(part)),
            Setting::Part(Control::ReverbSend),
        )
    };
    // Copied from part 1 (50): a change from part 2's own (60).
    assert_eq!(reverb(&mut shell, 1).value, 50);
    assert!(reverb(&mut shell, 1).edited);
    shell.send(Event::SetControl {
        control: Control::ReverbSend,
        value: 0,
    });
    shell.sent.clear();
    shell.send(Event::ResetControl(Control::ReverbSend));
    shell.assert_sent(go_keys::setting(Scope::Part(2), Control::ReverbSend, 60));
    assert_eq!(reverb(&mut shell, 0).value, 50, "part 1's own");
}

#[test]
fn a_muted_part_stays_muted_after_a_relaunch() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 70,
    });
    shell.send(Event::MutePart(0));
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    assert!(relaunched.view().layout.zones[0].muted);
    // Silent on the keyboard; its level kept for when it's unmuted.
    relaunched.connect_keyboard();
    let sent: Vec<u8> = relaunched
        .sent
        .iter()
        .flat_map(|(_, b)| b.clone())
        .collect();
    assert!(sets(
        &sent,
        &go_keys::setting(Scope::Part(1), Control::Level, 0)
    ));
    relaunched.send(Event::MutePart(0));
    assert!(relaunched.sent.last().is_some_and(|(_, bytes)| sets(
        bytes,
        &go_keys::setting(Scope::Part(1), Control::Level, 70)
    )));
}

#[test]
fn a_part_added_layers_on_every_key_and_leaves_the_others_as_they_are() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 90,
    });
    shell.sent.clear();

    // The new part 2 plays every key, over part 1, with the same sound and
    // settings (its effect, Effect 1, and reverb send, 50, too, though part
    // 2's own are Effect 2 and 60), and is edited next; part 1 keeps its
    // keys. Effect 1, left to the sound, still takes part 1's.
    shell.send(Event::AddPart);
    let mut expected = go_keys::part_patch(2, &patch("JUNO Piano 1"));
    let mut settings = Control::part_controls()
        .filter(|&control| control != Control::Octave)
        .map(|control| (control, control.default(Scope::Part(2))))
        .collect::<Edits>();
    settings.insert(Control::Level, 90);
    settings.insert(Control::Effect, 0);
    settings.insert(Control::ReverbSend, 50);
    expected.extend(go_keys::settings(Scope::Part(2), &settings));
    expected.extend(go_keys::effect_source(Unit::One, 1));
    // Effect 2: no part through it.
    expected.extend(go_keys::effect_thru(Unit::Two));
    expected.extend(go_keys::zone(1, Zone::FULL));
    expected.extend(go_keys::zone(2, Zone::FULL));
    shell.assert_sent(expected);
    let layout = shell.view().layout;
    assert_eq!(
        layout
            .zones
            .iter()
            .map(|z| (z.part, z.keys.as_str(), z.editing))
            .collect::<Vec<_>>(),
        [(0, "All keys", false), (1, "All keys", true)]
    );

    // Up to seven (Loop Mix takes part 8 on), then no more.
    for _ in 0..5 {
        shell.send(Event::AddPart);
    }
    assert!(!shell.view().layout.can_add);
    assert!(sent_contains(&shell, &go_keys::zone(7, Zone::FULL)));
    shell.sent.clear();
    shell.send(Event::AddPart);
    assert_eq!(shell.view().layout.zones.len(), 7);

    // Part 2 taken away: parts 3 to 7 move down one, written again.
    shell.send(Event::RemovePart(1));
    let zones = shell.view().layout.zones;
    assert_eq!(zones.len(), 6);
    assert_eq!((zones[0].low, zones[0].high), (0, 127));
    assert!(contains(
        &shell.sent[0].1,
        &go_keys::part_patch(6, &patch("JUNO Piano 1"))
    ));
    assert!(shell.sent[0].1.ends_with(&off_from(7)));
}

#[test]
fn a_temperament_tunes_the_part_in_its_key() {
    let mut shell = Shell::connected();
    shell.send(Event::ToggleEditor);
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::Temperament,
        value: 1,
    });
    shell.send(Event::SetControl {
        control: Control::TuningKey,
        value: 2,
    });
    let in_d = Edits::from([(Control::Temperament, 1), (Control::TuningKey, 2)]);
    assert_eq!(
        shell.sent,
        [
            (
                "go".to_string(),
                go_keys::settings(Scope::Part(1), &Edits::from([(Control::Temperament, 1)]))
            ),
            ("go".to_string(), go_keys::settings(Scope::Part(1), &in_d)),
        ]
    );
    let groups = shell.view().editor.unwrap().groups;
    let tune = groups.iter().find(|group| group.title == "Tune").unwrap();
    assert_eq!(tune.title, "Tune");
    let texts: Vec<&str> = tune.controls.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(
        texts,
        ["Just", "D", "0", "0", "2", "From sound", "From sound"]
    );

    // Back to equal: every note's offset goes back to 0.
    shell.sent.clear();
    shell.send(Event::ResetControl(Control::Temperament));
    shell.assert_sent(go_keys::settings(
        Scope::Part(1),
        &Edits::from([(Control::Temperament, 0), (Control::TuningKey, 2)]),
    ));
}

#[test]
fn a_part_setting_kept_as_the_keyboard_s_is_dropped() {
    let settings = Settings::from_json(
        r#"{"system_edits":[{"control":"Level","value":80},{"control":"ReverbLevel","value":90}]}"#,
    );
    let mut shell = Shell::with_settings(settings);
    shell.connect_keyboard(); // would panic writing Level to the keyboard
    shell.send(Event::ToggleEditor);
    let editor = shell.view().editor.unwrap();
    assert_eq!(editor.groups[0].controls[0].text, "100");
    let level = effect_text(&mut shell, EffectBlock::Reverb, Control::ReverbLevel);
    assert_eq!(level, "90");
}

#[test]
fn removing_an_earlier_part_keeps_editing_the_same_one() {
    let mut shell = Shell::with_settings(None);
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::AddPart); // part 2, edited
    let grand = shell.id_of("88StageGrand");
    shell.send(Event::Select(grand));
    shell.send(Event::AddPart); // part 3, edited
    shell.send(Event::EditPart(1));
    shell.send(Event::RemovePart(0));
    let zones = shell.view().layout.zones;
    let editing = zones.iter().find(|z| z.editing).unwrap();
    assert_eq!(editing.sound.as_deref(), Some("88StageGrand"));
    assert_eq!(editing.part, 0, "now part 1");
}

#[test]
fn a_part_added_to_a_split_leaves_the_split_alone() {
    let mut shell = Shell::with_settings(None);
    split(&mut shell);
    let before: Vec<(u8, u8)> = shell
        .view()
        .layout
        .zones
        .iter()
        .map(|z| (z.low, z.high))
        .collect();
    shell.send(Event::AddPart);
    let after: Vec<(u8, u8)> = shell
        .view()
        .layout
        .zones
        .iter()
        .map(|z| (z.low, z.high))
        .collect();
    assert_eq!(after[..2], before[..]);
    assert_eq!(after[2], (0, 127));
}

#[test]
fn the_only_part_can_t_be_removed() {
    let mut shell = Shell::with_settings(None);
    assert!(!shell.view().layout.zones[0].removable);
    shell.send(Event::AddPart);
    let zones = shell.view().layout.zones;
    assert!(zones.iter().all(|zone| zone.removable));
}

#[test]
fn open_editor_opens_it_on_a_part_whether_it_was_open_or_not() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::AddPart);
    shell.send(Event::OpenEditor(0));
    assert!(shell.view().editor.is_some());
    assert_eq!(editing(&shell.view()).part, 0);
    shell.send(Event::OpenEditor(1));
    assert!(shell.view().editor.is_some(), "still open");
    assert_eq!(editing(&shell.view()).part, 1);
}

#[test]
fn a_layer_s_keys_move_as_one_write() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyHigh,
        value: 59,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyLow,
        value: 48,
    });

    // Moved up an octave: both ends in one write, the low end past the
    // old high one.
    shell.sent.clear();
    shell.send(Event::SetLayerKeys { low: 60, high: 71 });
    shell.assert_sent(go_keys::sound_bytes(
        1,
        &BTreeMap::from([((0, 6), 60), ((0, 7), 71)]),
    ));
    assert_eq!(layers(&shell).cards[0].detail, "C4–B4");

    // Ends given the wrong way round are put in order; at the keyboard's
    // ends, every key past them.
    shell.send(Event::SetLayerKeys { low: 96, high: 36 });
    assert_eq!(layers(&shell).cards[0].detail, "All keys");
}

#[test]
fn a_muted_part_stays_silent_until_unmuted_and_keeps_its_level() {
    let mut shell = Shell::connected();
    let level = |value| go_keys::setting(Scope::Part(1), Control::Level, value);

    shell.sent.clear();
    shell.send(Event::MutePart(0));
    assert!(shell.view().layout.zones[0].muted);
    shell.assert_sent(level(0));

    // Its level changes, but the keyboard isn't told while it's muted.
    shell.sent.clear();
    shell.send(Event::ToggleEditor);
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 80,
    });
    assert_eq!(shell.sent, []);

    // A new sound, then 0 again: the level the part has, written to the
    // same place, is replaced while it waits its turn.
    shell.send(Event::Open(Place::All));
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    let mut expected = JUNO_PIANO_ON_1.to_vec();
    expected.extend(level(0));
    shell.assert_sent(expected);

    // Unmuted, it's back at its level.
    shell.sent.clear();
    shell.send(Event::MutePart(0));
    assert!(!shell.view().layout.zones[0].muted);
    shell.assert_sent(level(80));
}

#[test]
fn a_muted_part_stays_muted_when_the_keyboard_reconnects() {
    let mut shell = Shell::connected();
    shell.send(Event::MutePart(0));
    shell.sent.clear();
    shell.reconnect_keyboard();
    let level = go_keys::setting(Scope::Part(1), Control::Level, 0);
    assert!(
        shell
            .sent
            .iter()
            .any(|(_, bytes)| bytes.windows(level.len()).any(|window| window == level))
    );
}

/// The part being edited's setting, as the Part tab shows it.
fn part_text(shell: &mut Shell, part: u8, control: Control) -> String {
    shell.send(Event::OpenEditor(part));
    shell.send(Event::ShowTab(Tab::Part));
    find_control(shell.view().editor.unwrap().groups, Setting::Part(control)).text
}

#[test]
fn a_part_s_settings_copy_to_another_and_nothing_else() {
    // JUNO Piano 1 above (part 1), 88StageGrand below (part 2), its sound
    // read and a layer of it changed.
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    split(&mut shell);
    shell.send(Event::Select(shell.id_of("88StageGrand")));
    shell.send(Event::OpenEditor(1));
    shell.send(Event::ShowTab(Tab::Layers));
    shell.receive(sound_replies(2));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Pitch,
        value: 10,
    });
    let grand = shell.view().layout.zones[1].clone();

    shell.send(Event::EditPart(0));
    for (control, value) in [
        (Control::Level, 80),
        (Control::Cutoff, 10),
        (Control::AnalogFeel, 40),
    ] {
        shell.send(Event::SetControl { control, value });
    }
    shell.sent.clear();
    shell.send(Event::CopyPartSettings { from: 0, to: 1 });

    // Written to part 2 as they are: no sound again, as none goes back to
    // From sound.
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    for setting in [
        go_keys::setting(Scope::Part(2), Control::Level, 80),
        go_keys::setting(Scope::Part(2), Control::Cutoff, 10),
        // Part 1's own reverb send, not part 2's.
        go_keys::setting(Scope::Part(2), Control::ReverbSend, 50),
    ] {
        assert!(sets(&sent, &setting), "{setting:02X?}");
    }
    assert!(!contains(
        &sent,
        &go_keys::part_patch(2, &patch("88StageGrand"))
    ));
    assert!(shell.saved.is_some(), "kept");

    // Its sound, keys and layers as they were.
    let view = shell.view();
    let after = &view.layout.zones[1];
    assert_eq!(
        (&after.sound, after.low, after.high),
        (&grand.sound, grand.low, grand.high)
    );
    assert_eq!(part_text(&mut shell, 1, Control::Level), "80");
    assert_eq!(part_text(&mut shell, 1, Control::AnalogFeel), "40");
    let reverb = effect_text(&mut shell, EffectBlock::Part(1), Control::ReverbSend);
    assert_eq!(reverb, "50");
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(layers(&shell).cards.iter().any(|card| card.edited));

    // Back from a part at From sound: the sound is written again, as it's
    // made, its layer edits after it.
    shell.send(Event::OpenEditor(0));
    shell.send(Event::ResetControl(Control::AnalogFeel));
    shell.sent.clear();
    shell.send(Event::CopyPartSettings { from: 0, to: 1 });
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(contains(
        &sent,
        &go_keys::part_patch(2, &patch("88StageGrand"))
    ));
    assert_eq!(part_text(&mut shell, 1, Control::AnalogFeel), "From sound");

    // To itself, or to a part that isn't there: nothing.
    shell.sent.clear();
    shell.send(Event::CopyPartSettings { from: 1, to: 1 });
    shell.send(Event::CopyPartSettings { from: 0, to: 3 });
    assert_eq!(shell.sent, []);
}

fn keys_only(shell: &Shell) -> Vec<bool> {
    shell
        .view()
        .layout
        .zones
        .iter()
        .map(|zone| zone.midi_only)
        .collect()
}

#[test]
fn a_part_played_only_from_midi_leaves_the_keys_and_comes_back_to_its_own() {
    let mut shell = Shell::connected();
    split(&mut shell);
    shell.sent.clear();

    // Part 2 (below C4): its zone on over note 0 alone, so the keys never
    // reach it; MIDI on its channel still plays it.
    shell.send(Event::MidiOnlyPart(1));
    shell.assert_sent(
        [
            go_keys::zone(
                1,
                Zone {
                    low: 60,
                    ..Zone::FULL
                },
            ),
            go_keys::zone(
                2,
                Zone {
                    low: 0,
                    high: 0,
                    ..Zone::FULL
                },
            ),
        ]
        .concat(),
    );
    assert_eq!(keys_only(&shell), [false, true]);
    let zones = shell.view().layout.zones;
    assert_eq!((zones[1].low, zones[1].high), (0, 59), "its keys kept");
    assert!(!zones[0].can_midi_only, "the keys must play a part");

    // The last part the keys play stays theirs.
    shell.sent.clear();
    shell.send(Event::MidiOnlyPart(0));
    assert_eq!(shell.sent, []);
    assert_eq!(keys_only(&shell), [false, true]);

    // Kept, and back to its keys.
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    assert_eq!(keys_only(&relaunched), [false, true]);
    relaunched.connect_keyboard();
    relaunched.sent.clear();
    relaunched.send(Event::MidiOnlyPart(1));
    assert!(sent_contains(&relaunched, &split_zones(60)));
    assert_eq!(keys_only(&relaunched), [false, false]);
}

#[test]
fn a_part_added_or_a_layout_started_plays_from_the_keys() {
    let mut shell = Shell::connected();
    shell.send(Event::AddPart);
    shell.send(Event::MidiOnlyPart(1));
    shell.send(Event::AddPart);
    assert_eq!(keys_only(&shell), [false, true, false]);
    shell.send(Event::EditPart(1));
    one_part(&mut shell);
    assert_eq!(keys_only(&shell), [false]);
}

#[test]
fn removing_the_last_part_on_the_keys_gives_them_the_part_edited() {
    let mut shell = Shell::connected();
    shell.send(Event::AddPart);
    shell.send(Event::MidiOnlyPart(0));
    shell.send(Event::RemovePart(1));
    assert_eq!(keys_only(&shell), [false]);
}

#[test]
fn a_part_duplicates_whole_on_its_own_keys() {
    // 88StageGrand below (part 2), its sound read, a layer changed.
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    split(&mut shell);
    shell.send(Event::Select(shell.id_of("88StageGrand")));
    shell.send(Event::OpenEditor(1));
    shell.send(Event::ShowTab(Tab::Layers));
    shell.receive(sound_replies(2));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Pitch,
        value: 10,
    });
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 80,
    });
    shell.send(Event::MutePart(1));
    shell.send(Event::EditPart(0));
    shell.sent.clear();

    shell.send(Event::DuplicatePart(1));
    let zones = shell.view().layout.zones;
    assert_eq!(zones.len(), 3);
    let (grand, copy) = (&zones[1], &zones[2]);
    assert_eq!(
        (&copy.sound, copy.low, copy.high),
        (&grand.sound, grand.low, grand.high)
    );
    assert!(copy.editing, "edited next");
    assert!(!copy.muted, "heard");
    assert_eq!(part_text(&mut shell, 2, Control::Level), "80");
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(layers(&shell).cards.iter().any(|card| card.edited));
    // Its sound and settings written to part 3.
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(contains(
        &sent,
        &go_keys::part_patch(3, &patch("88StageGrand"))
    ));
    assert!(sets(
        &sent,
        &go_keys::setting(Scope::Part(3), Control::Level, 80)
    ));

    // No room: nothing.
    for _ in 0..4 {
        shell.send(Event::AddPart);
    }
    shell.sent.clear();
    shell.send(Event::DuplicatePart(0));
    shell.send(Event::DuplicatePart(9));
    assert_eq!(shell.view().layout.zones.len(), 7);
    assert_eq!(shell.sent, []);
}

#[test]
fn a_midi_only_part_s_copy_is_midi_only_too() {
    let mut shell = Shell::connected();
    shell.send(Event::AddPart);
    shell.send(Event::MidiOnlyPart(1));
    shell.send(Event::DuplicatePart(1));
    assert_eq!(keys_only(&shell), [false, true, true]);
}

#[test]
fn a_preset_of_fewer_parts_leaves_the_rest_silent_not_only_off_the_keys() {
    use crate::sim::{Keyboard, linear};
    let level = |keyboard: &Keyboard, part: u8| {
        keyboard
            .memory
            .get(&linear([0x10, 0x00, 0x20 + part - 1, 0x07]))
            .copied()
    };
    let on = |keyboard: &Keyboard, part: u8| {
        keyboard
            .memory
            .get(&linear([0x10, 0x00, 0x50 + part - 1, 0x01]))
            .copied()
    };
    let mut shell = editing_piano();
    split(&mut shell);
    shell.send(Event::SavePreset { name: "Two".into() });
    for _ in 0..3 {
        shell.send(Event::AddPart);
    }
    shell.send(Event::SavePreset {
        name: "Five".into(),
    });
    shell.send(Event::Open(Place::Presets));
    let two = shell.view().presets.unwrap()[0].id;

    shell.send(Event::RecallPreset(two));
    shell.pass_time();
    let keyboard = Keyboard::from_sent(&shell);
    for part in 3..=5 {
        assert_eq!(on(&keyboard, part), Some(0), "part {part} off the keys");
        assert_eq!(
            level(&keyboard, part),
            Some(0),
            "part {part} silent for MIDI"
        );
    }
    assert_eq!(
        level(&keyboard, 2),
        Some(100),
        "a part played keeps its level"
    );

    // Played again: its level back.
    shell.send(Event::AddPart);
    let keyboard = Keyboard::from_sent(&shell);
    assert_eq!(level(&keyboard, 3), Some(100));
    assert_eq!(on(&keyboard, 3), Some(1));
}

#[test]
fn a_part_that_moves_keeps_its_reverb_send() {
    // Part 2's own is 60, part 1's 50: moved to part 1, it stays at 60.
    let mut shell = editing_piano();
    shell.send(Event::AddPart);
    shell.send(Event::ResetControl(Control::ReverbSend));
    shell.send(Event::RemovePart(0));
    shell.send(Event::ToggleEditor);
    let send = find_control(
        effect_settings(&mut shell, EffectBlock::Part(0)),
        Setting::Part(Control::ReverbSend),
    );
    assert_eq!(send.value, 60);
    let saved = shell.saved.clone().unwrap();
    let edits = &saved.setup.parts[0].edits;
    assert!(
        edits
            .iter()
            .any(|e| e.control == Control::ReverbSend && e.value == 60),
        "kept as a change on part 1: {edits:?}"
    );
}

#[test]
fn a_part_past_the_last_edits_the_last() {
    let written = |pick: &dyn Fn(&mut Shell)| {
        let mut shell = Shell::connected();
        split(&mut shell);
        pick(&mut shell);
        shell.sent.clear();
        shell.send(Event::SetControl {
            control: Control::Level,
            value: 50,
        });
        shell.sent.clone()
    };
    let last = written(&|shell| shell.send(Event::EditPart(1)));
    assert_ne!(last, Vec::new());
    assert_eq!(written(&|shell| shell.send(Event::EditPart(9))), last);
    assert_eq!(
        written(&|shell| shell.send(Event::ShowEffectBlock(EffectBlock::Part(9)))),
        last
    );
}

#[test]
fn settings_copied_onto_another_effect_route_the_part_there() {
    // Part 1 through Effect 2, part 2 at the default, Effect 1.
    let start = || {
        let mut shell = Shell::connected();
        split(&mut shell);
        shell.send(Event::EditPart(0));
        shell.send(Event::SetControl {
            control: Control::Effect,
            value: 1,
        });
        shell.sent.clear();
        shell
    };
    let flat =
        |shell: &Shell| -> Vec<u8> { shell.sent.iter().flat_map(|(_, b)| b.clone()).collect() };
    // Routed back by hand: the setting, then the effects' sources.
    let mut by_hand = start();
    by_hand.send(Event::SetControl {
        control: Control::Effect,
        value: 0,
    });
    let setting = go_keys::setting(Scope::Part(1), Control::Effect, 0);
    let routing: Vec<u8> = flat(&by_hand)[setting.len()..].to_vec();
    assert_ne!(routing, Vec::<u8>::new());
    let mut copied = start();
    copied.send(Event::CopyPartSettings { from: 1, to: 0 });
    let sent = flat(&copied);
    assert!(sets(&sent, &setting));
    assert!(sets(&sent, &routing), "{routing:02X?} in {sent:02X?}");
}

#[test]
fn a_part_removed_while_its_sound_waits_is_sent_no_sound() {
    let mut shell = Shell::connected();
    split(&mut shell);
    shell.sounds_fast = true;
    shell.send(Event::EditPart(1));
    shell.send(Event::Next);
    // Held back by the pace.
    shell.send(Event::Next);
    shell.send(Event::RemovePart(1));
    shell.sent.clear();
    shell.pass_time();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    // Part 2's sound would be its patch at 18 00 20 00 (Patch Common).
    assert!(!contains(
        &sent,
        &[0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x18, 0x00, 0x20]
    ));
    assert_eq!(shell.view().layout.zones.len(), 1);
}

#[test]
fn a_sound_held_back_on_one_part_leaves_another_s_compare_alone() {
    // Part 2's new sound goes when the pace allows; part 1, compared
    // meanwhile, isn't written again.
    let mut shell = Shell::connected();
    split(&mut shell);
    shell.send(Event::EditPart(0));
    shell.send(Event::Next);
    shell.pass_time();
    shell.sounds_fast = true;
    shell.send(Event::EditPart(1));
    shell.send(Event::Next);
    shell.send(Event::Next);
    shell.send(Event::OpenEditor(0));
    shell.send(Event::SetControl {
        control: Control::Cutoff,
        value: 10,
    });
    shell.send(Event::Compare(true));
    assert!(shell.view().editor.unwrap().compare.held);
    shell.sent.clear();
    shell.pass_time();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(contains(&sent, &part_2_s_sound()), "part 2's sound goes");
    let part_1 = go_keys::setting(Scope::Part(1), Control::Cutoff, 0);
    assert!(!sets(&sent, &part_1), "part 1 not written again");
}

/// The start of any sound written to part 2: its address.
fn part_2_s_sound() -> Vec<u8> {
    go_keys::part_patch(2, &patch("JUNO Piano 1"))[..11].to_vec()
}

#[test]
fn a_part_removed_gives_its_keys_to_the_part_below_else_above() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::AddPart);
    shell.send(Event::AddPart);
    for (part, low, high) in [(0, 72, 127), (1, 60, 71), (2, 0, 59)] {
        shell.send(Event::SetKeys { part, low, high });
    }
    let ranges = |shell: &Shell| -> Vec<(u8, u8)> {
        let zones = shell.view().layout.zones;
        zones.iter().map(|z| (z.low, z.high)).collect()
    };

    // The middle one: the part below takes its keys.
    shell.send(Event::RemovePart(1));
    assert_eq!(ranges(&shell), [(72, 127), (0, 71)]);

    // The lowest: none below, so the part above does.
    shell.send(Event::RemovePart(1));
    assert_eq!(ranges(&shell), [(0, 127)]);
}

#[test]
fn a_part_playing_nothing_has_no_sound_for_the_shell_to_word() {
    // Before the settings load, no sound is picked: the lane and the
    // effects' block send none, never a placeholder the shell must know.
    let mut shell = Shell::start();
    assert_eq!(editing(&shell.view()).sound, None);
    shell.send(Event::ShowEffects(true));
    let effects = shell.view().effects_sheet.unwrap();
    assert_eq!(effects.parts[0].sound, None);

    // Once one is picked, its name.
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    assert_eq!(
        editing(&shell.view()).sound.as_deref(),
        Some("JUNO Piano 1")
    );
    shell.send(Event::ShowEffects(true));
    let effects = shell.view().effects_sheet.unwrap();
    assert_eq!(effects.parts[0].sound.as_deref(), Some("JUNO Piano 1"));
}
