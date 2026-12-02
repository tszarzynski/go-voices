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

/// Gives the selected layer a wave, and its right one for a stereo pair.
pub fn set_wave(model: &mut Model, group: u16, number: u16) -> Vec<u8> {
    let Some(wave) = model.waves.get(group, number).copied() else {
        return Vec::new();
    };
    let right = model.waves.right_of(&wave).map_or(0, |right| right.number);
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
    let waves: Vec<(u16, u16)> = choosable(model).map(|w| (w.group, w.number)).collect();
    browse::step(&waves, Some(now), forward)
        .map_or_else(Vec::new, |(group, number)| set_wave(model, group, number))
}

/// The waves the picker lists, for its search.
pub fn listed_waves<'a>(model: &'a Model, query: &str) -> impl Iterator<Item = &'a Wave> {
    let query = query.trim().to_lowercase();
    choosable(model).filter(move |wave| wave.name.to_lowercase().contains(&query))
}

/// A layer's wave name, from the sound as it is now.
pub fn wave_name(model: &Model, layer: u8) -> String {
    let layers = current(model);
    let (group, number) = layer::wave(layer, layers.sound());
    match model.waves.get(group, number) {
        Some(wave) => wave.shown_name().into(),
        None if number == 0 => "No wave".into(),
        None => format!("Wave {group}·{number}"),
    }
}
