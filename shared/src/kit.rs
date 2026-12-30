#![deny(clippy::wildcard_enum_match_arm)]
#![allow(
    clippy::wildcard_imports,
    reason = "one module, its parts in files: each sees the others as its own"
)]
//! A part's drum kit: a sound on each key (Roland's drum tones), read from
//! the keyboard and changed there.
//!
//! A kit is the JUNO-DS's "Drum": its common settings (name, level), then a
//! tone for each of 88 keys, A0 to C8 (MIDI 21–108), each with up to four
//! waves (its wave mix table), a pitch envelope, a filter and an amp. The
//! layout is the JUNO-DS MIDI Implementation's "Drum Common" and "Drum
//! Tone"; what was checked on the GO:KEYS is in `docs/notes/plans/drums.md`.

use crate::words;
use alloc::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    string::String,
    vec,
    vec::Vec,
};
use core::{iter, ops::RangeInclusive};

use facet::Facet;
use serde::{Deserialize, Serialize};

use crate::{
    app::Model,
    codec::{self, Choices, Encoding, U7},
    go_keys,
    layers::RETRIES,
    parts,
};

mod control;
mod edit;
mod labels;
mod reads;

pub use control::*;
pub use edit::*;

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

/// A name's bytes, first in the common block and in each key's.
pub const NAME_SIZE: usize = 12;

/// The size of block `block`, in bytes.
#[must_use]
pub const fn block_size(block: u8) -> usize {
    if block == COMMON {
        COMMON_SIZE
    } else {
        KEY_SIZE
    }
}

/// A kit's blocks: the common settings, then each key.
pub fn blocks() -> impl Iterator<Item = u8> {
    iter::once(COMMON).chain(KEYS)
}

/// The keys the GO:KEYS plays with no octave shift, C2 to C7.
const PLAYED: RangeInclusive<u8> = 36..=96;

/// How many of a kit's blocks are asked for at once. Asked all at once
/// (89 requests), the keyboard drops some: the probe, asking one at a time,
/// lost none. Each reply asks for the next.
pub const AT_ONCE: usize = 4;

/// A kit's blocks in the order they're asked for: the common settings, the
/// key shown, the keys the keyboard plays, then the rest.
fn read_order(shown: u8) -> impl Iterator<Item = u8> {
    iter::once(COMMON)
        .chain(KEYS.contains(&shown).then_some(shown))
        .chain(PLAYED.filter(move |&key| key != shown))
        .chain(KEYS.filter(move |&key| key != shown && !PLAYED.contains(&key)))
}

/// Where a byte of a kit is: its block ([`COMMON`], or a key's MIDI note)
/// and its index there.
pub type Place = (u8, u8);

/// Bytes of a kit, by place.
pub type Bytes = BTreeMap<Place, u8>;

/// How many waves a key can stack (Roland's wave mix table).
pub const WAVES: u8 = 4;

/// Where a key's wave `n`'s settings start, and how far apart they are.
const WAVE_FIRST: u8 = 0x21;
const WAVE_SIZE: u8 = 0x1D;

/// The key a kit's editor shows first: C2, the GO:KEYS' lowest, a kick
/// in most kits.
pub const FIRST_SHOWN: u8 = 36;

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

