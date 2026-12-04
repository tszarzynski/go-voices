//! Editing a sound: every change goes through `edit`, kept and written whole; resets, following the red pad, keys, copy and paste.

use super::*;

/// The selected layer's setting, as it is now.
pub fn value(model: &Model, control: LayerControl) -> Option<i16> {
    value_of_layer(model, control, model.layer)
}

/// Layer `layer`'s setting, as it is now.
pub fn value_of_layer(model: &Model, control: LayerControl, layer: u8) -> Option<i16> {
    let layers = current(model);
    layers.ready().then(|| control.value(layer, layers.sound()))
}

/// The selected layer's setting, as the sound had it.
pub fn original(model: &Model, control: LayerControl) -> Option<i16> {
    original_of(model, control, model.layer)
}

/// Layer `layer`'s setting, as the sound had it.
pub fn original_of(model: &Model, control: LayerControl, layer: u8) -> Option<i16> {
    let layers = current(model);
    layers
        .ready()
        .then(|| control.value(layer, |place| layers.was(place).unwrap_or_default()))
}

/// Writes these bytes of the part being edited's sound, keeping them as
/// changes.
pub(super) fn write(model: &mut Model, bytes: &[(Place, u8)]) -> Vec<u8> {
    let part = model.part(model.editing());
    let layers = current_mut(model);
    layers.change(bytes);
    let stale = layers.stale_routes();
    layers.change(&stale);
    let all: Vec<(Place, u8)> = bytes.iter().chain(&stale).copied().collect();
    go_keys::sound_bytes(part, &layers.whole(&all))
}

/// The layers an edit reaches: the selected one, and with every layer
/// edited at once, each that plays too. The one rule the editor's writes,
/// its layer pads and its blocks' "varies" all follow.
pub fn reached(model: &Model) -> Vec<u8> {
    let layers = current(model);
    (0..LAYERS)
        .filter(|&layer| {
            layer == model.layer
                || (model.all_layers && LayerControl::Switch.value(layer, layers.sound()) == 1)
        })
        .collect()
}

/// The layers a change to `control` goes to: those an edit reaches; but a
/// layer's keys and velocities, its switch, and the whole sound's settings
/// only the selected one's (the whole sound's are one).
pub(super) fn linked(model: &Model, control: LayerControl) -> Vec<u8> {
    let own = control.is_range() || control.is_whole_sound() || control == LayerControl::Switch;
    if own {
        Vec::from([model.layer])
    } else {
        reached(model)
    }
}

/// Changes the selected layer's setting, and with every layer edited at
/// once, each playing layer's: a knob by the same amount, keeping their
/// differences; a choice to the same.
pub fn set(model: &mut Model, control: LayerControl, value: i16) -> Vec<u8> {
    // Following the red pad is written one way only.
    if control == LayerControl::FollowsModulation {
        return set_follows(model, model.layer, value != 0);
    }
    if !current(model).ready() {
        return Vec::new();
    }
    let value = in_range(model, control, value);
    edit(model, |model, layers| {
        let byte = layers.sound();
        let by = value - control.value(model.layer, byte);
        linked(model, control)
            .into_iter()
            .flat_map(|layer| {
                let value = if layer == model.layer
                    || !control.choices().is_empty()
                    || !control.is_linear()
                {
                    value
                } else {
                    control.value(layer, byte) + by
                };
                control.bytes_in(layer, value, byte)
            })
            .chain(followers_of(control, value, byte))
            .chain(
                layer::modulation_route(byte)
                    .filter(|_| control.is_modulation())
                    .into_iter()
                    .flat_map(|route| claimed(route, None, byte)),
            )
            .collect()
    })
}

/// An edit of layer `layer`: nothing for a layer the sound doesn't have.
fn edit_layer(
    model: &mut Model,
    layer: u8,
    changes: impl FnOnce(&Model, &Layers) -> Vec<(Place, u8)>,
) -> Vec<u8> {
    if layer >= LAYERS {
        return Vec::new();
    }
    edit(model, changes)
}

