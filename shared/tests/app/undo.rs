//! Undo and Redo: every change to what's kept, taken back and done again,
//! the keyboard sent only what differs.

use crate::{shell::*, sim::differences};

/// The keyboard `shell` sends to is as its settings kept say.
fn assert_keyboard_as_kept(shell: &Shell) {
    let found = differences(shell);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// What `shell` sent, as one run.
fn sent(shell: &Shell) -> Vec<u8> {
    shell
        .sent
        .iter()
        .flat_map(|(_, bytes)| bytes.clone())
        .collect()
}

/// The names Undo and Redo show.
fn names(shell: &Shell) -> (Option<String>, Option<String>) {
    let view = shell.view();
    (view.undo, view.redo)
}

#[test]
fn a_knob_turned_is_one_step_and_undoing_it_sends_that_setting_alone() {
    let mut shell = editing_piano();
    for value in [5, 10, 20, 30] {
        shell.set(Control::Cutoff, value);
    }
    assert_eq!(names(&shell), (Some("Change Cutoff".into()), None));
    shell.sent.clear();
    shell.send(Event::Undo);
    assert_eq!(
        sent(&shell),
        go_keys::setting(Scope::Part(1), Control::Cutoff, 0)
    );
    assert_eq!(
        names(&shell),
        (Some("Pick Sound".into()), Some("Change Cutoff".into()))
    );

    shell.sent.clear();
    shell.send(Event::Redo);
    assert_eq!(
        sent(&shell),
        go_keys::setting(Scope::Part(1), Control::Cutoff, 30)
    );
}

#[test]
fn two_drags_of_one_knob_are_two_steps() {
    let mut shell = editing_piano();
    let turn = |shell: &mut Shell, values: [i16; 2]| {
        for value in values {
            shell.set(Control::Cutoff, value);
        }
        shell.send(Event::DragEnded);
    };
    turn(&mut shell, [5, 10]);
    turn(&mut shell, [20, 30]);

    shell.sent.clear();
    shell.send(Event::Undo);
    assert_eq!(
        sent(&shell),
        go_keys::setting(Scope::Part(1), Control::Cutoff, 10),
        "the second drag alone"
    );
    assert_eq!(
        names(&shell),
        (Some("Change Cutoff".into()), Some("Change Cutoff".into()))
    );
    shell.send(Event::Undo);
    assert_eq!(names(&shell).0, Some("Pick Sound".into()));
}

#[test]
fn presses_on_a_knob_are_a_step_until_a_pause() {
    // ↑ or ↓ pressed on one knob: one step while the presses keep
    // coming, a new one after a second without (31 Dec, "A step per
    // pause").
    let mut shell = editing_piano();
    let press = |shell: &mut Shell, value: i16| {
        shell.set(Control::Cutoff, value);
        shell.send(Event::Nudged);
    };
    let pause = core::time::Duration::from_secs(1);
    press(&mut shell, 5);
    press(&mut shell, 6);
    shell.pass_waits_of(pause);
    press(&mut shell, 7);
    press(&mut shell, 8);

    shell.sent.clear();
    shell.send(Event::Undo);
    assert_eq!(
        sent(&shell),
        go_keys::setting(Scope::Part(1), Control::Cutoff, 6),
        "the presses after the pause alone"
    );
    shell.send(Event::Undo);
    assert_eq!(
        names(&shell).0,
        Some("Pick Sound".into()),
        "the first two as one"
    );
}

#[test]
fn a_pause_after_a_press_doesn_t_split_a_drag_begun_since() {
    let mut shell = editing_piano();
    shell.set(Control::Cutoff, 5);
    shell.send(Event::Nudged);
    // A drag on another knob, still held when the press's pause runs out.
    shell.set(Control::Resonance, 20);
    shell.pass_waits_of(core::time::Duration::from_secs(1));
    shell.set(Control::Resonance, 30);
    shell.send(Event::DragEnded);

    shell.send(Event::Undo);
    assert_eq!(
        names(&shell),
        (
            Some("Change Cutoff".into()),
            Some("Change Resonance".into())
        ),
        "the drag undone whole, the press left"
    );
}

#[test]
fn a_stroke_across_the_step_lfo_s_bars_is_one_step() {
    let mut shell = layers_read();
    let stroke = |shell: &mut Shell, value: i16| {
        for control in [
            LayerControl::Step1,
            LayerControl::Step2,
            LayerControl::Step3,
        ] {
            shell.send(Event::SetLayerControl { control, value });
        }
        shell.send(Event::DragEnded);
    };
    stroke(&mut shell, 10);
    stroke(&mut shell, 20);
    assert_eq!(names(&shell).0, Some("Change Steps".into()));

    shell.send(Event::Undo);
    shell.send(Event::ShowSection(Section::Step));
    let steps = |shell: &Shell| -> Vec<i16> {
        let layers = shell.view().editor.unwrap().layers.unwrap();
        layers
            .groups
            .into_iter()
            .flat_map(|group| group.steps)
            .take(3)
            .map(|step| step.value)
            .collect()
    };
    assert_eq!(steps(&shell), [10, 10, 10], "the second stroke alone");
    shell.send(Event::Undo);
    assert_eq!(
        names(&shell).0,
        Some("Pick Sound".into()),
        "the first, whole"
    );
}

#[test]
fn undoing_a_mute_sends_the_level_back() {
    let mut shell = editing_piano();
    shell.set(Control::Level, 90);
    shell.send(Event::MutePart(0));
    shell.sent.clear();
    shell.send(Event::Undo);
    assert_eq!(
        sent(&shell),
        go_keys::setting(Scope::Part(1), Control::Level, 90)
    );
    assert!(!shell.view().layout.zones[0].muted);
}

#[test]
fn a_layer_change_undone_writes_its_bytes_back_without_reading_the_sound_again() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Level,
        value: 60,
    });
    assert_eq!(names(&shell).0, Some("Change Level".into()));
    shell.sent.clear();
    shell.send(Event::Undo);
    let bytes = sent(&shell);
    // The layer's level as the sound has it (100), and nothing else: not
    // the sound, not a read.
    let place = LayerControl::Level.places(0, 0).next().unwrap();
    let level = layer::Bytes::from([(place, 100)]);
    assert_eq!(bytes, go_keys::sound_bytes(1, &level));
    assert_eq!(layers(&shell).status, None, "still read");
}

