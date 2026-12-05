//! A part's drum kit: a sound on each key (Roland's drum tones), read from
//! the keyboard and changed there.
//!
//! A kit is the JUNO-DS's "Drum": its common settings (name, level), then a
//! tone for each of 88 keys, A0 to C8 (MIDI 21–108), each with up to four
//! waves (its wave mix table), a pitch envelope, a filter and an amp. The
//! layout is the JUNO-DS MIDI Implementation's "Drum Common" and "Drum
//! Tone"; what was checked on the GO:KEYS is in `docs/plans/drums.md`.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec,
    vec::Vec,
};
use core::{iter, ops::RangeInclusive};

/// The block of the kit's common settings.
pub const COMMON: u8 = 0;

/// The keys a kit has a tone for, as MIDI notes: each one's block.
pub const KEYS: RangeInclusive<u8> = 21..=108;

/// How many keys a kit has.
const KEY_COUNT: usize = 88;

/// The size of one key's tone, in bytes (`01 43` in Roland's 7-bit sizes).
pub const KEY_SIZE: usize = 128 + 0x43;

/// The size of the common settings, in bytes.
pub const COMMON_SIZE: usize = 0x12;

/// The size of block `block`, in bytes.
#[must_use]
pub const fn block_size(block: u8) -> usize {
    if block == COMMON {
        COMMON_SIZE
    } else {
        KEY_SIZE
    }
}

/// A kit's blocks, in the order they're read: the common settings, then
/// each key.
pub fn blocks() -> impl Iterator<Item = u8> {
    iter::once(COMMON).chain(KEYS)
}

/// Where a byte of a kit is: its block ([`COMMON`], or a key's MIDI note)
/// and its index there.
pub type Place = (u8, u8);

/// Bytes of a kit, by place.
pub type Bytes = BTreeMap<Place, u8>;

/// A kit's bytes, as read from the keyboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitData {
    /// The common settings.
    common: [u8; COMMON_SIZE],
    /// Each key's tone, from [`KEYS`]' first.
    keys: Vec<[u8; KEY_SIZE]>,
}

impl Default for KitData {
    fn default() -> Self {
        Self {
            common: [0; COMMON_SIZE],
            keys: vec![[0; KEY_SIZE]; KEY_COUNT],
        }
    }
}

impl KitData {
    /// Block `block`'s bytes, if there's such a block.
    fn block(&self, block: u8) -> Option<&[u8]> {
        if block == COMMON {
            return Some(&self.common);
        }
        let key = usize::from(block.checked_sub(*KEYS.start())?);
        self.keys.get(key).map(<[u8; KEY_SIZE]>::as_slice)
    }

    /// Block `block`'s bytes to change, if there's such a block.
    fn block_mut(&mut self, block: u8) -> Option<&mut [u8]> {
        if block == COMMON {
            return Some(&mut self.common);
        }
        let key = usize::from(block.checked_sub(*KEYS.start())?);
        self.keys.get_mut(key).map(<[u8; KEY_SIZE]>::as_mut_slice)
    }

    /// The byte at `place`, if there's one.
    #[must_use]
    pub fn get(&self, (block, index): Place) -> Option<u8> {
        self.block(block)?.get(usize::from(index)).copied()
    }

    /// Puts `data` into `block` from `index` on (what a read brings back).
    pub fn fill(&mut self, block: u8, index: usize, data: &[u8]) {
        let Some(target) = self.block_mut(block) else {
            return;
        };
        for (slot, &byte) in target.iter_mut().skip(index).zip(data) {
            *slot = byte;
        }
    }
}

/// A name of 12 ASCII bytes, without its trailing spaces.
fn name(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take(12)
        .map(|&byte| char::from(byte))
        .collect::<String>()
        .trim_end()
        .into()
}

/// A part's kit in the editor: as read, and what's changed.
#[derive(Clone, Debug, Default)]
pub struct Kit {
    /// As read from the keyboard, once all of it has come back.
    read: Option<KitData>,
    /// Coming back: what has so far.
    incoming: KitData,
    /// The blocks whole in `incoming`.
    received: BTreeSet<u8>,
    /// Asked for from this keyboard part, not all back yet.
    pub(crate) reading: Option<u8>,
    /// Which read it asked for: a reply to any other is another kit's.
    pub(crate) read_id: u32,
    /// Bytes changed: each one's value, and what it was.
    pub(crate) edits: BTreeMap<Place, (u8, u8)>,
}

impl Kit {
    /// Where block `block` is known: the kit read, or that block come back.
    fn data(&self, block: u8) -> Option<&KitData> {
        self.read
            .as_ref()
            .or_else(|| self.received.contains(&block).then_some(&self.incoming))
    }