/// An edit of the sound being edited, the one way every edit goes: nothing
/// until it's read; the bytes `changes` makes from the sound as it is are
/// written and kept as changes. A solo holds through it (you shape the
/// layer you hear), unless the edit switches a layer on or off: then what
/// plays is the sound's again.
pub(super) fn edit(
    model: &mut Model,
    changes: impl FnOnce(&Model, &Layers) -> Vec<(Place, u8)>,
) -> Vec<u8> {
    if !current(model).ready() {
        return Vec::new();
    }
    let changes = changes(model, current(model));
    let switches = changes.iter().any(|&(place, _)| is_switch(place));
    let mut bytes = if switches {
        end_solo(model)
    } else {
        Vec::new()
    };
    bytes.extend(write(model, &changes));
    bytes
}

/// A layer's on/off switch.
fn is_switch(place: Place) -> bool {
    (0..LAYERS).any(|layer| {
        LayerControl::Switch
            .places(layer, 0)
            .any(|switch| switch == place)
    })
}

/// A route's target newly set: the switch for it on, for each layer that
/// follows the route, so it moves what the layer follows.
pub(super) fn followers_of(
    control: LayerControl,
    value: i16,
    byte: impl Fn(Place) -> u8 + Copy,
) -> Vec<(Place, u8)> {
    let (Some(target), Some(route)) = (control.target(), layer::modulation_route(byte)) else {
        return Vec::new();
    };
    if value == 0 {
        return Vec::new();
    }
    // As the Modulation block shows them following: a route with no source has
    // none, whatever switches are left on in it.
    (0..LAYERS)
        .filter(|&layer| layer::follows(layer, byte))
        .map(|layer| layer::route_switch(layer, route, target))
        .filter(|&place| byte(place) == 0)
        .map(|place| (place, 1))
        .collect()
}

/// A free route about to be given CC 1 as its source: the switches left
/// on in it of every layer but `but`, off, so no layer that doesn't follow
/// it starts to. Nothing for a route that has a source.
pub(super) fn claimed(
    route: u8,
    but: Option<u8>,
    byte: impl Fn(Place) -> u8 + Copy,
) -> Vec<(Place, u8)> {
    if byte(layer::route_source(route)) != 0 {
        return Vec::new();
    }
    (0..LAYERS)
        .filter(|&layer| Some(layer) != but)
        .flat_map(|layer| {
            (0..ROUTE_TARGETS).map(move |target| layer::route_switch(layer, route, target))
        })
        .filter(|&place| byte(place) != 0)
        .map(|place| (place, 0))
        .collect()
}

/// A range's ends can't cross; a key range reaching the keyboard's end
/// takes in every key past it, as the sounds' own ranges do.
pub(super) fn in_range(model: &Model, control: LayerControl, value: i16) -> i16 {
    let other = |control| value_of(model, control);
    let key = u8::try_from(value.clamp(0, 127)).unwrap_or_default();
    match control {
        LayerControl::KeyLow if key <= go_keys::FIRST => i16::from(go_keys::to_ends(key, key).0),
        LayerControl::KeyHigh if key >= go_keys::LAST => i16::from(go_keys::to_ends(key, key).1),
        LayerControl::KeyLow => value.min(other(LayerControl::KeyHigh)),
        LayerControl::KeyHigh => value.max(other(LayerControl::KeyLow)),
        LayerControl::VelocityLow => value.min(other(LayerControl::VelocityHigh)),
        LayerControl::VelocityHigh => value.max(other(LayerControl::VelocityLow)),
        _ => value,
    }
}

/// The selected layer's setting, as it is now, or 0 if the sound isn't
/// read yet.
pub(super) fn value_of(model: &Model, control: LayerControl) -> i16 {
    value(model, control).unwrap_or_default()
}

/// Puts the selected layer's setting back as the sound had it, and with
/// every layer edited at once, each playing layer's.
pub fn reset(model: &mut Model, control: LayerControl) -> Vec<u8> {
    // Following the red pad: each of its switches as the sound had it (a
    // reversed one reversed); a source given with it goes back unused.
    if control == LayerControl::FollowsModulation {
        return edit(model, |model, layers| {
            layer::modulation_route(layers.sound())
                .map(|route| {
                    layers.originals(
                        (0..ROUTE_TARGETS)
                            .map(|target| layer::route_switch(model.layer, route, target)),
                    )
                })
                .unwrap_or_default()
        });
    }
    edit(model, |model, layers| {
        linked(model, control)
            .into_iter()
            .filter_map(|layer| {
                let value = original_of(model, control, layer)?;
                // A range's ends still can't cross (ranges are the selected
                // layer's alone).
                let value = if layer == model.layer {
                    in_range(model, control, value)
                } else {
                    value
                };
                Some(control.bytes_in(layer, value, layers.sound()))
            })
            .flatten()
            // A target's switches, which setting it turned on, as they
            // were; but not a layer's made to follow the red pad, or to
            // stop: those switches are its following, the Modulation block's to
            // reset.
            .chain(
                control
                    .target()
                    .zip(layer::modulation_route(layers.sound()))
                    .into_iter()
                    .flat_map(|(target, route)| {
                        let was = |place| layers.was(place).unwrap_or_default();
                        layers.originals(
                            (0..LAYERS)
                                .filter(|&layer| {
                                    layer::follows(layer, layers.sound())
                                        == layer::follows(layer, was)
                                })
                                .map(|layer| layer::route_switch(layer, route, target)),
                        )
                    }),
            )
            .collect()
    })
}

