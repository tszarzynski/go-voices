//! The sound's modulation routes other than the red pad's: edited in the
//! Modulation block.

use crate::shell::*;

fn route(shell: &Shell, route: u8) -> RouteView {
    modulation(shell)
        .routes
        .into_iter()
        .find(|view| view.route == route)
        .unwrap()
}

fn set(shell: &mut Shell, route: u8, part: RoutePart, value: i16) {
    shell.send(Event::SetRoute { route, part, value });
}

/// Every byte sent since the last clear, one after another.
fn sent(shell: &Shell) -> Vec<u8> {
    shell
        .sent
        .iter()
        .flat_map(|(_, bytes)| bytes.clone())
        .collect()
}

/// The places of route `route` of the edited sound: its source, then a
/// target's (from 0) target and amount, as `written` takes them.
const fn source_of(route: u8) -> (u8, u8) {
    (layer::COMMON, 0x2B + 9 * route)
}

const fn target_of(route: u8, target: u8) -> (u8, u8) {
    (layer::COMMON, 0x2B + 9 * route + 1 + 2 * target)
}

/// Layer `layer`'s switch for route `route`'s target `target`.
const fn switch_of(layer: u8, route: u8, target: u8) -> (u8, u8) {
    (layer + 1, 0x17 + 4 * route + target)
}

#[test]
fn a_route_added_takes_the_last_free_one_and_moves_what_it_s_set_to() {
    // The red pad's route the first, the rest free.
    let mut shell = modulation_read_with([98, 0, 0, 0]);
    assert!(modulation(&shell).route_free);
    assert_eq!(modulation(&shell).routes, []);

    shell.send(Event::AddRoute);
    assert!(sets(&sent(&shell), &written(&[(source_of(3), 102)])));
    let added = route(&shell, 3);
    assert_eq!(added.title, "Route 4");
    assert_eq!(added.source.text, "Velocity");
    assert!(added.edited);
    assert!(
        !added
            .source
            .choices
            .iter()
            .any(|choice| choice.label == "Red pad"),
        "the red pad's is its own"
    );

    // Velocity on the cutoff: every playing layer follows it at first.
    shell.sent.clear();
    set(&mut shell, 3, RoutePart::Target(0), 2);
    let mut want: Vec<((u8, u8), u8)> = Vec::from([(target_of(3, 0), 2)]);
    want.extend((0..4).map(|layer| (switch_of(layer, 3, 0), 1)));
    assert!(
        sets(&sent(&shell), &written(&want)),
        "{:02X?}",
        sent(&shell)
    );
    set(&mut shell, 3, RoutePart::Amount(0), 40);
    set(
        &mut shell,
        3,
        RoutePart::Switch {
            target: 0,
            layer: 1,
        },
        2,
    );
    let cutoff = &route(&shell, 3).targets[0];
    assert_eq!(cutoff.target.text, "Cutoff");
    assert_eq!(cutoff.amount.text, "+40");
    let layers: Vec<&str> = cutoff
        .layers
        .iter()
        .map(|layer| layer.text.as_str())
        .collect();
    assert_eq!(layers, ["On", "Reverse", "On", "On"]);
    assert!(sets(
        &sent(&shell),
        &written(&[((layer::COMMON, 0x2B + 27 + 2), 64 + 40)])
    ));

    // Another target for it: the layers set apart stay as they are.
    for layer in 0..4 {
        set(&mut shell, 3, RoutePart::Switch { target: 0, layer }, 0);
    }
    set(&mut shell, 3, RoutePart::Target(0), 1);
    assert!(
        route(&shell, 3).targets[0]
            .layers
            .iter()
            .all(|layer| layer.text == "Off")
    );

    // The other targets wait for one: nothing to set until then.
    let second = &route(&shell, 3).targets[1];
    assert_eq!(second.target.text, "Off");
    assert!(!second.amount.active && !second.layers[0].active);
}

#[test]
fn a_route_of_the_sound_s_own_leaves_the_red_pad_its_route() {
    // No route in use: the red pad's is the first free one.
    let mut shell = modulation_read_with([0, 0, 0, 0]);
    for _ in 0..3 {
        shell.send(Event::AddRoute);
    }
    let routes: Vec<u8> = modulation(&shell).routes.iter().map(|r| r.route).collect();
    assert_eq!(routes, [1, 2, 3], "the last free ones");
    assert!(!modulation(&shell).route_free, "the first is the red pad's");

    // CC 1 is the red pad's: not a source another route can take.
    shell.sent.clear();
    set(&mut shell, 3, RoutePart::Source, 1);
    set(&mut shell, 3, RoutePart::Source, 98);
    assert_eq!(sent(&shell), Vec::<u8>::new());

    // The red pad's moves go to its own route, the first.
    shell.send(Event::SetLayerControl {
        control: LayerControl::ModTarget1,
        value: 2,
    });
    assert!(sets(
        &sent(&shell),
        &written(&[(source_of(0), 1), (target_of(0, 0), 2)])
    ));
    let routes: Vec<u8> = modulation(&shell).routes.iter().map(|r| r.route).collect();
    assert_eq!(routes, [1, 2, 3], "unchanged");

    // A route's own source set to LFO 1 stays: it isn't the red pad's.
    set(&mut shell, 2, RoutePart::Source, 105);
    assert_eq!(route(&shell, 2).source.text, "LFO 1");
}