#[test]
fn a_sound_picked_over_layer_changes_comes_back_with_them() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Level,
        value: 60,
    });
    let grand = shell.id_of("88StageGrand");
    shell.send(Event::Select(grand));
    assert_eq!(names(&shell).0, Some("Pick Sound".into()));
    shell.pass_time();
    shell.sent.clear();
    shell.send(Event::Undo);
    shell.pass_time();
    let bytes = sent(&shell);
    assert!(bytes.starts_with(&go_keys::part_patch(1, &patch("JUNO Piano 1"))));
    let place = LayerControl::Level.places(0, 0).next().unwrap();
    let level = layer::Bytes::from([(place, 60)]);
    assert!(
        contains(&bytes, &go_keys::sound_bytes(1, &level)),
        "the layer change written after it"
    );
    assert_eq!(
        editing(&shell.view()).sound.as_deref(),
        Some("JUNO Piano 1")
    );
}

#[test]
fn sounds_picked_one_after_another_are_one_step() {
    let mut shell = editing_piano();
    shell.send(Event::MutePart(0));
    shell.send(Event::Next);
    shell.send(Event::Next);
    shell.send(Event::Next);
    shell.send(Event::Undo);
    assert_eq!(
        editing(&shell.view()).sound.as_deref(),
        Some("JUNO Piano 1")
    );
    assert_eq!(names(&shell).0, Some("Mute Part".into()));
}

#[test]
fn a_part_removed_comes_back() {
    let mut shell = editing_piano();
    split(&mut shell);
    shell.send(Event::Select(shell.id_of("88StageGrand")));
    shell.send(Event::RemovePart(1));
    assert_eq!(shell.view().layout.zones.len(), 1);
    shell.send(Event::Undo);
    let zones = shell.view().layout.zones;
    let keys: Vec<(u8, u8)> = zones.iter().map(|z| (z.low, z.high)).collect();
    assert_eq!(keys, [(60, 127), (0, 59)]);
    assert_eq!(zone_for(&mut shell, "88StageGrand").keys, "Up to B3");
    assert_keyboard_as_kept(&shell);
}