/// Puts layer `layer`'s setting back as the sound had it, that layer's
/// alone, whichever is selected: [`reset`] as if it were selected.
pub fn reset_of(model: &mut Model, layer: u8, control: LayerControl) -> Vec<u8> {
    if layer >= LAYERS {
        return Vec::new();
    }
    let selected = (model.layer, model.all_layers);
    (model.layer, model.all_layers) = (layer, false);
    let bytes = reset(model, control);
    (model.layer, model.all_layers) = selected;
    bytes
}

/// Layer `layer` follows the red pad's modulation, or stops.
pub fn toggle_follows(model: &mut Model, layer: u8) -> Vec<u8> {
    write_follows(model, layer, |follows| !follows)
}

/// Layer `layer` follows the red pad's modulation (`on`), or doesn't.
pub(super) fn set_follows(model: &mut Model, layer: u8, on: bool) -> Vec<u8> {
    write_follows(model, layer, |_| on)
}

/// Layer `layer` follows the red pad's modulation, or doesn't, as `on`
/// has it from whether it does now: the one way it's written.
fn write_follows(model: &mut Model, layer: u8, on: impl FnOnce(bool) -> bool) -> Vec<u8> {
    edit_layer(model, layer, |_, layers| {
        let byte = layers.sound();
        let Some(route) = layer::modulation_route(byte) else {
            return Vec::new();
        };
        let follows = layer::follows(layer, byte);
        let on = on(follows);
        if follows == on {
            return Vec::new();
        }
        // On: each switch as the sound had it if it was on (a reversed one
        // stays reversed), else on; and a route that was off gets CC 1, no
        // other layer following it by switches left on.
        let mut changes: Vec<(Place, u8)> = (0..ROUTE_TARGETS)
            .map(|target| {
                let place = layer::route_switch(layer, route, target);
                let was = layers.was(place).unwrap_or_default();
                let value = match (on, was) {
                    (false, _) => 0,
                    (true, 0) => 1,
                    (true, was) => was,
                };
                (place, value)
            })
            .collect();
        let source = layer::route_source(route);
        if on && byte(source) == 0 {
            changes.push((source, layer::CC1_SOURCE));
            changes.extend(claimed(route, Some(layer), byte));
        }
        changes
    })
}

/// Switches layer `layer` on or off, leaving which layer is edited (and
/// All) as it is.
pub fn toggle(model: &mut Model, layer: u8) -> Vec<u8> {
    edit_layer(model, layer, |_, layers| {
        let on = LayerControl::Switch.value(layer, layers.sound()) == 1;
        LayerControl::Switch.bytes(layer, i16::from(!on))
    })
}

/// Sets the selected layer's keys, both ends in one write so neither is
/// held back by the other: in order, and at the keyboard's ends taking in
/// every key past them.
pub fn set_keys(model: &mut Model, low: u8, high: u8) -> Vec<u8> {
    let (low, high) = (low.min(high).min(127), high.max(low).min(127));
    let (low, high) = go_keys::to_ends(low, high);
    write_keys(model, i16::from(low), i16::from(high))
}

/// Sets the selected layer's velocities, both ends in one write so neither
/// is held back by the other: in order, within 1–127.
pub fn set_velocities(model: &mut Model, low: u8, high: u8) -> Vec<u8> {
    let (low, high) = (low.min(high).clamp(1, 127), high.max(low).clamp(1, 127));
    write_range(
        model,
        [
            (LayerControl::VelocityLow, i16::from(low)),
            (LayerControl::VelocityHigh, i16::from(high)),
        ],
    )
}

