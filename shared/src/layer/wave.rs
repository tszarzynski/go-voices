//! A layer's wave, and the values written in several bytes the keyboard takes only whole.

use super::*;

/// A tone's values of several bytes, by first index and size: the
/// keyboard takes them only whole, and ignores a write of part of one
/// (checked). Its settings written in nibbles (the delay time, each LFO's
/// rate), and its wave's group, left and right numbers.
pub(super) fn whole_values() -> impl Iterator<Item = (u8, u8)> {
    LayerControl::iter()
        .filter_map(|control| match control.spec() {
            (At::Tone(index), encoding @ Encoding::Nibbles) => Some((index, encoding.size())),
            _ => None,
        })
        .chain([WAVE_GROUP, WAVE_LEFT, WAVE_RIGHT].map(|first| (first, 4)))
}

/// All the places of the value of several bytes `place` is part of: just
/// `place` if it's a byte of its own.
#[must_use]
pub fn whole_value((block, index): Place) -> Vec<Place> {
    whole_values()
        .filter(|_| (1..=LAYERS).contains(&block))
        .find(|&(first, size)| (first..first + size).contains(&index))
        .map_or_else(
            || Vec::from([(block, index)]),
            |(first, size)| (first..first + size).map(|index| (block, index)).collect(),
        )
}

/// Where layer `layer`'s wave is: its group type, group, and left and
/// right wave numbers.
pub fn wave_places(layer: u8) -> impl Iterator<Item = Place> {
    (WAVE_GROUP_TYPE..WAVE_RIGHT + 4).map(move |index| (layer + 1, index))
}

/// Where a layer's wave is: the group type (internal), the group and the
/// left and right wave numbers, each four 4-bit bytes.
pub(super) const WAVE_GROUP_TYPE: u8 = 0x27;

pub(super) const WAVE_GROUP: u8 = 0x28;

pub(super) const WAVE_LEFT: u8 = 0x2C;

pub(super) const WAVE_RIGHT: u8 = 0x30;

/// A layer's wave: its group and its (left) number, from the sound's bytes.
#[must_use]
pub fn wave(layer: u8, byte: impl Fn(Place) -> u8) -> (u16, u16) {
    let read = |index: u8| {
        (0..4).fold(0u16, |value, i| {
            value << 4 | u16::from(byte((layer + 1, index + i)) & 0x0F)
        })
    };
    (read(WAVE_GROUP), read(WAVE_LEFT))
}

/// The bytes that give layer `layer` this wave: the group, the left number,
/// and the right one for a stereo pair (0 for none).
#[must_use]
pub fn wave_bytes(layer: u8, group: u16, left: u16, right: u16) -> Vec<(Place, u8)> {
    let tone = layer + 1;
    let at = |start: u8, value: u16| {
        go_keys::nibbles4(value)
            .into_iter()
            .zip(start..)
            .map(move |(byte, index)| ((tone, index), byte))
    };
    core::iter::once(((tone, WAVE_GROUP_TYPE), 0))
        .chain(at(WAVE_GROUP, group))
        .chain(at(WAVE_LEFT, left))
        .chain(at(WAVE_RIGHT, right))
        .collect()
}