    /// A byte as it was read, if it's come back.
    fn read_byte(&self, place: Place) -> Option<u8> {
        self.data(place.0)?.get(place)
    }

    /// A byte as it is now: changed, or as read.
    #[must_use]
    pub fn byte(&self, place: Place) -> Option<u8> {
        self.edits
            .get(&place)
            .map(|&(value, _)| value)
            .or_else(|| self.read_byte(place))
    }

    /// What a byte was before any change.
    #[must_use]
    pub fn was(&self, place: Place) -> Option<u8> {
        self.edits
            .get(&place)
            .map(|&(_, was)| was)
            .or_else(|| self.read_byte(place))
    }

    /// Read from the keyboard, all of it.
    #[must_use]
    pub const fn ready(&self) -> bool {
        self.read.is_some()
    }

    /// Block `block` has come back: it can be shown and changed.
    #[must_use]
    pub fn has(&self, block: u8) -> bool {
        self.data(block).is_some()
    }

    /// The kit's name, once its common settings are back.
    #[must_use]
    pub fn name(&self) -> Option<String> {
        self.data(COMMON).map(|data| name(&data.common))
    }

    /// Key `key`'s name (the drum on it), once it's back.
    #[must_use]
    pub fn key_name(&self, key: u8) -> Option<String> {
        Some(name(self.data(key)?.block(key)?))
    }

    /// A new sound: nothing read, nothing changed. Replies still to come
    /// answer a read it no longer waits for.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// Asked for again: what came back of the last read is dropped.
    pub(crate) fn ask(&mut self, part: u8, read: u32) {
        self.reading = Some(part);
        self.read_id = read;
        self.received.clear();
    }

    /// Part of the kit came back. True once all of it has.
    pub(crate) fn receive(&mut self, block: u8, index: usize, data: &[u8]) -> bool {
        self.incoming.fill(block, index, data);
        if index + data.len() >= block_size(block) {
            self.received.insert(block);
        }
        if blocks().all(|block| self.received.contains(&block)) {
            self.read = Some(core::mem::take(&mut self.incoming));
            self.received.clear();
            self.reading = None;
            return true;
        }
        false
    }

    /// Block `block` has come back whole in the read under way.
    pub(crate) fn received(&self, block: u8) -> bool {
        self.received.contains(&block)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key's tone named `name`.
    fn tone(name: &[u8; 12]) -> [u8; KEY_SIZE] {
        let mut tone = [0; KEY_SIZE];
        tone[..12].copy_from_slice(name);
        tone
    }

    #[test]
    fn a_kit_is_read_block_by_block() {
        let mut kit = Kit::default();
        kit.ask(1, 1);
        assert!(!kit.receive(COMMON, 0, b"808 Kit     "));
        assert_eq!(kit.name().as_deref(), None, "not whole yet");
        assert!(!kit.receive(COMMON, 12, &[0; COMMON_SIZE - 12]));
        assert_eq!(kit.name().as_deref(), Some("808 Kit"));
        // A key in two replies, as the keyboard may split it.
        let snare = tone(b"808 Snare 1 ");
        assert!(!kit.receive(38, 0, &snare[..128]));
        assert!(!kit.has(38));
        assert!(!kit.receive(38, 128, &snare[128..]));
        assert_eq!(kit.key_name(38).as_deref(), Some("808 Snare 1"));
        assert_eq!(kit.key_name(36), None);
        let done = KEYS
            .filter(|&key| key != 38)
            .map(|key| kit.receive(key, 0, &tone(b"Off         ")))
            .collect::<Vec<bool>>();
        assert_eq!(done.iter().filter(|&&done| done).count(), 1);
        assert!(done.last().copied().unwrap_or_default());
        assert!(kit.ready());
        assert_eq!(kit.reading, None);
        assert_eq!(kit.key_name(36).as_deref(), Some("Off"));
        assert_eq!(kit.key_name(38).as_deref(), Some("808 Snare 1"));
    }

    #[test]
    fn a_changed_byte_keeps_what_it_was() {
        let mut kit = Kit::default();
        kit.ask(1, 1);
        kit.receive(36, 0, &tone(b"Kick        "));
        kit.edits.insert((36, 0x0E), (90, 0));
        assert_eq!(kit.byte((36, 0x0E)), Some(90));
        assert_eq!(kit.was((36, 0x0E)), Some(0));
        assert_eq!(kit.byte((37, 0x0E)), None, "not back yet");
        kit.forget();
        assert_eq!(kit.byte((36, 0x0E)), None);
    }
}
