//! The Layers and Sound tabs: the diagram, editing a layer, ranges, waves, copy and paste.

use crate::shell::*;

#[test]
fn an_lfo_s_block_knows_what_it_moves() {
    let mut shell = layers_read();
    assert_eq!(layers(&shell).movers[0].targets, []);
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Pitch,
        value: 10,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Pan,
        value: 20,
    });
    let view = layers(&shell);
    assert_eq!(view.movers[0].targets, [Section::Pitch, Section::Amp]);
    assert_eq!(view.movers[0].link, "moves Pitch · Pan");
    assert_eq!(view.path[1].link, "moved by LFO 1");
    assert_eq!(view.path[3].link, "moved by LFO 1", "its pan, the amp's");
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo2Wave,
        value: 12,
    });
    assert_eq!(layers(&shell).movers[2].targets, [Section::Lfo2]);
}

#[test]
fn a_solo_holds_when_the_sound_is_written_again() {
    let mut shell = layers_read();
    shell.send(Event::SoloLayer(Some(1)));
    assert!(layers(&shell).cards[1].soloed);
    // A reconnect writes the part's sound again, every layer on.
    shell.sent.clear();
    shell.reconnect_keyboard();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let alone = written(&[((0, 5), 0), ((0, 14), 1), ((0, 23), 0), ((0, 32), 0)]);
    assert!(sets(&sent, &alone), "the solo written again");
    assert!(layers(&shell).cards[1].soloed);
}

#[test]
fn a_layer_out_of_range_is_left_alone() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerKeys { low: 48, high: 72 });
    shell.sent.clear();
    shell.send(Event::ResetLayer(29));
    shell.send(Event::ToggleFollowsModulation(29));
    assert_eq!(shell.sent, []);
    assert_eq!(layers(&shell).cards[0].detail, "C3–C5");
}

#[test]
fn switching_a_layer_on_or_off_leaves_which_is_edited() {
    let mut shell = layers_read();
    shell.send(Event::EditAllLayers(true));
    shell.send(Event::ToggleLayer(2));
    assert!(layers(&shell).all, "still All");
    shell.send(Event::EditAllLayers(false));
    assert!(layers(&shell).cards[0].chosen, "still layer 1");
}

#[test]
fn reset_clears_what_an_lfo_moves() {
    let mut shell = layers_read();
    assert_eq!(layers(&shell).movers[0].targets, []);
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Filter,
        value: 20,
    });
    assert_eq!(layers(&shell).movers[0].targets, [Section::Filter]);
    shell.send(Event::ResetEditor);
    let view = layers(&shell);
    assert_eq!(view.movers[0].targets, []);
    assert_eq!(view.movers[0].link, "", "it moves nothing");
}

#[test]
fn reset_clears_what_an_lfo_moves_on_every_layer() {
    let mut shell = layers_read();
    shell.send(Event::EditAllLayers(true));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Filter,
        value: 20,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo2Amp,
        value: -30,
    });
    shell.send(Event::ResetEditor);
    for layer in 0..4 {
        shell.send(Event::EditAllLayers(false));
        shell.send(Event::SelectLayer(layer));
        let view = layers(&shell);
        assert_eq!(view.movers[0].targets, [], "layer {layer}");
        assert_eq!(view.movers[1].targets, [], "layer {layer}");
    }
}

#[test]
fn the_filter_type_chosen_says_what_it_does() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::FilterType,
        value: 3,
    });
    let filter = layer_control(&mut shell, LayerControl::FilterType);
    assert_eq!(filter.text, "High pass");
    assert_eq!(filter.about, shared::words::about("High pass"));
    assert_ne!(filter.about, "");
    assert_eq!(layer_control(&mut shell, LayerControl::Cutoff).about, "");
}

#[test]
fn with_every_layer_a_block_says_what_varies() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 90,
    });
    assert!(layers(&shell).path[2].detail.starts_with("Cutoff 90"));
    shell.send(Event::EditAllLayers(true));
    let view = layers(&shell);
    assert!(
        view.path[2].detail.starts_with("Cutoff varies"),
        "{}",
        view.path[2].detail
    );
    assert!(!view.path[1].detail.contains("varies"), "the same on each");
}

#[test]
fn the_layers_tab_shows_the_layer_as_the_sound_flows() {
    let mut shell = layers_read();
    let view = layers(&shell);
    // The diagram: the sound's path through the layer, then what moves it.
    let names = |blocks: &[BlockView]| blocks.iter().map(|b| b.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&view.path), ["Wave", "Pitch", "Filter", "Amp"]);
    assert_eq!(names(&view.movers), ["LFO 1", "LFO 2", "Step LFO"]);
    assert_eq!(names(&view.shared), ["Mix", "Modulation"]);
    assert_eq!(view.shared[0].summary, "1 & 2 Separate");
    // The wave block names the wave read.
    assert_eq!(view.path[0].summary, "Fng.EB1 mf A");
    // A layer's keys and velocities are the mix's, named for the layer.
    shell.send(Event::ShowSection(Section::Mix));
    let titles: Vec<String> = layers(&shell).groups.into_iter().map(|g| g.title).collect();
    assert_eq!(titles, ["Combining", "Layer 1 · fades"]);
    shell.send(Event::ShowSection(Section::Wave));
    // One part at a time: the wave first, then each part's own cards.
    assert_eq!(view.section, Section::Wave);
    let titles: Vec<&str> = view.groups.iter().map(|g| g.title.as_str()).collect();
    assert_eq!(titles, ["Strength & grit"]);
    shell.send(Event::ShowSection(Section::Amp));
    let amp = layers(&shell);
    assert!(amp.wave.is_none(), "the wave shows with the Wave part");
    shell.send(Event::ShowSection(Section::Pitch));
    let pitch = layers(&shell);
    let envelope = envelope_group(&pitch.groups);
    assert_eq!(envelope.envelope.len(), 6, "the pitch envelope drawn too");
    assert!(amp.path[3].selected);
    shell.send(Event::ShowSection(Section::Wave));
}

