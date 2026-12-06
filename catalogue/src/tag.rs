//! What a sound is built from, told by its waves' names: the machine a
//! wave was sampled from (a TB-303, a Juno, a Jupiter-8 …) or its kind (a
//! saw, noise, voices). A sound has a tag if any of its playing layers'
//! waves does; Pad and Vocal also if it's filed as one.

use facet::Facet;

use alloc::string::String;

use crate::Category;
use serde::{Deserialize, Serialize};

/// A tag, in the order the tree lists them: machines, then kinds.
#[derive(
    Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[repr(C)]
pub enum Tag {
    /// Roland's TB-303 bass line: `TB303 Saw HD`, `TB Dst Sqr A`.
    Tb303,
    /// Roland's Juno synths: `Juno Saw HD`.
    Juno,
    /// Roland's Jupiter-8: `JP-8 Saw`.
    Jupiter8,
    /// Roland's SH-101 and SH-2 monosynths.
    Sh,
    /// A Moog (Roland calls its waves `MG`): `MG Saw HD`.
    Moog,
    /// An Oberheim: `OB2 Saw HD`.
    Oberheim,
    /// A Sequential Prophet-5: `P5 Saw HD`.
    Prophet5,
    /// Roland's D-50 (its LA synthesis): `D-50 Saw`, `LA-Saw`.
    D50,
    /// Roland's JD-800: `JD Fat Saw`.
    Jd800,
    /// Roland's TR-808 and TR-909 drum machines.
    Tr,
    /// The supersaw: several detuned saws as one.
    SuperSaw,
    /// A saw wave of any kind.
    Saw,
    /// A square or pulse wave.
    Square,
    /// A sine wave.
    Sine,
    /// A triangle wave.
    Triangle,
    /// Noise.
    Noise,
    /// A pad: filed as a soft or bright pad, or on a pad's wave.
    Pad,
    /// Voices: filed as vox, or on a voice's wave (aahs, oohs, doos,
    /// formants, vox).
    Vocal,
}

impl Tag {
    /// Every tag, in order.
    pub const ALL: [Self; 18] = [
        Self::Tb303,
        Self::Juno,
        Self::Jupiter8,
        Self::Sh,
        Self::Moog,
        Self::Oberheim,
        Self::Prophet5,
        Self::D50,
        Self::Jd800,
        Self::Tr,
        Self::SuperSaw,
        Self::Saw,
        Self::Square,
        Self::Sine,
        Self::Triangle,
        Self::Noise,
        Self::Pad,
        Self::Vocal,
    ];

    /// As shown and searched for.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tb303 => "TB-303",
            Self::Juno => "Juno",
            Self::Jupiter8 => "Jupiter-8",
            Self::Sh => "SH-101 & SH-2",
            Self::Moog => "Moog",
            Self::Oberheim => "Oberheim",
            Self::Prophet5 => "Prophet-5",
            Self::D50 => "D-50",
            Self::Jd800 => "JD-800",
            Self::Tr => "TR-808 & 909",
            Self::SuperSaw => "Super saw",
            Self::Saw => "Saw",
            Self::Square => "Square",
            Self::Sine => "Sine",
            Self::Triangle => "Triangle",
            Self::Noise => "Noise",
            Self::Pad => "Pad",
            Self::Vocal => "Vocal",
        }
    }

    /// A machine's (not a kind of wave).
    #[must_use]
    pub const fn machine(self) -> bool {
        (self as u8) <= Self::Tr as u8
    }

    /// Whether a wave named `wave` carries it.
    #[must_use]
    pub fn of(self, wave: &str) -> bool {
        let starts = |prefix: &str| wave.starts_with(prefix);
        let has = |part: &str| wave.contains(part);
        let word = |w: &str| wave.split([' ', '.']).any(|each| each == w);
        match self {
            Self::Tb303 => starts("TB"),
            Self::Juno => has("Juno"),
            Self::Jupiter8 => has("JP-8") || has("JP8"),
            Self::Sh => has("SH-101") || has("SH-2"),
            Self::Moog => word("MG") || has("Moog"),
            Self::Oberheim => starts("OB"),
            Self::Prophet5 => starts("P5 "),
            Self::D50 => has("D-50") || starts("LA-"),
            Self::Jd800 => starts("JD "),
            Self::Tr => has("TR808") || has("TR909") || has("TR606"),
            Self::SuperSaw => has("Super Saw") || has("Trance Saw") || has("Unison Saw"),
            Self::Saw => has("Saw"),
            Self::Square => has("Sqr") || has("Square") || has("Pulse"),
            Self::Sine => has("Sine"),
            Self::Triangle => has("Triangle"),
            Self::Noise => has("Noise"),
            Self::Pad => has("Pad"),
            Self::Vocal => [
                "Vox", "Voice", "Female", "Male", "Choir", "Aah", "Ooh", "Doos", "Hum", "Formant",
            ]
            .iter()
            .any(|part| has(part)),
        }
    }

    /// The first three of `tags`, as a sound's row shows them:
    /// `TB-303 · Saw`.
    #[must_use]
    pub fn text<'a>(tags: impl IntoIterator<Item = &'a Self>) -> String {
        let mut text = String::new();
        for (index, tag) in tags.into_iter().take(3).enumerate() {
            if index > 0 {
                text.push_str(" · ");
            }
            text.push_str(tag.name());
        }
        text
    }

    /// Whether a sound filed as `category` carries it, whatever its waves.
    #[must_use]
    pub const fn of_category(self, category: Category) -> bool {
        matches!(
            (self, category),
            (Self::Pad, Category::SoftPad | Category::BrightPad) | (Self::Vocal, Category::Vox)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wave_s_name_tells_its_tags() {
        let tags = |wave: &str| -> alloc::vec::Vec<Tag> {
            Tag::ALL.into_iter().filter(|tag| tag.of(wave)).collect()
        };
        assert_eq!(tags("TB303 Saw HD"), [Tag::Tb303, Tag::Saw]);
        assert_eq!(tags("Juno Sqr HD"), [Tag::Juno, Tag::Square]);
        assert_eq!(tags("MG Saw HD"), [Tag::Moog, Tag::Saw]);
        assert_eq!(tags("Real MG Saw"), [Tag::Moog, Tag::Saw]);
        assert_eq!(tags("Super Saw A"), [Tag::SuperSaw, Tag::Saw]);
        assert_eq!(tags("Female Ahs A"), [Tag::Vocal]);
        assert_eq!(tags("Gospel Hum A"), [Tag::Vocal]);
        assert_eq!(tags("OB2 Pad 1 A"), [Tag::Oberheim, Tag::Pad]);
        assert!(Tag::Pad.of_category(Category::SoftPad));
        assert!(!Tag::Pad.of_category(Category::Vox));
        assert_eq!(tags("XPr.P mp A L"), []);
        assert!(Tag::Tr.machine() && !Tag::SuperSaw.machine());
    }
}
