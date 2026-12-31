//! A drum kit read from the keyboard for the Kit editor.

use crate::shell::*;

/// Connected, the Edit panel open on part 1 playing `kit`, nothing sent yet.
fn editing_kit(kit: &str) -> Shell {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of(kit)));
    shell.send(Event::ToggleEditor);
    shell.sent.clear();
    shell
}

/// The reads of a kit's first blocks: its common settings, then the key
/// shown and the next keys, four at once.
fn first_reads(part: u8, shown: u8) -> Vec<u8> {
    let next: Vec<u8> = (36..).filter(|&key| key != shown).take(2).collect();
    [0, shown, next[0], next[1]]
        .into_iter()
        .flat_map(|block| go_keys::read_kit_block(part, block))
        .collect()
}

#[test]
fn the_layers_tab_on_a_kit_reads_the_kit_once() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(sent_contains(&shell, &first_reads(1, 36)));
    assert!(!sent_contains(&shell, &go_keys::read_sound(1)), "no layers");
    answer_kit(&mut shell, 1, b"Pop Kit 1   ");
    assert!(kit(&shell).whole);
    // Read: not asked again on coming back to it.
    shell.send(Event::ShowTab(Tab::Part));
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(!sent_contains(&shell, &go_keys::read_kit_block(1, 0)));
}

#[test]
fn a_kit_not_all_back_is_asked_again_on_coming_back_to_it() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.sent.clear();
    shell.send(Event::ShowTab(Tab::Part));
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(sent_contains(&shell, &first_reads(1, 36)));
}

#[test]
fn a_lost_reply_asks_again_for_its_key_alone_and_keeps_the_rest() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.sent.clear();
    // The common settings and key 37 come back; 36's reply was lost.
    let replies = kit_replies(1, b"Pop Kit 1   ", |_, _| {});
    shell.receive(replies[&go_keys::read_kit_block(1, 0)].clone());
    shell.receive(replies[&go_keys::read_kit_block(1, 37)].clone());
    // 36 asked again, and the next after the four (common, 36, 37, 38).
    assert!(sent_contains(&shell, &go_keys::read_kit_block(1, 36)));
    assert!(sent_contains(&shell, &go_keys::read_kit_block(1, 39)));
    assert!(!sent_contains(&shell, &go_keys::read_kit_block(1, 37)));
    answer_kit(&mut shell, 1, b"Pop Kit 1   ");
    assert!(kit(&shell).whole);
}

#[test]
fn another_kit_is_read_afresh() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    answer_kit(&mut shell, 1, b"Pop Kit 1   ");
    shell.send(Event::Select(shell.id_of("Analog Kit")));
    assert!(sent_contains(&shell, &first_reads(1, 36)));
}

#[test]
fn a_sound_after_a_kit_reads_its_layers() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    answer_kit(&mut shell, 1, b"Pop Kit 1   ");
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    assert!(sent_contains(&shell, &go_keys::read_sound(1)));
    assert!(!sent_contains(&shell, &go_keys::read_kit_block(1, 0)));
}

/// Connected, Pop Kit 1 on part 1, its kit read: key 36 at level 100,
/// keys 36 and 38 with wave 1 on (the snare as 2190, a wave the GO:KEYS
/// hasn't), 38 with wave 2 too.
fn kit_read() -> Shell {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    answer_kit_tweaked(&mut shell, 1, b"Pop Kit 1   ", |key, tone| {
        if key == 36 {
            tone[0x0E] = 100;
            tone[0x21] = 1;
            tone[0x23..0x2B].copy_from_slice(&[0, 0, 0, 1, 0, 2, 14, 4]);
        }
        if key == 38 {
            tone[0x21] = 1;
            tone[0x23..0x2B].copy_from_slice(&[0, 0, 0, 1, 0, 8, 8, 14]);
            tone[0x3E] = 1;
        }
    });
    shell.sent.clear();
    shell
}

fn kit(shell: &Shell) -> KitView {
    shell.view().editor.unwrap().drum_kit.unwrap().kit.unwrap()
}

/// The editor window, showing a kit.
fn kit_window(shell: &Shell) -> shared::KitWindowView {
    match shell.view().editor_window {
        Some(EditorWindowView::Kit(window)) => window,
        other => panic!("not a kit: {other:?}"),
    }
}

