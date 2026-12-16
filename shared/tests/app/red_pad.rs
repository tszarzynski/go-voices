//! The red pad: what it moves, and which layers follow it.

use crate::shell::*;

#[test]
fn resetting_whether_a_layer_follows_keeps_its_reversed_switch() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    show_red_pad(&mut shell);
    // Layer 1's first switch reversed.
    shell.receive(sound_replies_tweaked(
        1,
        [98, 99, 100, 101],
        |layer, tone| {
            if layer == 0 {
                tone[0x17] = 2;
            }
        },
    ));
    shell.send(Event::ToggleFollowsModulation(0));
    assert!(!follows(&shell)[0]);
    shell.sent.clear();
    shell.send(Event::ResetLayerControl(LayerControl::FollowsModulation));
    assert!(
        sent_contains(&shell, &written(&[((1, 0x17), 2)])),
        "reversed again: {:02X?}",
        shell.sent
    );
    assert!(!shell.view().editor.unwrap().edited);
}

#[test]
fn resetting_a_target_leaves_a_layer_made_to_follow_following() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    show_red_pad(&mut shell);
    // Layer 3 doesn't follow, then is made to.
    shell.receive(sound_replies_tweaked(
        1,
        [98, 99, 100, 101],
        |layer, tone| {
            if layer == 2 {
                tone[0x17] = 0;
            }
        },
    ));
    shell.send(Event::ToggleFollowsModulation(2));
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget2,
        value: 2,
    });
    shell.sent.clear();
    shell.send(Event::ResetLayerControl(LayerControl::ModTarget2));
    assert!(
        !sent_contains(&shell, &written(&[((3, 0x18), 0)])),
        "{:02X?}",
        shell.sent
    );
    assert!(follows(&shell)[2]);
}

#[test]
fn setting_a_target_leaves_layers_that_ignore_the_red_pad_alone() {
    // Route 2 free (source 0): no layer follows, though layer 2 has a
    // switch for it left on.
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    show_red_pad(&mut shell);
    shell.receive(sound_replies_tweaked(
        1,
        [99, 0, 100, 101],
        |layer, tone| {
            if layer == 1 {
                tone[0x17 + 4] = 1;
            }
        },
    ));
    assert_eq!(follows(&shell), [false; 4]);
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget2,
        value: 2,
    });
    assert_eq!(follows(&shell), [false; 4], "still: none chose to");
}

#[test]
fn resetting_a_target_puts_back_the_switches_it_set() {
    let mut shell = layers_read();
    show_red_pad(&mut shell);
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget2,
        value: 2,
    });
    assert!(shell.view().editor.unwrap().edited);
    shell.send(Event::ResetLayerControl(LayerControl::ModTarget2));
    assert!(!shell.view().editor.unwrap().edited, "nothing left changed");
    assert!(!layers(&shell).shared[1].edited);
}

#[test]
fn a_new_target_reaches_the_layers_that_follow() {
    let mut shell = modulation_read_with([98, 99, 100, 101]);
    // Layer 2 stops following; the others follow (switch 1 on).
    shell.send(Event::ToggleFollowsModulation(1));
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget2,
        value: 2,
    });
    // Target 2's switch (17 + 1) on for layers 1, 3 and 4, not 2.
    let sent = &shell.sent[0].1;
    for tone in [1u8, 3, 4] {
        assert!(
            contains(sent, &written(&[((tone, 0x18), 1)])),
            "layer {tone}"
        );
    }
    assert!(!contains(sent, &written(&[((2, 0x18), 1)])));
}

#[test]
fn following_again_keeps_a_reversed_switch() {
    // Layer 1's target 2 reversed, as a sound may have it.
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    show_red_pad(&mut shell);
    shell.receive(sound_replies_tweaked(
        1,
        [98, 99, 100, 101],
        |layer, tone| {
            if layer == 0 {
                tone[0x18] = 2;
            }
        },
    ));
    shell.send(Event::ToggleFollowsModulation(0));
    shell.sent.clear();
    shell.send(Event::ToggleFollowsModulation(0));
    // Its 4 switches written back: 1 and the reversed 2, then on.
    let switches = go_keys::writes(&shell.sent[0].1)
        .into_iter()
        .find(|(address, _)| address == &[0x11, 0x00, 0x20, 0x17])
        .map(|(_, data)| data);
    assert_eq!(switches, Some(Vec::from([1, 2, 1, 1])));
}

