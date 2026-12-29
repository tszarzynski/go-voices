//! Which preset, and whose (D-76): one of the person's by a UUID made when
//! it's saved, one of the app's by its id in the app's list
//! (`femme-rhodes`). Never by name, never by place.

use alloc::string::{String, ToString};
use core::fmt;

use facet::Facet;
use rand_chacha::{
    ChaCha20Rng,
    rand_core::{RngCore, SeedableRng},
};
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

/// One of the person's presets: a random UUID (version 4), made once when
/// it's saved and never reused.
///
/// Held as its text (`3f2a9c1e-…`), as it's kept and as the shell sees
/// it; read only if it is one. The default is the nil UUID: none, a kept
/// one that couldn't be read.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(try_from = "String", into = "String")]
pub struct Uuid(String);

/// The nil UUID, as text.
const NIL: &str = "00000000-0000-0000-0000-000000000000";

impl Default for Uuid {
    fn default() -> Self {
        Self(NIL.into())
    }
}

impl Uuid {
    /// `text` if it's a UUID, in its usual form.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let uuid = uuid::Uuid::try_parse(text).ok()?;
        Some(Self(uuid.hyphenated().to_string()))
    }

    /// Whether it's none: the nil UUID, the default.
    #[must_use]
    pub fn is_nil(&self) -> bool {
        self.0 == NIL
    }
}

impl TryFrom<String> for Uuid {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text).ok_or("not a UUID")
    }
}

impl From<Uuid> for String {
    fn from(uuid: Uuid) -> Self {
        uuid.0
    }
}

impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where new presets' UUIDs come from: `ChaCha20`, seeded with random
/// bytes the shell gives at start (the core has no randomness of its
/// own), so a run from the same seed makes the same ones (the tests').
#[derive(Clone, Debug)]
pub struct Uuids(ChaCha20Rng);

impl Uuids {
    /// From `seed`: its first 32 bytes, any short of that 0.
    #[must_use]
    pub fn seeded(seed: &[u8]) -> Self {
        // Fewer would repeat UUIDs from launch to launch: a shell's bug.
        debug_assert!(seed.len() >= 32, "a seed of {} bytes", seed.len());
        let mut bytes = [0; 32];
        let taken = seed.len().min(bytes.len());
        bytes[..taken].copy_from_slice(&seed[..taken]);
        Self(ChaCha20Rng::from_seed(bytes))
    }

    /// A new one.
    pub fn next(&mut self) -> Uuid {
        let mut bytes = [0; 16];
        self.0.fill_bytes(&mut bytes);
        let uuid = uuid::Builder::from_random_bytes(bytes).into_uuid();
        Uuid(uuid.hyphenated().to_string())
    }
}

impl Default for Uuids {
    fn default() -> Self {
        Self(ChaCha20Rng::from_seed([0; 32]))
    }
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeSet;

    use super::*;

    #[test]
    fn each_made_is_a_version_4_uuid_and_none_repeats() {
        let mut uuids = Uuids::seeded(&[7; 32]);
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
        let first = |seed: u8| Uuids::seeded(&[seed; 32]).next();
        assert_eq!(first(1), first(1));
        assert_ne!(first(1), first(2));
    }

    #[test]
    fn only_a_uuid_reads_and_none_is_nil() {
        // As serde reads it.
        let read = |text: &str| Uuid::try_from(String::from(text)).ok();
        let text = "3f2a9c1e-0b4d-4e5f-8a6b-7c8d9e0f1a2b";
        assert_eq!(read(text), Uuid::parse(text));
        assert_eq!(read("4"), None);
        assert_eq!(read("femme-rhodes"), None);
        assert!(Uuid::default().is_nil());
        assert!(!Uuid::parse(text).unwrap().is_nil());
    }

    #[test]
    fn only_a_uuid_parses_and_in_its_usual_form() {
        let text = "3F2A9C1E-0B4D-4E5F-8A6B-7C8D9E0F1A2B";
        assert_eq!(Uuid::parse(text).unwrap().0, text.to_ascii_lowercase());
        assert_eq!(Uuid::parse(&text.replace('-', "")), Uuid::parse(text));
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