#[test]
fn a_kit_shows_its_drums_as_pads_and_the_key_s_settings() {
    let shell = kit_read();
    let kit = kit(&shell);
    assert_eq!(kit.name, "Pop Kit 1");
    assert!(kit.whole);
    let pads: Vec<(&str, &str, bool)> = kit
        .pads
        .iter()
        .filter(|pad| pad.drum)
        .map(|pad| (pad.note.as_str(), pad.name.as_str(), pad.selected))
        .collect();
    assert_eq!(pads, [("C2", "Key 36", true), ("D2", "Key 38", false)]);
    assert_eq!(kit.title, "C2 · Key 36");
    let titles: Vec<&str> = kit.groups.iter().map(|g| g.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Sound",
            "Filter",
            "Amp envelope",
            "Filter envelope",
            "Pitch envelope",
            "Hits",
            "Random",
            "Sends"
        ]
    );
    // An envelope drawn, its levels on a line of their own.
    let amp = &kit.groups[2];
    assert_eq!(amp.envelope.len(), 6);
    assert_eq!(
        amp.lines,
        [Setting::Key {
            wave: 0,
            control: KeyControl::AmpLevel1
        }]
    );
    let waves: Vec<(&str, &str, bool)> = kit
        .waves
        .iter()
        .map(|wave| (wave.name.as_str(), wave.detail.as_str(), wave.on))
        .collect();
    assert_eq!(
        waves,
        [
            ("TR909 Kick 1", "Group 1 · 740", true),
            ("No wave", "Group 0 · 0", false),
            ("No wave", "Group 0 · 0", false),
            ("No wave", "Group 0 · 0", false),
        ]
    );
    let level = &kit.groups[0].controls[0];
    assert_eq!(
        (level.label.as_str(), level.text.as_str()),
        ("Level", "100")
    );
}

#[test]
fn a_wave_the_app_can_t_name_says_so() {
    let mut shell = kit_read();
    shell.send(Event::SelectKey(38));
    let wave = &kit(&shell).waves[0];
    // Worded as a layer's: by its group and number.
    assert_eq!(wave.name, "Wave 1·2190");
    assert_eq!(wave.detail, "Group 1 · 2190, not on the GO:KEYS");
}

#[test]
fn a_changed_key_is_marked() {
    let mut shell = kit_read();
    shell.send(Event::SetKeyControl {
        wave: 0,
        control: KeyControl::Level,
        value: 90,
    });
    let kit = kit(&shell);
    assert!(kit.pads[0].edited);
    // Whole octaves from C2: C2 to B2, a black key among them.
    assert_eq!(kit.pads.len(), 12);
    assert!(kit.pads[1].black && !kit.pads[1].drum);
    assert!(kit.groups[0].controls[0].edited);
    assert!(shell.view().editor.unwrap().edited);
}

#[test]
fn a_key_hit_stays_unshown_while_following_is_off() {
    let mut shell = kit_read();
    shell.send(Event::FollowKeys(false));
    shell.receive(vec![0x90, 38, 100]);
    assert_eq!(kit(&shell).title, "C2 · Key 36");
    shell.send(Event::FollowKeys(true));
    shell.receive(vec![0x90, 38, 100]);
    assert_eq!(kit(&shell).title, "D2 · Key 38");
}

#[test]
fn follow_keys_is_remembered() {
    let mut shell = kit_read();
    shell.send(Event::FollowKeys(false));
    let saved = shell.saved.clone().unwrap();
    assert!(saved.keys_still);
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.send(Event::ShowEditorWindow(true));
    assert!(!kit_window(&relaunched).follow);
}

#[test]
fn a_key_hit_on_the_keyboard_is_shown() {
    let mut shell = kit_read();
    // Note on, D2, on part 1's channel; one on channel 2 isn't part 1's.
    let renders = shell.renders;
    shell.receive(vec![0x90, 38, 100, 0x91, 40, 100]);
    assert_eq!(kit(&shell).title, "D2 · Key 38");
    assert!(shell.renders > renders, "redrawn");
    // The key shown hit again: nothing to redraw.
    let renders = shell.renders;
    shell.receive(vec![0x90, 38, 100]);
    assert_eq!(shell.renders, renders);
}

/// Sets a key setting of the key shown.
fn set(shell: &mut Shell, control: KeyControl, value: i16) {
    shell.send(Event::SetKeyControl {
        wave: 0,
        control,
        value,
    });
}

