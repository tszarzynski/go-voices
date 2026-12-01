//! The envelopes' shapes, for drawing.

use super::*;

/// The pitch envelope's shape of layer `layer`, as [`envelope`]'s: its
/// levels (−63…+63) about the middle, 500.
#[must_use]
pub fn pitch_envelope(layer: u8, byte: impl Fn(Place) -> u8) -> Vec<(u16, u16)> {
    use LayerControl as C;
    let raw = |control: C| u32::from(byte(control.place(layer, 0).0));
    let level = |control| {
        u16::try_from(raw(control).clamp(1, 127).saturating_sub(1) * 1000 / 126).unwrap_or(500)
    };
    let width = |control| u16::try_from(raw(control) * 200 / 127).unwrap_or_default();
    let mut x = 0;
    let mut points = Vec::from([(0, level(C::PitchLevel0))]);
    for (time, to) in [
        (C::PitchAttack, C::PitchLevel1),
        (C::PitchDecay, C::PitchLevel2),
        (C::PitchTime3, C::PitchLevel3),
    ] {
        x += width(time);
        points.push((x, level(to)));
    }
    points.push((1000 - width(C::PitchRelease), level(C::PitchLevel3)));
    points.push((1000, level(C::PitchLevel4)));
    points
}

/// An envelope's shape, as points from 0 to 1000 across and up, for the
/// filter (`amp` false) or amp envelope of layer `layer`. Times take a
/// share of the width each; the sustain holds for a fixed share.
#[must_use]
pub fn envelope(layer: u8, amp: bool, byte: impl Fn(Place) -> u8) -> Vec<(u16, u16)> {
    use LayerControl as C;
    let raw = |control: C| u32::from(byte(control.place(layer, 0).0));
    let scale = |value: u32, to: u32| u16::try_from(value * to / 127).unwrap_or_default();
    // Times T1–T4, then levels L0–L4 (the amp's first and last are 0).
    let (times, levels) = if amp {
        (
            [C::AmpAttack, C::AmpDecay, C::AmpTime3, C::AmpRelease],
            [
                None,
                Some(C::AmpLevel1),
                Some(C::AmpLevel2),
                Some(C::AmpSustain),
                None,
            ],
        )
    } else {
        (
            [
                C::FilterAttack,
                C::FilterDecay,
                C::FilterTime3,
                C::FilterRelease,
            ],
            [
                Some(C::FilterLevel0),
                Some(C::FilterLevel1),
                Some(C::FilterLevel2),
                Some(C::FilterSustain),
                Some(C::FilterLevel4),
            ],
        )
    };
    let level = |i: usize| levels[i].map_or(0, |control| scale(raw(control), 1000));
    // Four times of up to 200 each; the sustain takes the rest.
    let width = |i: usize| scale(raw(times[i]), 200);
    let mut x = 0;
    let mut points = Vec::from([(0, level(0))]);
    for i in 0..3 {
        x += width(i);
        points.push((x, level(i + 1)));
    }
    points.push((1000 - width(3), level(3)));
    points.push((1000, level(4)));
    points
}