/// Puts the selected layer's keys back as the sound had them: both ends
/// at once, so neither is held back by the other's changed end.
pub fn reset_keys(model: &mut Model) -> Vec<u8> {
    original(model, LayerControl::KeyLow)
        .zip(original(model, LayerControl::KeyHigh))
        .map_or_else(Vec::new, |(low, high)| write_keys(model, low, high))
}

/// Writes the selected layer's two key ends together.
pub(super) fn write_keys(model: &mut Model, low: i16, high: i16) -> Vec<u8> {
    write_range(
        model,
        [(LayerControl::KeyLow, low), (LayerControl::KeyHigh, high)],
    )
}

/// Writes both ends of one of the selected layer's ranges together.
fn write_range(model: &mut Model, ends: [(LayerControl, i16); 2]) -> Vec<u8> {
    edit(model, |model, layers| {
        ends.into_iter()
            .flat_map(|(control, value)| control.bytes_in(model.layer, value, layers.sound()))
            .collect()
    })
}

/// Puts the changed bytes `which` picks back as the sound had them: a
/// tab's Reset, its places picked by the tab.
pub fn reset_where(model: &mut Model, which: impl Fn(Place) -> bool) -> Vec<u8> {
    edit(model, |_, layers| {
        layers.originals(layers.edits.keys().copied().filter(|&place| which(place)))
    })
}

/// Puts a block of the diagram back as the sound had it, every place its
/// changed mark looks at: a layer's block on the layers a change to each
/// of its settings goes to; the Mix on every layer, with the whole sound's
/// settings; Modulation whole, its routes and which layers follow it.
pub fn reset_section(model: &mut Model, section: Section) -> Vec<u8> {
    let controls = section.groups().iter().flat_map(|&(_, controls)| controls);
    let mut places: BTreeSet<Place> = controls
        .flat_map(|&control| {
            let layers = if section == Section::Mix {
                (0..LAYERS).collect()
            } else {
                linked(model, control)
            };
            layers
                .into_iter()
                .flat_map(move |layer| control.places(layer, 0))
        })
        .collect();
    if section == Section::Wave {
        places.extend(reached(model).into_iter().flat_map(layer::wave_places));
    }
    let modulation = section == Section::Modulation;
    reset_where(model, |place| {
        places.contains(&place) || modulation && layer::in_modulation(place)
    })
}

/// Puts a layer's own settings back as the sound had them (whether it
/// follows the red pad is the Modulation block's).
pub fn reset_layer(model: &mut Model, layer: u8) -> Vec<u8> {
    edit_layer(model, layer, |_, layers| {
        layers.originals(
            layers
                .edits
                .keys()
                .copied()
                .filter(|&place| layer::is_own_setting(layer, place)),
        )
    })
}

/// Copies a layer as it is now, to paste later.
pub fn copy(model: &mut Model, layer: u8) {
    let layers = current(model);
    if !layers.ready() || layer >= LAYERS {
        return;
    }
    let tone = core::array::from_fn(|index| {
        u8::try_from(index)
            .ok()
            .and_then(|index| layers.byte((layer + 1, index)))
            .unwrap_or_default()
    });
    let sound = model.sound(model.editing()).map(|patch| patch.name.clone());
    model.copied = Some(Copied { tone, layer, sound });
}

/// Pastes the layer copied onto `layer`, switched on: its wave and every
/// setting, as changes.
pub fn paste(model: &mut Model, layer: u8) -> Vec<u8> {
    let Some(tone) = model.copied.as_ref().map(|copied| copied.tone) else {
        return Vec::new();
    };
    edit_layer(model, layer, |_, _| {
        // Its own route switches stay: which routes it follows is the Red
        // pad's, and another sound's routes may be other things.
        (0u8..)
            .zip(tone)
            .map(|(index, byte)| ((layer + 1, index), byte))
            .filter(|&(place, _)| !layer::in_modulation(place))
            .chain(LayerControl::Switch.bytes(layer, 1))
            .collect()
    })
}

/// Plays one layer alone (`Some`), or every one again (`None`), without
/// changing the sound.
pub fn solo(model: &mut Model, layer: Option<u8>) -> Vec<u8> {
    let mut bytes = end_solo(model);
    let part = model.part(model.editing());
    let Some(layer) = layer.filter(|&layer| layer < LAYERS && current(model).ready()) else {
        return bytes;
    };
    model.solo = Some(layer);
    bytes.extend(solo_bytes(part, layer));
    bytes
}