#[test]
fn the_layers_tab_reads_the_sound_and_edits_it() {
    let mut shell = layers_read();
    let view = layers(&shell);
    assert_eq!(view.status, None);
    let editor = shell.view().editor.unwrap();
    assert_eq!(editor.title, "Layers · JUNO Piano 1");
    assert_eq!(view.flow, "Layer 1 · how the sound flows");
    let waves: Vec<&str> = view.cards.iter().map(|c| c.wave.as_str()).collect();
    assert_eq!(
        waves,
        [
            "Fng.EB1 mf A",
            "Fng.EB1 mf B",
            "Fng.EB1 mf C",
            "Fng.EB1 ff A"
        ]
    );
    assert!(view.cards.iter().all(|c| c.on));
    assert!(view.cards[0].selected);
    assert_eq!(view.wave.unwrap().detail, "Group 1 · 291");
    assert_eq!(layer_control(&mut shell, LayerControl::Cutoff).text, "40");
    shell.send(Event::ShowSection(Section::Amp));
    let groups = layers(&shell).groups;
    assert_eq!(envelope_group(&groups).envelope.len(), 6);

    // Layer 2's cutoff: written to tone 2, shown as changed.
    shell.send(Event::SelectLayer(1));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 110,
    });
    shell.assert_sent(go_keys::sound_bytes(1, &BTreeMap::from([((2, 0x49), 110)])));
    let control = layer_control(&mut shell, LayerControl::Cutoff);
    assert_eq!((control.text.as_str(), control.edited), ("110", true));
    let view = layers(&shell);
    assert!(view.cards[1].edited && !view.cards[0].edited);
    assert!(shell.view().editor.unwrap().edited);

    // Back as the sound had it.
    shell.sent.clear();
    shell.send(Event::ResetLayerControl(LayerControl::Cutoff));
    shell.assert_sent(go_keys::sound_bytes(1, &BTreeMap::from([((2, 0x49), 40)])));
    assert!(!shell.view().editor.unwrap().edited);
}

#[test]
fn solo_plays_one_layer_until_the_tab_changes() {
    let mut shell = layers_read();
    shell.send(Event::SoloLayer(Some(2)));
    let solo: BTreeMap<(u8, u8), u8> = (0..4u8)
        .map(|l| ((0, 5 + 9 * l), u8::from(l == 2)))
        .collect();
    shell.assert_sent(go_keys::sound_bytes(1, &solo));
    assert!(layers(&shell).cards[2].soloed);
    assert!(
        !shell.view().editor.unwrap().edited,
        "a solo isn't a change"
    );

    shell.sent.clear();
    shell.send(Event::ShowTab(Tab::Part));
    let all: BTreeMap<(u8, u8), u8> = (0..4u8).map(|l| ((0, 5 + 9 * l), 1)).collect();
    shell.assert_sent(go_keys::sound_bytes(1, &all));
}

#[test]
fn a_solo_holds_while_the_layer_is_edited_until_a_layer_switches() {
    let mut shell = layers_read();
    shell.send(Event::SelectLayer(2));
    shell.send(Event::SoloLayer(Some(2)));
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 40,
    });
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(
        !sets(&sent, &written(&[((0, 5), 1)])),
        "layer 1 not switched back on"
    );
    assert!(layers(&shell).cards[2].soloed, "still soloed");

    // Switching a layer on or off changes what plays: the solo ends.
    shell.send(Event::ToggleLayer(0));
    assert!(!layers(&shell).cards[2].soloed);
}

#[test]
fn waves_step_and_come_in_stereo_pairs() {
    let mut shell = layers_read();
    shell.send(Event::StepWave(true));
    assert_eq!(layers(&shell).wave.unwrap().name, "Fng.EB1 mf B");

    shell.send(Event::SearchWaves(Some("ac.pno*p".into())));
    let picker = shell.view().waves.unwrap();
    assert!(picker.rows.iter().all(|row| !row.name.ends_with(" R")));
    assert_eq!(picker.rows[0].name, "Ac.Pno*p A");
    shell.sent.clear();
    shell.send(Event::SetWave {
        group: 1,
        number: 1,
    });
    // Internal, group 1, left 1, right 2: one message from 27 on.
    assert_eq!(
        go_keys::writes(&shell.sent[0].1),
        [(
            [0x11, 0x00, 0x20, 0x27],
            Vec::from([0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 2])
        )]
    );
    assert_eq!(layers(&shell).wave.unwrap().detail, "Group 1 · 1–2 stereo");
    shell.send(Event::SearchWaves(None));
    assert_eq!(shell.view().waves, None);
}

#[test]
fn a_layer_copies_onto_another_even_of_another_sound() {
    let mut shell = layers_read();
    assert_eq!(layers(&shell).paste, None, "nothing copied yet");
    shell.send(Event::SelectLayer(1));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 110,
    });
    shell.send(Event::CopyLayer(1));
    assert_eq!(
        layers(&shell).paste,
        Some(PasteView {
            layer: 1,
            sound: Some("JUNO Piano 1".into())
        })
    );

    // Onto layer 4, switched off first: it takes layer 2's tone, as
    // changed, and plays.
    shell.send(Event::SelectLayer(3));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Switch,
        value: 0,
    });
    shell.sent.clear();
    shell.send(Event::PasteLayer(3));
    // Its switch, then its whole tone but its route switches (17–26),
    // which stay its own: 1·292 where it had 1·294, cutoff 110.
    let writes = go_keys::writes(&shell.sent[0].1);
    assert_eq!(writes[0], ([0x11, 0x00, 0x10, 5 + 9 * 3], Vec::from([1])));
    assert_eq!(
        (writes[1].0, writes[1].1.len()),
        ([0x11, 0x00, 0x26, 0x00], 0x17)
    );
    let (address, tone) = &writes[2];
    assert_eq!(
        (*address, tone.len()),
        ([0x11, 0x00, 0x26, 0x27], 154 - 0x27)
    );
    assert_eq!((tone[0x2F - 0x27], tone[0x49 - 0x27]), (4, 110));
    let view = layers(&shell);
    assert_eq!(view.cards[3].wave, "Fng.EB1 mf B");
    assert!(view.cards[3].on && view.cards[3].edited);
    assert_eq!(layer_control(&mut shell, LayerControl::Cutoff).text, "110");

    // Still there for the next sound, once it's read.
    shell.send(Event::Next);
    shell.receive(sound_replies(1));
    assert_eq!(
        layers(&shell).paste,
        Some(PasteView {
            layer: 1,
            sound: Some("JUNO Piano 1".into())
        })
    );
}

