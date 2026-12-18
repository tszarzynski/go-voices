//! The waves a tone is built from, by group and number, with their names.
//!
//! The names come from GO Tone Bridge's `go-wave-names.json`
//! (<https://github.com/madbadware/go-tone-bridge>, MIT), converted into
//! `data/waves.tsv`: group, number (from 1), name, and for the left wave
//! of a stereo pair its right wave's number. A pair is known by that
//! number, never by its names.

use alloc::vec::Vec;

/// The waves in `data/waves.tsv`.
const WAVES_TSV: &str = include_str!("../data/waves.tsv");

/// One wave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wave {
    /// Its group: 1 or 2.
    pub group: u16,
    /// Its number in the group, from 1.
    pub number: u16,
    /// e.g. `Fng.EB1 mf A`.
    pub name: &'static str,
    /// Its part in a stereo pair, if it's in one.
    pub pair: Pair,
}

/// A wave's part in a stereo pair: two waves, left and right, that play
/// together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pair {
    /// A wave of its own.
    #[default]
    None,
    /// The left wave, standing for the pair: its right wave's number, in
    /// the same group.
    Left(u16),
    /// The right wave, which goes with its left one.
    Right,
}

impl Wave {
    /// Its name as shown: a stereo pair's left wave stands for the pair,
    /// without the ` L` its name ends in.
    #[must_use]
    pub fn shown_name(&self) -> &'static str {
        match self.pair {
            Pair::Left(_) => self.name.strip_suffix(" L").unwrap_or(self.name),
            Pair::None | Pair::Right => self.name,
        }
    }

    /// The right wave of a stereo pair, which goes with its left one.
    #[must_use]
    pub const fn is_right(&self) -> bool {
        matches!(self.pair, Pair::Right)
    }
}

/// Every wave, in group and number order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waves(Vec<Wave>);

impl Waves {
    /// The built-in list.
    ///
    /// # Panics
    ///
    /// If `data/waves.tsv` has a bad row, which its tests rule out.
    #[must_use]
    #[expect(
        clippy::expect_used,
        reason = "built-in data, checked by its tests: not input from outside"
    )]
    pub fn builtin() -> Self {
        let mut waves: Vec<Wave> = WAVES_TSV
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                let mut fields = line.split('\t');
                let mut number = || {
                    fields
                        .next()
                        .and_then(|f| f.parse().ok())
                        .expect("a number")
                };
                let (group, number) = (number(), number());
                let name = fields.next().expect("a name");
                let pair = fields.next().map_or(Pair::None, |right| {
                    Pair::Left(right.parse().expect("a number"))
                });
                Wave {
                    group,
                    number,
                    name,
                    pair,
                }
            })
            .collect();
        let rights: Vec<(u16, u16)> = waves
            .iter()
            .filter_map(|wave| match wave.pair {
                Pair::Left(right) => Some((wave.group, right)),
                Pair::None | Pair::Right => None,
            })
            .collect();
        for wave in &mut waves {
            if rights.contains(&(wave.group, wave.number)) {
                wave.pair = Pair::Right;
            }
        }
        Self(waves)
    }

    /// Every wave.
    #[must_use]
    pub fn all(&self) -> &[Wave] {
        &self.0
    }

    /// The wave with this group and number.
    #[must_use]
    pub fn get(&self, group: u16, number: u16) -> Option<&Wave> {
        // Kept in group and number order.
        self.0
            .binary_search_by_key(&(group, number), |wave| (wave.group, wave.number))
            .ok()
            .map(|index| &self.0[index])
    }

    /// For a left wave, the right one that goes with it.
    #[must_use]
    pub fn right_of(&self, wave: &Wave) -> Option<&Wave> {
        match wave.pair {
            Pair::Left(right) => self.get(wave.group, right),
            Pair::None | Pair::Right => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_are_in_group_and_number_order_for_lookups() {
        let waves = Waves::builtin();
        assert!(
            waves
                .all()
                .is_sorted_by_key(|wave| (wave.group, wave.number))
        );
    }

    #[test]
    fn names_waves_and_pairs_them() {
        let waves = Waves::builtin();
        assert_eq!(waves.all().len(), 1045);
        // The finger bass the keyboard's "Cmp'd Fng Bs" starts from.
        assert_eq!(waves.get(1, 291).unwrap().name, "Fng.EB1 mf A");
        let left = waves.get(1, 1).unwrap();
        assert_eq!(left.name, "Ac.Pno*p A L");
        assert_eq!(waves.right_of(left).unwrap().number, 2);
        assert_eq!(waves.right_of(waves.get(1, 291).unwrap()), None);
        assert_eq!(waves.get(2, 1).unwrap().name, "GrandP* 1 mp");
    }

    #[test]
    fn a_pair_is_known_by_number_not_by_the_names_l_and_r() {
        let waves = Waves::builtin();
        // "L" for low here, not left: no right wave goes with it.
        let wood = waves.get(1, 802).unwrap();
        assert_eq!(wood.name, "Wood Block L");
        assert_eq!(waves.right_of(wood), None);
        assert_eq!(wood.shown_name(), "Wood Block L");
        assert_eq!(waves.get(1, 645).unwrap().shown_name(), "Metal Vox L");
        // A real pair: the left stands for both, the right is its own.
        let piano = waves.get(1, 1).unwrap();
        assert_eq!(piano.shown_name(), "Ac.Pno*p A");
        assert!(waves.get(1, 2).unwrap().is_right());
        assert!(!piano.is_right());
        let pairs = waves.all().iter().filter(|w| w.is_right()).count();
        assert_eq!(pairs, 64);
        // Each right is the next number, as the keyboard lays them out.
        for wave in waves.all() {
            if let Pair::Left(right) = wave.pair {
                assert_eq!(right, wave.number + 1, "{wave:?}");
            }
        }
    }
}