#[test]
fn a_preset_deleted_or_updated_comes_back_as_it_was() {
    let (mut shell, id) = with_a_preset();
    let saved = shell.saved.clone().unwrap().presets;
    shell.send(Event::DeletePreset(mine(&id)));
    assert_eq!(names(&shell).0, Some("Delete Preset".into()));
    shell.send(Event::Undo);
    assert_eq!(shell.saved.clone().unwrap().presets, saved);

    shell.send(Event::AddPart);
    shell.send(Event::UpdatePreset(mine(&id)));
    assert_ne!(shell.saved.clone().unwrap().presets, saved);
    shell.send(Event::Undo);
    assert_eq!(shell.saved.clone().unwrap().presets, saved);
    assert_eq!(shell.view().layout.zones.len(), 3, "what plays stays");

    shell.send(Event::RenamePreset {
        id: mine(&id),
        name: "Sunday".into(),
    });
    shell.send(Event::Undo);
    assert_eq!(shell.saved.clone().unwrap().presets, saved);
}

#[test]
fn a_preset_recalled_is_undone_back_to_what_played() {
    let (mut shell, id) = with_a_preset();
    one_part(&mut shell);
    let before = shell.saved.clone().unwrap().setup;
    shell.send(Event::RecallPreset(id));
    if shell.view().unsaved {
        shell.send(Event::Unsaved(Answer::Discard));
    }
    assert_eq!(shell.view().layout.zones.len(), 2);
    shell.send(Event::Undo);
    assert_eq!(shell.saved.clone().unwrap().setup, before);
    assert_eq!(shell.view().layout.zones.len(), 1);
    assert_keyboard_as_kept(&shell);
}

#[test]
fn favourites_recents_and_solo_stay_as_they_are() {
    let mut shell = editing_piano();
    split(&mut shell);
    shell.send(Event::SoloPart(0));
    let grand = shell.id_of("88StageGrand");
    shell.send(Event::ToggleFavourite(grand));
    shell.send(Event::Select(grand));
    shell.send(Event::Undo);
    let saved = shell.saved.clone().unwrap();
    assert_eq!(saved.favourites, ["87.64.1"]);
    assert_eq!(saved.recents.first().map(String::as_str), Some("87.64.1"));
    assert!(shell.view().layout.zones[0].soloed);
}

#[test]
fn undo_ends_a_compare_first() {
    let mut shell = editing_piano();
    shell.set(Control::Cutoff, 10);
    shell.set(Control::Resonance, 10);
    shell.send(Event::Compare(true));
    shell.send(Event::Undo);
    let editor = shell.view().editor.unwrap();
    assert!(!editor.compare.held);
    // The keyboard has the edits again, the last undone.
    assert_keyboard_as_kept(&shell);
}

#[test]
fn nothing_to_undo_at_launch_and_the_first_change_can_be() {
    let mut shell = Shell::with_settings(None);
    assert_eq!(names(&shell), (None, None));
    shell.send(Event::AddPart);
    assert_eq!(names(&shell).0, Some("Add Part".into()));
    shell.send(Event::Undo);
    assert_eq!(shell.view().layout.zones.len(), 1);
}

#[test]
fn a_sound_picked_over_layer_changes_says_so_and_undo_brings_them_back() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Level,
        value: 60,
    });
    shell.sent.clear();
    shell.send(Event::Select(shell.id_of("88StageGrand")));
    assert_eq!(
        shell.view().notice.as_deref(),
        Some("Layer edits on Part 1 replaced")
    );
    // Picking on, it stays; Undo goes back past every pick.
    shell.send(Event::Next);
    shell.send(Event::Next);
    assert!(shell.view().notice.is_some());
    shell.send(Event::Undo);
    assert_eq!(shell.view().notice, None);
    assert_eq!(
        editing(&shell.view()).sound.as_deref(),
        Some("JUNO Piano 1")
    );

    // Read again, as any sound picked: each read answered in turn, its
    // edit on top.
    shell.pass_time();
    let read = go_keys::read_sound(1);
    let reads = sent(&shell)
        .windows(read.len())
        .filter(|w| *w == read)
        .count();
    for _ in 0..reads {
        shell.receive(sound_replies(1));
    }
    assert_eq!(layers(&shell).status, None);
    assert_eq!(layer_control(&mut shell, LayerControl::Level).value, 60);
}