#[test]
fn a_layer_plays_a_range_of_keys_and_velocities() {
    let mut shell = layers_read();
    shell.send(Event::ShowSection(Section::Mix));
    let card = |shell: &Shell| layers(shell).cards[0].clone();
    assert_eq!(card(&shell).detail, "All keys");
    assert_eq!((layers(&shell).first, layers(&shell).last), (36, 96));
    assert_eq!((card(&shell).low, card(&shell).high), (0, 127));
    assert_eq!(
        (card(&shell).velocity_low, card(&shell).velocity_high),
        (1, 127)
    );
    assert!(!layers(&shell).velocity_layers, "the test sound's: off");
    let pairs: Vec<String> = layers(&shell)
        .pairs
        .into_iter()
        .map(|pair| pair.label)
        .collect();
    assert_eq!(pairs, ["Separate", "Separate"]);
    // Where the part plays: every key, as it was added.
    assert_eq!(
        (layers(&shell).part.low, layers(&shell).part.high),
        (0, 127)
    );

    // Up to B3: the left hand.
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyHigh,
        value: 59,
    });
    shell.assert_sent(go_keys::sound_bytes(1, &BTreeMap::from([((0, 7), 59)])));
    assert_eq!(card(&shell).detail, "Up to B3");
    assert!(card(&shell).edited);

    // The lowest key can't pass the highest.
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyLow,
        value: 70,
    });
    assert_eq!(card(&shell).detail, "B3");
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyLow,
        value: 48,
    });
    assert_eq!(card(&shell).detail, "C3–B3");

    // The keyboard's lowest key means every key below it too.
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyLow,
        value: 36,
    });
    shell.assert_sent(go_keys::sound_bytes(1, &BTreeMap::from([((0, 6), 0)])));
    assert_eq!(card(&shell).detail, "Up to B3");

    // Fading in over the six keys below.
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyFadeLow,
        value: 6,
    });
    shell.assert_sent(go_keys::sound_bytes(1, &BTreeMap::from([((0, 8), 6)])));
    assert_eq!(card(&shell).fade_low, 6, "drawn on its lane");

    // Only when played hard.
    shell.send(Event::SetLayerControl {
        control: LayerControl::VelocityLow,
        value: 122,
    });
    assert_eq!(card(&shell).detail, "Up to B3 · Velocity 122–127");

    // Reset puts its ranges back too.
    shell.send(Event::ResetLayer(0));
    assert_eq!(card(&shell).detail, "All keys");
    assert!(!shell.view().editor.unwrap().edited);
}

#[test]
fn a_new_sound_forgets_layer_changes_and_is_read_again() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 110,
    });
    shell.sent.clear();
    shell.send(Event::Next);
    let bytes = &shell.sent[0].1;
    assert!(bytes.ends_with(&go_keys::read_sound(1)), "read again");
    assert_eq!(layers(&shell).status, Some(LayersStatus::Reading));
}

#[test]
fn every_playing_layer_can_be_edited_at_once() {
    let mut shell = layers_read();
    // Layer 4 off: left alone.
    shell.send(Event::ToggleLayer(3));
    shell.send(Event::SelectLayer(1));
    // Layer 3's cutoff differs: 60 against the others' 40.
    shell.send(Event::SelectLayer(2));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 60,
    });
    shell.send(Event::SelectLayer(0));
    shell.send(Event::EditAllLayers(true));
    let view = layers(&shell);
    assert_eq!(view.flow, "All playing layers · how the sound flows");
    let selected: Vec<bool> = view.cards.iter().map(|c| c.selected).collect();
    assert_eq!(selected, [true, true, true, false], "every playing layer");
    shell.send(Event::ShowSection(Section::Mix));
    let titles: Vec<String> = layers(&shell).groups.into_iter().map(|g| g.title).collect();
    assert_eq!(
        titles,
        ["Combining"],
        "a layer's keys and velocities are its own"
    );
    shell.send(Event::ShowSection(Section::Filter));

    // A knob moves each by the same amount, keeping their difference.
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 50,
    });
    shell.assert_sent(go_keys::sound_bytes(
        1,
        &BTreeMap::from([((1, 0x49), 50), ((2, 0x49), 50), ((3, 0x49), 70)]),
    ));

    // A choice is set alike.
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::FilterType,
        value: 2,
    });
    shell.assert_sent(go_keys::sound_bytes(
        1,
        &BTreeMap::from([((1, 0x48), 2), ((2, 0x48), 2), ((3, 0x48), 2)]),
    ));

    // Keys stay each layer's own.
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::VelocityLow,
        value: 100,
    });
    shell.assert_sent(go_keys::sound_bytes(1, &BTreeMap::from([((0, 10), 100)])));

    // Reset puts each back as the sound had it: 40 for all three.
    shell.sent.clear();
    shell.send(Event::ResetLayerControl(LayerControl::Cutoff));
    shell.assert_sent(go_keys::sound_bytes(
        1,
        &BTreeMap::from([((1, 0x49), 40), ((2, 0x49), 40), ((3, 0x49), 40)]),
    ));

    // Off again: one layer.
    shell.send(Event::EditAllLayers(false));
    assert_eq!(layers(&shell).flow, "Layer 1 · how the sound flows");
}

/// The keyboard takes a value of several bytes (a wave's number, an LFO's
/// rate) only whole: a change to one of its bytes is kept and sent as the
/// whole value, and so is putting it back.

#[test]
fn each_tab_s_reset_puts_back_everything_it_shows() {
    let mut shell = layers_read();
    let set = |shell: &mut Shell, control, value| {
        shell.send(Event::SetLayerControl { control, value });
    };
    // Layers: knobs on every layer, a wave, a layer pasted and switched,
    // keys, the whole sound, the step LFO.
    shell.send(Event::EditAllLayers(true));
    set(&mut shell, LayerControl::Cutoff, 100);
    set(&mut shell, LayerControl::Lfo1Rate, 140);
    set(&mut shell, LayerControl::Lfo1FadeTime, 90);
    shell.send(Event::EditAllLayers(false));
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    shell.send(Event::CopyLayer(0));
    shell.send(Event::PasteLayer(2));
    shell.send(Event::ToggleLayer(3));
    shell.send(Event::SelectLayer(1));
    shell.send(Event::SetLayerKeys { low: 48, high: 72 });
    set(&mut shell, LayerControl::VelocityLow, 90);
    set(&mut shell, LayerControl::Structure12, 4);
    set(&mut shell, LayerControl::Booster34, 3);
    set(&mut shell, LayerControl::Lfo2Wave, 12);
    set(&mut shell, LayerControl::Step3, -20);
    set(&mut shell, LayerControl::FxmSwitch, 1);
    set(&mut shell, LayerControl::RandomPitch, 13);
    // Modulation: a target, an amount, a layer that stops following.
    set(&mut shell, LayerControl::ModTarget2, 2);
    set(&mut shell, LayerControl::ModAmount2, 30);
    shell.send(Event::ToggleFollowsModulation(2));

    // Everything written since the sound was read, by address: the last
    // byte written to each.
    let since = shell.sent.len();
    shell.send(Event::ResetEditor);
    assert!(
        !shell.view().editor.unwrap().edited,
        "Layers: nothing changed"
    );
    assert!(layers(&shell).cards.iter().all(|card| !card.edited));

    // The bytes written back are the sound's own.
    let original = sound_replies(1);
    let sound: BTreeMap<[u8; 4], u8> = go_keys::writes(&original)
        .into_iter()
        .flat_map(|(address, data)| bytes_at(address, &data))
        .collect();
    let written: BTreeMap<[u8; 4], u8> = shell.sent[since..]
        .iter()
        .flat_map(|(_, bytes)| go_keys::writes(bytes))
        .flat_map(|(address, data)| bytes_at(address, &data))
        .collect();
    assert!(!written.is_empty());
    for (address, byte) in &written {
        assert_eq!(sound.get(address), Some(byte), "{address:02X?}");
    }
}

