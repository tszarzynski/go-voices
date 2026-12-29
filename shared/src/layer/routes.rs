//! The red pad's modulation route: where it is, its places, and which layers follow it.

use super::*;
use crate::words;

/// Whether layer `layer` follows the sound's modulation route: its switches
/// for it on, and the route given a source.
#[must_use]
pub fn follows(layer: u8, byte: impl Fn(Place) -> u8) -> bool {
    modulation_route(&byte).is_some_and(|route| {
        byte(route_source(route)) != 0 && LayerControl::FollowsModulation.value(layer, &byte) == 1
    })
}

/// Where route `route`'s source is.
#[must_use]
pub const fn route_source(route: u8) -> Place {
    (COMMON, ROUTES + ROUTE_SIZE * route)
}

/// Where route `route`'s target `target` is (both from 0).
pub(super) const fn route_target(route: u8, target: u8) -> Place {
    (COMMON, route_source(route).1 + 1 + 2 * target)
}

/// Where the amount of route `route`'s target `target` is (both from 0).
pub(super) const fn route_amount(route: u8, target: u8) -> Place {
    (COMMON, route_source(route).1 + 2 + 2 * target)
}

/// Where layer `layer`'s switch for route `route`'s target `target` is (all
/// from 0).
#[must_use]
pub const fn route_switch(layer: u8, route: u8, target: u8) -> Place {
    (layer + 1, ROUTE_SWITCHES + ROUTE_TARGETS * route + target)
}

/// Roland's TMT Control Switch (Patch Common `28`).
///
/// A route moving "Layer switch" only switches layers with it on (heard,
/// 5 December 2026: the red pad switched layers only once it was on; every
/// sound read had it off).
pub const TMT_CONTROL: Place = (COMMON, 0x28);

/// The target "Layer switch" (Roland's TMT).
pub const LAYER_SWITCH: u8 = 28;

/// Whether a route with a source moves "Layer switch".
pub fn switches_layers(byte: impl Fn(Place) -> u8) -> bool {
    (0..ROUTE_COUNT).any(|route| {
        byte(route_source(route)) != 0
            && (0..ROUTE_TARGETS).any(|target| byte(route_target(route, target)) == LAYER_SWITCH)
    })
}

/// Every place of route `route` but its source: its targets and amounts,
/// and each layer's switches for it.
pub fn route_places(route: u8) -> impl Iterator<Item = Place> {
    let (_, source) = route_source(route);
    (source + 1..source + ROUTE_SIZE)
        .map(|index| (COMMON, index))
        .chain((0..LAYERS).flat_map(move |layer| {
            (0..ROUTE_TARGETS).map(move |target| route_switch(layer, route, target))
        }))
}

/// The sound's modulation route: the one the red modulation pad drives
/// (the GO:KEYS sounds' own, or one on CC 1), or else the first that's off.
/// `None` if every route is in use for something else.
#[must_use]
pub fn modulation_route(byte: impl Fn(Place) -> u8) -> Option<u8> {
    let source = |route: u8| byte(route_source(route));
    [PAD_SOURCE, CC1_SOURCE, 0]
        .into_iter()
        .find_map(|wanted| (0..ROUTE_COUNT).find(|&route| source(route) == wanted))
}

/// Whether `place` is part of the sound's modulation: its common settings
/// (the routes), or a tone's switches for them.
#[must_use]
pub fn in_modulation((block, index): Place) -> bool {
    let routes = ROUTES..ROUTES + ROUTE_SIZE * ROUTE_COUNT;
    let switches = ROUTE_SWITCHES..ROUTE_SWITCHES + ROUTE_TARGETS * ROUTE_COUNT;
    (block == COMMON && routes.contains(&index))
        || ((1..=LAYERS).contains(&block) && switches.contains(&index))
}