#[test]
fn a_key_s_setting_is_written_to_the_kit() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Pitch, 67);
    shell.assert_sent(dt1([0x11, 0x10, 0x2E, 0x0F], &[67]));
    shell.send(Event::SelectKey(38));
    shell.sent.clear();
    // 01 3B, the amp's decay, on the snare.
    set(&mut shell, KeyControl::AmpDecay, 20);
    shell.assert_sent(dt1([0x11, 0x10, 0x33, 0x3B], &[20]));
}

#[test]
fn a_wave_is_written_whole() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Wave, 761);
    shell.assert_sent(dt1([0x11, 0x10, 0x2E, 0x27], &[0, 2, 15, 9]));
}

#[test]
fn nothing_is_written_before_the_key_is_back() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.sent.clear();
    set(&mut shell, KeyControl::Level, 90);
    assert_eq!(shell.sent, []);
}

#[test]
fn a_key_s_setting_and_the_key_are_put_back() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Level, 90);
    set(&mut shell, KeyControl::Pan, 20);
    shell.sent.clear();
    shell.send(Event::ResetKeyControl {
        wave: 0,
        control: KeyControl::Level,
    });
    shell.assert_sent(dt1([0x11, 0x10, 0x2E, 0x0E], &[100]));
    shell.sent.clear();
    shell.send(Event::ResetKey(36));
    shell.assert_sent(dt1([0x11, 0x10, 0x2E, 0x12], &[0]));
    assert_eq!(shell.saved.clone().unwrap().setup.parts[0].kit, []);
}

#[test]
fn a_kit_s_changes_are_kept_and_sent_with_it_again() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Level, 90);
    let saved = shell.saved.clone().unwrap();
    assert_eq!(
        saved.setup.parts[0].kit,
        [KitEdit {
            block: 36,
            index: 0x0E,
            value: 90,
            was: 100
        }]
    );
    // Relaunched: the kit, then its change.
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();
    let kit = go_keys::part_patch(1, &patch("Pop Kit 1"));
    let sent = &relaunched.sent[0].1;
    let at = |part: &[u8]| sent.windows(part.len()).position(|w| w == part);
    let change = at(&dt1([0x11, 0x10, 0x2E, 0x0E], &[90])).unwrap();
    assert!(at(&kit).unwrap() < change);
}

#[test]
fn a_new_sound_forgets_the_kit_s_changes() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Level, 90);
    shell.send(Event::Select(shell.id_of("Rock Kit")));
    assert_eq!(shell.saved.clone().unwrap().setup.parts[0].kit, []);
}

#[test]
fn reset_all_puts_the_kit_back() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Level, 90);
    shell.sent.clear();
    shell.send(Event::ResetEditor);
    shell.assert_sent(dt1([0x11, 0x10, 0x2E, 0x0E], &[100]));
}

#[test]
fn a_key_picked_before_it_s_back_is_asked_for_next_and_the_pads_stay() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.sent.clear();
    let replies = kit_replies(1, b"Pop Kit 1   ", |_, _| {});
    shell.receive(replies[&go_keys::read_kit_block(1, 0)].clone());
    shell.sent.clear();
    shell.send(Event::SelectKey(80));
    let kit = kit(&shell);
    assert_eq!(kit.title, "G#5 · reading…");
    assert_eq!(kit.groups, []);
    shell.receive(replies[&go_keys::read_kit_block(1, 36)].clone());
    assert_eq!(
        shell.sent,
        [("go".to_string(), go_keys::read_kit_block(1, 80))]
    );
}

#[test]
fn a_key_s_wave_is_picked_from_the_list_and_written_whole() {
    let mut shell = kit_read();
    shell.send(Event::SelectKey(38));
    shell.send(Event::ChooseKeyWave(1));
    let picker = shell.view().waves.unwrap();
    assert!(
        picker.rows.iter().all(|row| !row.current),
        "wave 2 has none"
    );
    shell.sent.clear();
    shell.send(Event::SetWave {
        group: 1,
        number: 761,
    });
    // Key 38's wave 2, from 11 10 32 3E: on, group type, group 1, 761, no
    // right wave.
    assert!(sent_contains(
        &shell,
        &dt1(
            [0x11, 0x10, 0x32, 0x3E],
            &[1, 0, 0, 0, 0, 1, 0, 2, 15, 9, 0, 0, 0, 0]
        )
    ));
    let wave = &kit(&shell).waves[1];
    assert_eq!(
        (wave.name.as_str(), wave.on, wave.edited),
        ("TR808 Snr 1", true, true)
    );
    let picker = shell.view().waves.unwrap();
    assert!(
        picker
            .rows
            .iter()
            .any(|row| row.current && row.number == 761)
    );
    // Closed, then opened from a layer: SetWave is a layer's again.
    shell.send(Event::SearchWaves(None));
    shell.send(Event::SearchWaves(Some(String::new())));
    shell.send(Event::SetWave {
        group: 1,
        number: 762,
    });
    assert_eq!(kit(&shell).waves[1].name, "TR808 Snr 1");
}

