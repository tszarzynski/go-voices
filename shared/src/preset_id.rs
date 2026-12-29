//! Which preset, and whose (D-76): one of the person's by a UUID made when
//! it's saved, one of the app's by its id in the app's list
//! (`femme-rhodes`). Never by name, never by place.

use alloc::string::String;
use core::fmt::{self, Write as _};

use facet::Facet;
use serde::{Deserialize, Serialize};

/// Which preset, and whose.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub enum PresetId {
    /// One of the person's, which they can rename, update and delete.
    Mine(Uuid),
    /// One of the app's, as it comes with it: recalled, never changed.
    App(String),
}

impl PresetId {
    /// The person's preset's UUID; `None` for one of the app's.
    #[must_use]
    pub const fn mine(&self) -> Option<&Uuid> {
        match self {
            Self::Mine(id) => Some(id),
            Self::App(_) => None,
        }
    }

    /// One of the app's id in its list; `None` for the person's.
    #[must_use]
    pub fn app(&self) -> Option<&str> {
        match self {
            Self::Mine(_) => None,
            Self::App(id) => Some(id),
        }
    }
}

/// One of the person's presets: a random UUID (version 4), as text, made
/// once when it's saved and never reused.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(transparent)]
pub struct Uuid(String);

impl Uuid {
    /// These bytes as a version 4 UUID.
    fn from_bytes(mut bytes: [u8; 16]) -> Self {
        bytes[6] = bytes[6] & 0x0F | 0x40;
        bytes[8] = bytes[8] & 0x3F | 0x80;
        let mut text = String::with_capacity(36);
        for (index, byte) in bytes.iter().enumerate() {
            if matches!(index, 4 | 6 | 8 | 10) {
                text.push('-');
            }
            // Writing to a String can't fail.
            let _ = write!(text, "{byte:02x}");
        }
        Self(text)
    }

    /// The preset a build before UUIDs numbered `number`: the same UUID
    /// every time, so what was loaded still finds it.
    #[must_use]
    pub fn numbered(number: u32) -> Self {
        let mut bytes = [0; 16];
        bytes[12..].copy_from_slice(&number.to_be_bytes());
        Self::from_bytes(bytes)
    }

    /// `text` if it's a UUID, lower case.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let well_formed = text.len() == 36
            && text.char_indices().all(|(index, c)| match index {
                8 | 13 | 18 | 23 => c == '-',
                _ => c.is_ascii_hexdigit(),
            });
        well_formed.then(|| Self(text.to_ascii_lowercase()))
    }
}

impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where new presets' UUIDs come from: random bytes the shell gives at
/// start (the core has no randomness of its own), stepped with `SplitMix64`,
/// so a run from the same seed makes the same ones (the tests').
#[derive(Clone, Debug, Default)]
pub struct Uuids(u64);

impl Uuids {
    #[must_use]
    pub const fn seeded(seed: u64) -> Self {
        Self(seed)
    }

    /// A new one.
    pub fn next(&mut self) -> Uuid {
        let mut bytes = [0; 16];
        for half in bytes.as_chunks_mut::<8>().0 {
            half.copy_from_slice(&self.step().to_le_bytes());
        }
        Uuid::from_bytes(bytes)
    }

    const fn step(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod tests {
    use alloc::{collections::BTreeSet, string::ToString};

    use super::*;

    #[test]
    fn each_made_is_a_version_4_uuid_and_none_repeats() {
        let mut uuids = Uuids::seeded(7);
        let made: BTreeSet<Uuid> = (0..1000).map(|_| uuids.next()).collect();
        assert_eq!(made.len(), 1000);
        for uuid in &made {
            assert_eq!(Uuid::parse(&uuid.to_string()).as_ref(), Some(uuid));
            assert_eq!(&uuid.0[14..15], "4");
            assert!(matches!(&uuid.0[19..20], "8" | "9" | "a" | "b"));
        }
    }

    #[test]
    fn a_seed_makes_its_own_and_the_same_each_time() {
        let first = |seed| Uuids::seeded(seed).next();
        assert_eq!(first(1), first(1));
        assert_ne!(first(1), first(2));
    }

    #[test]
    fn a_number_kept_before_is_always_the_same_uuid_and_each_its_own() {
        assert_eq!(Uuid::numbered(5), Uuid::numbered(5));
        assert_ne!(Uuid::numbered(5), Uuid::numbered(6));
        assert_eq!(Uuid::numbered(5).0, "00000000-0000-4000-8000-000000000005");
    }

    #[test]
    fn only_a_uuid_parses_and_in_lower_case() {
        let text = "3F2A9C1E-0B4D-4E5F-8A6B-7C8D9E0F1A2B";
        assert_eq!(Uuid::parse(text).unwrap().0, text.to_ascii_lowercase());
        for not in [
            "",
            "12",
            "femme-rhodes",
            &text[1..],
            &text.replace('-', "x"),
        ] {
            assert_eq!(Uuid::parse(not), None, "{not}");
        }
    }
}
