//! A GO:KEYS as the tests see it: its memory, written by what the app
//! sends. A part's sound newly set puts its temporary sound back to the
//! sound's own: every sound here is the made-up one the tests answer reads
//! with ([`sound_replies`]), and every kit the made-up kit ([`KIT_NAME`],
//! [`kit_replies`]), with what the app's presets say it had
//! ([`kit_as_made`]). The tests compare two of them: what a run of changes
//! left, and what sending the same settings whole leaves.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

use crate::shell::*;

/// The keyboard's memory, by linear address, as written.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Keyboard {
    /// What's been written, since each part's sound was last set.
    pub memory: BTreeMap<u32, u8>,
    /// The parts whose sound has been set: the rest of their sound area
    /// is the sound's own ([`own`]).
    set: BTreeSet<u8>,
    /// Bank select MSB and LSB, by channel, for the next program change.
    banks: [(u8, u8); 16],
    /// Where the app has written since the part's sound was last set: an
    /// answer the tests make up doesn't undo those.
    written: BTreeSet<u32>,
    /// The panel's tempo, moved by the presses of its buttons the app sends.
    pub panel_tempo: i16,
    /// Presses of the tempo buttons taken.
    pub presses: usize,
    /// Reads of the panel's tempo asked for.
    pub panel_reads: usize,
    /// Of those, how many were answered.
    pub panel_answered: usize,
}

/// The name of the made-up kit every kit read is answered with.
pub const KIT_NAME: &[u8; 12] = b"Test Kit    ";

/// A 7-bit address as one number.
pub const fn linear([a, b, c, d]: [u8; 4]) -> u32 {
    (a as u32) << 21 | (b as u32) << 14 | (c as u32) << 7 | d as u32
}

/// Where part `part`'s sound starts, and where the next part's does.
const fn sound_area(part: u8) -> core::ops::Range<u32> {
    let start = linear([0x11 + (part - 1) / 4, ((part - 1) % 4) * 0x20, 0, 0]);
    start..start + (0x20 << 14)
}

/// Every part's sound and kit as the tests answer reads, by address: what a
/// sound newly set has till it's written to. Made once.
fn own() -> &'static BTreeMap<u32, u8> {
    static OWN: OnceLock<BTreeMap<u32, u8>> = OnceLock::new();
    OWN.get_or_init(|| {
        (1..=16)
            .flat_map(|part| {
                let kit: Vec<u8> = kit_replies(part, KIT_NAME, |_, _| {})
                    .into_values()
                    .flatten()
                    .collect();
                [sound_replies(part), kit]
            })
            .flat_map(|bytes| go_keys::writes(&bytes))
            .flat_map(|(address, data)| (linear(address)..).zip(data))
            .collect()
    })
}

/// A kit's bytes, by key and place in it.
type KitBytes = BTreeMap<(u8, u8), u8>;

/// What each kit had where the app's presets change it, as they were made on
/// a GO:KEYS, by its address (`86.64.1`): putting a key back sends it, so
/// the made-up kit has it too. Made once.
fn kit_as_made(sound: &str) -> &'static KitBytes {
    static MADE: OnceLock<BTreeMap<String, KitBytes>> = OnceLock::new();
    static NONE: KitBytes = BTreeMap::new();
    MADE.get_or_init(|| {
        let mut made = BTreeMap::<_, KitBytes>::new();
        for part in shared::classics::all().iter().flat_map(|p| &p.setup.parts) {
            if let (Some(sound), false) = (&part.sound, part.kit.is_empty()) {
                made.entry(sound.clone())
                    .or_default()
                    .extend(part.kit.iter().map(|e| ((e.block, e.index), e.was)));
            }
        }
        made
    })
    .get(sound)
    .unwrap_or(&NONE)
}

/// The part whose sound area `n` is in, if any.
fn area_of(n: u32) -> Option<u8> {
    (1..=16).find(|&part| sound_area(part).contains(&n))
}

/// Where part `part`'s sound is picked: bank MSB, LSB and program.
const fn patch_place(part: u8) -> u32 {
    linear([0x10, 0x00, 0x20 + part - 1, 0x04])
}

impl Keyboard {
    /// Takes in what the app sent.
    pub fn feed(&mut self, bytes: &[u8]) {
        for message in go_keys::messages(bytes) {
            let bytes = &message.bytes;
            match bytes.first().copied() {
                Some(0xF0) => self.data_set(bytes),
                Some(status) if status & 0xF0 == 0xB0 && bytes.len() == 3 => {
                    let bank = &mut self.banks[usize::from(status & 0x0F)];
                    match bytes[1] {
                        0 => bank.0 = bytes[2],
                        32 => bank.1 = bytes[2],
                        _ => {}
                    }
                }
                // A program change reaches part 1, on the app's channel.
                Some(status) if status & 0xF0 == 0xC0 && bytes.len() == 2 => {
                    let (msb, lsb) = self.banks[usize::from(status & 0x0F)];
                    self.write(patch_place(1), &[msb, lsb, bytes[1]]);
                }
                _ => {}
            }
        }
    }