#[test]
fn a_key_s_wave_steps_from_one_the_keyboard_hasn_t_to_the_nearest() {
    let mut shell = kit_read();
    shell.send(Event::SelectKey(38));
    // 2190 in group 1 is past its named waves: back, the last of them.
    shell.send(Event::StepKeyWave {
        wave: 0,
        forward: false,
    });
    assert_eq!(kit(&shell).waves[0].detail, "Group 1 · 861");
    shell.send(Event::StepKeyWave {
        wave: 0,
        forward: false,
    });
    assert_ne!(kit(&shell).waves[0].detail, "Group 1 · 861");
    // Reset puts the kit's wave back.
    shell.send(Event::ResetKey(38));
    assert_eq!(kit(&shell).waves[0].name, "Wave 1·2190");
}

#[test]
fn a_stereo_wave_writes_its_right_wave_too() {
    let mut shell = kit_read();
    shell.send(Event::ChooseKeyWave(0));
    shell.sent.clear();
    shell.send(Event::SetWave {
        group: 1,
        number: 1,
    });
    // Key 36's wave 1, from 11 10 2E 21: on, group 1, left 1, right 2.
    assert!(sent_contains(
        &shell,
        &dt1(
            [0x11, 0x10, 0x2E, 0x21],
            &[1, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 2]
        )
    ));
    assert_eq!(kit(&shell).waves[0].detail, "Group 1 · 1–2 stereo");
    shell.send(Event::ResetKeyControl {
        wave: 0,
        control: KeyControl::Wave,
    });
    let wave = &kit(&shell).waves[0];
    assert_eq!((wave.name.as_str(), wave.edited), ("TR909 Kick 1", false));
    assert!(!kit(&shell).pads[0].edited, "the right wave went back too");
}

#[test]
fn the_editor_window_reads_and_shows_the_part_s_kit() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Part));
    shell.sent.clear();
    shell.send(Event::ShowEditorWindow(true));
    let window = kit_window(&shell);
    assert_eq!(window.status, Some(LayersStatus::Reading));
    assert!(sent_contains(&shell, &first_reads(1, 36)));
    answer_kit(&mut shell, 1, b"Pop Kit 1   ");
    let window = kit_window(&shell);
    assert_eq!(
        (
            window.name.part,
            window.name.sound.as_deref().unwrap_or_default(),
            window.name.category.as_str()
        ),
        (0, "Pop Kit 1", "Drum kits")
    );
    assert!(window.kit.unwrap().whole);
    // A key hit is shown there too.
    shell.receive(vec![0x90, 38, 100]);
    assert_eq!(kit_window(&shell).kit.unwrap().title, "D2 · Key 38");
    // Reset Kit puts back the kit alone, whichever tab the panel shows.
    shell.send(Event::SetKeyControl {
        wave: 0,
        control: KeyControl::Level,
        value: 90,
    });
    assert!(kit_window(&shell).edited);
    shell.send(Event::ResetKit);
    assert!(!kit_window(&shell).edited);
    shell.send(Event::ShowEditorWindow(false));
    assert_eq!(shell.view().editor_window, None);
}

#[test]
fn the_editor_window_on_a_sound_shows_its_layers_alone() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    shell.send(Event::ShowTab(Tab::Part));
    shell.sent.clear();
    shell.send(Event::ShowEditorWindow(true));
    let Some(EditorWindowView::Layers(window)) = shell.view().editor_window else {
        panic!("not layers");
    };
    assert_eq!(
        (
            window.name.part,
            window.name.sound.as_deref().unwrap_or_default()
        ),
        (0, "JUNO Piano 1")
    );
    assert_eq!(window.layers.status, Some(LayersStatus::Reading));
    assert!(
        sent_contains(&shell, &go_keys::read_sound(1)),
        "its layers read"
    );
    assert!(!sent_contains(&shell, &go_keys::read_kit_block(1, 0)));
    assert!(!shell.view().editor.unwrap().kit);
}