#[test]
fn the_notice_goes_after_a_while_or_with_anything_else() {
    let mut shell = layers_read();
    let edit = |shell: &mut Shell| {
        shell.send(Event::SetLayerControl {
            control: LayerControl::Level,
            value: 60,
        });
    };
    edit(&mut shell);
    shell.send(Event::Select(shell.id_of("88StageGrand")));
    assert!(shell.view().notice.is_some());
    shell.send(Event::MutePart(0));
    assert_eq!(shell.view().notice, None, "something else done");

    // Untouched, a while.
    let mut shell = layers_read();
    edit(&mut shell);
    shell.send(Event::Select(shell.id_of("88StageGrand")));
    shell.pass_time();
    assert_eq!(shell.view().notice, None);

    // A sound with nothing changed replaced: nothing to say.
    let mut shell = editing_piano();
    shell.send(Event::Select(shell.id_of("88StageGrand")));
    assert_eq!(shell.view().notice, None);
}

#[test]
fn the_app_s_presets_are_no_step_to_undo() {
    // They come with the app at launch, never kept with the person's
    // (D-76): nothing to undo, and Undo leaves them listed.
    let mut shell = Shell::with_settings(None);
    assert_eq!(names(&shell).0, None, "not a change to undo");
    shell.send(Event::Open(Place::Group(PresetGroup::Sounds)));
    let listed = shell.view().presets.unwrap().len();
    assert!(listed > 0, "the app's, listed at launch");
    shell.send(Event::MutePart(0));
    shell.send(Event::Undo);
    assert_eq!(shell.view().presets.unwrap().len(), listed);
    assert!(shell.saved.clone().unwrap().presets.is_empty(), "none kept");
}

#[test]
fn a_solo_ends_rather_than_land_on_another_part_when_undo_moves_parts() {
    let mut shell = editing_piano();
    shell.send(Event::AddPart);
    shell.send(Event::AddPart);
    shell.send(Event::SoloPart(1));
    shell.send(Event::RemovePart(0));
    assert!(
        shell.view().layout.zones[0].soloed,
        "the soloed part, moved"
    );
    shell.sent.clear();
    shell.send(Event::Undo);
    let zones = shell.view().layout.zones;
    assert_eq!(zones.len(), 3);
    assert!(zones.iter().all(|zone| !zone.soloed), "{zones:?}");
    assert!(contains(&sent(&shell), &go_keys::solo(None)));
    assert_keyboard_as_kept(&shell);
}

#[test]
fn a_layer_solo_doesn_t_make_undo_write_the_part_again() {
    let mut shell = layers_read();
    shell.send(Event::SoloLayer(Some(1)));
    shell.set(Control::ReverbLevel, 30);
    shell.sent.clear();
    shell.send(Event::Undo);
    let bytes = sent(&shell);
    assert!(
        !contains(&bytes, &go_keys::part_patch(1, &patch("JUNO Piano 1"))),
        "{bytes:02X?}"
    );
    // Its part as it was: the solo goes on. (Not kept, the keyboard plays
    // it as a fresh launch wouldn't: no keyboard check here.)
    assert!(layers(&shell).cards[1].soloed);
}

#[test]
fn a_layer_solo_ends_when_undo_changes_its_part_s_sound() {
    let mut shell = layers_read();
    // Something between: the next pick's a step of its own.
    shell.send(Event::MutePart(0));
    shell.send(Event::Select(shell.id_of("88StageGrand")));
    shell.pass_time();
    shell.receive(sound_replies(1));
    shell.send(Event::SoloLayer(Some(1)));
    assert!(layers(&shell).cards[1].soloed);
    shell.send(Event::Undo);
    assert_eq!(
        editing(&shell.view()).sound.as_deref(),
        Some("JUNO Piano 1")
    );
    assert!(layers(&shell).cards.iter().all(|card| !card.soloed));
}

