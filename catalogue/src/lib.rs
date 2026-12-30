//! The sounds a Roland GO:KEYS plays over MIDI: its JUNO-DS patches, the
//! GM2 set and the drum kits, each with the bank select and program change
//! that picks it.
//!
//! The list comes from the GO:Plus project's `GO-sounds.md`, converted by
//! `tools/import-sounds` into `data/patches.tsv`; the drum kits it leaves
//! out, read from the keyboard by `tools/probes/drums.py`, are in
//! `data/kits.tsv`. The waves the sounds are
//! built from, with their names, are in `data/waves.tsv` ([`Waves`]); the
//! waves each sound plays, read from the keyboard by
//! `tools/probes/sounds.py`, in `data/sound-waves.tsv`, and its [`Tag`]s
//! told from them.
//!
//! Builds without `std` (`default-features = false`).

// Nothing from outside (MIDI, saved settings) may crash the core: no
// unwrap, expect or panic outside tests, except where an exemption says why.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod category;
mod patch;
mod search;
mod tag;
mod wave;

pub use category::Category;
pub use patch::{Bank, Patch, PatchError};
pub use search::Query;
pub use tag::Tag;
pub use wave::{Pair, Wave, Waves};

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

/// The patches in `data/patches.tsv`, in the keyboard's order.
const PATCHES_TSV: &str = include_str!("../data/patches.tsv");

/// The drum kits `patches.tsv` hasn't, as the keyboard names them (GM2's as
/// GM2 does), in its order: the JUNO-DS's and GM2's. The 808, 909, EDM Kit
/// 1 and Drum&Bs kits have keys on waves the GO:KEYS lacks, so they're
/// marked `unlisted`: only the presets that fill those keys play them
/// (D-79). The nearly silent ones (`DanceMixKit`, `StudioKt` DS1 and 2,
/// EEU-Oriental) are left out. See `docs/notes/plans/drums.md`.
const KITS_TSV: &str = include_str!("../data/kits.tsv");

/// The waves each sound's playing layers use, by bank select and program:
/// MSB, LSB, program, then group 1 wave numbers, space-separated.
const SOUND_WAVES_TSV: &str = include_str!("../data/sound-waves.tsv");

/// Every patch, in catalogue order. A patch's id is its index here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalogue {
    patches: Vec<Patch>,
    /// Each patch's id by its bank select (MSB, LSB) and program.
    ids: BTreeMap<(u8, u8, u8), usize>,
    /// How many patches carry each tag, in `Tag::ALL`'s order.
    tag_counts: [usize; Tag::ALL.len()],
}

impl Catalogue {
    /// How many patches carry `tag`: counted once, as the tags are given.
    #[must_use]
    pub fn tag_count(&self, tag: Tag) -> usize {
        Tag::ALL
            .iter()
            .position(|&each| each == tag)
            .map_or(0, |index| self.tag_counts[index])
    }

