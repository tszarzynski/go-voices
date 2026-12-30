//! A sound's or a kit's bytes as changed from what the keyboard sent: each
//! byte's value now and what it was. The Layers and the Drum Kit editors
//! keep their changes alike, through these; each reads its own way.

use alloc::{collections::BTreeMap, vec::Vec};

/// A byte's place: its block and its index in it.
type Place = (u8, u8);

/// Each changed byte: its value now, and what it was.
pub type Changes = BTreeMap<Place, (u8, u8)>;

/// What a store of [`Changes`] does with them.
pub trait ByteChanges {
    /// A byte as it is now: changed, or as `read` has it.
    fn now_or(&self, place: Place, read: impl FnOnce() -> Option<u8>) -> Option<u8>;

    /// What a byte was before any change: as `read` has it, if unchanged.
    fn was_or(&self, place: Place, read: impl FnOnce() -> Option<u8>) -> Option<u8>;

    /// The changed bytes, as they are now: to write after what was read.
    fn changed_bytes(&self) -> BTreeMap<Place, u8>;

    /// Which of `places` are changed, as they were: to put back.
    fn originals_of(&self, places: impl IntoIterator<Item = Place>) -> Vec<(Place, u8)>;

    /// Keeps the bytes of one value (`value`) whole while any of them is
    /// changed, those not changed yet as `read` has them, so it's written
    /// whole; none of them once it's all back to what it was.
    fn keep_whole(&mut self, value: &[Place], read: impl Fn(Place) -> Option<u8>);
}

impl ByteChanges for Changes {
    fn now_or(&self, place: Place, read: impl FnOnce() -> Option<u8>) -> Option<u8> {
        self.get(&place).map(|&(now, _)| now).or_else(read)
    }

    fn was_or(&self, place: Place, read: impl FnOnce() -> Option<u8>) -> Option<u8> {
        self.get(&place).map(|&(_, was)| was).or_else(read)
    }

    fn changed_bytes(&self) -> BTreeMap<Place, u8> {
        self.iter()
            .map(|(&place, &(now, _))| (place, now))
            .collect()
    }

    fn originals_of(&self, places: impl IntoIterator<Item = Place>) -> Vec<(Place, u8)> {
        places
            .into_iter()
            .filter_map(|place| Some((place, self.get(&place)?.1)))
            .collect()
    }

    fn keep_whole(&mut self, value: &[Place], read: impl Fn(Place) -> Option<u8>) {
        let changed = value
            .iter()
            .any(|place| self.get(place).is_some_and(|&(now, was)| now != was));
        for &place in value {
            if changed {
                if !self.contains_key(&place)
                    && let Some(was) = read(place)
                {
                    self.insert(place, (was, was));
                }
            } else {
                self.remove(&place);
            }
        }
    }
}