#[test]
fn all_layers_sets_rates_and_random_pitch_alike() {
    let mut shell = layers_read();
    shell.send(Event::SelectLayer(1));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Rate,
        value: 125,
    });
    shell.send(Event::SelectLayer(0));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Rate,
        value: 100,
    });
    shell.send(Event::EditAllLayers(true));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Rate,
        value: 110,
    });
    shell.send(Event::SelectLayer(1));
    assert_eq!(
        layer_control(&mut shell, LayerControl::Lfo1Rate).value,
        110,
        "the same rate, not past 127 into tempo"
    );
}

#[test]
fn velocity_ranges_say_when_the_sound_doesn_t_use_them() {
    let mut shell = layers_read();
    shell.send(Event::ShowSection(Section::Mix));
    let note = |shell: &Shell| {
        layers(shell)
            .groups
            .into_iter()
            .find(|g| g.title == "Layer 1 · fades")
            .unwrap()
            .note
    };
    // The test sound's mix table has 0 there: Off.
    assert!(note(&shell).contains("Velocity layers"), "{}", note(&shell));
    shell.send(Event::SetLayerControl {
        control: LayerControl::VelocityControl,
        value: 1,
    });
    assert_eq!(
        shell.sent.last().unwrap().1,
        go_keys::sound_bytes(1, &BTreeMap::from([((0, 0x04), 1)]))
    );
    assert_eq!(note(&shell), "");
    assert_eq!(
        layer_control(&mut shell, LayerControl::VelocityControl).text,
        "On"
    );
}

#[test]
fn resetting_one_end_of_a_range_keeps_it_in_order() {
    let mut shell = layers_read();
    // The sound's velocities are 1–127; Softest 60, then Hardest 30 pushes
    // it down to 30 too (the ends can't cross).
    shell.send(Event::SetLayerControl {
        control: LayerControl::VelocityLow,
        value: 60,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::VelocityHigh,
        value: 30,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::VelocityLow,
        value: 10,
    });
    // Hardest back to the sound's 127, then Softest to its 1: in order.
    shell.send(Event::ResetLayerControl(LayerControl::VelocityHigh));
    shell.send(Event::ResetLayerControl(LayerControl::VelocityLow));
    let card = layers(&shell).cards[0].clone();
    let (low, high) = (card.velocity_low, card.velocity_high);
    assert!(low <= high, "{low}–{high}");
}

#[test]
fn the_whole_sound_and_the_step_lfo() {
    let mut shell = layers_read();

    // A whole-sound setting is written once, even with every layer edited.
    shell.send(Event::EditAllLayers(true));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Structure12,
        value: 4,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::Booster12,
        value: 2,
    });
    assert_eq!(
        shell.sent,
        [
            (
                "go".to_string(),
                go_keys::sound_bytes(1, &BTreeMap::from([((0, 0x00), 4)]))
            ),
            (
                "go".to_string(),
                go_keys::sound_bytes(1, &BTreeMap::from([((0, 0x01), 2)]))
            ),
        ]
    );
    assert_eq!(
        layer_control(&mut shell, LayerControl::Structure12).text,
        "5 Ring, 2 filters"
    );
    assert!(shell.view().editor.unwrap().edited);
    shell.send(Event::EditAllLayers(false));

    // The step LFO: its block says whether an LFO plays it.
    let step = |shell: &Shell| layers(shell).movers[2].link.clone();
    assert_eq!(step(&shell), "", "no LFO plays it");
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Wave,
        value: 12,
    });
    assert_eq!(step(&shell), "played by LFO 1");
    shell.send(Event::ShowSection(Section::Step));
    let groups = layers(&shell).groups;
    let group = group_with(&groups, Setting::Layer(LayerControl::StepType));
    assert_eq!(group.steps.len(), 16);
    assert_eq!(group.controls.len(), 1, "the step type");
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Step5,
        value: 12,
    });
    shell.assert_sent(go_keys::sound_bytes(
        1,
        &BTreeMap::from([((1, 128 + 0x0E), 76)]),
    ));
}

#[test]
fn every_setting_explains_itself() {
    let mut shell = layers_read();
    let texts = shell.texts.clone().unwrap();
    let help = |setting: Setting| {
        texts
            .settings
            .iter()
            .find(|text| text.setting == setting)
            .map(|text| text.help.clone())
            .unwrap_or_default()
    };
    let shown = |groups: &[GroupView]| -> Vec<Setting> {
        groups
            .iter()
            .flat_map(|g| &g.controls)
            .map(|c| c.setting)
            .collect()
    };
    let layer = shown(&layers(&shell).groups);
    assert!(layer.iter().all(|&setting| !help(setting).is_empty()));
    shell.send(Event::ShowTab(Tab::Part));
    let part = shown(&shell.view().editor.unwrap().groups);
    assert!(part.iter().all(|&setting| !help(setting).is_empty()));
    assert!(
        texts
            .blocks
            .iter()
            .any(|block| block.section == Section::Filter && !block.what.is_empty())
    );
}

#[test]
fn the_layers_tab_says_why_it_cant_edit() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    assert_eq!(layers(&shell).status, Some(LayersStatus::NotConnected));
    // Connected from its button: read at once.
    shell.connect_keyboard();
    assert_eq!(layers(&shell).status, Some(LayersStatus::Reading));
    shell.send(Event::Open(Place::Category {
        bank: Bank::Gm2Drums,
        category: Category::Drums,
    }));
    let kit = shell.listed()[0];
    shell.send(Event::Select(kit));
    // A kit is read instead, in its own tab view.
    let editor = shell.view().editor.unwrap();
    assert_eq!(editor.layers, None);
    assert_eq!(editor.drum_kit.unwrap().status, Some(LayersStatus::Reading));
}

