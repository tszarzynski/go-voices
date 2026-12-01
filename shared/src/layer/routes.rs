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

/// Where layer `layer`'s switch for route `route`'s target `target` is (all
/// from 0).
#[must_use]
pub const fn route_switch(layer: u8, route: u8, target: u8) -> Place {
    (layer + 1, ROUTE_SWITCHES + ROUTE_TARGETS * route + target)
}

/// Every place of route `route` but its source: its targets and amounts,
/// and each layer's switches for it.
pub fn route_places(route: u8) -> impl Iterator<Item = Place> {
    let source = ROUTES + ROUTE_SIZE * route;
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