    /// Takes in what it answered: its data sets are what it holds, but
    /// where the app has written since (a test's made-up answer is the
    /// sound's own, the app's writes not on it); the rest (notes,
    /// controllers, a program change of its own) isn't the app's doing.
    pub fn feed_answers(&mut self, bytes: &[u8]) {
        for message in go_keys::messages(bytes) {
            if message.bytes.first() == Some(&0xF0) {
                for (address, data) in go_keys::writes(&message.bytes) {
                    for (n, &byte) in (linear(address)..).zip(&data) {
                        if !self.written.contains(&n) {
                            self.memory.insert(n, byte);
                        }
                    }
                }
            }
        }
    }

    /// A DT1's bytes written; a press of a tempo button steps the panel's
    /// tempo; a read of it counted; any other read ignored.
    fn data_set(&mut self, message: &[u8]) {
        for (up, step) in [(true, 1), (false, -1)] {
            if message == go_keys::tempo_press(up).as_slice() {
                self.panel_tempo += step;
                self.presses += 1;
            }
        }
        if message == go_keys::read_panel_tempo().as_slice() {
            self.panel_reads += 1;
        }
        for (address, data) in go_keys::writes(message) {
            self.write(linear(address), &data);
        }
    }

    fn write(&mut self, at: u32, data: &[u8]) {
        for (n, &byte) in (at..).zip(data) {
            self.memory.insert(n, byte);
            self.written.insert(n);
        }
        // A part's sound set: its layers and kit the sound's own again.
        for part in 1..=16 {
            let place = patch_place(part);
            if (at..).zip(data).any(|(n, _)| n == place) {
                let area = sound_area(part);
                self.memory.retain(|n, _| !area.contains(n));
                self.written.retain(|n| !area.contains(n));
                self.set.insert(part);
            }
        }
    }

    /// The byte at `n`: as written, or the sound's own in a sound area
    /// whose sound has been set; none if neither.
    pub fn get(&self, n: u32) -> Option<u8> {
        self.memory.get(&n).copied().or_else(|| {
            area_of(n)
                .filter(|part| self.set.contains(part))
                .and_then(|part| self.made(part, n).or_else(|| own().get(&n).copied()))
        })
    }

    /// What the kit part `part` plays had, where [`kit_as_made`] says.
    pub fn kit_made(&self, part: u8) -> &'static KitBytes {
        let place = patch_place(part);
        let [msb, lsb, pc] =
            [0, 1, 2].map(|i| self.memory.get(&(place + i)).copied().unwrap_or_default());
        // Sent counted from 0, named from 1.
        kit_as_made(&format!("{msb}.{lsb}.{}", pc + 1))
    }

    /// The byte at `n` of the kit part `part` plays, where that says.
    fn made(&self, part: u8, n: u32) -> Option<u8> {
        self.kit_made(part)
            .iter()
            .find(|&(&(block, index), _)| {
                linear(go_keys::kit_byte(part, block, usize::from(index))) == n
            })
            .map(|(_, &value)| value)
    }

    /// Takes in everything `shell` sent, in order.
    pub fn from_sent(shell: &Shell) -> Self {
        let mut keyboard = Self::default();
        for (_, bytes) in &shell.log {
            keyboard.feed(bytes);
        }
        keyboard
    }

    /// Where two keyboards playing `parts` parts differ, a line each: a
    /// byte both have that isn't the same, or one of a part's sound one has
    /// changed and the other has as the sound's own. Settings only one has
    /// written are left out: the other may have the keyboard's own there.
    pub fn differences(&self, other: &Self, parts: u8) -> Vec<String> {
        let sounds: Vec<_> = (1..=parts).map(sound_area).collect();
        let in_sound = |n: &u32| sounds.iter().any(|area| area.contains(n));
        let mut lines: Vec<String> = (1..=parts)
            .filter(|part| self.set.contains(part) != other.set.contains(part))
            .map(|part| format!("part {part}: its sound set on one only"))
            .collect();
        let keys: BTreeSet<u32> = self
            .memory
            .keys()
            .chain(other.memory.keys())
            .copied()
            .collect();
        for n in keys {
            match (self.get(n), other.get(n)) {
                (Some(a), Some(b)) if a != b => {
                    lines.push(format!("{:08X}: {a:02X} ≠ {b:02X}", seven(n)));
                }
                (Some(a), None) if in_sound(&n) => {
                    lines.push(format!("{:08X}: {a:02X} ≠ the sound's own", seven(n)));
                }
                (None, Some(b)) if in_sound(&n) => {
                    lines.push(format!("{:08X}: the sound's own ≠ {b:02X}", seven(n)));
                }
                _ => {}
            }
        }
        lines
    }
}

/// A linear address as its four 7-bit bytes, for reading.
const fn seven(n: u32) -> u32 {
    (n >> 21 & 0x7F) << 24 | (n >> 14 & 0x7F) << 16 | (n >> 7 & 0x7F) << 8 | n & 0x7F
}

/// Where the keyboard `shell` has sent to differs from one sent its
/// settings kept whole, a line each.
pub fn differences(shell: &Shell) -> Vec<String> {
    let mut whole = Shell::with_settings(shell.saved.clone());
    whole.connect_keyboard();
    let parts = u8::try_from(shell.view().layout.zones.len()).unwrap();
    Keyboard::from_sent(shell).differences(&Keyboard::from_sent(&whole), parts)
}

/// A small, steady source of numbers for runs of changes that are the
/// same each time a test runs.
pub struct Dice(u64);

impl Dice {
    pub const fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    /// 0 up to `n`, not including it.
    pub fn below(&mut self, n: usize) -> usize {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        usize::try_from(x >> 33).unwrap() % n
    }

    pub fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
}