#[test]
fn on_the_mac_layers_have_no_tab() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::Start {
        platform: Platform::Mac,
        seed: vec![1; 32],
    });
    shell.send(Event::ToggleEditor);
    let tabs: Vec<Tab> = shell
        .view()
        .editor
        .unwrap()
        .tabs
        .iter()
        .map(|t| t.tab)
        .collect();
    assert_eq!(tabs, [Tab::Part, Tab::Changed]);
    shell.send(Event::ShowTab(Tab::Layers));
    assert_eq!(tab(&shell), Tab::Part);
    assert_eq!(shell.view().editor.unwrap().layers, None, "not built");
}

#[test]
fn a_solo_of_a_layer_that_isn_t_there_does_nothing() {
    let mut shell = layers_read();
    shell.send(Event::SoloLayer(Some(7)));
    assert_eq!(shell.sent, []);
}

#[test]
fn a_layer_toggles_and_its_keys_and_the_tab_reset() {
    let mut shell = layers_read();
    shell.send(Event::ToggleLayer(2));
    let view = layers(&shell);
    assert!(!view.cards[2].on);
    assert!(view.cards[0].chosen, "switching it doesn't pick it");
    shell.send(Event::ToggleLayer(2));
    assert!(layers(&shell).cards[2].on);

    // Both ends back at once, though the low end can't pass the high one:
    // shown, and written to the keyboard.
    shell.send(Event::SelectLayer(2));
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyHigh,
        value: 50,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::KeyLow,
        value: 50,
    });
    assert_ne!(layers(&shell).cards[2].detail, "All keys");
    shell.sent.clear();
    shell.send(Event::ResetLayerKeys);
    assert_eq!(layers(&shell).cards[2].detail, "All keys");
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    // Layer 3's row of the tone mix table: its keys from 5 + 9 × 2 + 1.
    assert!(
        sets(&sent, &written(&[((0, 24), 0), ((0, 25), 127)])),
        "both ends written back"
    );

    // Reset puts back what the tab showing changes.
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 110,
    });
    assert!(shell.view().editor.unwrap().edited);
    shell.send(Event::ResetEditor);
    assert!(!shell.view().editor.unwrap().edited);
    shell.send(Event::ShowTab(Tab::Part));
    shell.set(Control::Pan, 30);
    shell.send(Event::ResetEditor);
    assert!(!shell.view().editor.unwrap().edited);
}

#[test]
fn settings_that_do_nothing_as_the_sound_is_are_marked() {
    let mut shell = layers_read();
    let active = |shell: &mut Shell, control| layer_control(shell, control).active;
    let set = |shell: &mut Shell, control, value| {
        shell.send(Event::SetLayerControl { control, value });
    };
    // The booster drives structures 3 and 4 only (Parameter Guide p. 7).
    assert!(!active(&mut shell, LayerControl::Booster12), "1 Separate");
    set(&mut shell, LayerControl::Structure12, 2);
    assert!(
        active(&mut shell, LayerControl::Booster12),
        "3 Mixed, boosted"
    );
    // With a structure of 2–10, layer 1's pan moves come from layer 2's
    // (p. 10); layer 2's own count.
    assert!(!active(&mut shell, LayerControl::AlternatePan));
    assert!(!active(&mut shell, LayerControl::Pan), "its own pan too");
    shell.send(Event::SelectLayer(1));
    assert!(active(&mut shell, LayerControl::AlternatePan));
    shell.send(Event::SelectLayer(0));

    // A filter that's off has nothing to set; Low pass 2 and 3 ignore
    // resonance (p. 8).
    set(&mut shell, LayerControl::FilterType, 0);
    assert!(!active(&mut shell, LayerControl::Cutoff));
    set(&mut shell, LayerControl::FilterType, 5);
    assert!(active(&mut shell, LayerControl::Cutoff));
    assert!(!active(&mut shell, LayerControl::Resonance));
    set(&mut shell, LayerControl::FilterType, 1);
    assert!(active(&mut shell, LayerControl::Resonance));

    // FXM's colour and depth, with FXM on.
    set(&mut shell, LayerControl::FxmSwitch, 0);
    assert!(!active(&mut shell, LayerControl::FxmDepth));
    set(&mut shell, LayerControl::FxmSwitch, 1);
    assert!(active(&mut shell, LayerControl::FxmDepth));

    // Chaos ignores the rate (p. 11); the rate's detune isn't for note
    // values.
    set(&mut shell, LayerControl::Lfo1Wave, 10);
    assert!(!active(&mut shell, LayerControl::Lfo1Rate));
    set(&mut shell, LayerControl::Lfo1Wave, 0);
    set(&mut shell, LayerControl::Lfo1Rate, 130);
    assert!(!active(&mut shell, LayerControl::Lfo1RateDetune));
    set(&mut shell, LayerControl::Lfo1Rate, 60);
    assert!(active(&mut shell, LayerControl::Lfo1RateDetune));

    // Velocity ranges, with Velocity layers On.
    assert!(
        !active(&mut shell, LayerControl::VelocityFadeLow),
        "the test sound's: off"
    );
    set(&mut shell, LayerControl::VelocityControl, 1);
    assert!(active(&mut shell, LayerControl::VelocityFadeLow));
}

#[test]
fn part_settings_that_do_nothing_are_marked() {
    let mut shell = layers_read();
    shell.send(Event::ShowTab(Tab::Part));
    let active = |shell: &Shell, control: Control| {
        shell
            .view()
            .editor
            .unwrap()
            .groups
            .into_iter()
            .flat_map(|group| group.controls)
            .find(|c| c.setting == Setting::Part(control))
            .unwrap()
            .active
    };
    shell.set(Control::Glide, 0);
    assert!(!active(&shell, Control::GlideTime));
    shell.set(Control::Mono, 1);
    assert!(!active(&shell, Control::Legato), "Poly");
    shell.set(Control::Mono, 0);
    assert!(active(&shell, Control::Legato), "Mono");
    assert!(
        !active(&shell, Control::TuningKey),
        "Equal: the same in every key"
    );
    shell.set(Control::Temperament, 1);
    assert!(active(&shell, Control::TuningKey));
}

