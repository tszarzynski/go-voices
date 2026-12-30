//! A layer's wave: which it is, and choosing another.

use super::*;

/// The selected layer's wave: its group and number.
pub fn wave(model: &Model) -> Option<(u16, u16)> {
    let layers = current(model);
    layers
        .ready()
        .then(|| layer::wave(model.layer, layers.sound()))
}

/// The waves a layer can be given: each stereo pair once, by its left wave.
pub fn choosable(model: &Model) -> impl Iterator<Item = &Wave> {
    model.waves.all().iter().filter(|wave| !wave.is_right())
}

/// Wave `group`·`number`'s right wave's number for a stereo pair (0 for
/// none); `None` if the catalogue hasn't the wave. A layer's and a kit
/// key's.
pub fn right_of(model: &Model, group: u16, number: u16) -> Option<u16> {
    let wave = model.waves.get(group, number)?;
    Some(model.waves.right_of(wave).map_or(0, |right| right.number))
}

/// The wave after (or before) `now` among those a layer or a kit key can
/// be given, wrapping round; from one not among them, the nearest by
/// number that way.
pub fn next(model: &Model, now: (u16, u16), forward: bool) -> Option<(u16, u16)> {
    let waves: Vec<(u16, u16)> = choosable(model)
        .map(|wave| (wave.group, wave.number))
        .collect();
    if waves.contains(&now) {
        return browse::step(&waves, Some(now), forward);
    }
    if forward {
        waves
            .iter()
            .find(|&&each| each > now)
            .or_else(|| waves.first())
    } else {
        waves
            .iter()
            .rev()
            .find(|&&each| each < now)
            .or_else(|| waves.last())
    }
    .copied()
}

/// Gives the selected layer a wave, and its right one for a stereo pair.
pub fn set_wave(model: &mut Model, group: u16, number: u16) -> Vec<u8> {
    let Some(right) = right_of(model, group, number) else {
        return Vec::new();
    };
    edit(model, |model, _| {
        layer::wave_bytes(model.layer, group, number, right)
    })
}

/// Whether layer `layer`'s wave is changed from the sound's.
pub fn wave_changed(model: &Model, layer: u8) -> bool {
    let layers = current(model);
    let was = |place| layers.was(place).unwrap_or_default();
    layers.ready() && layer::wave(layer, layers.sound()) != layer::wave(layer, was)
}

/// Puts layer `layer`'s wave back as the sound had it.
pub fn reset_wave(model: &mut Model, layer: u8) -> Vec<u8> {
    let places: Vec<Place> = layer::wave_bytes(layer, 0, 0, 0)
        .into_iter()
        .map(|(place, _)| place)
        .collect();
    reset_where(model, |place| places.contains(&place))
}

/// The next (or previous) wave for the selected layer, wrapping around.
pub fn step_wave(model: &mut Model, forward: bool) -> Vec<u8> {
    let Some(now) = wave(model) else {
        return Vec::new();
    };
    next(model, now, forward)
        .map_or_else(Vec::new, |(group, number)| set_wave(model, group, number))
}

/// The waves the picker lists, for its search.
pub fn listed_waves<'a>(model: &'a Model, query: &str) -> impl Iterator<Item = &'a Wave> {
    let query = catalogue::Query::new(query);
    choosable(model).filter(move |wave| query.matches(wave.name))
}

/// A layer's wave name, from the sound as it is now.
pub fn wave_name(model: &Model, layer: u8) -> String {
    let (group, number) = layer::wave(layer, current(model).sound());
    named(model, group, number).0
}

/// Wave `group`·`number`, a layer's or a kit key's: its name and where it
/// is, worded alike everywhere. By number where the app has no name for
/// it (most likely a wave the GO:KEYS hasn't, which is silent).
pub fn named(model: &Model, group: u16, number: u16) -> (String, String) {
    let found = model.waves.get(group, number);
    let right = found
        .and_then(|wave| model.waves.right_of(wave))
        .map(|right| right.number);
    let name = match found {
        Some(wave) => wave.shown_name().into(),
        None if number == 0 => crate::words::NO_WAVE.into(),
        None => crate::words::unnamed_wave(group, number),
    };
    (
        name,
        crate::words::wave_place(group, number, right, found.is_some()),
    )
}