#[test]
fn following_a_free_route_gives_it_cc_1_and_resetting_takes_it_back() {
    let mut shell = modulation_read_with([99, 0, 100, 101]);
    // Layers follow nothing yet on route 2: switch one on.
    shell.send(Event::ToggleFollowsModulation(0));
    assert!(
        sent_contains(&shell, &written(&[((layer::COMMON, 0x34), 1)])),
        "route 2's source: CC 1"
    );
    // Back off, and nothing's left changed.
    shell.send(Event::ToggleFollowsModulation(0));
    assert!(!shell.view().editor.unwrap().edited);

    // A target, then its reset: the source goes back too.
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget1,
        value: 2,
    });
    shell.send(Event::ResetLayerControl(LayerControl::ModTarget1));
    assert!(!shell.view().editor.unwrap().edited, "nothing left changed");
}

#[test]
fn paste_keeps_the_layer_s_own_route_switches() {
    let mut shell = layers_read();
    show_red_pad(&mut shell);
    shell.send(Event::ToggleFollowsModulation(0)); // layer 1 off the pad
    shell.send(Event::ShowTab(Tab::Layers));
    shell.send(Event::CopyLayer(0));
    shell.sent.clear();
    shell.send(Event::PasteLayer(1));
    show_red_pad(&mut shell);
    let follows: Vec<bool> = modulation(&shell).follows.iter().map(|f| f.on).collect();
    assert_eq!(follows, [false, true, true, true], "layer 2 still follows");
}

#[test]
fn a_free_route_s_layers_don_t_follow_until_it_has_a_source() {
    // Route 2 off (source 0), and the layers' switches for route 1 (the
    // first off one is route 2's, whose switches are 0) … set them on.
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    show_red_pad(&mut shell);
    shell.receive(sound_replies_tweaked(1, [99, 0, 100, 101], |_, tone| {
        tone[0x17 + 4] = 1; // route 2's first switch
    }));
    assert_eq!(follows(&shell), [false; 4], "no source: nothing follows");
    shell.sent.clear();
    shell.send(Event::ToggleFollowsModulation(0));
    assert!(
        sent_contains(&shell, &written(&[((layer::COMMON, 0x34), 1)])),
        "following gives the route CC 1"
    );
    assert!(follows(&shell)[0]);
}

#[test]
fn the_red_pad_block_edits_the_pad_s_route() {
    let mut shell = layers_read();
    // A part setting, which the Layers tab's Reset leaves alone.
    shell.send(Event::SetControl {
        control: Control::AnalogFeel,
        value: 100,
    });
    show_red_pad(&mut shell);
    shell.sent.clear();
    let editor = shell.view().editor.unwrap();
    assert!(!editor.edited, "nothing of the Layers tab's changed yet");
    assert_eq!(modulation(&shell).shared[1].summary, "All layers follow");
    let group = modulation_group(&shell);
    assert!(
        group.note.contains("red pad") && group.note.contains("silver"),
        "both pads explained: {}",
        group.note
    );
    assert_eq!(
        layer_control(&mut shell, LayerControl::ModTarget1).text,
        "Vibrato (LFO 1)"
    );
    assert_eq!(
        layer_control(&mut shell, LayerControl::ModAmount1).text,
        "+10"
    );
    assert_eq!(
        layer_control(&mut shell, LayerControl::ModTarget2).text,
        "Off"
    );
    assert_eq!(follows(&shell), [true; 4], "every layer follows it");
    let first = &modulation(&shell).follows[0];
    assert_eq!(
        (first.label.as_str(), first.wave.as_str(), first.plays),
        ("Layer 1", "Fng.EB1 mf A", true)
    );

    // Route 1 (the pad's, source 98): its second target and amount. Its
    // source is left alone.
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget2,
        value: 2,
    });
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModAmount2,
        value: 40,
    });
    // Target 2's switch on too, for each layer that follows the route.
    assert_eq!(
        shell.sent,
        [
            (
                "go".to_string(),
                go_keys::sound_bytes(
                    1,
                    &BTreeMap::from([
                        ((layer::COMMON, 0x2E), 2),
                        ((1, 0x18), 1),
                        ((2, 0x18), 1),
                        ((3, 0x18), 1),
                        ((4, 0x18), 1),
                    ])
                )
            ),
            (
                "go".to_string(),
                go_keys::sound_bytes(1, &BTreeMap::from([((layer::COMMON, 0x2F), 104)]))
            ),
        ]
    );
    assert_eq!(
        layer_control(&mut shell, LayerControl::ModTarget2).text,
        "Cutoff"
    );
    assert!(shell.view().editor.unwrap().edited);

    // Layer 2 stops following it: its 4 switches for route 1.
    shell.sent.clear();
    shell.send(Event::ToggleFollowsModulation(1));
    let off: BTreeMap<(u8, u8), u8> = (0x17..0x1B).map(|i| ((2, i), 0)).collect();
    shell.assert_sent(go_keys::sound_bytes(1, &off));
    assert_eq!(follows(&shell), [true, false, true, true]);

    assert_eq!(modulation(&shell).shared[1].link, "moves Vibrato · Cutoff");

    // The Layers tab's Reset: the modulation back as the sound had it; the
    // part's analog feel stays.
    shell.send(Event::ResetEditor);
    assert!(!shell.view().editor.unwrap().edited);
    assert_eq!(
        layer_control(&mut shell, LayerControl::ModTarget2).text,
        "Off"
    );
    assert_eq!(follows(&shell), [true; 4]);
    shell.send(Event::ShowTab(Tab::Part));
    assert!(shell.view().editor.unwrap().edited);
}