#[test]
fn a_combining_pair_says_where_only_one_of_it_plays() {
    // Where one layer of a pair doesn't sound, the other plays as
    // Separate, whatever the structure (the Parameter Guide, p. 7).
    let mut shell = layers_read();
    shell.send(Event::ShowSection(Section::Mix));
    let apart = |shell: &Shell| -> Vec<bool> {
        layers(shell)
            .pairs
            .iter()
            .map(|pair| pair.partly_apart)
            .collect()
    };
    let set = |shell: &mut Shell, control, value| {
        shell.send(Event::SetLayerControl { control, value });
    };
    set(&mut shell, LayerControl::Structure12, 4);
    assert_eq!(apart(&shell), [false, false], "both on every key");
    set(&mut shell, LayerControl::KeyHigh, 60);
    assert_eq!(apart(&shell), [true, false], "layer 1 stops at C4");
    set(&mut shell, LayerControl::Structure12, 0);
    assert_eq!(apart(&shell), [false, false], "Separate anyway");
    // A layer off, in a pair that combines.
    set(&mut shell, LayerControl::Structure34, 2);
    shell.send(Event::ToggleLayer(3));
    assert_eq!(apart(&shell), [false, true]);
    // Velocities count only while Velocity layers is On.
    shell.send(Event::ToggleLayer(3));
    shell.send(Event::SelectLayer(2));
    set(&mut shell, LayerControl::VelocityLow, 90);
    assert_eq!(apart(&shell), [false, false]);
    set(&mut shell, LayerControl::VelocityControl, 1);
    assert_eq!(apart(&shell), [false, true]);
    // Where the part plays: layer 1 stops at C4, but the part plays only
    // below it, where both layers sound.
    set(&mut shell, LayerControl::VelocityControl, 0);
    shell.send(Event::SelectLayer(0));
    set(&mut shell, LayerControl::Structure12, 4);
    assert!(apart(&shell)[0]);
    shell.send(Event::SetKeys {
        part: 0,
        low: 36,
        high: 59,
    });
    assert!(!apart(&shell)[0], "the part never reaches C4");
}

#[test]
fn a_layer_s_velocities_move_as_one_write() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::VelocityHigh,
        value: 30,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::VelocityLow,
        value: 10,
    });
    let velocities = |shell: &Shell| {
        let card = layers(shell).cards[0].clone();
        (card.velocity_low, card.velocity_high)
    };

    // Moved up past the old hardest: both ends in one write.
    shell.sent.clear();
    shell.send(Event::SetLayerVelocities { low: 50, high: 90 });
    shell.assert_sent(go_keys::sound_bytes(
        1,
        &BTreeMap::from([((0, 10), 50), ((0, 11), 90)]),
    ));
    assert_eq!(velocities(&shell), (50, 90));

    // Ends given the wrong way round are put in order, from 1.
    shell.send(Event::SetLayerVelocities { low: 127, high: 0 });
    assert_eq!(velocities(&shell), (1, 127));
}

#[test]
fn each_pair_says_which_layers_it_combines() {
    let mut shell = layers_read();
    shell.send(Event::ShowSection(Section::Mix));
    let pairs: Vec<Vec<u8>> = layers(&shell)
        .pairs
        .into_iter()
        .map(|pair| pair.layers)
        .collect();
    assert_eq!(pairs, [[0, 1], [2, 3]]);
}

/// The Changed tab's layer settings: each one's name and value.
fn changed_layers(shell: &Shell) -> Vec<(String, String)> {
    shell
        .view()
        .editor
        .unwrap()
        .changed
        .unwrap()
        .layers
        .into_iter()
        .map(|row| (row.label, row.text))
        .collect()
}

#[test]
fn the_changed_tab_lists_each_layer_s_settings_and_resets_one() {
    let mut shell = layers_read();
    let set = |shell: &mut Shell, control, value| {
        shell.send(Event::SetLayerControl { control, value });
    };
    set(&mut shell, LayerControl::Cutoff, 100);
    set(&mut shell, LayerControl::AmpAttack, 20);
    shell.send(Event::SelectLayer(1));
    shell.send(Event::SetWave {
        group: 1,
        number: 1,
    });
    set(&mut shell, LayerControl::BiasLevel, 30);
    set(&mut shell, LayerControl::Structure12, 4);
    shell.send(Event::ToggleLayer(3));
    shell.send(Event::ShowTab(Tab::Changed));
    let changes = shell.view().editor.unwrap().changed.unwrap();
    assert_eq!(changes.part, [], "the part's unchanged");
    let names: Vec<String> = changes.layers.iter().map(|row| row.label.clone()).collect();
    assert_eq!(
        names,
        [
            "Layer 1 · Filter · Cutoff",
            "Layer 1 · Amp · Attack",
            "Layer 2 · Wave",
            "Layer 2 · Amp · Bias · Level",
            "Layer 4",
            "Mix · Combining 1 & 2",
        ],
        "layer by layer, then the whole sound's; named by block, and by \
         group where the block has two of a name"
    );
    assert_eq!(changed_layers(&shell)[0].1, "100");
    assert_eq!(changed_layers(&shell)[2].1, "Ac.Pno*p A", "its wave");
    assert_eq!(changed_layers(&shell)[4].1, "Off", "layer 4 switched off");
    let change = |index: usize| changes.layers[index].change;
    assert_eq!(
        change(0),
        Change::Layer {
            layer: 0,
            control: LayerControl::Cutoff
        }
    );
    assert_eq!(change(2), Change::Wave(1));
    assert_eq!(change(5), Change::Sound(LayerControl::Structure12));

    // Layer 1's cutoff back, with layer 2 selected and every layer edited
    // at once: layer 1's alone, and the selection kept.
    shell.send(Event::EditAllLayers(true));
    shell.sent.clear();
    shell.send(Event::ResetChange(change(0)));
    assert_ne!(shell.sent.len(), 0, "written");
    let names: Vec<String> = changed_layers(&shell)
        .into_iter()
        .map(|row| row.0)
        .collect();
    assert_eq!(names[0], "Layer 1 · Amp · Attack");
    assert_eq!(names.len(), 5);
    shell.send(Event::ResetChange(Change::Wave(1)));
    shell.send(Event::ResetChange(Change::Sound(LayerControl::Structure12)));
    let names: Vec<String> = changed_layers(&shell)
        .into_iter()
        .map(|row| row.0)
        .collect();
    assert_eq!(
        names,
        [
            "Layer 1 · Amp · Attack",
            "Layer 2 · Amp · Bias · Level",
            "Layer 4"
        ]
    );
    shell.send(Event::ShowTab(Tab::Layers));
    let reached = |shell: &Shell| {
        layers(shell)
            .cards
            .iter()
            .filter(|card| card.selected)
            .map(|card| card.layer)
            .collect::<Vec<u8>>()
    };
    assert!(reached(&shell).len() > 1, "still every layer at once");
    shell.send(Event::EditAllLayers(false));
    assert_eq!(reached(&shell), [1], "layer 2 still selected");
    shell.send(Event::ShowTab(Tab::Changed));

    // Its Reset puts back everything listed.
    shell.send(Event::ResetEditor);
    assert_eq!(changed_layers(&shell), []);
    assert!(!shell.view().editor.unwrap().edited);
}

