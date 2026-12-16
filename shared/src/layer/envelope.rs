//! The envelopes' shapes, for drawing.

use super::*;

/// The pitch envelope's shape of layer `layer`, as [`envelope`]'s: its
/// levels (−63…+63) about the middle, 500.
#[must_use]
pub fn pitch_envelope(layer: u8, byte: impl Fn(Place) -> u8) -> Vec<(u16, u16)> {
    use LayerControl as C;
    let raw = |control| raw_byte(control, layer, &byte);
    let level = |control| {
        u16::try_from(raw(control).clamp(1, 127).saturating_sub(1) * 1000 / 126).unwrap_or(500)
    };
    let width = |control| u16::try_from(raw(control) * 200 / 127).unwrap_or_default();
    shape(
        [
            C::PitchLevel0,
            C::PitchLevel1,
            C::PitchLevel2,
            C::PitchLevel3,
            C::PitchLevel4,
        ]
        .map(level),
        [
            C::PitchAttack,
            C::PitchDecay,
            C::PitchTime3,
            C::PitchRelease,
        ]
        .map(width),
    )
}

/// An envelope's shape, as points from 0 to 1000 across and up, for the
/// filter (`amp` false) or amp envelope of layer `layer`. Times take a
/// share of the width each; the sustain holds for a fixed share.
#[must_use]
pub fn envelope(layer: u8, amp: bool, byte: impl Fn(Place) -> u8) -> Vec<(u16, u16)> {
    use LayerControl as C;
    let raw = |control| raw_byte(control, layer, &byte);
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
    shape(
        levels.map(|level| level.map_or(0, |control| scale(raw(control), 1000))),
        // Four times of up to 200 each; the sustain takes the rest.
        times.map(|time| scale(raw(time), 200)),
    )
}

/// A setting's byte for layer `layer`, to scale for drawing.
fn raw_byte(control: LayerControl, layer: u8, byte: impl Fn(Place) -> u8) -> u32 {
    u32::from(byte(control.place(layer, 0).0))
}

/// An envelope's points, from its levels L0–L4 and the widths of its times
/// T1–T4.
///
/// The first three times come one after another, the release ends at 1000
/// from the sustain's level (L3), and the last level is at the end.
#[must_use]
pub fn shape(levels: [u16; 5], widths: [u16; 4]) -> Vec<(u16, u16)> {
    let mut x = 0;
    let mut points = Vec::from([(0, levels[0])]);
    for (&width, &level) in widths[..3].iter().zip(&levels[1..4]) {
        x += width;
        points.push((x, level));
    }
    points.push((1000 - widths[3], levels[3]));
    points.push((1000, levels[4]));
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pitch_envelope_is_drawn_about_the_middle_its_times_a_fifth_each_at_most() {
        use LayerControl as C;
        // Levels −63, +63 and 0 as bytes 1, 127 and 64; times 127, 0, 64.
        let bytes = [
            (C::PitchLevel0, 1),
            (C::PitchLevel1, 127),
            (C::PitchLevel2, 64),
            (C::PitchLevel3, 64),
            (C::PitchLevel4, 0),
            (C::PitchAttack, 127),
            (C::PitchDecay, 0),
            (C::PitchTime3, 64),
            (C::PitchRelease, 127),
        ];
        let byte = |place: Place| {
            bytes
                .iter()
                .find(|(control, _)| control.place(1, 0).0 == place)
                .map_or(0, |&(_, value)| value)
        };
        // Byte 0 is below −63: drawn at the bottom too.
        let expected = shape([0, 1000, 500, 500, 0], [200, 0, 100, 200]);
        assert_eq!(pitch_envelope(1, byte), expected);
    }
}