#[test]
fn the_red_pad_is_the_layers_tab_s() {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget2,
        value: 2,
    });
    assert!(shell.view().editor.unwrap().edited, "the Layers tab's");
    assert!(
        layers(&shell).cards.iter().all(|card| !card.edited),
        "no one layer's"
    );
    // Not the Part tab's: its Reset leaves it.
    shell.send(Event::ShowTab(Tab::Part));
    assert!(!shell.view().editor.unwrap().edited);
    shell.send(Event::ResetEditor);
    show_red_pad(&mut shell);
    assert_eq!(
        layer_control(&mut shell, LayerControl::ModTarget2).text,
        "Cutoff"
    );
    shell.send(Event::ResetEditor);
    assert_eq!(
        layer_control(&mut shell, LayerControl::ModTarget2).text,
        "Off"
    );
}

#[test]
fn a_free_route_is_given_cc_1() {
    // No route on the pad or CC 1: route 2 is off.
    let mut shell = modulation_read_with([99, 0, 100, 101]);
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget1,
        value: 2,
    });
    shell.assert_sent(go_keys::sound_bytes(
        1,
        &BTreeMap::from([((layer::COMMON, 0x34), 1), ((layer::COMMON, 0x35), 2)]),
    ));
    // Now on CC 1, it's still the route edited.
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModAmount1,
        value: 30,
    });
    shell.assert_sent(go_keys::sound_bytes(
        1,
        &BTreeMap::from([((layer::COMMON, 0x36), 94)]),
    ));
}

/// A route's target, amount and the layers following it (each switch's
/// value), as shown, for each target set.
type Move = (String, i16, Vec<i16>);

#[test]
fn the_sound_s_other_routes_are_shown_to_edit() {
    // Route 2 on velocity: cutoff +30, on layers 1 and 2. Route 3 on
    // aftertouch, which the GO:KEYS doesn't send: level −20, on every layer.
    // Route 4 on CC 64, the hold pedal's: reverb +30, on no layer.
    let replies = sound_replies_routed(
        1,
        [98, 102, 97, 64],
        |layer, tone| {
            if layer < 2 {
                tone[0x17 + 4] = 1;
            }
            tone[0x17 + 8] = 1;
        },
        |common| {
            common[0x2B + 9 + 1..0x2B + 9 + 3].copy_from_slice(&[2, 64 + 30]);
            common[0x2B + 18 + 1..0x2B + 18 + 3].copy_from_slice(&[4, 64 - 20]);
            common[0x2B + 27 + 1..0x2B + 27 + 3].copy_from_slice(&[8, 64 + 30]);
        },
    );
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    shell.send(Event::ToggleEditor);
    show_red_pad(&mut shell);
    shell.receive(replies);
    let routes = modulation(&shell).routes;
    let seen: Vec<(u8, String, Vec<Move>, bool)> = routes
        .into_iter()
        .map(|route| {
            let moves = route
                .targets
                .into_iter()
                .filter(|target| target.target.value != 0)
                .map(|target| {
                    (
                        target.target.text,
                        target.amount.value,
                        target.layers.iter().map(|layer| layer.value).collect(),
                    )
                })
                .collect();
            (route.route, route.source.text, moves, route.note.is_empty())
        })
        .collect();
    assert_eq!(
        seen,
        [
            (
                1,
                "Velocity".into(),
                vec![("Cutoff".into(), 30, vec![1, 1, 0, 0])],
                true
            ),
            (
                2,
                "Aftertouch".into(),
                vec![("Level".into(), -20, vec![1, 1, 1, 1])],
                false
            ),
            (
                3,
                "Pedal (CC 64)".into(),
                vec![("Reverb".into(), 30, vec![0, 0, 0, 0])],
                true
            ),
        ],
        "the red pad's own route is the block's; aftertouch's says it does nothing"
    );
    assert!(!modulation(&shell).route_free, "all four in use");
    // Not in the other blocks.
    shell.send(Event::ShowSection(Section::Mix));
    assert_eq!(modulation(&shell).routes, []);
}