/// The name a key's bytes carry.
#[must_use]
pub fn key_name_of(bytes: &[u8]) -> String {
    name(bytes)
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
    /// Of blocks partly back, which bytes have come.
    arrived: BTreeMap<u8, Vec<bool>>,
    /// The blocks still to ask for, in order.
    queue: VecDeque<u8>,
    /// How many blocks are asked for and not back.
    out: usize,
    /// How many replies have come for it: a check finding none since
    /// takes those out as lost.
    pub(crate) heard: u32,
    /// Asked for from this keyboard part, not all back yet.
    pub(crate) reading: Option<u8>,
    /// Which read it asked for: a reply to any other is another kit's.
    pub(crate) read_id: u32,
    /// Bytes changed: each one's value, and what it was.
    pub(crate) edits: BTreeMap<Place, (u8, u8)>,
    /// Blocks asked for again, a reply lost: how many times each.
    tries: BTreeMap<u8, u8>,
    /// A block asked for again [`RETRIES`] times and still lost: not asked
    /// again until it's picked again, shown again or a keyboard connects.
    pub(crate) failed: bool,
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

    /// Block `block`, the common settings or a key's, has come back: it
    /// can be shown and changed. No other block is the kit's.
    #[must_use]
    pub fn has(&self, block: u8) -> bool {
        (block == COMMON || KEYS.contains(&block)) && self.data(block).is_some()
    }

    /// The kit's name, once its common settings are back.
    #[must_use]
    pub fn name(&self) -> Option<String> {
        self.data(COMMON).map(|data| name(&data.common))
    }

    /// Key `key`'s name (the drum on it), as it is now, once it's back.
    #[must_use]
    pub fn key_name(&self, key: u8) -> Option<String> {
        let bytes = (0..12)
            .map(|index| self.byte((key, index)))
            .collect::<Option<Vec<u8>>>()?;
        Some(name(&bytes))
    }

    /// A new sound: nothing read, nothing changed. Replies still to come
    /// answer a read it no longer waits for.
    pub fn forget(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key setting's place (key C2, waves 1 and 4), how it's
    /// written, its range and its choices: one snapshot, so a table
    /// rewritten keeps every row.
    #[test]
    fn every_key_setting_as_snapshotted() {
        use core::fmt::Write as _;
        use strum::IntoEnumIterator as _;
        let mut out = String::new();
        for control in KeyControl::iter() {
            let places: Vec<Place> = [0, 3]
                .into_iter()
                .flat_map(|wave| control.places(36, wave))
                .collect();
            let choices: Vec<(i16, &str)> = control.choices().iter().collect();
            writeln!(
                out,
                "{control:?} {places:?} {:?} {:?} {choices:?}",
                control.spec().encoding,
                control.range()
            )
            .unwrap();
        }
        insta::assert_snapshot!(out);
    }
    use crate::roland::implementation;

    #[test]
    fn a_drum_key_s_alternate_pan_and_random_pitch_read_as_a_layer_s() {
        use crate::layer::LayerControl;
        for (key, layer) in [
            (KeyControl::AlternatePan, LayerControl::AlternatePan),
            (KeyControl::RandomPitch, LayerControl::RandomPitch),
        ] {
            let (low, high) = key.range();
            for value in low..=high {
                assert_eq!(key.text(value), layer.text(value), "{key:?} at {value}");
            }
        }
    }

    #[test]
    fn each_setting_is_written_where_roland_s_midi_implementation_names_it() {
        // Checked against Roland's own table, not the app's: a setting's
        // byte moved writes another setting, and the tests that go through
        // the app's table would agree with it. Each wave's setting is
        // checked on all four waves.
        for control in <KeyControl as strum::IntoEnumIterator>::iter() {
            for wave in 0..4 {
                let (key, index) = control.place(36, wave);
                assert_eq!(key, 36, "{control:?}: on the key's own block");
                let n = wave + 1;
                let expected = if control == KeyControl::Wave {
                    alloc::format!("WMT{n} Wave Number L (Mono)")
                } else if control == KeyControl::WaveRight {
                    alloc::format!("WMT{n} Wave Number R")
                } else if [KeyControl::WaveGroupType, KeyControl::WaveGroup].contains(&control) {
                    // Reserved in Roland's table, laid out as a patch's wave
                    // has them (`docs/go-keys-midi.md`).
                    "(reserve) <*>".into()
                } else {
                    let name = control
                        .roland()
                        .unwrap_or_else(|| panic!("{control:?}: no Roland name for its tooltip"));
                    if control.of_wave() {
                        name.replacen("WMT ", &alloc::format!("WMT{n} "), 1)
                    } else {
                        name.into()
                    }
                };
                assert_eq!(
                    implementation::name("Drum Tone", index),
                    Some(expected.as_str()),
                    "{control:?}, wave {n}: at {index:#04X}"
                );
                if !control.of_wave() {
                    break;
                }
            }
        }
    }

    #[test]
    fn each_setting_s_range_is_one_its_encoding_can_write() {
        // Else a value in range would be refused, or (before) written as a
        // byte with its top bit set: a status byte, the message cut short.
        for control in <KeyControl as strum::IntoEnumIterator>::iter() {
            let (low, high) = control.range();
            let (span_low, span_high) = control.spec().encoding.span();
            assert!(
                span_low <= low && high <= span_high,
                "{control:?}: {low}–{high}, written {span_low}–{span_high}"
            );
        }
    }

    /// A key's tone named `name`.
    fn tone(name: &[u8; 12]) -> [u8; KEY_SIZE] {
        let mut tone = [0; KEY_SIZE];
        tone[..12].copy_from_slice(name);
        tone
    }

    #[test]
    fn a_kit_is_read_block_by_block() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        assert!(!kit.receive(COMMON, 0, b"808 Kit     "));
        assert_eq!(kit.name().as_deref(), None, "not whole yet");
        assert!(kit.receive(COMMON, 12, &[0; COMMON_SIZE - 12]));
        assert_eq!(kit.name().as_deref(), Some("808 Kit"));
        // A key in two replies, as the keyboard may split it.
        let snare = tone(b"808 Snare 1 ");
        assert!(!kit.receive(38, 0, &snare[..128]));
        assert!(!kit.has(38));
        assert!(kit.receive(38, 128, &snare[128..]));
        assert_eq!(kit.key_name(38).as_deref(), Some("808 Snare 1"));
        assert_eq!(kit.key_name(36), None);
        for key in KEYS.filter(|&key| key != 38) {
            assert!(!kit.ready());
            kit.receive(key, 0, &tone(b"Off         "));
        }
        assert!(kit.ready());
        assert_eq!(kit.reading, None);
        assert_eq!(kit.key_name(36).as_deref(), Some("Off"));
        assert_eq!(kit.key_name(38).as_deref(), Some("808 Snare 1"));
    }

    /// A kit with key 38 back: level 100, wave 1 on as wave 2190.
    fn snare() -> Kit {
        let mut kit = Kit::default();
        kit.ask(1, 1, 36);
        let mut tone = tone(b"808 Snare 1 ");
        tone[0x0E] = 100;
        tone[0x21] = 1;
        tone[0x27..0x2B].copy_from_slice(&[0, 8, 8, 14]);
        kit.receive(38, 0, &tone);
        kit
    }

    #[test]
    fn a_key_whose_first_reply_is_lost_isn_t_back() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        let snare = tone(b"808 Snare 1 ");
        assert!(!kit.receive(38, 128, &snare[128..]), "its end alone");
        assert!(!kit.has(38));
        assert!(kit.receive(38, 0, &snare[..128]));
        assert_eq!(kit.key_name(38).as_deref(), Some("808 Snare 1"));
    }

    #[test]
    fn once_a_read_fails_the_other_blocks_lost_aren_t_asked_again() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        let out = kit.next_blocks();
        for _ in 0..=RETRIES {
            kit.lost(out[0]);
            kit.next_blocks();
        }
        assert!(kit.failed);
        for &block in &out[1..] {
            kit.lost(block);
        }
        assert!(kit.queue.is_empty());
        assert_eq!((kit.reading, kit.out), (None, 0));
    }

    #[test]
    fn a_key_shown_is_asked_for_next_once_the_ones_out_are_back() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        assert_eq!(kit.next_blocks(), [COMMON, 38, 36, 37]);
        assert!(kit.waiting());
        for block in [COMMON, 36, 37] {
            kit.receive(block, 0, &tone(b"Drum        "));
        }
        kit.receive(38, 0, &tone(b"Snare       "));
        assert!(!kit.waiting(), "all back");
        kit.prefer(60);
        assert_eq!(kit.next_blocks(), [60, 39, 40, 41]);
        // A key back already, or asked for, stays where it is.
        kit.prefer(38);
        kit.prefer(61);
        kit.prefer(61);
        kit.receive(60, 0, &tone(b"Drum        "));
        assert_eq!(kit.next_blocks(), [61]);
    }

    #[test]
    fn a_reply_lost_for_a_key_back_or_still_to_ask_is_not_asked_again() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        kit.next_blocks();
        kit.receive(38, 0, &tone(b"Snare       "));
        kit.lost(38);
        kit.lost(50);
        assert_eq!(kit.next_blocks(), [39]);
    }

    #[test]
    fn a_kit_is_asked_for_a_few_blocks_at_a_time_the_key_shown_first() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        assert_eq!(kit.next_blocks(), [COMMON, 38, 36, 37]);
        assert_eq!(kit.next_blocks(), Vec::<u8>::new(), "four out");
        kit.receive(38, 0, &tone(b"Snare       "));
        assert_eq!(kit.next_blocks(), [39]);
        // 36's reply lost: asked again first, 38 kept.
        kit.lost(36);
        assert_eq!(kit.next_blocks(), [36]);
        kit.ask(1, 2, 38);
        assert_eq!(kit.next_blocks(), [COMMON, 36, 37, 39], "38 is back");
        assert_eq!(kit.key_name(38).as_deref(), Some("Snare"));
    }

    #[test]
    fn a_setting_is_read_where_the_drum_tone_has_it() {
        let kit = snare();
        assert_eq!(kit.value(38, 0, KeyControl::Level), Some(100));
        assert_eq!(kit.value(38, 0, KeyControl::WaveSwitch), Some(1));
        assert_eq!(kit.value(38, 0, KeyControl::Wave), Some(2190));
        assert_eq!(kit.value(38, 1, KeyControl::WaveSwitch), Some(0));
        assert_eq!(kit.value(36, 0, KeyControl::Level), None, "not back");
        // 01 3B, the amp's decay: 128 + 0x3B.
        assert_eq!(KeyControl::AmpDecay.place(38, 0), (38, 187));
        assert_eq!(KeyControl::OneShot.place(38, 0), (38, 193));
        assert_eq!(KeyControl::WaveLevel.place(38, 3), (38, 0x78 + 0x18));
    }

    #[test]
    fn a_value_of_several_bytes_is_changed_whole() {
        let mut kit = snare();
        // 761, TR808 Snr 1: only the low bytes differ from 2190's.
        kit.change(&KeyControl::Wave.bytes(38, 0, 761));
        assert_eq!(kit.value(38, 0, KeyControl::Wave), Some(761));
        assert_eq!(kit.bytes().len(), 4, "all four written");
        kit.change(&KeyControl::Wave.bytes(38, 0, 2190));
        assert!(kit.bytes().is_empty(), "back as it was");
    }

    #[test]
    fn a_value_is_held_in_its_range() {
        let mut kit = snare();
        kit.change(&KeyControl::Level.bytes(38, 0, 200));
        assert_eq!(kit.value(38, 0, KeyControl::Level), Some(127));
        assert_eq!(kit.value_was(38, 0, KeyControl::Level), Some(100));
    }

    #[test]
    fn a_changed_byte_keeps_what_it_was() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 36);
        kit.receive(36, 0, &tone(b"Kick        "));
        kit.edits.insert((36, 0x0E), (90, 0));
        assert_eq!(kit.byte((36, 0x0E)), Some(90));
        assert_eq!(kit.was((36, 0x0E)), Some(0));
        assert_eq!(kit.byte((37, 0x0E)), None, "not back yet");
        kit.forget();
        assert_eq!(kit.byte((36, 0x0E)), None);
    }
}