/// The switches that play only `layer` of keyboard part `part`'s sound.
pub(super) fn solo_bytes(part: u8, layer: u8) -> Vec<u8> {
    switch_bytes(part, |other| i16::from(other == layer))
}

/// Every layer's switch of keyboard part `part`'s sound, each as `on` has
/// it.
fn switch_bytes(part: u8, on: impl Fn(u8) -> i16) -> Vec<u8> {
    let switches: Bytes = (0..LAYERS)
        .flat_map(|layer| LayerControl::Switch.bytes(layer, on(layer)))
        .collect();
    go_keys::sound_bytes(part, &switches)
}

/// A solo, written again after part `index`'s sound is (a reconnect, a
/// channel or seamless change): the sound's own switches would end it on
/// the keyboard while the app still shows it.
pub fn solo_again(model: &Model, index: usize) -> Vec<u8> {
    model
        .solo
        .filter(|_| index == model.editing())
        .map_or_else(Vec::new, |layer| solo_bytes(model.part(index), layer))
}

/// Ends a solo: each layer's switch back as it is.
pub fn end_solo(model: &mut Model) -> Vec<u8> {
    if model.solo.take().is_none() {
        return Vec::new();
    }
    let part = model.part(model.editing());
    let layers = current(model);
    switch_bytes(part, |layer| {
        LayerControl::Switch.value(layer, layers.sound())
    })
}

/// Sets a part of one of the sound's other routes, not the red pad's: its
/// source, a target, an amount or a layer's switch. A target newly set
/// moves every playing layer, until some are set apart.
pub fn set_route(model: &mut Model, route: u8, part: RoutePart, value: i16) -> Vec<u8> {
    edit(model, |_, layers| {
        let byte = layers.sound();
        if !layer::edited_routes(byte).contains(&route) {
            return Vec::new();
        }
        let Some(change) = layer::route_byte(route, part, value) else {
            return Vec::new();
        };
        let followers = match part {
            RoutePart::Target(target) if change.1 != 0 => {
                let switches =
                    |layer| layer::route_place(route, RoutePart::Switch { target, layer });
                if (0..LAYERS).any(|layer| byte(switches(layer)) != 0) {
                    Vec::new()
                } else {
                    (0..LAYERS)
                        .filter(|&layer| LayerControl::Switch.value(layer, byte) == 1)
                        .map(|layer| (switches(layer), 1))
                        .collect()
                }
            }
            _ => Vec::new(),
        };
        core::iter::once(change).chain(followers).collect()
    })
}

/// Puts a part of one of the sound's other routes back as the sound had it.
pub fn reset_route_part(model: &mut Model, route: u8, part: RoutePart) -> Vec<u8> {
    edit(model, |_, layers| {
        if !layer::edited_routes(layers.sound()).contains(&route) {
            return Vec::new();
        }
        layers.originals(core::iter::once(layer::route_place(route, part)))
    })
}

/// Starts a route of the sound's own, on the last free one: Velocity
/// moving nothing yet.
pub fn add_route(model: &mut Model) -> Vec<u8> {
    edit(model, |_, layers| {
        layer::free_route(layers.sound())
            .map(|route| {
                let mut bytes = layer::route_cleared(route);
                bytes[0].1 = layer::ROUTE_SOURCES[0];
                bytes
            })
            .unwrap_or_default()
    })
}

/// Takes one of the sound's other routes away: nothing drives it, it
/// moves nothing, and no layer follows it.
pub fn remove_route(model: &mut Model, route: u8) -> Vec<u8> {
    edit(model, |_, layers| {
        if layer::edited_routes(layers.sound()).contains(&route) {
            layer::route_cleared(route)
        } else {
            Vec::new()
        }
    })
}

/// Puts one of the sound's other routes back whole, as the sound had it.
pub fn reset_route(model: &mut Model, route: u8) -> Vec<u8> {
    if route >= layer::ROUTE_COUNT {
        return Vec::new();
    }
    let places: Vec<Place> = core::iter::once(layer::route_source(route))
        .chain(layer::route_places(route))
        .collect();
    reset_where(model, |place| places.contains(&place))
}
