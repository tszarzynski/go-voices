//! The sounds a Roland GO:KEYS plays over MIDI: its JUNO-DS patches, the
//! GM2 set and the drum kits, each with the bank select and program change
//! that picks it.
//!
//! The list comes from the GO:Plus project's `GO-sounds.md`, converted by
//! `tools/import-sounds` into `data/patches.tsv`; the drum kits it leaves
//! out, read from the keyboard by `tools/probes/drums.py`, are in
//! `data/kits.tsv`. The waves the sounds are
//! built from, with their names, are in `data/waves.tsv` ([`Waves`]).
//!
//! Builds without `std` (`default-features = false`).

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod category;
mod patch;
mod search;
mod wave;

pub use category::Category;
pub use patch::{Bank, Patch, PatchError};
pub use search::Query;
pub use wave::{Wave, Waves};

use alloc::{collections::BTreeMap, vec::Vec};

/// The patches in `data/patches.tsv`, in the keyboard's order.
const PATCHES_TSV: &str = include_str!("../data/patches.tsv");

/// The drum kits `patches.tsv` hasn't, as the keyboard names them (GM2's as
/// GM2 does), in its order: the JUNO-DS's that play whole on the GO:KEYS,
/// and GM2's. Kits whose main hits are on waves the GO:KEYS lacks (808, 909,
/// EDM Kit 1, Drum&Bs, `DanceMixKit`, `StudioKt` DS1 and 2, EEU-Oriental) are
/// left out: they'd play with silent keys. See `docs/plans/drums.md`.
const KITS_TSV: &str = include_str!("../data/kits.tsv");

/// Every patch, in catalogue order. A patch's id is its index here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalogue {
    patches: Vec<Patch>,
    /// Each patch's id by its bank select (MSB, LSB) and program.
    ids: BTreeMap<(u8, u8, u8), usize>,
}

impl Catalogue {
    /// The built-in catalogue.
    ///
    /// # Panics
    ///
    /// If `data/patches.tsv` or `data/kits.tsv` has a bad row, which their
    /// tests rule out.
    #[must_use]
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
        Ok(Self { patches, ids })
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
        assert_eq!(catalogue.patches().len(), 1383 + 31);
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
        // Its silent keys made whole by a preset.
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
}