/// A route source's name. The system controls as this GO:KEYS has them
/// (System Common `18`–`1B`): CC 1 (the red pad), aftertouch, CC 2, CC 4.
#[must_use]
pub fn source_name(source: u8) -> String {
    match source {
        0 => words::OFF.into(),
        1 | 98 => words::RED_PAD.into(),
        11 => "Expression (CC 11)".into(),
        64 => words::PEDAL.into(),
        2..=95 => format!("CC {source}"),
        96 => words::BEND_BOTH_PADS.into(),
        97 | 99 => "Aftertouch".into(),
        100 => "CC 2".into(),
        101 => "CC 4".into(),
        102 => words::VELOCITY.into(),
        103 => words::KEY_FOLLOW.into(),
        104 => words::TEMPO.into(),
        105 => words::LFO_1.into(),
        106 => words::LFO_2.into(),
        107 => words::PITCH_ENVELOPE.into(),
        108 => words::FILTER_ENVELOPE.into(),
        109 => words::AMP_ENVELOPE.into(),
        _ => format!("Source {source}"),
    }
}

/// Whether anything can drive this source: not aftertouch (97, and
/// system control 2, which this GO:KEYS sets to it), which its keys don't
/// send. A controller can come from a pedal or another keyboard.
#[must_use]
pub const fn source_sent(source: u8) -> bool {
    !matches!(source, 0 | 97 | 99)
}

/// A route target's name.
#[must_use]
pub fn target_name(target: u8) -> &'static str {
    MOD_TARGETS
        .get(usize::from(target))
        .copied()
        .unwrap_or("Unknown")
}

/// What of one of the sound's other routes is set.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum RoutePart {
    /// What drives it (Roland's matrix control source).
    Source,
    /// Its `n`th target (0–3): what it moves.
    Target(u8),
    /// How far its `n`th target moves, ±63.
    Amount(u8),
    /// Whether layer `layer` follows its `target`th target: 0 no, 1 yes,
    /// 2 the other way.
    Switch {
        /// Which target (0–3).
        target: u8,
        /// Which layer (0–3).
        layer: u8,
    },
}

/// The sources an other route can be given, in the menu's order.
///
/// How the key is played, the sound's own LFOs and envelopes, then what
/// the keyboard or its sustain pedal sends. Not CC 1 or system control 1,
/// the red pad's, which would make it the red pad's route; nor (for now) a
/// controller another keyboard sends, which nothing passes on. A sound's
/// own source outside these is still shown and kept.
pub const ROUTE_SOURCES: [u8; 10] = [102, 103, 105, 106, 107, 108, 109, 96, 104, 64];

/// The targets an other route can be given, in Roland's order: all but
/// the layer switch (which needs the mix set up for it) and the
/// multi-effect's controls.
pub fn route_target_choices() -> impl Iterator<Item = u8> {
    (0..28).chain(core::iter::once(29))
}

/// The sound's routes but the red pad's that are in use (have a source),
/// for editing.
#[must_use]
pub fn edited_routes(byte: impl Fn(Place) -> u8) -> Vec<u8> {
    let pad = modulation_route(&byte);
    (0..ROUTE_COUNT)
        .filter(|&route| Some(route) != pad && byte(route_source(route)) != 0)
        .collect()
}

/// The route a new one takes: the last free one, so the red pad keeps the
/// first; none if only the red pad's is left.
#[must_use]
pub fn free_route(byte: impl Fn(Place) -> u8) -> Option<u8> {
    let pad = modulation_route(&byte);
    (0..ROUTE_COUNT)
        .rev()
        .find(|&route| Some(route) != pad && byte(route_source(route)) == 0)
}

/// Where a part of route `route` is: a layer's switch in its tone, the rest
/// in the common settings.
#[must_use]
pub const fn route_place(route: u8, part: RoutePart) -> Place {
    match part {
        RoutePart::Source => route_source(route),
        RoutePart::Target(target) => route_target(route, target),
        RoutePart::Amount(target) => route_amount(route, target),
        RoutePart::Switch { target, layer } => route_switch(layer, route, target),
    }
}

/// A part of a route as a value: an amount ±63, the rest as written.
#[must_use]
pub fn route_value(route: u8, part: RoutePart, byte: impl Fn(Place) -> u8) -> i16 {
    let value = i16::from(byte(route_place(route, part)));
    match part {
        RoutePart::Amount(_) => value - 64,
        RoutePart::Source | RoutePart::Target(_) | RoutePart::Switch { .. } => value,
    }
}