#[test]
fn a_kit_s_part_tab_shows_only_what_works_on_drums() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Part));
    let editor = shell.view().editor.unwrap();
    let titles: Vec<&str> = editor.groups.iter().map(|g| g.title.as_str()).collect();
    assert!(
        !titles.contains(&"Mono") && !titles.contains(&"Glide") && !titles.contains(&"Vibrato")
    );
    let tune = group_with(&editor.groups, Setting::Part(Control::CoarseTune));
    let labels: Vec<&str> = tune.controls.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"Coarse") || labels.iter().any(|l| l.contains("Coarse")));
    assert!(!labels.iter().any(|l| l.contains("Temperament")));
    // A sound that isn't a kit shows them all.
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    let editor = shell.view().editor.unwrap();
    group_with(&editor.groups, Setting::Part(Control::VibratoRate));
}

#[test]
fn every_kit_setting_shown_has_a_tooltip() {
    let shell = kit_read();
    let texts = shell.texts.clone().unwrap();
    let kit = kit(&shell);
    let shown = kit
        .groups
        .iter()
        .chain(kit.waves.iter().map(|wave| &wave.group))
        .flat_map(|group| &group.controls);
    for control in shown {
        assert!(
            texts
                .settings
                .iter()
                .any(|text| text.setting == control.setting && !text.help.is_empty()),
            "{} has none",
            control.label
        );
    }
}

#[test]
fn the_changed_tab_lists_a_kit_s_changes_each_put_back_alone() {
    let mut shell = kit_read();
    shell.send(Event::SetKeyControl {
        wave: 0,
        control: KeyControl::AmpDecay,
        value: 20,
    });
    shell.send(Event::SelectKey(38));
    shell.send(Event::ChooseKeyWave(1));
    shell.send(Event::SetWave {
        group: 1,
        number: 761,
    });
    shell.send(Event::SearchWaves(None));
    shell.send(Event::ShowTab(Tab::Changed));
    let changes = shell.view().editor.unwrap().changed.unwrap();
    let rows: Vec<(&str, &str)> = changes
        .kit
        .iter()
        .map(|row| (row.label.as_str(), row.text.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("C2 Key 36 · Amp envelope · Decay", "20"),
            ("D2 Key 38 · Wave 2", "TR808 Snr 1"),
        ]
    );
    let decay = changes.kit[0].change;
    shell.send(Event::ResetChange(decay));
    let changes = shell.view().editor.unwrap().changed.unwrap();
    assert_eq!(changes.kit.len(), 1);
    // The wave goes back whole: its group, number and right wave.
    let wave = changes.kit[0].change;
    shell.send(Event::ResetChange(wave));
    let changes = shell.view().editor.unwrap().changed.unwrap();
    assert_eq!(changes.kit, []);
    assert!(!shell.view().editor.unwrap().edited);
}

#[test]
fn compare_plays_the_kit_as_made_and_its_changes_again_after() {
    let mut shell = kit_read();
    shell.send(Event::SetKeyControl {
        wave: 0,
        control: KeyControl::Level,
        value: 90,
    });
    shell.sent.clear();
    shell.send(Event::Compare(true));
    assert!(!sent_contains(
        &shell,
        &dt1([0x11, 0x10, 0x2E, 0x0E], &[90])
    ));
    shell.sent.clear();
    shell.send(Event::Compare(false));
    assert!(sent_contains(&shell, &dt1([0x11, 0x10, 0x2E, 0x0E], &[90])));
}

