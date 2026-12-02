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