/// The byte that sets a part of route `route` to `value`, kept in range.
///
/// None for a part out of range, or the red pad's source (CC 1, system
/// control 1), which would take the route from the red pad's settings.
#[must_use]
pub fn route_byte(route: u8, part: RoutePart, value: i16) -> Option<(Place, u8)> {
    let in_range = |high: i16| u8::try_from(value.clamp(0, high)).ok();
    let byte = match part {
        RoutePart::Source if matches!(value, 1 | 98) => None,
        RoutePart::Source => in_range(109),
        RoutePart::Target(n) | RoutePart::Amount(n) if n >= ROUTE_TARGETS => None,
        RoutePart::Target(_) => in_range(33),
        RoutePart::Amount(_) => u8::try_from(value.clamp(-63, 63) + 64).ok(),
        RoutePart::Switch { target, layer } if target >= ROUTE_TARGETS || layer >= LAYERS => None,
        RoutePart::Switch { .. } => in_range(2),
    }?;
    (route < ROUTE_COUNT).then_some((route_place(route, part), byte))
}

/// Every byte of route `route` set as a route with nothing: no source, no
/// target, amounts 0, no layer following.
#[must_use]
pub fn route_cleared(route: u8) -> Vec<(Place, u8)> {
    core::iter::once((route_source(route), 0))
        .chain((0..ROUTE_TARGETS).flat_map(|target| {
            [
                (route_target(route, target), 0),
                (route_amount(route, target), 64),
            ]
        }))
        .chain((0..LAYERS).flat_map(move |layer| {
            (0..ROUTE_TARGETS).map(move |target| (route_switch(layer, route, target), 0))
        }))
        .collect()
}

/// Whether any byte of route `route` differs from what the sound had
/// (`was`, none for a byte never changed).
#[must_use]
pub fn route_changed(
    route: u8,
    byte: impl Fn(Place) -> u8,
    was: impl Fn(Place) -> Option<u8>,
) -> bool {
    core::iter::once(route_source(route))
        .chain(route_places(route))
        .any(|place| was(place).is_some_and(|was| was != byte(place)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_modulation_is_where_roland_s_table_puts_the_routes_and_their_switches() {
        use crate::roland::implementation::name;
        let common = |index: u8| name("Patch Common", index).unwrap_or_default();
        let tone = |index: u8| name("Patch Tone", index).unwrap_or_default();
        for index in 0..=255u8 {
            let route = common(index).starts_with("Matrix Control");
            assert_eq!(
                in_modulation((COMMON, index)),
                route,
                "{index:02X} {}",
                common(index)
            );
            let switch = tone(index).starts_with("Tone Control");
            for layer in 1..=LAYERS {
                assert_eq!(
                    in_modulation((layer, index)),
                    switch,
                    "{index:02X} {}",
                    tone(index)
                );
            }
        }
        assert!(!in_modulation((LAYERS + 1, 0x17)));
    }

    #[test]
    fn a_route_part_past_the_four_routes_targets_or_layers_is_never_written() {
        // An event from the shell names any number: past the last, its byte
        // would be another route's, or the next block's.
        let last = ROUTE_COUNT - 1;
        let (targets, layers) = (ROUTE_TARGETS, LAYERS);
        assert!(route_byte(last, RoutePart::Target(targets - 1), 3).is_some());
        assert!(route_byte(last + 1, RoutePart::Target(0), 3).is_none());
        assert!(route_byte(0, RoutePart::Target(targets), 3).is_none());
        assert!(route_byte(0, RoutePart::Amount(targets), 3).is_none());
        let switch = |target, layer| RoutePart::Switch { target, layer };
        assert!(route_byte(0, switch(targets - 1, layers - 1), 1).is_some());
        assert!(route_byte(0, switch(targets, 0), 1).is_none());
        assert!(route_byte(0, switch(0, layers), 1).is_none());
    }
}