/// The diagram's block for `section`.
fn block(shell: &Shell, section: Section) -> BlockView {
    let view = layers(shell);
    view.path
        .into_iter()
        .chain(view.movers)
        .chain(view.shared)
        .find(|block| block.section == section)
        .unwrap_or_else(|| panic!("{section:?} drawn"))
}

fn set_layer(shell: &mut Shell, control: LayerControl, value: i16) {
    shell.send(Event::SetLayerControl { control, value });
}

#[test]
fn a_block_s_reset_puts_back_that_block_of_the_selected_layer() {
    let mut shell = layers_read();
    set_layer(&mut shell, LayerControl::Cutoff, 90);
    set_layer(&mut shell, LayerControl::Level, 50);
    shell.send(Event::SelectLayer(1));
    set_layer(&mut shell, LayerControl::Cutoff, 80);
    shell.send(Event::SelectLayer(0));
    shell.sent.clear();
    shell.send(Event::ResetSection(Section::Filter));
    let cutoff = LayerControl::Cutoff.places(0, 0).next().unwrap();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(
        sets(&sent, &written(&[(cutoff, 40)])),
        "the cutoff written back"
    );
    assert!(
        !block(&shell, Section::Filter).edited,
        "the filter put back"
    );
    assert!(block(&shell, Section::Amp).edited, "the amp left alone");
    shell.send(Event::SelectLayer(1));
    assert!(
        block(&shell, Section::Filter).edited,
        "layer 2's left alone"
    );
}

#[test]
fn with_every_layer_a_block_s_reset_puts_back_each() {
    let mut shell = layers_read();
    shell.send(Event::EditAllLayers(true));
    set_layer(&mut shell, LayerControl::Cutoff, 90);
    shell.sent.clear();
    shell.send(Event::ResetSection(Section::Filter));
    assert_ne!(shell.sent, [], "sent");
    for layer in 0..4 {
        shell.send(Event::EditAllLayers(false));
        shell.send(Event::SelectLayer(layer));
        assert!(!block(&shell, Section::Filter).edited, "layer {layer}");
    }
}

#[test]
fn the_mix_and_modulation_reset_whole() {
    let mut shell = layers_read();
    set_layer(&mut shell, LayerControl::Structure12, 4);
    shell.send(Event::SetLayerKeys { low: 48, high: 72 });
    shell.send(Event::SelectLayer(2));
    shell.send(Event::SetLayerKeys { low: 40, high: 60 });
    shell.send(Event::ToggleFollowsModulation(1));
    set_layer(&mut shell, LayerControl::Cutoff, 90);
    assert!(block(&shell, Section::Mix).edited);
    assert!(block(&shell, Section::Modulation).edited);
    shell.sent.clear();
    shell.send(Event::ResetSection(Section::Mix));
    assert_ne!(shell.sent, [], "sent");
    assert!(!block(&shell, Section::Mix).edited, "the mix put back");
    let cards = layers(&shell).cards;
    assert_eq!((cards[0].low, cards[2].low), (0, 0), "every layer's keys");
    assert!(block(&shell, Section::Modulation).edited, "modulation left");
    shell.send(Event::ResetSection(Section::Modulation));
    assert!(!block(&shell, Section::Modulation).edited);
    assert!(
        block(&shell, Section::Filter).edited,
        "the filter left alone"
    );
}

#[test]
fn the_editor_window_s_reset_puts_back_the_layers_whichever_tab_shows() {
    let mut shell = layers_read();
    shell.send(Event::ShowEditorWindow(true));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Filter,
        value: 20,
    });
    shell.send(Event::ShowTab(Tab::Part));
    let edited = |shell: &Shell| match shell.view().editor_window {
        Some(EditorWindowView::Layers(window)) => window.edited,
        other => panic!("not layers: {other:?}"),
    };
    assert!(edited(&shell));
    shell.send(Event::ResetLayers);
    assert!(!edited(&shell));
    shell.send(Event::ShowTab(Tab::Layers));
    assert_eq!(layers(&shell).movers[0].targets, []);
}

#[test]
fn the_part_tab_says_what_s_changed_in_the_layers() {
    let mut shell = layers_read();
    shell.send(Event::ShowTab(Tab::Part));
    let editor = shell.view().editor.unwrap();
    assert_eq!(editor.layers_line, "As the sound was made");
    assert_eq!(editor.kit_line, "");
    assert!(!shell.view().editing_kit);
    shell.send(Event::ShowTab(Tab::Layers));
    shell.send(Event::SetLayerControl {
        control: LayerControl::Lfo1Filter,
        value: 20,
    });
    shell.send(Event::ShowTab(Tab::Part));
    assert_eq!(
        shell.view().editor.unwrap().layers_line,
        "1 setting changed"
    );
}

#[test]
fn a_layer_soloed_is_heard_even_switched_off_and_the_others_aren_t_until_it_ends() {
    let mut shell = layers_read();
    shell.send(Event::ToggleLayer(3));
    shell.send(Event::SoloLayer(Some(3)));
    let heard = |shell: &Shell| -> Vec<bool> {
        layers(shell).cards.iter().map(|card| card.heard).collect()
    };
    assert_eq!(heard(&shell), [false, false, false, true]);
    assert!(!layers(&shell).cards[3].on, "its own switch stays off");

    // Ended: as the sound has it again, layer 4 off.
    shell.send(Event::SoloLayer(None));
    assert_eq!(heard(&shell), [true, true, true, false]);
}

#[test]
fn waves_picked_on_two_layers_are_two_steps() {
    let mut shell = layers_read();
    shell.send(Event::SetWave {
        group: 1,
        number: 1,
    });
    shell.send(Event::SelectLayer(1));
    shell.send(Event::SetWave {
        group: 1,
        number: 3,
    });
    shell.send(Event::Undo);
    shell.send(Event::SelectLayer(0));
    assert_eq!(
        layers(&shell).wave.unwrap().detail,
        "Group 1 · 1–2 stereo",
        "a step of its own"
    );
}