#[test]
fn layer_switch_turns_on_the_sound_s_tmt_control_and_its_reset_puts_it_back() {
    let mut shell = modulation_read_with([98, 99, 100, 101]);
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget1,
        value: 28,
    });
    assert!(
        sent_contains(&shell, &written(&[(layer::TMT_CONTROL, 1)])),
        "the switch on: {:02X?}",
        shell.sent
    );

    // Another target: the switch as the sound had it.
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget1,
        value: 2,
    });
    assert!(sent_contains(&shell, &written(&[(layer::TMT_CONTROL, 0)])));

    // Again, then reset: nothing left changed.
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget1,
        value: 28,
    });
    shell.send(Event::ResetLayerControl(LayerControl::ModTarget1));
    assert!(!shell.view().editor.unwrap().edited, "nothing left changed");
}

#[test]
fn a_layer_set_to_follow_or_not_is_written_so() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    show_red_pad(&mut shell);
    // Layer 1 follows the pad's first target.
    shell.receive(sound_replies_tweaked(
        1,
        [98, 99, 100, 101],
        |layer, tone| {
            if layer == 0 {
                tone[0x17] = 1;
            }
        },
    ));
    assert!(follows(&shell)[0]);
    for (value, byte) in [(0, 0), (1, 1)] {
        shell.sent.clear();
        shell.send(Event::SetLayerControl {
            control: LayerControl::FollowsModulation,
            value,
        });
        assert_eq!(follows(&shell)[0], value == 1);
        let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
        assert!(
            sets(&sent, &written(&[((1, 0x17), byte)])),
            "set to {value}: {:02X?}",
            shell.sent
        );
    }
}

#[test]
fn a_layer_made_to_follow_leaves_the_pad_s_route_as_it_is() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    show_red_pad(&mut shell);
    // The pad's route is the first (source 98); layer 1 doesn't follow it.
    shell.receive(sound_replies_tweaked(
        1,
        [98, 99, 100, 101],
        |layer, tone| {
            if layer == 0 {
                tone[0x17] = 0;
            }
        },
    ));
    assert!(!follows(&shell)[0]);
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::FollowsModulation,
        value: 1,
    });
    assert!(follows(&shell)[0]);
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let source = layer::route_source(0);
    assert!(
        !sets(&sent, &written(&[(source, layer::CC1_SOURCE)])),
        "the pad's source written over: {:02X?}",
        shell.sent
    );
}

#[test]
fn a_free_route_s_target_turned_off_still_keeps_cc_1() {
    // Route 2 off (source 0), with a target of its own: turned off, that's
    // still a change on the route, so its CC 1 stays.
    let mut shell = editing_piano();
    show_red_pad(&mut shell);
    shell.receive(sound_replies_routed(
        1,
        [99, 0, 100, 101],
        |_, _| {},
        |common| common[0x35] = 3,
    ));
    shell.sent.clear();
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget1,
        value: 0,
    });
    assert!(
        sent_contains(
            &shell,
            &written(&[((layer::COMMON, 0x34), 1), ((layer::COMMON, 0x35), 0)])
        ),
        "{:02X?}",
        shell.sent
    );
    assert!(shell.view().editor.unwrap().edited);
}