#[test]
fn a_part_solo_ends_when_undo_gives_its_part_another_sound() {
    // Two presets of two parts each, the first parts' sounds different.
    let (mut shell, gig) = with_a_preset();
    shell.send(Event::Open(Place::All));
    shell.send(Event::EditPart(0));
    shell.send(Event::Select(shell.id_of("88StgGrand 2")));
    shell.send(Event::SavePreset {
        name: "Other".into(),
    });
    shell.send(Event::RecallPreset(gig));
    shell.send(Event::SoloPart(0));
    // Back to Other: two parts still, but the soloed one isn't the same.
    shell.send(Event::Undo);
    let zones = shell.view().layout.zones;
    assert_eq!(zones.len(), 2);
    assert!(zones.iter().all(|zone| !zone.soloed), "{zones:?}");
    assert_keyboard_as_kept(&shell);

    // A sound picked on another part, undone: the solo stays.
    shell.send(Event::SoloPart(0));
    shell.send(Event::EditPart(1));
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    shell.send(Event::Undo);
    assert!(shell.view().layout.zones[0].soloed);
}

#[test]
fn a_change_the_keyboard_s_reply_makes_is_no_step() {
    // As saved before values were kept whole: part of a wave's number,
    // made whole once the sound is read.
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
    relaunched.receive(sound_replies(1));
    assert_eq!(
        relaunched.saved.clone().unwrap().setup.parts[0]
            .layers
            .len(),
        4,
        "made whole"
    );
    assert_eq!(names(&relaunched), (None, None));
}

#[test]
fn saving_then_recalling_from_one_answer_is_one_step() {
    let (mut shell, gig) = with_a_preset();
    shell.send(Event::NewPreset(None));
    shell.send(Event::SavePreset {
        name: "Solo".into(),
    });
    shell.set(Control::Pan, 30);
    let before = shell.saved.clone().unwrap();
    shell.send(Event::RecallPreset(gig));
    assert!(shell.view().unsaved);
    shell.send(Event::Unsaved(Answer::Save));
    assert_eq!(names(&shell).0, Some("Recall Preset".into()));
    shell.send(Event::Undo);
    let undone = shell.saved.clone().unwrap();
    assert_eq!(undone.presets, before.presets, "the save undone too");
    assert_eq!(undone.setup, before.setup);
}

#[test]
fn a_layer_s_keys_and_its_velocities_are_steps_of_their_own() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerKeys { low: 40, high: 80 });
    shell.send(Event::SetLayerVelocities { low: 20, high: 100 });
    assert_eq!(names(&shell).0, Some("Set Velocities".into()));
    shell.send(Event::Undo);
    assert_eq!(names(&shell).0, Some("Set Layer Keys".into()));
}

#[test]
fn undoing_a_setting_back_to_from_sound_writes_the_part_whole() {
    let mut shell = editing_piano();
    shell.set(Control::StretchTune, 1);
    let one_setting = go_keys::setting(Scope::Part(1), Control::StretchTune, 1).len();
    shell.sent.clear();
    shell.send(Event::Undo);
    // From sound isn't a value the keyboard takes: the sound is written
    // again to bring back its own.
    assert!(
        sent(&shell).len() > one_setting * 4,
        "the part written whole, not one setting"
    );
    assert_keyboard_as_kept(&shell);
}

#[test]
fn stepping_through_the_presets_is_recalling_one_not_picking_a_sound() {
    let (mut shell, first) = with_a_preset();
    shell.send(Event::SavePreset {
        name: "Second".into(),
    });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let loaded = |shell: &Shell| shell.view().loaded.map(|l| l.id);
    let second = loaded(&shell);
    // To the other of the two, whichever way it lies.
    shell.send(Event::Next);
    if loaded(&shell) == second {
        shell.send(Event::Previous);
    }
    assert_eq!(loaded(&shell), Some(first));
    assert_eq!(names(&shell).0, Some("Recall Preset".into()));
}

#[test]
fn new_after_the_unsaved_question_is_named_new_preset() {
    let mut shell = editing_piano();
    shell.send(Event::AddPart);
    shell.send(Event::NewPreset(None));
    assert!(shell.view().unsaved, "asked first");
    shell.send(Event::Unsaved(Answer::Discard));
    assert_eq!(names(&shell).0, Some("New Preset".into()));
}