#[test]
fn a_layer_past_the_last_picks_the_last() {
    let written = |layer: u8| {
        let mut shell = layers_read();
        shell.send(Event::SelectLayer(layer));
        shell.sent.clear();
        shell.send(Event::SetLayerControl {
            control: LayerControl::Level,
            value: 50,
        });
        shell.sent.clone()
    };
    assert_ne!(written(3), Vec::new());
    assert_eq!(written(9), written(3));
}

#[test]
fn a_sound_read_whole_is_redrawn() {
    let mut shell = editing_piano();
    shell.send(Event::ShowTab(Tab::Layers));
    let renders = shell.renders;
    shell.receive(sound_replies(1));
    assert_eq!(layers(&shell).status, None);
    assert!(shell.renders > renders, "redrawn");
}

/// `control`'s value on each layer, from layer 1 to 4, as part 1's sound
/// on the simulated keyboard holds it.
fn on_each_layer(shell: &Shell, control: LayerControl) -> Vec<i16> {
    (0..4).map(|layer| held(shell, layer, control)).collect()
}

/// `control`'s value on layer `layer` of part 1's sound, as the simulated
/// keyboard holds it.
fn held(shell: &Shell, layer: u8, control: LayerControl) -> i16 {
    control.value(layer, |(block, index)| {
        let address = go_keys::sound_byte(1, block, usize::from(index));
        shell.keyboard.get(crate::sim::linear(address)).unwrap()
    })
}

#[test]
fn every_layer_at_once_still_moves_one_layer_s_range_and_switch() {
    let mut shell = layers_read();
    let keys = on_each_layer(&shell, LayerControl::KeyLow);
    shell.send(Event::SelectLayer(1));
    shell.send(Event::EditAllLayers(true));
    set_layer(&mut shell, LayerControl::KeyLow, 40);
    let mut expected = keys;
    expected[1] = 40;
    assert_eq!(on_each_layer(&shell, LayerControl::KeyLow), expected);
}

#[test]
fn every_layer_at_once_takes_a_choice_as_it_is_not_as_a_step() {
    // A filter type is a choice: each layer gets it, not its own moved by
    // as much.
    let mut shell = layers_read();
    shell.send(Event::SelectLayer(1));
    set_layer(&mut shell, LayerControl::FilterType, 3);
    shell.send(Event::SelectLayer(0));
    shell.send(Event::EditAllLayers(true));
    set_layer(&mut shell, LayerControl::FilterType, 2);
    assert_eq!(
        on_each_layer(&shell, LayerControl::FilterType),
        [2, 2, 2, 2]
    );
}

#[test]
fn a_range_s_ends_can_t_cross() {
    let mut shell = layers_read();
    set_layer(&mut shell, LayerControl::KeyLow, 60);
    set_layer(&mut shell, LayerControl::KeyHigh, 50);
    assert_eq!(held(&shell, 0, LayerControl::KeyHigh), 60);
    set_layer(&mut shell, LayerControl::VelocityHigh, 90);
    set_layer(&mut shell, LayerControl::VelocityLow, 100);
    assert_eq!(held(&shell, 0, LayerControl::VelocityLow), 90);
    set_layer(&mut shell, LayerControl::VelocityLow, 30);
    set_layer(&mut shell, LayerControl::VelocityHigh, 20);
    assert_eq!(held(&shell, 0, LayerControl::VelocityHigh), 30);
    // The top key reaching the keyboard's last takes in every key past it.
    set_layer(&mut shell, LayerControl::KeyHigh, i16::from(go_keys::LAST));
    assert_eq!(held(&shell, 0, LayerControl::KeyHigh), 127);
}

#[test]
fn the_wave_section_reset_puts_the_wave_back() {
    let mut shell = layers_read();
    let before = layers(&shell).cards[0].wave.clone();
    shell.send(Event::ShowSection(Section::Wave));
    shell.send(Event::SearchWaves(Some(String::new())));
    shell.send(Event::SetWave {
        group: 1,
        number: 761,
    });
    shell.send(Event::SearchWaves(None));
    assert_ne!(layers(&shell).cards[0].wave, before);
    shell.send(Event::ResetSection(Section::Wave));
    assert_eq!(layers(&shell).cards[0].wave, before);
}

#[test]
fn a_layer_past_the_fourth_is_neither_copied_nor_soloed() {
    let mut shell = layers_read();
    shell.send(Event::CopyLayer(4));
    shell.sent.clear();
    shell.send(Event::PasteLayer(1));
    assert_eq!(shell.sent, [], "nothing copied");
    shell.send(Event::SoloLayer(Some(4)));
    assert_eq!(shell.sent, [], "nothing soloed");
    assert!(layers(&shell).cards.iter().all(|card| !card.soloed));
}

#[test]
fn a_layer_s_wave_reads_no_wave_at_0_and_its_numbers_if_unknown() {
    let mut shell = editing_piano();
    shell.send(Event::ShowTab(Tab::Layers));
    // Layer 1 no wave; layer 2 group 1 · 65535, which no wave is.
    shell.receive(sound_replies_tweaked(
        1,
        [98, 99, 100, 101],
        |layer, tone| match layer {
            0 => tone[0x28..0x30].fill(0),
            1 => tone[0x2C..0x30].copy_from_slice(&[15, 15, 15, 15]),
            _ => {}
        },
    ));
    let cards = layers(&shell).cards;
    assert_eq!(cards[0].wave, "No wave");
    assert_eq!(cards[1].wave, "Wave 1·65535");
}

#[test]
fn a_velocity_curve_is_drawn_and_nothing_else_is() {
    let mut shell = layers_read();
    for curve in [
        LayerControl::CutoffVelocityCurve,
        LayerControl::FilterEnvVelocityCurve,
        LayerControl::AmpVelocityCurve,
    ] {
        assert_eq!(layer_control(&mut shell, curve).kind, ControlKind::Curves);
    }
    assert_eq!(
        layer_control(&mut shell, LayerControl::Cutoff).kind,
        ControlKind::Knob
    );
}

#[test]
fn only_the_mix_and_modulation_reset_the_whole_sound() {
    let shell = layers_read();
    let view = layers(&shell);
    let blocks: Vec<_> = [view.path, view.movers, view.shared].concat();
    let whole: Vec<Section> = blocks
        .iter()
        .filter(|block| block.resets_whole_sound)
        .map(|block| block.section)
        .collect();
    assert!(blocks.len() > whole.len());
    assert!(whole.contains(&Section::Mix), "{whole:?}");
    assert!(whole.contains(&Section::Modulation), "{whole:?}");
    assert!(
        whole
            .iter()
            .all(|section| matches!(section, Section::Mix | Section::Modulation)),
        "{whole:?}"
    );
}
