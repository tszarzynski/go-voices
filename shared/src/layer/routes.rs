//! The red pad's modulation route: where it is, its places, and which layers follow it.

use super::*;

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

/// A route of the sound's other than the red pad's: what drives it, and
/// what it moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtherRoute {
    /// Its source: CC 1–95, Bend (96), Aftertouch (97), the system controls
    /// (98–101), Velocity (102), Key follow (103), Tempo (104), LFO 1 and 2
    /// (105–106), the pitch, filter and amp envelopes (107–109).
    pub source: u8,
    /// Each target it moves: the target, its amount (±63) and the layers
    /// that follow it there (from 0).
    pub moves: Vec<(u8, i16, Vec<u8>)>,
}

/// The sound's routes but the red pad's, each with a source and something
/// it moves: what else plays on the sound (the Parameter Guide's matrix
/// control, p. 12).
#[must_use]
pub fn other_routes(byte: impl Fn(Place) -> u8) -> Vec<OtherRoute> {
    let pad = modulation_route(&byte);
    (0..ROUTE_COUNT)
        .filter(|&route| Some(route) != pad)
        .filter_map(|route| {
            let source = byte(route_source(route));
            if source == 0 {
                return None;
            }
            let moves: Vec<(u8, i16, Vec<u8>)> = (0..ROUTE_TARGETS)
                .filter_map(|target| {
                    let to = byte(route_target(route, target));
                    let amount = i16::from(byte(route_amount(route, target))) - 64;
                    let layers = (0..LAYERS)
                        .filter(|&layer| byte(route_switch(layer, route, target)) != 0)
                        .collect();
                    (to != 0 && amount != 0).then_some((to, amount, layers))
                })
                .collect();
            (!moves.is_empty()).then_some(OtherRoute { source, moves })
        })
        .collect()
}

/// A route source's name. The system controls as this GO:KEYS has them
/// (System Common `18`–`1B`): CC 1 (the red pad), aftertouch, CC 2, CC 4.
#[must_use]
pub fn source_name(source: u8) -> String {
    match source {
        0 => "Off".into(),
        1 | 98 => "Red pad".into(),
        11 => "Expression (CC 11)".into(),
        64 => "Pedal (CC 64)".into(),
        2..=95 => format!("CC {source}"),
        96 => "Bend (silver pad)".into(),
        97 | 99 => "Aftertouch".into(),
        100 => "CC 2".into(),
        101 => "CC 4".into(),
        102 => "Velocity".into(),
        103 => "Key follow".into(),
        104 => "Tempo".into(),
        105 => "LFO 1".into(),
        106 => "LFO 2".into(),
        107 => "Pitch envelope".into(),
        108 => "Filter envelope".into(),
        109 => "Amp envelope".into(),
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
        _ => value,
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