#[test]
fn a_key_is_copied_and_pasted_whole_and_put_back() {
    let mut shell = kit_read();
    assert_eq!(kit(&shell).copied, "", "nothing to paste");
    let kick = kit(&shell).waves[0].name.clone();
    shell.send(Event::CopyKey(36));
    assert_eq!(kit(&shell).copied, "Key 36");
    shell.send(Event::PasteKey(38));
    shell.send(Event::SelectKey(38));
    let pasted = kit(&shell);
    assert_eq!(pasted.title, "D2 · Key 36", "its name too");
    assert!(pasted.pads.iter().any(|pad| pad.key == 38 && pad.edited));
    assert_eq!(pasted.waves[0].name, kick);
    assert!(!pasted.waves[1].on, "36's wave 2 is off");
    let saved = shell.saved.clone().unwrap().setup.parts[0].kit.clone();
    assert!(saved.iter().all(|edit| edit.block == 38));
    assert!(saved.contains(&KitEdit {
        block: 38,
        index: 0x0E,
        value: 100,
        was: 0
    }));
    // Key 38's wave number: all four bytes of the word written.
    assert_eq!(
        saved
            .iter()
            .filter(|edit| (0x27..0x2B).contains(&edit.index))
            .count(),
        4
    );
    shell.send(Event::ResetKey(38));
    assert_eq!(kit(&shell).title, "D2 · Key 38");
    assert_eq!(shell.saved.clone().unwrap().setup.parts[0].kit, []);
}

#[test]
fn pasting_onto_the_key_copied_changes_nothing() {
    let mut shell = kit_read();
    shell.send(Event::CopyKey(36));
    shell.send(Event::PasteKey(36));
    assert_eq!(shell.saved.clone().unwrap().setup.parts[0].kit, []);
}

#[test]
fn a_choke_group_names_the_keys_in_it_and_marks_them() {
    let mut shell = kit_read();
    let hits = |shell: &Shell| {
        let mute_group = Setting::Key {
            wave: 0,
            control: KeyControl::MuteGroup,
        };
        group_with(&kit(shell).groups, mute_group).clone()
    };
    assert_eq!(hits(&shell).note, "", "in no group");
    set(&mut shell, KeyControl::MuteGroup, 1);
    assert_eq!(hits(&shell).note, "Choke group 1: no other key in it yet.");
    shell.send(Event::SelectKey(38));
    set(&mut shell, KeyControl::MuteGroup, 1);
    assert_eq!(hits(&shell).note, "Choke group 1, with C2 Key 36.");
    let marked: Vec<(u8, u8)> = kit(&shell)
        .pads
        .iter()
        .filter(|pad| pad.choke != 0)
        .map(|pad| (pad.key, pad.choke))
        .collect();
    assert_eq!(marked, [(36, 1), (38, 1)]);
    assert_eq!(
        hits(&shell).controls[0].label,
        "Choke group",
        "as drum machines call it"
    );
}

#[test]
fn a_wave_s_velocity_range_shows_with_waves_by_velocity_on() {
    let mut shell = kit_read();
    let labels = |shell: &Shell| -> Vec<String> {
        kit(shell).waves[0]
            .group
            .controls
            .iter()
            .map(|control| control.label.clone())
            .collect()
    };
    assert!(!labels(&shell).contains(&"Softest".to_owned()));
    set(&mut shell, KeyControl::VelocityControl, 1);
    let shown = labels(&shell);
    assert_eq!(shown[shown.len() - 2..], ["Softest", "Hardest"]);
    set(&mut shell, KeyControl::VelocityControl, 2);
    assert!(!labels(&shell).contains(&"Softest".to_owned()), "Random");
}

#[test]
fn a_search_typed_and_cleared_keeps_choosing_for_the_key() {
    let mut shell = kit_read();
    shell.send(Event::ChooseKeyWave(0));
    shell.send(Event::SearchWaves(Some("kick".into())));
    shell.send(Event::SearchWaves(Some(String::new())));
    assert!(shell.view().waves.unwrap().kit, "still the key's");
    shell.send(Event::SearchWaves(None));
    // Opened from a layer: an empty search while closed.
    shell.send(Event::SearchWaves(Some(String::new())));
    assert!(!shell.view().waves.unwrap().kit);
}

#[test]
fn a_key_hit_while_choosing_a_wave_leaves_the_key_shown() {
    let mut shell = kit_read();
    shell.send(Event::ChooseKeyWave(0));
    shell.receive(vec![0x90, 38, 100]);
    assert_eq!(kit(&shell).title, "C2 · Key 36");
}

#[test]
fn waves_by_velocity_is_in_the_hits_card() {
    let shell = kit_read();
    let groups = kit(&shell).groups;
    let by_velocity = Setting::Key {
        wave: 0,
        control: KeyControl::VelocityControl,
    };
    let hits = group_with(&groups, by_velocity);
    assert_eq!(hits.title, "Hits");
}