    /// The built-in catalogue.
    ///
    /// # Panics
    ///
    /// If `data/patches.tsv` or `data/kits.tsv` has a bad row, which their
    /// tests rule out.
    #[must_use]
    #[expect(
        clippy::panic,
        reason = "built-in data, checked by its tests: not input from outside"
    )]
    pub fn builtin() -> Self {
        let mut catalogue =
            Self::parse(PATCHES_TSV).unwrap_or_else(|(line, e)| panic!("patches.tsv:{line}: {e}"));
        let kits = Self::parse(KITS_TSV).unwrap_or_else(|(line, e)| panic!("kits.tsv:{line}: {e}"));
        for patch in kits.patches {
            let id = catalogue.patches.len();
            catalogue
                .ids
                .entry((patch.msb, patch.lsb, patch.pc))
                .or_insert(id);
            catalogue.patches.push(patch);
        }
        catalogue.add_waves(SOUND_WAVES_TSV, &Waves::builtin());
        catalogue
    }

    /// Reads one patch per line: name, category code, MSB, LSB and program
    /// (1–128), separated by tabs.
    ///
    /// # Errors
    ///
    /// The first bad line's number (from 1) and what's wrong with it.
    pub fn parse(tsv: &str) -> Result<Self, (usize, PatchError)> {
        let patches: Vec<Patch> = tsv
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.is_empty())
            .map(|(i, line)| line.parse().map_err(|e| (i + 1, e)))
            .collect::<Result<_, _>>()?;
        // The first of any that share one, as a search would find.
        let mut ids = BTreeMap::new();
        for (id, patch) in patches.iter().enumerate() {
            ids.entry((patch.msb, patch.lsb, patch.pc)).or_insert(id);
        }
        Ok(Self {
            patches,
            ids,
            tag_counts: [0; Tag::ALL.len()],
        })
    }

    /// Gives each patch in `tsv` (MSB, LSB, program, wave numbers) its
    /// waves, their names and tags. One playing a wave `waves` hasn't is
    /// left out: the six JUNO-DS "Sampled" sounds (87·72·059–064), whose
    /// waves (2403–2413) only the JUNO-DS has, are silent on the GO:KEYS.
    fn add_waves(&mut self, tsv: &str, waves: &Waves) {
        let mut silent = BTreeSet::new();
        for line in tsv.lines() {
            let mut fields = line.split('\t');
            let mut number = || fields.next().and_then(|field| field.parse::<u8>().ok());
            let (Some(msb), Some(lsb), Some(pc)) = (number(), number(), number()) else {
                continue;
            };
            let Some(&id) = self.ids.get(&(msb, lsb, pc)) else {
                continue;
            };
            let numbers: Vec<u16> = fields
                .next()
                .unwrap_or_default()
                .split_whitespace()
                .filter_map(|number| number.parse().ok())
                .collect();
            let patch = &mut self.patches[id];
            patch.wave_names = numbers
                .iter()
                .filter_map(|&number| waves.get(1, number).map(|wave| wave.name))
                .collect();
            if patch.wave_names.len() < numbers.len() {
                silent.insert(id);
            }
            patch.tags = Tag::ALL
                .into_iter()
                .filter(|tag| {
                    tag.of_category(patch.category)
                        || patch.wave_names.iter().any(|wave| tag.of(wave))
                })
                .collect();
            patch.tags_text = Tag::text(&patch.tags);
            patch.waves = numbers;
        }
        if !silent.is_empty() {
            let mut id = 0;
            self.patches.retain(|_| {
                id += 1;
                !silent.contains(&(id - 1))
            });
            self.ids.clear();
            for (id, patch) in self.patches.iter().enumerate() {
                self.ids
                    .entry((patch.msb, patch.lsb, patch.pc))
                    .or_insert(id);
            }
        }
        for (count, tag) in self.tag_counts.iter_mut().zip(Tag::ALL) {
            *count = self
                .patches
                .iter()
                .filter(|patch| patch.tags.contains(&tag))
                .count();
        }
    }

    /// Every patch, in catalogue order.
    #[must_use]
    pub fn patches(&self) -> &[Patch] {
        &self.patches
    }

    /// The patch with this id.
    #[must_use]
    pub fn get(&self, id: usize) -> Option<&Patch> {
        self.patches.get(id)
    }

    /// The id of the patch with this bank select (MSB, LSB) and program.
    #[must_use]
    pub fn id(&self, msb: u8, lsb: u8, pc: u8) -> Option<usize> {
        self.ids.get(&(msb, lsb, pc)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_builtin_catalogue_has_every_sound() {
        let catalogue = Catalogue::builtin();
        // patches.tsv's and kits.tsv's, but the six silent.
        assert_eq!(catalogue.patches().len(), 1383 + 31 - 6);
        let first = &catalogue.patches()[0];
        assert_eq!(first.name, "88StageGrand");
        assert_eq!((first.msb, first.lsb, first.pc), (87, 64, 1));
    }

    #[test]
    fn every_builtin_sound_has_its_own_address() {
        let mut seen = alloc::collections::BTreeMap::new();
        for patch in Catalogue::builtin().patches() {
            let address = (patch.msb, patch.lsb, patch.pc);
            if let Some(other) = seen.insert(address, &patch.name) {
                panic!("{} and {other} share {address:?}", patch.name);
            }
        }
    }

    #[test]
    fn the_builtin_catalogue_covers_every_bank() {
        let catalogue = Catalogue::builtin();
        for bank in Bank::ALL {
            assert!(
                catalogue.patches().iter().any(|p| p.bank() == Some(bank)),
                "{bank:?}"
            );
        }
    }

    #[test]
    fn the_kits_are_listed_once_each() {
        let catalogue = Catalogue::builtin();
        let kits = catalogue.patches().iter().filter(|p| p.kit()).count();
        assert_eq!(kits, 33, "the 31 in kits.tsv and GM2's Standard and SFX");
        let analog = catalogue.get(catalogue.id(120, 0, 26).unwrap()).unwrap();
        assert_eq!(analog.name, "Analog Kit");
        assert_eq!(analog.bank(), Some(Bank::Gm2Drums));
        let pop = catalogue.get(catalogue.id(86, 64, 1).unwrap()).unwrap();
        assert_eq!(pop.bank(), Some(Bank::JunoDsDrums));
        // Its silent keys made whole by a preset, which finds it, but not
        // listed (D-79): nor are 909, EDM Kit 1 and Drum&Bs.
        let gapped: Vec<&str> = catalogue
            .patches()
            .iter()
            .filter(|p| !p.listed)
            .map(|p| p.name.as_str())
            .collect();
        assert_eq!(gapped, ["808 Kit", "909 Kit", "EDM Kit 1", "Drum&Bs Kit"]);
        assert!(catalogue.id(86, 65, 4).is_some(), "808 Kit");
        assert!(
            catalogue.id(86, 65, 1).is_none(),
            "StudioKt DS1: nearly all silent"
        );
    }

    #[test]
    fn a_bad_line_is_reported_by_number() {
        let tsv = "Piano\tPNO\t87\t64\t1\nGO Grand\tPNO\t0\t68\t1\n";
        assert_eq!(Catalogue::parse(tsv), Err((2, PatchError::Bank(0))));
    }

    #[test]
    fn each_sound_has_its_waves_and_tags_and_the_silent_are_left_out() {
        let catalogue = Catalogue::builtin();
        let read = catalogue
            .patches()
            .iter()
            .filter(|p| !p.waves.is_empty())
            .count();
        assert_eq!(
            read, 1375,
            "every sound but GM2's two kits, which have no layers, and the six silent"
        );
        let grand = catalogue.get(catalogue.id(87, 64, 1).unwrap()).unwrap();
        assert_eq!(grand.waves, [37, 46]);
        assert_eq!(grand.tags, []);
        // The JUNO-DS's "Sampled" sounds: only its own waves.
        for pc in 59..=64 {
            assert!(catalogue.id(87, 72, pc).is_none(), "87·72·{pc}");
        }
        assert!(
            !catalogue
                .patches()
                .iter()
                .any(|p| p.category == Category::Sample)
        );
        // Ids follow the patches left: each one's id finds it.
        for (id, p) in catalogue.patches().iter().enumerate() {
            let first = catalogue.id(p.msb, p.lsb, p.pc).unwrap();
            assert!(first <= id, "{}", p.name);
        }
        for tag in Tag::ALL {
            let carried = catalogue.patches().iter().filter(|p| p.tags.contains(&tag));
            assert_eq!(catalogue.tag_count(tag), carried.count(), "{tag:?}");
        }
        assert!(
            catalogue
                .patches()
                .iter()
                .any(|p| p.tags.contains(&Tag::Tb303))
        );
    }
}