#[test]
fn a_route_removed_moves_nothing_and_a_reset_brings_the_sound_s_back() {
    let replies = sound_replies_routed(
        1,
        [98, 102, 0, 0],
        |_, tone| tone[0x17 + 4] = 1,
        |common| common[0x2B + 9 + 1..0x2B + 9 + 3].copy_from_slice(&[2, 64 + 30]),
    );
    let mut shell = editing_piano();
    show_red_pad(&mut shell);
    shell.receive(replies);
    assert_eq!(route(&shell, 1).targets[0].target.text, "Cutoff");
    assert!(!route(&shell, 1).edited);

    shell.sent.clear();
    shell.send(Event::RemoveRoute(1));
    assert!(sets(
        &sent(&shell),
        &written(&[
            (source_of(1), 0),
            (target_of(1, 0), 0),
            (switch_of(0, 1, 0), 0)
        ])
    ));
    assert_eq!(modulation(&shell).routes, []);

    // The Modulation block's reset: the sound's route as it was.
    shell.send(Event::ResetSection(Section::Modulation));
    let back = route(&shell, 1);
    assert_eq!(back.source.text, "Velocity");
    assert_eq!(back.targets[0].amount.value, 30);
    assert!(!back.edited);

    // A part of it back on its own.
    set(&mut shell, 1, RoutePart::Amount(0), -10);
    assert!(route(&shell, 1).targets[0].amount.edited);
    shell.send(Event::ResetRoutePart {
        route: 1,
        part: RoutePart::Amount(0),
    });
    assert_eq!(route(&shell, 1).targets[0].amount.value, 30);
}

#[test]
fn a_route_removed_is_listed_where_the_red_pad_s_has_none_yet() {
    // The sound's own route the first, the red pad given none: its route
    // the first free one, the second.
    let replies = sound_replies_routed(
        1,
        [102, 0, 0, 0],
        |_, tone| tone[0x17] = 1,
        |common| common[0x2B + 1..0x2B + 3].copy_from_slice(&[2, 64 + 30]),
    );
    let mut shell = editing_piano();
    show_red_pad(&mut shell);
    shell.receive(replies);
    shell.send(Event::RemoveRoute(0));
    shell.send(Event::ShowTab(Tab::Changed));
    let changes = shell.view().editor.unwrap().changed.unwrap();
    let rows: Vec<(String, String)> = changes
        .layers
        .iter()
        .map(|row| (row.label.clone(), row.text.clone()))
        .collect();
    assert_eq!(rows, [("Modulation · Route 1".into(), "Removed".into())]);
    shell.send(Event::ResetChange(Change::Route(0)));
    show_red_pad(&mut shell);
    assert_eq!(route(&shell, 0).source.text, "Velocity");
}

#[test]
fn a_preset_keeps_a_route_of_the_sound_s_own() {
    let mut shell = modulation_read_with([98, 0, 0, 0]);
    shell.send(Event::AddRoute);
    set(&mut shell, 3, RoutePart::Source, 105);
    set(&mut shell, 3, RoutePart::Target(0), 5);
    shell.send(Event::SavePreset {
        name: "Wobble".into(),
    });
    let change = written(&[(source_of(3), 105), (target_of(3, 0), 5)]);

    // A relaunch: written again when the keyboard connects.
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    relaunched.connect_keyboard();
    assert!(sets(&sent(&relaunched), &change));
}

#[test]
fn the_changed_tab_lists_a_route_changed_whole() {
    let mut shell = modulation_read_with([98, 0, 0, 0]);
    shell.send(Event::AddRoute);
    set(&mut shell, 3, RoutePart::Source, 106);
    set(&mut shell, 3, RoutePart::Target(0), 5);
    shell.send(Event::ShowTab(Tab::Changed));
    let changes = shell.view().editor.unwrap().changed.unwrap();
    let rows: Vec<(String, String)> = changes
        .layers
        .iter()
        .map(|row| (row.label.clone(), row.text.clone()))
        .collect();
    assert_eq!(
        rows,
        [("Modulation · Route 4".into(), "LFO 2 → Pan".into())]
    );
    shell.send(Event::ResetChange(Change::Route(3)));
    let changes = shell.view().editor.unwrap().changed.unwrap();
    assert_eq!(changes.layers, []);
}