#[test]
fn a_pasted_name_is_listed_as_changed_and_put_back() {
    let mut shell = kit_read();
    shell.send(Event::CopyKey(36));
    shell.send(Event::PasteKey(38));
    shell.send(Event::ShowTab(Tab::Changed));
    let changes = shell.view().editor.unwrap().changed.unwrap();
    let name = changes
        .kit
        .iter()
        .find(|row| row.label == "D2 · Name")
        .unwrap()
        .clone();
    assert_eq!(name.text, "Key 36");
    shell.send(Event::ResetChange(name.change));
    shell.send(Event::ShowTab(Tab::Layers));
    shell.send(Event::SelectKey(38));
    assert_eq!(kit(&shell).title, "D2 · Key 38");
}

#[test]
fn a_read_whose_last_replies_are_all_lost_asks_again_a_while_on() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    let replies = kit_replies(1, b"Pop Kit 1   ", |_, _| {});
    let last = go_keys::read_kit_block(1, 108);
    let mut dropped = false;
    loop {
        let asked: Vec<Vec<u8>> = shell
            .sent
            .drain(..)
            .flat_map(|(_, bytes)| {
                bytes
                    .split_inclusive(|&byte| byte == 0xF7)
                    .map(<[u8]>::to_vec)
                    .collect::<Vec<_>>()
            })
            .collect();
        // The round asking for key 108: every reply lost, none after.
        if !dropped && asked.contains(&last) {
            dropped = true;
            continue;
        }
        let answers: Vec<u8> = asked
            .iter()
            .filter_map(|request| replies.get(request))
            .flatten()
            .copied()
            .collect();
        if answers.is_empty() {
            break;
        }
        shell.receive(answers);
    }
    assert!(dropped);
    assert!(!kit(&shell).whole, "stalled");
    shell.pass_time();
    answer_kit(&mut shell, 1, b"Pop Kit 1   ");
    assert!(kit(&shell).whole, "asked again and finished");
}

#[test]
fn a_key_s_setting_undone_goes_back_without_reading_the_kit_again() {
    let mut shell = kit_read();
    let pitch = |shell: &Shell| {
        let setting = Setting::Key {
            wave: 0,
            control: KeyControl::Pitch,
        };
        find_control(kit(shell).groups, setting).value
    };
    let was = pitch(&shell);
    set(&mut shell, KeyControl::Pitch, 67);
    set(&mut shell, KeyControl::Pitch, 70);
    assert_eq!(shell.view().undo.as_deref(), Some("Change Pitch"));
    shell.sent.clear();
    shell.send(Event::Undo);
    assert_eq!(pitch(&shell), was, "the turn undone as one");
    // Its byte as the kit has it, and nothing else: not a read.
    shell.assert_sent(dt1([0x11, 0x10, 0x2E, 0x0F], &[u8::try_from(was).unwrap()]));
    shell.send(Event::Redo);
    assert_eq!(pitch(&shell), 70);
}

#[test]
fn waves_picked_on_two_keys_are_two_steps() {
    let mut shell = kit_read();
    for (key, number) in [(38, 761), (36, 762)] {
        shell.send(Event::SelectKey(key));
        shell.send(Event::ChooseKeyWave(1));
        shell.send(Event::SetWave { group: 1, number });
    }
    shell.send(Event::Undo);
    shell.send(Event::SelectKey(38));
    assert_eq!(
        kit(&shell).waves[1].name,
        "TR808 Snr 1",
        "a step of its own"
    );
}

#[test]
fn a_wave_past_the_last_picks_the_last() {
    let written = |wave: u8| {
        let mut shell = kit_read();
        shell.send(Event::ChooseKeyWave(wave));
        shell.sent.clear();
        shell.send(Event::SetWave {
            group: 1,
            number: 1,
        });
        shell.sent.clone()
    };
    assert_ne!(written(3), Vec::new());
    assert_eq!(written(9), written(3));
}

#[test]
fn a_name_put_back_leaves_the_key_s_other_changes() {
    // The name is the key's first 12 bytes; Assign type, the 13th, stays.
    let mut shell = kit_read();
    shell.send(Event::CopyKey(36));
    shell.send(Event::PasteKey(38));
    shell.send(Event::SelectKey(38));
    set(&mut shell, KeyControl::AssignType, 1);
    shell.send(Event::SelectKey(36));
    set(&mut shell, KeyControl::Level, 90);
    shell.send(Event::ShowTab(Tab::Changed));
    let labels = |shell: &Shell| -> Vec<String> {
        let changes = shell.view().editor.unwrap().changed.unwrap();
        // Without the key's name, which the reset changes: `D2 · Hits · Hit again`.
        changes
            .kit
            .iter()
            .map(|row| {
                let (key, rest) = row.label.split_once(" · ").unwrap_or((&row.label, ""));
                let note = key.split(' ').next().unwrap();
                format!("{note} · {rest}")
            })
            .collect()
    };
    let before = labels(&shell);
    assert!(
        before
            .iter()
            .any(|label| label.starts_with("D2") && label.ends_with(KeyControl::AssignType.label())),
        "{before:?}"
    );
    let name = shell
        .view()
        .editor
        .unwrap()
        .changed
        .unwrap()
        .kit
        .into_iter()
        .find(|row| row.label == "D2 · Name")
        .unwrap();
    shell.send(Event::ResetChange(name.change));
    let after = labels(&shell);
    let expected: Vec<String> = before
        .into_iter()
        .filter(|label| label != "D2 · Name")
        .collect();
    assert_eq!(after, expected);
}

#[test]
fn a_key_s_wave_between_two_steps_to_the_one_on_that_side() {
    // Group 1 · 2 is the right of a stereo pair, so not among those
    // offered: forward is 3, back 1.
    let step = |forward: bool| {
        let mut shell = kit_read();
        set(&mut shell, KeyControl::Wave, 2);
        assert_eq!(kit(&shell).waves[0].detail, "Group 1 · 2");
        shell.send(Event::StepKeyWave { wave: 0, forward });
        kit(&shell).waves[0].detail.clone()
    };
    assert_eq!(step(true), "Group 1 · 3");
    assert_eq!(step(false), "Group 1 · 1–2 stereo");
}

#[test]
fn a_wave_past_the_fourth_is_never_written() {
    let mut shell = kit_read();
    shell.sent.clear();
    shell.send(Event::SetKeyControl {
        wave: 9,
        control: KeyControl::Wave,
        value: 761,
    });
    assert_eq!(shell.sent, []);
}

#[test]
fn a_wave_chosen_before_its_key_is_back_isn_t_written() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ChooseKeyWave(0));
    shell.send(Event::SetWave {
        group: 1,
        number: 1,
    });
    assert_eq!(shell.sent, []);
}

#[test]
fn a_key_is_pasted_only_onto_a_key_of_the_kit() {
    let mut shell = kit_read();
    shell.send(Event::CopyKey(36));
    shell.sent.clear();
    // Below the kit's keys, and 0, its common settings' block.
    for key in [20, 0] {
        shell.send(Event::PasteKey(key));
        assert_eq!(shell.sent, [], "key {key}");
    }
}

#[test]
fn a_key_is_pasted_only_once_the_key_is_back() {
    let mut shell = kit_read();
    shell.send(Event::CopyKey(36));
    // Another kit, its keys not read yet.
    shell.send(Event::Select(shell.id_of("Analog Kit")));
    shell.sent.clear();
    shell.send(Event::PasteKey(38));
    assert_eq!(shell.sent, []);
}

#[test]
fn a_late_reply_for_a_replaced_kit_is_dropped() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    let old = kit_replies(1, b"Pop Kit 1   ", |_, _| {});
    // Another kit before the first read's replies come: read again.
    shell.send(Event::Select(shell.id_of("Analog Kit")));
    shell.receive(old[&go_keys::read_kit_block(1, 0)].clone());
    let shown = shell.view().editor.unwrap().drum_kit.unwrap().kit;
    assert_eq!(shown, None, "the old kit's settings aren't the new one's");
    answer_kit(&mut shell, 1, b"Analog Kit  ");
    assert!(kit(&shell).whole);
    assert_eq!(kit(&shell).name, "Analog Kit");
}

#[test]
fn a_kit_s_check_leaves_another_part_s_sound_read_alone() {
    // Part 1's kit stalls, its last replies lost; part 2's sound is asked
    // for; then the kit's check comes round.
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.send(Event::DuplicatePart(0));
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    shell.send(Event::EditPart(1));
    shell.send(Event::ShowTab(Tab::Layers));
    shell.pass_time();
    shell.receive(sound_replies(2));
    let layers = shell.view().editor.unwrap().layers.unwrap();
    assert_eq!(layers.status, None, "part 2's sound read whole");
}
