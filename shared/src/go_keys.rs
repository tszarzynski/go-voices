#![deny(clippy::wildcard_enum_match_arm)]
//! The GO:KEYS' Roland SysEx: writes (DT1) to its temporary performance,
//! which is how a split or a layer is set up.
//!
//! The keyboard runs a JUNO-DS-style performance with 16 parts. Each part
//! has a patch, and each part's zone says whether the keyboard plays it, on
//! which keys and with what octave shift. The addresses and layout come
//! from GO:Plus (<https://github.com/waldt/goplus>, `goplus.py`:
//! `PART_MODEL`, `ZONE_MODEL`, `construct_dt1_command`). The tests check
//! the bytes against that code's output.

use alloc::{format, string::String, vec::Vec};
use core::ops::RangeInclusive;

use catalogue::Patch;

use crate::{
    codec::U7,
    kit,
    layer::{self, Bytes},
    mfx,
    part::{self, Control, Edits, Scope, Target, Unit},
};

/// The GO:KEYS model ID.
const MODEL_ID: [u8; 4] = [0x00, 0x00, 0x00, 0x3C];
/// Roland, device ID 17.
const HEADER: [u8; 3] = [0xF0, 0x41, 0x10];
/// Data set 1: write.
const DT1: u8 = 0x12;
/// Request data 1: read.
const RQ1: u8 = 0x11;

/// A DT1 message writing `data` from `address` on. Only 7-bit bytes: one
/// with its top bit set would end the message there. Whether the keyboard
/// takes it is [`may_send`]'s to say.
#[must_use]
pub fn dt1(address: [U7; 4], data: &[U7]) -> Vec<u8> {
    let address = address.map(U7::get);
    let data = data.iter().map(|byte| byte.get());
    let checksum = checksum(address.into_iter().chain(data.clone()));
    HEADER
        .into_iter()
        .chain(MODEL_ID)
        .chain([DT1])
        .chain(address)
        .chain(data)
        .chain([checksum, 0xF7])
        .collect()
}

/// A DT1 writing `bytes` from `address` on, each worked out here: nothing,
/// if one isn't 7-bit (a mistake, which tests stop at).
fn write(address: [u8; 4], bytes: &[u8]) -> Vec<u8> {
    let at = U7::all(&address);
    let data = U7::all(bytes);
    debug_assert!(
        at.is_some() && data.is_some(),
        "not 7-bit: {address:02X?} {bytes:02X?}"
    );
    match (at, data) {
        (Some(at), Some(data)) => dt1([at[0], at[1], at[2], at[3]], &data),
        _ => Vec::new(),
    }
}

/// [`write`], of bytes already 7-bit.
fn write_u7(address: [u8; 4], data: &[U7]) -> Vec<u8> {
    write(
        address,
        &data.iter().map(|byte| byte.get()).collect::<Vec<_>>(),
    )
}

/// Where the app may write: in the setup, the effect switches and their
/// sources (`01 00 00 0A`–`0E`); System Common's master tune and key shift
/// and Patch Remain (`02 00 00 00`–`07`); System Controller's velocity and
/// curve; the temporary performance (`10 …`); each part's temporary sound
/// and kit (`11 …`–`14 …`). Never the keyboard's stored memory: its user
/// patches, kits and performances (invariant 16).
const WRITABLE: [([u8; 4], [u8; 4]); 5] = [
    ([0x01, 0x00, 0x00, 0x0A], [0x01, 0x00, 0x00, 0x0E]),
    ([0x02, 0x00, 0x00, 0x00], [0x02, 0x00, 0x00, 0x07]),
    ([0x02, 0x00, 0x40, 0x02], [0x02, 0x00, 0x40, 0x03]),
    ([0x10, 0x00, 0x00, 0x00], [0x10, 0x7F, 0x7F, 0x7F]),
    ([0x11, 0x00, 0x00, 0x00], [0x14, 0x7F, 0x7F, 0x7F]),
];

/// Whether every message in these bytes may go to the keyboard: anything
/// but a data set for the GO:KEYS that writes outside the temporary memory
/// (invariant 16).
#[must_use]
pub fn may_send(bytes: &[u8]) -> bool {
    messages(bytes)
        .iter()
        .all(|message| allowed(&message.bytes))
}

/// Whether this one whole message may go to the keyboard: [`may_send`].
fn allowed(message: &[u8]) -> bool {
    // Roland's own: only reads and writes to this keyboard, by its device
    // and model IDs, so no other ID can reach its memory.
    let Some(roland) = message.strip_prefix(&[0xF0, 0x41]) else {
        return true;
    };
    let Some((model, command)) = roland
        .strip_prefix(&HEADER[2..])
        .and_then(|rest| rest.split_first_chunk::<4>())
        .and_then(|(model, rest)| Some((*model, *rest.first()?)))
    else {
        return false;
    };
    if command == RQ1 {
        return model == MODEL_ID || model == PANEL_MODEL;
    }
    // Under the second model ID, only a press of a tempo button.
    if let Some(body) = message
        .strip_prefix(&HEADER)
        .and_then(|rest| rest.strip_prefix(&PANEL_MODEL))
        .and_then(|rest| rest.strip_prefix(&[DT1]))
    {
        return [TEMPO_UP, TEMPO_DOWN].iter().any(|button| {
            body.strip_prefix(button)
                .is_some_and(|rest| rest.len() == 3 && rest[0] == 0)
        });
    }
    let Some(body) = dt1_body(message) else {
        return false;
    };
    let Some((address, rest)) = body.split_first_chunk::<4>() else {
        return false;
    };
    // The data, without the checksum and the F7.
    let size = rest.len().saturating_sub(2);
    let Ok(size) = u32::try_from(size) else {
        return false;
    };
    let first = linear(*address);
    size > 0
        && address.iter().all(|&byte| byte <= 0x7F)
        && WRITABLE
            .iter()
            .any(|&(low, high)| linear(low) <= first && first + size - 1 <= linear(high))
}

/// These bytes as whole messages for the keyboard, each with what it sets:
/// those [`may_send`] refuses left out (a mistake, which tests stop at).
#[must_use]
pub fn outgoing(bytes: &[u8]) -> Vec<Message> {
    messages(bytes)
        .into_iter()
        .filter(|message| {
            let allowed = allowed(&message.bytes);
            debug_assert!(
                allowed,
                "a write outside the keyboard's temporary memory: {:02X?}",
                message.bytes
            );
            allowed
        })
        .collect()
}

/// The GO:KEYS' lowest key, C2, as a MIDI note (60 is middle C, C4).
pub const FIRST: u8 = 36;

/// Its highest key, C7.
pub const LAST: u8 = 96;

/// Its 61 keys.
pub const KEYS: RangeInclusive<u8> = FIRST..=LAST;

/// The notes' names, C first.
pub const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// A MIDI note's name: 60 is `C4`.
#[must_use]
pub fn note_name(note: u8) -> String {
    format!(
        "{}{}",
        NOTE_NAMES[usize::from(note % 12)],
        i16::from(note / 12) - 1
    )
}

/// A range of keys (a part's, a layer's) with an end at the keyboard's
/// taking in every key past it, as the sounds' own ranges do: 0 below, 127
/// above. It keeps playing with the octave shifted.
#[must_use]
pub const fn to_ends(low: u8, high: u8) -> (u8, u8) {
    (
        if low <= FIRST { 0 } else { low },
        if high >= LAST { 127 } else { high },
    )
}

/// Which keys a range plays, in words: `All keys`, `Up to B3`, `From C4`,
/// `C3–B3`. Past the keyboard's ends counts as every key that way.
#[must_use]
pub fn keys_text(low: u8, high: u8) -> String {
    match (low <= FIRST, high >= LAST) {
        (true, true) => "All keys".into(),
        (true, false) => format!("Up to {}", note_name(high)),
        (false, true) => format!("From {}", note_name(low)),
        _ if low == high => note_name(low),
        _ => format!("{}–{}", note_name(low), note_name(high)),
    }
}

/// The Roland checksum of an address and its data or size.
fn checksum(bytes: impl IntoIterator<Item = u8>) -> u8 {
    let sum = bytes
        .into_iter()
        .fold(0u8, |sum, byte| sum.wrapping_add(byte) & 0x7F);
    (128 - sum) & 0x7F
}

/// An RQ1 message asking for `size` bytes from `address` on.
#[must_use]
pub fn rq1(address: [u8; 4], size: usize) -> Vec<u8> {
    rq1_of(MODEL_ID, address, size)
}

/// [`rq1`], to the model ID `model`.
fn rq1_of(model: [u8; 4], address: [u8; 4], size: usize) -> Vec<u8> {
    let size = [21, 14, 7, 0].map(|shift| u8::try_from(size >> shift & 0x7F).unwrap_or_default());
    HEADER
        .into_iter()
        .chain(model)
        .chain([RQ1])
        .chain(address)
        .chain(size)
        .chain([checksum(address.into_iter().chain(size)), 0xF7])
        .collect()
}

/// The DT1 messages in `bytes` from a GO:KEYS, with good checksums: each
/// one's address and data.
#[must_use]
pub fn writes(bytes: &[u8]) -> Vec<([u8; 4], Vec<u8>)> {
    bytes
        .split(|&byte| byte == 0xF7)
        .filter_map(|message| {
            let start = message.iter().position(|&byte| byte == 0xF0)?;
            let (&sum, body) = dt1_body(&message[start..])?.split_last()?;
            let (&address, data) = body.split_first_chunk::<4>()?;
            (!data.is_empty() && checksum(body.iter().copied()) == sum)
                .then(|| (address, data.to_vec()))
        })
        .collect()
}

/// Where the keyboard's own playing preferences are: System Common's master
/// tune and key shift (5 bytes), System Controller's velocity and curve.
const PREFERENCES: [([u8; 4], usize); 2] =
    [([0x02, 0x00, 0x00, 0x00], 5), ([0x02, 0x00, 0x40, 0x02], 2)];

/// Asks for the keyboard's own playing preferences.
#[must_use]
pub fn read_preferences() -> Vec<u8> {
    PREFERENCES
        .iter()
        .flat_map(|&(address, size)| rq1(address, size))
        .collect()
}

/// The GO:KEYS's second model ID, which its panel answers to (GO:Plus's
/// `MODEL_ID_AUX`): the tempo, and its buttons.
const PANEL_MODEL: [u8; 4] = [0x00, 0x00, 0x00, 0x28];
/// The panel's tempo, which synced rates follow: two 7-bit bytes, high
/// then low.
const PANEL_TEMPO: [u8; 4] = [0x01, 0x00, 0x01, 0x08];
/// The tempo up button: 0 written presses it, a bpm up.
const TEMPO_UP: [u8; 4] = [0x01, 0x00, 0x05, 0x04];
/// The tempo down button.
const TEMPO_DOWN: [u8; 4] = [0x01, 0x00, 0x05, 0x03];

/// Asks for the panel's tempo.
#[must_use]
pub fn read_panel_tempo() -> Vec<u8> {
    rq1_of(PANEL_MODEL, PANEL_TEMPO, 2)
}

/// A press of the tempo up button (`up`) or down, as GO:Plus's
/// `loopmix_tempo` presses them: the only writes under the panel's model ID
/// (invariant 16).
#[must_use]
pub fn tempo_press(up: bool) -> Vec<u8> {
    let button = if up { TEMPO_UP } else { TEMPO_DOWN };
    HEADER
        .into_iter()
        .chain(PANEL_MODEL)
        .chain([DT1])
        .chain(button)
        .chain([0, checksum(button.into_iter().chain([0])), 0xF7])
        .collect()
}

/// The panel's tempo in these bytes from the keyboard, if they hold its
/// answer: the last one, with a good checksum.
#[must_use]
pub fn panel_tempo(bytes: &[u8]) -> Option<i16> {
    bytes
        .split(|&byte| byte == 0xF7)
        .filter_map(|message| {
            let start = message.iter().position(|&byte| byte == 0xF0)?;
            let body = message[start..]
                .strip_prefix(&HEADER)?
                .strip_prefix(&PANEL_MODEL)?
                .strip_prefix(&[DT1])?;
            let (&sum, body) = body.split_last()?;
            let [high, low] = *body.strip_prefix(&PANEL_TEMPO)? else {
                return None;
            };
            (checksum(body.iter().copied()) == sum).then(|| i16::from(high) << 7 | i16::from(low))
        })
        .next_back()
}

/// The keyboard's own playing preferences in these bytes from it: each
/// one a reply holds whole.
#[must_use]
pub fn preferences(bytes: &[u8]) -> Vec<(Control, i16)> {
    let wanted = [
        Control::MasterTune,
        Control::Transpose,
        Control::KeyVelocity,
        Control::KeyCurve,
    ];
    writes(bytes)
        .into_iter()
        .flat_map(|(address, data)| {
            wanted.into_iter().filter_map(move |control| {
                let Target::Keyboard(at) = control.target() else {
                    return None;
                };
                let start = usize::from(at[3].checked_sub(address[3])?);
                let size = usize::from(control.encoding().size());
                (at[..3] == address[..3] && start + size <= data.len()).then(|| {
                    (
                        control,
                        control.encoding().decode(|n| data[start + usize::from(n)]),
                    )
                })
            })
        })
        .collect()
}

/// A value as four 4-bit bytes, highest first, as the keyboard writes a
/// wave number or an effect's parameter.
pub(crate) fn nibbles4(value: u16) -> [U7; 4] {
    [12, 8, 4, 0].map(|shift| U7::nibble(u32::from(value) >> shift))
}

/// A whole MIDI message, and what it sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Its bytes, with its status byte.
    pub bytes: Vec<u8>,
    /// For a data set, where it writes; `None` otherwise.
    pub place: Option<WritePlace>,
}

/// Where a data set (DT1) writes: its address, then its length (high byte
/// first). Two with the same write the same bytes.
pub type WritePlace = [u8; 6];

/// MIDI bytes as whole messages, each with what it sets.
///
/// A data set (DT1) is keyed by its address and length, so a newer one for
/// the same place can replace it while it waits to be sent; anything else
/// has no key. A `SysEx` runs from `F0` to `F7`, a channel message has its
/// data; anything else is skipped.
#[must_use]
pub fn messages(bytes: &[u8]) -> Vec<Message> {
    crux_midi::wire::split(bytes)
        .into_iter()
        .map(|bytes| Message {
            place: place_of(&bytes),
            bytes,
        })
        .collect()
}

/// What follows a GO:KEYS data set's header, model ID and DT1: its
/// address, data and checksum (and `F7`, if it's there). `None` for any
/// other message.
fn dt1_body(message: &[u8]) -> Option<&[u8]> {
    message
        .strip_prefix(&HEADER)?
        .strip_prefix(&MODEL_ID)?
        .strip_prefix(&[DT1])
}

/// Where a data set writes; `None` for any other message.
fn place_of(message: &[u8]) -> Option<WritePlace> {
    let [a, b, c, d] = *dt1_body(message)?.first_chunk::<4>()?;
    let [high, low] = u16::try_from(message.len()).ok()?.to_be_bytes();
    Some([a, b, c, d, high, low])
}

/// The keyboard's parts.
const PARTS: RangeInclusive<u8> = 1..=16;

/// Checks that `part` is one of the keyboard's.
///
/// # Panics
///
/// If `part` isn't 1–16.
fn assert_part(part: u8) {
    assert!(PARTS.contains(&part), "part {part}");
}

/// Where part `part`'s sound (its temporary patch) starts: `11 00 00 00`,
/// then `00 20 00 00` on for each part.
const fn sound_address(part: u8) -> [u8; 4] {
    [0x11 + (part - 1) / 4, ((part - 1) % 4) * 0x20, 0, 0]
}

/// Where a block of a sound starts: the common settings at `00 00 00`, the
/// tone mix table at `00 10 00`, tone n at `00 20 00` + 2(n − 1).
const fn block_offset(block: u8) -> u8 {
    match block {
        0 => 0x10,
        layer::COMMON => 0x00,
        tone => 0x20 + 2 * (tone - 1),
    }
}

/// A sound's blocks, in the order [`read_sound`] asks for them: the tone
/// mix table, the tones, the common settings.
pub fn sound_blocks() -> impl Iterator<Item = u8> {
    (0..=layer::LAYERS).chain([layer::COMMON])
}

/// The address of `index` in `block` of part `part`'s sound.
#[must_use]
pub fn sound_byte(part: u8, block: u8, index: usize) -> [u8; 4] {
    let [a, b, _, _] = sound_address(part);
    let high = u8::try_from(index / 128).unwrap_or_default();
    let low = u8::try_from(index % 128).unwrap_or_default();
    [a, b, block_offset(block) + high, low]
}

/// Asks for part `part`'s sound: its tone mix table, four tones and common
/// settings.
///
/// # Panics
///
/// If `part` isn't 1–16.
#[must_use]
pub fn read_sound(part: u8) -> Vec<u8> {
    assert_part(part);
    sound_blocks()
        .flat_map(|block| rq1(sound_byte(part, block, 0), layer::block_size(block)))
        .collect()
}

/// For an address in part `part`'s sound: its block and index there.
#[must_use]
pub fn in_sound(part: u8, address: [u8; 4]) -> Option<(u8, usize)> {
    let [a, b, offset, low] = address;
    if [a, b] != sound_address(part)[..2] {
        return None;
    }
    sound_blocks().find_map(|block| {
        let index = usize::from(offset.checked_sub(block_offset(block))?) * 128 + usize::from(low);
        // No block reaches 256 bytes: one past it is no row of its own.
        (index < layer::block_size(block)).then_some((block, index))
    })
}

/// Writes these bytes of part `part`'s sound, one DT1 for each run of
/// bytes next to each other.
///
/// # Panics
///
/// If `part` isn't 1–16.
#[must_use]
pub fn sound_bytes(part: u8, bytes: &Bytes) -> Vec<u8> {
    assert_part(part);
    runs(
        bytes
            .iter()
            .map(|(&(block, index), &byte)| (block, index, [byte])),
    )
    .into_iter()
    .flat_map(|(block, index, data)| write(sound_byte(part, block, usize::from(index)), &data))
    .collect()
}

/// A 7-bit address as one number.
const fn linear(address: [u8; 4]) -> u32 {
    let [a, b, c, d] = address;
    (a as u32) << 21 | (b as u32) << 14 | (c as u32) << 7 | d as u32
}

/// One number as a 7-bit address.
const fn seven_bit(n: u32) -> [u8; 4] {
    [
        (n >> 21 & 0x7F) as u8,
        (n >> 14 & 0x7F) as u8,
        (n >> 7 & 0x7F) as u8,
        (n & 0x7F) as u8,
    ]
}

/// Where part `part`'s drum kit starts: its sound's address and
/// `00 10 00 00` (Roland's "Temporary Drum").
const fn kit_address(part: u8) -> u32 {
    linear(sound_address(part)) + (0x10 << 14)
}

/// Where a block of a kit starts, from the kit's start: the common
/// settings at `00 00 00`, key k's tone at `00 10 00` + 2(k − 21) in the
/// middle byte, carrying (key 108 at `01 3E 00`).
const fn kit_block_offset(block: u8) -> u32 {
    if block == kit::COMMON {
        0
    } else {
        (0x10 + 2 * (block - *kit::KEYS.start()) as u32) << 7
    }
}

/// The address of `index` in `block` of part `part`'s kit.
#[must_use]
pub fn kit_byte(part: u8, block: u8, index: usize) -> [u8; 4] {
    let index = u32::try_from(index).unwrap_or_default();
    seven_bit(kit_address(part) + kit_block_offset(block) + index)
}

/// Asks for part `part`'s kit: its common settings, then each key's tone
/// (88 reads; about 11 s over Bluetooth, checked).
///
/// # Panics
///
/// If `part` isn't 1–16.
#[must_use]
pub fn read_kit(part: u8) -> Vec<u8> {
    assert_part(part);
    kit::blocks()
        .flat_map(|block| read_kit_block(part, block))
        .collect()
}

/// Asks for block `block` of part `part`'s kit.
///
/// # Panics
///
/// If `part` isn't 1–16.
#[must_use]
pub fn read_kit_block(part: u8, block: u8) -> Vec<u8> {
    assert_part(part);
    rq1(kit_byte(part, block, 0), kit::block_size(block))
}

/// For an address in part `part`'s kit: its block and index there.
#[must_use]
pub fn in_kit(part: u8, address: [u8; 4]) -> Option<(u8, usize)> {
    let from = usize::try_from(linear(address).checked_sub(kit_address(part))?).ok()?;
    if from < kit::COMMON_SIZE {
        return Some((kit::COMMON, from));
    }
    // Each key's tone in two rows of 128.
    let first = usize::try_from(kit_block_offset(*kit::KEYS.start())).ok()?;
    let keys = from.checked_sub(first)?;
    let key = u8::try_from(keys / 256)
        .ok()?
        .checked_add(*kit::KEYS.start())?;
    let index = keys % 256;
    (kit::KEYS.contains(&key) && index < kit::KEY_SIZE).then_some((key, index))
}

/// Writes these bytes of part `part`'s kit, one DT1 for each run of bytes
/// next to each other.
///
/// # Panics
///
/// If `part` isn't 1–16.
#[must_use]
pub fn kit_bytes(part: u8, bytes: &kit::Bytes) -> Vec<u8> {
    assert_part(part);
    runs(
        bytes
            .iter()
            .map(|(&(block, index), &byte)| (block, index, [byte])),
    )
    .into_iter()
    .flat_map(|(block, index, data)| write(kit_byte(part, block, usize::from(index)), &data))
    .collect()
}

/// Opens these layers (1–4) of part `part`'s sound to the chorus.
///
/// Each tone's chorus send (its output to the MFX, `0D`) at full. Many sounds' layers
/// send none, and a part's chorus send only scales what they send (heard,
/// 4 December 2026: JUNO Piano 1's four at 0, no chorus at any part send).
///
/// # Panics
///
/// If `part` isn't 1–16.
#[must_use]
pub fn layers_to_chorus(part: u8, layers: impl IntoIterator<Item = u8>) -> Vec<u8> {
    let sends: Bytes = layers.into_iter().map(|tone| ((tone, 0x0D), 127)).collect();
    sound_bytes(part, &sends)
}

/// Writes next to each other, in order, as runs: each write's group (a
/// sound's block, an address's first three bytes), where in it it starts
/// and its data. Only writes in the same group join, so a run of a sound's
/// bytes can cross into its next 128.
fn runs<G: PartialEq, D: IntoIterator<Item = u8>>(
    writes: impl IntoIterator<Item = (G, u8, D)>,
) -> Vec<(G, u8, Vec<u8>)> {
    let mut joined: Vec<(G, u8, Vec<u8>)> = Vec::new();
    for (group, start, data) in writes {
        match joined.last_mut() {
            Some((run_group, run_start, run))
                if *run_group == group
                    && usize::from(*run_start) + run.len() == usize::from(start) =>
            {
                run.extend(data);
            }
            _ => joined.push((group, start, data.into_iter().collect())),
        }
    }
    joined
}

/// The start of part `part`'s block (1–16): `10 00 2p 00`.
const fn part_address(part: u8, offset: u8) -> [u8; 4] {
    [0x10, 0x00, 0x20 + part - 1, offset]
}

/// The start of zone `part`'s block (1–16): `10 00 5p 00`.
const fn zone_address(part: u8, offset: u8) -> [u8; 4] {
    [0x10, 0x00, 0x50 + part - 1, offset]
}

/// Sets part `part`'s patch: bank MSB, bank LSB and program.
///
/// # Panics
///
/// If `part` isn't 1–16.
#[must_use]
pub fn part_patch(part: u8, patch: &Patch) -> Vec<u8> {
    assert_part(part);
    // Program change 1–128 as 0–127.
    write(
        part_address(part, 0x04),
        &[patch.msb, patch.lsb, patch.pc.wrapping_sub(1)],
    )
}

/// Writes a setting for `scope`: a part (1–16), or the whole keyboard.
/// The temperament and its key go together, with [`settings`].
///
/// # Panics
///
/// If the part isn't 1–16, a part's setting is written for the whole
/// keyboard, or the setting is the temperament or its key.
#[must_use]
pub fn setting(scope: Scope, control: Control, value: i16) -> Vec<u8> {
    if !control.written(value) {
        return Vec::new();
    }
    control
        .data(value)
        .map(|data| write_u7(address(scope, control), &data))
        .unwrap_or_default()
}

/// Where `control` is written for `scope`.
///
/// # Panics
///
/// As [`setting`].
#[expect(
    clippy::panic,
    reason = "a programming mistake (a setting asked for the wrong scope), never input from outside: documented under Panics"
)]
fn address(scope: Scope, control: Control) -> [u8; 4] {
    if let Scope::Part(part) = scope {
        assert_part(part);
    }
    match (control.target(), scope) {
        (Target::Keyboard(address), _) => address,
        (Target::Part(offset), Scope::Part(part)) => part_address(part, offset),
        (Target::Zone(offset), Scope::Part(part)) => zone_address(part, offset),
        (Target::Sound(setting), Scope::Part(part)) => {
            let (block, index) = setting.common_place();
            sound_byte(part, block, usize::from(index))
        }
        (Target::Part(_) | Target::Zone(_) | Target::Scale | Target::Sound(_), Scope::Keyboard) => {
            panic!("{control:?} is a part's setting")
        }
        (Target::Scale | Target::Reverb | Target::Chorus | Target::Effect(_), _) => {
            panic!("{control:?} goes with `settings`")
        }
    }
}

/// Writes every one of `edits` for `scope`. With the temperament or its
/// key among them, the part's 12 notes are tuned from both (the other at
/// its default if it isn't).
///
/// # Panics
///
/// As [`setting`], or if the temperament is written for the whole keyboard.
#[must_use]
pub fn settings(scope: Scope, edits: &Edits) -> Vec<u8> {
    written_settings(scope, edits, true)
}

/// As [`settings`], but each setting a data set of its own, not joined
/// with those beside it: what's compared one setting at a time (Undo).
///
/// # Panics
///
/// As [`settings`].
#[must_use]
pub fn settings_apart(scope: Scope, edits: &Edits) -> Vec<u8> {
    written_settings(scope, edits, false)
}

/// [`settings`], those side by side `joined` as one data set or not.
#[expect(
    clippy::panic,
    reason = "a programming mistake (a setting asked for the wrong scope), never input from outside: documented under Panics"
)]
fn written_settings(scope: Scope, edits: &Edits, joined: bool) -> Vec<u8> {
    let value = |control: Control| {
        edits
            .get(&control)
            .copied()
            .unwrap_or_else(|| control.default(scope))
    };
    let any = |target: Target| edits.keys().any(|control| control.target() == target);
    // Settings side by side go as one data set: fewer messages to pace.
    let mut writes: Vec<([u8; 3], u8, Vec<u8>)> = edits
        .iter()
        // "From sound" leaves a sound's own setting alone.
        .filter(|&(control, &value)| !control.written_together() && control.written(value))
        .filter_map(|(&control, &value)| {
            let [a, b, c, d] = address(scope, control);
            Some((
                [a, b, c],
                d,
                control.data(value)?.into_iter().map(U7::get).collect(),
            ))
        })
        .collect();
    writes.sort_unstable_by_key(|&(group, start, _)| (group, start));
    let writes = if joined { runs(writes) } else { writes };
    let mut bytes: Vec<u8> = writes
        .into_iter()
        .flat_map(|([a, b, c], d, data)| write([a, b, c, d], &data))
        .collect();
    if any(Target::Scale) {
        let Scope::Part(part) = scope else {
            panic!("the temperament is a part's setting");
        };
        let offsets = part::scale(value(Control::Temperament), value(Control::TuningKey));
        bytes.extend(scale(part, offsets));
    }
    // The sound's own reverb or chorus: its source, written with the
    // effects' (`shared_sources`), brings its type and settings.
    if any(Target::Reverb) && value(Control::ReverbType) != part::SOUND_S_REVERB {
        bytes.extend(reverb(
            value(Control::ReverbType),
            value(Control::ReverbTime),
            value(Control::ReverbFeedback),
        ));
    }
    if any(Target::Chorus) && value(Control::ChorusType) != part::SOUND_S_CHORUS {
        bytes.extend(chorus(value(Control::ChorusType), value));
    }
    bytes
}

/// These messages with each data set that writes on from where the one
/// before it left off, in the same block, joined to it: fewer to pace. The
/// rest as they are, in order.
#[must_use]
pub fn joined(bytes: &[u8]) -> Vec<u8> {
    let mut joined = Vec::new();
    let mut run: Option<([u8; 4], Vec<u8>)> = None;
    for message in messages(bytes) {
        let Some((address, data)) = writes(&message.bytes).into_iter().next() else {
            joined.extend(
                run.take()
                    .map(|(at, data)| write(at, &data))
                    .unwrap_or_default(),
            );
            joined.extend(message.bytes);
            continue;
        };
        match &mut run {
            Some((at, run_data))
                if at[..3] == address[..3]
                    && usize::from(at[3]) + run_data.len() == usize::from(address[3])
                    && usize::from(address[3]) + data.len() <= 0x80 =>
            {
                run_data.extend(data);
            }
            _ => {
                joined.extend(
                    run.replace((address, data))
                        .map(|(at, data)| write(at, &data))
                        .unwrap_or_default(),
                );
            }
        }
    }
    joined.extend(run.map(|(at, data)| write(at, &data)).unwrap_or_default());
    joined
}

/// The address `offset` on from `start`.
const fn at(start: [u8; 3], offset: u8) -> [u8; 4] {
    let [a, b, c] = start;
    [a, b, c, offset]
}

/// Where the keyboard's chorus is (the performance's).
const CHORUS: [u8; 3] = [0x10, 0x00, 0x04];

/// Writes the keyboard's chorus: its own GM2 CHORUS (`kind` 0), its
/// parameters in Roland's GS/GM2 order: pre-LPF, level, feedback,
/// pre-delay, rate, depth, send to reverb (a GO:KEYS read 0, 64, 8, 80, 3,
/// 19, 0: that order's defaults); or the JUNO-DS's CHORUS (`kind` 1):
/// filter, cutoff, pre-delay, the rate's Hz/note switch, the rate in Hz
/// (0.05 steps) and as a note, depth, phase, feedback. The switch isn't in
/// the Parameter Guide's list; heard 4 December 2026: depth 127 one place
/// later was a clear chorus, the guide's order none. No filter, phase 90,
/// no feedback; its pre-delay, rate and depth as set.
fn chorus(kind: i16, value: impl Fn(Control) -> i16) -> Vec<u8> {
    // Roland's chorus type: 1 CHORUS, 3 GM2 CHORUS. The sound's own isn't
    // written here.
    let juno = match part::ChorusKind::of(kind) {
        Some(part::ChorusKind::Juno) => true,
        Some(part::ChorusKind::Gm2) => false,
        Some(part::ChorusKind::FromSound) | None => return Vec::new(),
    };
    let (roland_type, parameters): (u8, &[i16]) = if juno {
        (
            1,
            &[
                0,
                8,
                value(Control::JunoPreDelay),
                0,
                value(Control::JunoRate),
                0,
                value(Control::JunoDepth),
                90,
                0,
            ],
        )
    } else {
        (
            3,
            &[
                0,
                64,
                value(Control::ChorusFeedback),
                80,
                value(Control::ChorusRate),
                value(Control::ChorusDepth),
                0,
            ],
        )
    };
    [
        write(at(CHORUS, 0x00), &[roland_type]),
        write_u7(at(CHORUS, 0x04), &effect_parameters(parameters)),
    ]
    .concat()
}

/// Where an effect's 32 parameters start in its block.
const EFFECT_PARAMETERS: u8 = 0x11;

/// How many bytes an effect's parameter takes: [`effect_parameters`].
const PARAMETER_SIZE: u32 = 4;

/// Where effect `unit`'s parameter `slot` is.
fn effect_parameter(unit: Unit, slot: mfx::Slot) -> [u8; 4] {
    let start = linear(at(EFFECTS[usize::from(unit.index())], EFFECT_PARAMETERS));
    seven_bit(start + u32::from(slot.0) * PARAMETER_SIZE)
}

/// An effect's parameters as written: each [`PARAMETER_SIZE`] bytes of 4
/// bits, its value plus 32768 (the JUNO-DS MIDI Implementation).
fn effect_parameters(values: &[i16]) -> Vec<U7> {
    values
        .iter()
        // Plus 32768: the sign bit flipped.
        .flat_map(|&value| nibbles4(value.cast_unsigned() ^ 0x8000))
        .collect()
}

/// Where the keyboard's multi-effects are: MFX1–3 (the performance's).
const EFFECTS: [[u8; 3]; 3] = [[0x10, 0x00, 0x02], [0x10, 0x00, 0x08], [0x10, 0x00, 0x0A]];

/// The setup's MFX1 switch; MFX2's and MFX3's follow.
const EFFECT_SWITCHES: [u8; 3] = [0x01, 0x00, 0x00];
const FIRST_EFFECT_SWITCH: u8 = 0x0A;

/// The performance's MFX1 source (0 its own settings, n part n's sound's
/// own effect); MFX2's and MFX3's follow.
const EFFECT_SOURCES: [u8; 3] = [0x10, 0x00, 0x00];
const FIRST_EFFECT_SOURCE: u8 = 0x30;

/// An effect's MFX Chorus Send and Reverb Send, 0–127.
///
/// How much of what comes out of it goes on to the chorus and the reverb.
/// Heard on a GO:KEYS: they add to the parts' own sends, which take each
/// part before its effect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sends {
    pub chorus: i16,
    pub reverb: i16,
}

/// An effect's four controls (MFX Control 1–4), each a source (0 off, a
/// controller, 96 bend …), what it moves (0 off, or the type's `n`th
/// control from 1) and how far (±63).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub sources: [i16; 4],
    pub targets: [i16; 4],
    pub amounts: [i16; 4],
}

impl Controls {
    /// The block's bytes from `05`: each source and its sens (±63 as
    /// 1–127), then each assign.
    fn data(&self) -> Vec<u8> {
        let byte = |value: i16, high: i16| u8::try_from(value.clamp(0, high)).unwrap_or_default();
        self.sources
            .iter()
            .zip(self.amounts)
            .flat_map(|(&source, amount)| [byte(source, 101), byte(amount + 64, 127).max(1)])
            .chain(self.targets.iter().map(|&target| byte(target, 16)))
            .collect()
    }
}

/// Where each effect's control channel is: MFX1's in Performance Common
/// `0D`, MFX2's and MFX3's at `35`–`36`.
const CONTROL_CHANNELS: [[u8; 4]; 3] = [
    [0x10, 0x00, 0x00, 0x0D],
    [0x10, 0x00, 0x00, 0x35],
    [0x10, 0x00, 0x00, 0x36],
];

/// Sets the MIDI channel effect `unit`'s controls listen on (1–16), or none.
/// A control only moves its setting from a controller sent on it: this
/// GO:KEYS read none for MFX2 and MFX3.
#[must_use]
pub fn effect_channel(unit: Unit, channel: Option<u8>) -> Vec<u8> {
    let value = channel
        .filter(|channel| (1..=16).contains(channel))
        .map_or(16, |channel| channel - 1);
    write(CONTROL_CHANNELS[usize::from(unit.index())], &[value])
}

/// Writes effect `unit` as type `number` with these 32 parameters, its
/// sends and its controls.
///
/// It's switched on, taking the settings written here. With none, the
/// keyboard effect is switched off, and Effect 1 or 2 switched on to play a
/// sound's own (its source written by [`effect_source`]). Checked on a
/// GO:KEYS: a type and its parameters written are heard.
#[must_use]
pub fn effect(
    unit: Unit,
    chosen: Option<(u8, &[i16; mfx::PARAMETERS], Sends, Controls)>,
) -> Vec<u8> {
    let index = unit.index();
    let switch = at(EFFECT_SWITCHES, FIRST_EFFECT_SWITCH + index);
    let Some((number, parameters, Sends { chorus, reverb }, controls)) = chosen else {
        return write(switch, &[u8::from(unit != Unit::Keyboard)]);
    };
    let block = EFFECTS[usize::from(index)];
    let send = |value: i16| u8::try_from(value.clamp(0, 127)).unwrap_or_default();
    [
        write(switch, &[1]),
        write(at(EFFECT_SOURCES, FIRST_EFFECT_SOURCE + index), &[0]),
        write(at(block, 0x00), &[number]),
        write_u7(
            effect_parameter(unit, mfx::Slot(0)),
            &effect_parameters(parameters),
        ),
        write(at(block, 0x02), &[send(chorus), send(reverb)]),
        write(at(block, 0x05), &controls.data()),
    ]
    .concat()
}

/// Writes effect `unit`'s rates and times again, for a new tempo (D-72).
///
/// Of its 32 `parameters`, the two from each of `firsts`: a rate's or
/// time's switch and own value. Its type isn't written, so it plays on.
#[must_use]
pub fn effect_times(
    unit: Unit,
    parameters: &[i16; mfx::PARAMETERS],
    firsts: impl IntoIterator<Item = mfx::Slot>,
) -> Vec<u8> {
    firsts
        .into_iter()
        .filter_map(|first| {
            let pair = parameters.get(first.index()..first.index() + 2)?;
            Some(write_u7(
                effect_parameter(unit, first),
                &effect_parameters(pair),
            ))
        })
        .flatten()
        .collect()
}

/// Makes effect `unit` play the effect of keyboard part `part`'s sound.
#[must_use]
pub fn effect_source(unit: Unit, part: u8) -> Vec<u8> {
    write(
        at(EFFECT_SOURCES, FIRST_EFFECT_SOURCE + unit.index()),
        &[part],
    )
}

/// Makes effect `unit` pass the sound through unchanged.
///
/// The performance's own settings (source 0), type THRU. For an effect
/// left to the sound that no part picks: it has no sound to copy, and kept
/// the last type written, which parts joining before it in a chain went
/// through (read, 5 December 2026: source 0, the Equalizer just picked).
#[must_use]
pub fn effect_thru(unit: Unit) -> Vec<u8> {
    [
        effect_source(unit, 0),
        write(at(EFFECTS[usize::from(unit.index())], 0x00), &[0]),
    ]
    .concat()
}

/// Makes the keyboard's chorus and reverb those of keyboard part `chorus`'s
/// and `reverb`'s sounds, or (none) the performance's own (Performance
/// Common's Chorus and Reverb Source, `33` and `34`).
#[must_use]
pub fn shared_sources(chorus: Option<u8>, reverb: Option<u8>) -> Vec<u8> {
    write(
        at(EFFECT_SOURCES, 0x33),
        &[chorus.unwrap_or_default(), reverb.unwrap_or_default()],
    )
}

/// Switches on the keyboard's Patch Remain (System Common `07`).
///
/// Notes still sounding keep their sound when their part gets a new one.
/// Heard, 5 December 2026, by program change and by the part's patch
/// written.
#[must_use]
pub fn patch_remain() -> Vec<u8> {
    write([0x02, 0x00, 0x00, 0x07], &[1])
}

/// Stops every sound on every channel, for when notes hang.
///
/// Reset All Controllers (CC 121: hold, bend and modulation back), then
/// All Sounds Off (CC 120: every note now sounding, held or not; JUNO-DS
/// MIDI Implementation p. 6).
#[must_use]
pub fn stop_all() -> Vec<u8> {
    (0..16u8)
        .flat_map(|channel| [0xB0 | channel, 121, 0, 0xB0 | channel, 120, 0])
        .collect()
}

/// Makes keyboard part `part` the only one heard, or (none) every part
/// heard (Performance Common's Solo Part Select, `0C`).
#[must_use]
pub fn solo(part: Option<u8>) -> Vec<u8> {
    write(at(EFFECT_SOURCES, 0x0C), &[part.unwrap_or_default()])
}

/// Where the keyboard's reverb is (the performance's).
const REVERB: [u8; 3] = [0x10, 0x00, 0x06];

/// The keyboard's own reverb's type and first 4 parameters, as read from a
/// GO:KEYS: SRV HALL; pre-delay, time, size and high cut.
const OWN_REVERB: (u8, [i16; 4]) = (3, [10, 64, 7, 19]);

/// Writes the keyboard's reverb: its own (`kind` 0), or Roland's REVERB with
/// character `kind` − 1 (Room 1 … Pan delay), with this time and, for the
/// delays, feedback. A reverb parameter is 4 bytes of 4 bits, its value
/// plus 32768 (the JUNO-DS MIDI Implementation); REVERB's are its
/// character, time, HF damp and delay feedback (the Parameter Guide, p. 58).
fn reverb(kind: i16, time: i16, feedback: i16) -> Vec<u8> {
    let (own_type, [pre_delay, _, size, high_cut]) = OWN_REVERB;
    let (roland_type, parameters) = match kind {
        // Roland's REVERB, its character from 0 (types 1 to 8, Room 1 to
        // Pan delay); HF damp 13: damping above about 4 kHz.
        1..part::SOUND_S_REVERB => (1, [kind - 1, time, 13, feedback]),
        // The keyboard's own.
        _ => (own_type, [pre_delay, time, size, high_cut]),
    };
    [
        write(at(REVERB, 0x00), &[roland_type]),
        write_u7(at(REVERB, 0x03), &effect_parameters(&parameters)),
    ]
    .concat()
}

/// Tunes part `part`'s 12 notes by these offsets in cents, C first.
fn scale(part: u8, offsets: [i16; 12]) -> Vec<u8> {
    assert_part(part);
    let data = offsets.map(|cents| u8::try_from(cents.clamp(-64, 63) + 64).unwrap_or(64));
    write(part_address(part, 0x25), &data)
}

/// A zone: whether the keyboard plays the part, on which keys and with
/// what octave shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zone {
    /// The keyboard plays the part.
    pub on: bool,
    /// The lowest key, as a MIDI note (60 is middle C, C4).
    pub low: u8,
    /// The highest key.
    pub high: u8,
    /// −3 to +3.
    pub octave: i8,
}

impl Zone {
    /// The whole keyboard, no shift.
    pub const FULL: Self = Self {
        on: true,
        low: 0,
        high: 127,
        octave: 0,
    };

    /// Not played.
    pub const OFF: Self = Self {
        on: false,
        ..Self::FULL
    };
}

/// Sets zone `part`: its octave shift and switch (`+00`, `+01`), then its
/// key range (`+0C`, `+0D`). Two messages, as the bytes between them are
/// reserved.
///
/// # Panics
///
/// If `part` isn't 1–16, or the zone is out of range.
#[must_use]
pub fn zone(part: u8, zone: Zone) -> Vec<u8> {
    assert_part(part);
    let octave = i16::from(zone.octave);
    assert_eq!(Control::Octave.clamp(octave), octave, "octave {octave}");
    assert!(zone.low <= zone.high && zone.high <= 127, "keys {zone:?}");
    // The octave (`Control::Octave`, at +00) and the switch after it.
    let Some(shift) = Control::Octave.data(octave) else {
        return Vec::new();
    };
    let mut data: Vec<u8> = shift.into_iter().map(U7::get).collect();
    data.push(u8::from(zone.on));
    [
        write(zone_address(part, 0x00), &data),
        write(zone_address(part, 0x0C), &[zone.low, zone.high]),
    ]
    .concat()
}

#[cfg(test)]
mod tests {
    use catalogue::Category;

    use super::*;

    /// A DT1 of these bytes, each checked 7-bit.
    fn dt1(address: [u8; 4], data: &[u8]) -> Vec<u8> {
        let at = U7::all(&address).unwrap();
        super::dt1([at[0], at[1], at[2], at[3]], &U7::all(data).unwrap())
    }

    #[test]
    fn a_write_to_the_keyboard_s_stored_memory_is_never_sent() {
        // Its user patches, kits and performances, and the system's own
        // settings past what the app sets (invariant 16).
        for address in [
            [0x20, 0x00, 0x00, 0x00],
            [0x30, 0x00, 0x00, 0x00],
            [0x40, 0x00, 0x00, 0x00],
            [0x01, 0x00, 0x00, 0x00],
            [0x02, 0x00, 0x00, 0x08],
        ] {
            assert!(!may_send(&dt1(address, &[0])), "{address:02X?}");
        }
        // One that starts where it may and runs past.
        assert!(!may_send(&dt1([0x02, 0x00, 0x00, 0x06], &[0, 0, 0])));
        // One among others refuses them all.
        let mut bytes = patch_remain();
        bytes.extend(dt1([0x40, 0x00, 0x00, 0x00], &[0]));
        assert!(!may_send(&bytes));
        // What the app does write.
        assert!(may_send(&patch_remain()));
        assert!(may_send(&dt1([0x11, 0x00, 0x20, 0x49], &[90])));
        assert!(may_send(&dt1([0x14, 0x7F, 0x7F, 0x7F], &[1])));
        assert!(may_send(&stop_all()));
    }

    #[test]
    fn the_panel_s_tempo_is_read_and_stepped_as_go_plus_does() {
        // As goplus.py's loopmix_tempo builds them, and as heard on the
        // GO:KEYS (16 December 2026).
        assert_eq!(
            read_panel_tempo(),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x28, 0x11, 0x01, 0x00, 0x01, 0x08, 0x00, 0x00,
                0x00, 0x02, 0x74, 0xF7
            ]
        );
        assert_eq!(
            tempo_press(true),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x28, 0x12, 0x01, 0x00, 0x05, 0x04, 0x00, 0x76,
                0xF7
            ]
        );
        assert_eq!(
            tempo_press(false),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x28, 0x12, 0x01, 0x00, 0x05, 0x03, 0x00, 0x77,
                0xF7
            ]
        );
        // Its answer, 0 65: 101 bpm; one with a bad checksum, or another
        // address, isn't.
        let answer = |data: [u8; 2], sum: u8| {
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x28, 0x12, 0x01, 0x00, 0x01, 0x08, data[0],
                data[1], sum, 0xF7,
            ]
        };
        let sum = |data: [u8; 2]| checksum([0x01, 0x00, 0x01, 0x08, data[0], data[1]]);
        assert_eq!(
            panel_tempo(&answer([0x00, 0x65], sum([0x00, 0x65]))),
            Some(101)
        );
        assert_eq!(
            panel_tempo(&answer([0x01, 0x0C], sum([0x01, 0x0C]))),
            Some(140)
        );
        assert_eq!(panel_tempo(&answer([0x00, 0x65], 0)), None);
        assert_eq!(panel_tempo(&patch_remain()), None);
    }

    #[test]
    fn under_the_panel_s_model_only_a_tempo_button_is_pressed() {
        assert!(may_send(&tempo_press(true)));
        assert!(may_send(&tempo_press(false)));
        assert!(may_send(&read_panel_tempo()));
        // The tempo itself (ignored when written, but not the app's to
        // write), Loop Mix's leaving, a press with another value.
        let write = |address: [u8; 4], data: &[u8]| {
            let mut bytes = vec![0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x28, 0x12];
            bytes.extend(address);
            bytes.extend(data);
            bytes.push(checksum(address.into_iter().chain(data.iter().copied())));
            bytes.push(0xF7);
            bytes
        };
        assert!(!may_send(&write([0x01, 0x00, 0x01, 0x08], &[0x01, 0x0C])));
        assert!(!may_send(&write([0x01, 0x00, 0x00, 0x19], &[0])));
        assert!(!may_send(&write([0x01, 0x00, 0x05, 0x04], &[1])));
        assert!(!may_send(&write([0x01, 0x00, 0x05, 0x04], &[0, 0])));
        assert!(may_send(&write([0x01, 0x00, 0x05, 0x04], &[0])));
    }

    #[test]
    fn roland_messages_to_another_device_or_model_are_refused() {
        // A write to the temporary performance, allowed as the app's own.
        let at = |header: &[u8]| {
            let address = [0x10, 0x00, 0x20, 0x07];
            let mut bytes = header.to_vec();
            bytes.extend(address);
            bytes.push(1);
            bytes.push(checksum(address.into_iter().chain([1])));
            bytes.push(0xF7);
            bytes
        };
        assert!(may_send(&at(&[0xF0, 0x41, 0x10, 0, 0, 0, 0x3C, 0x12])));
        // Broadcast, another device, another model, a 3-byte model ID.
        assert!(!may_send(&at(&[0xF0, 0x41, 0x7F, 0, 0, 0, 0x3C, 0x12])));
        assert!(!may_send(&at(&[0xF0, 0x41, 0x11, 0, 0, 0, 0x3C, 0x12])));
        assert!(!may_send(&at(&[0xF0, 0x41, 0x10, 0, 0, 0, 0x29, 0x12])));
        assert!(!may_send(&at(&[0xF0, 0x41, 0x10, 0, 0, 0x3C, 0x12])));
        // Reads of the two models still go; other makers' messages too.
        assert!(may_send(&rq1([0x10, 0x00, 0x20, 0x00], 4)));
        assert!(may_send(&[0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7]));
    }

    #[test]
    fn writes_on_from_one_another_are_joined_in_order() {
        let mut bytes = dt1([0x10, 0x00, 0x20, 0x07], &[1]);
        bytes.extend(dt1([0x10, 0x00, 0x20, 0x08], &[2, 3]));
        // Over a byte already written, and a message that's no data set:
        // each stays where it was.
        bytes.extend(dt1([0x10, 0x00, 0x20, 0x07], &[4]));
        bytes.extend([0xC0, 5]);
        bytes.extend(dt1([0x10, 0x00, 0x21, 0x00], &[6]));
        let mut expected = dt1([0x10, 0x00, 0x20, 0x07], &[1, 2, 3]);
        expected.extend(dt1([0x10, 0x00, 0x20, 0x07], &[4]));
        expected.extend([0xC0, 5]);
        expected.extend(dt1([0x10, 0x00, 0x21, 0x00], &[6]));
        assert_eq!(joined(&bytes), expected);
    }

    #[test]
    fn writes_are_joined_only_within_a_row_of_128() {
        // 7F and on would be the next row's 00: kept apart.
        let mut bytes = dt1([0x10, 0x00, 0x20, 0x7E], &[1]);
        bytes.extend(dt1([0x10, 0x00, 0x20, 0x7F], &[2]));
        assert_eq!(joined(&bytes), dt1([0x10, 0x00, 0x20, 0x7E], &[1, 2]));
        let mut bytes = dt1([0x10, 0x00, 0x20, 0x7D], &[1]);
        bytes.extend(dt1([0x10, 0x00, 0x20, 0x7E], &[2, 3, 4]));
        assert_eq!(joined(&bytes), bytes);
        // A longer write well inside the row still joins.
        let mut bytes = dt1([0x10, 0x00, 0x20, 0x10], &[1]);
        bytes.extend(dt1([0x10, 0x00, 0x20, 0x11], &[2; 9]));
        let mut whole = Vec::from([1]);
        whole.extend([2; 9]);
        assert_eq!(joined(&bytes), dt1([0x10, 0x00, 0x20, 0x10], &whole));
    }

    #[test]
    fn a_write_of_no_data_isn_t_sent() {
        let empty = dt1([0x11, 0x00, 0x20, 0x49], &[]);
        assert!(!may_send(&empty));
    }

    #[test]
    fn a_preference_is_read_only_from_its_own_address_held_whole() {
        // Master Tune, four nibbles at 02 00 00 00: 0 4 0 0 is 1024, 0 cents.
        let whole = dt1([0x02, 0x00, 0x00, 0x00], &[0, 4, 0, 0]);
        assert!(preferences(&whole).contains(&(Control::MasterTune, 0)));
        let short = dt1([0x02, 0x00, 0x00, 0x00], &[0, 4, 0]);
        assert_eq!(preferences(&short), []);
        let elsewhere = dt1([0x03, 0x00, 0x00, 0x00], &[0, 4, 0, 0]);
        assert_eq!(preferences(&elsewhere), []);
    }

    #[test]
    fn an_effect_parameter_is_written_plus_32768_in_nibbles() {
        // The JUNO-DS MIDI Implementation: 32768 is 0, 32767 is −1.
        let nibbles = |values: &[i16]| -> Vec<u8> {
            effect_parameters(values).into_iter().map(U7::get).collect()
        };
        assert_eq!(nibbles(&[0]), [8, 0, 0, 0]);
        assert_eq!(nibbles(&[-1]), [7, 0xF, 0xF, 0xF]);
        assert_eq!(nibbles(&[-20000]), [3, 1, 0xE, 0]);
        assert_eq!(nibbles(&[100]), [8, 0, 6, 4]);
    }

    #[test]
    fn each_effect_takes_its_source_from_10_00_00_30_on() {
        assert_eq!(
            effect_source(Unit::One, 5),
            dt1([0x10, 0x00, 0x00, 0x30], &[5])
        );
        assert_eq!(
            effect_source(Unit::Two, 5),
            dt1([0x10, 0x00, 0x00, 0x31], &[5])
        );
        assert_eq!(
            effect_source(Unit::Keyboard, 5),
            dt1([0x10, 0x00, 0x00, 0x32], &[5])
        );
    }

    #[test]
    fn a_kit_is_where_the_probe_found_it() {
        // tools/probes/drums.py: part 1's kit at 11 10 00 00, key 21 at
        // 11 10 10 00, key 36 at 11 10 2E 00, key 108 at 11 11 3E 00; part
        // 8's at 12 70 00 00.
        let read = read_kit(1);
        assert!(read.starts_with(&rq1([0x11, 0x10, 0x00, 0x00], 0x12)));
        assert!(contains(&read, &rq1([0x11, 0x10, 0x10, 0x00], 195)));
        assert!(contains(&read, &rq1([0x11, 0x10, 0x2E, 0x00], 195)));
        assert!(read.ends_with(&rq1([0x11, 0x11, 0x3E, 0x00], 195)));
        assert_eq!(read.len(), 89 * rq1([0; 4], 1).len());
        assert!(read_kit(8).starts_with(&rq1([0x12, 0x70, 0x00, 0x00], 0x12)));
    }

    #[test]
    fn an_address_in_a_kit_is_its_block_and_index() {
        assert_eq!(in_kit(1, [0x11, 0x10, 0x00, 0x0C]), Some((kit::COMMON, 12)));
        assert_eq!(in_kit(1, [0x11, 0x10, 0x2E, 0x00]), Some((36, 0)));
        // A key's second row: 01 41, its one-shot switch.
        assert_eq!(in_kit(1, [0x11, 0x10, 0x2F, 0x41]), Some((36, 193)));
        assert_eq!(in_kit(1, [0x11, 0x11, 0x3E, 0x00]), Some((108, 0)));
        assert_eq!(in_kit(1, [0x11, 0x10, 0x2F, 0x43]), None, "past the tone");
        assert_eq!(in_kit(1, [0x11, 0x00, 0x20, 0x00]), None, "the sound's");
        assert_eq!(in_kit(2, [0x11, 0x10, 0x2E, 0x00]), None, "part 1's");
    }

    #[test]
    fn every_byte_of_a_sound_or_kit_is_found_where_it_s_written_and_none_past_it() {
        // A reply read as the wrong byte, or a byte past a block read as
        // its last, would show and keep a setting the keyboard hasn't.
        for part in 1..=16 {
            for block in sound_blocks() {
                let size = layer::block_size(block);
                for index in 0..size {
                    let address = sound_byte(part, block, index);
                    assert_eq!(
                        in_sound(part, address),
                        Some((block, index)),
                        "{address:02X?}"
                    );
                }
                let past = sound_byte(part, block, size);
                assert_ne!(in_sound(part, past), Some((block, size)), "{past:02X?}");
            }
            for block in core::iter::once(kit::COMMON).chain(kit::KEYS) {
                let size = kit::block_size(block);
                for index in 0..size {
                    let address = kit_byte(part, block, index);
                    assert_eq!(
                        in_kit(part, address),
                        Some((block, index)),
                        "{address:02X?}"
                    );
                }
                let past = kit_byte(part, block, size);
                assert_ne!(in_kit(part, past), Some((block, size)), "{past:02X?}");
            }
        }
    }

    #[test]
    fn a_kit_s_bytes_are_written_in_runs() {
        let bytes = kit::Bytes::from([((36, 0x0E), 90), ((36, 0x0F), 67), ((38, 193), 1)]);
        assert_eq!(
            kit_bytes(1, &bytes),
            [
                dt1([0x11, 0x10, 0x2E, 0x0E], &[90, 67]),
                dt1([0x11, 0x10, 0x33, 0x41], &[1]),
            ]
            .concat()
        );
    }

    /// `part` is somewhere in `bytes`.
    fn contains(bytes: &[u8], part: &[u8]) -> bool {
        bytes.windows(part.len()).any(|window| window == part)
    }

    #[test]
    fn layers_to_chorus_writes_each_tone_s_chorus_send_to_the_mfx() {
        assert_eq!(
            layers_to_chorus(5, 1..=4),
            [0x20, 0x22, 0x24, 0x26]
                .into_iter()
                .flat_map(|tone| dt1([0x12, 0x00, tone, 0x0D], &[127]))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn an_effect_is_written_as_the_probe_wrote_it() {
        // tools/probes/mfx.py's DISTORTION on MFX3, heard on a GO:KEYS:
        // switch on, the performance's settings, type 36, then drive 110,
        // Built-in, flat, centre, level 100.
        let mut parameters = [0_i16; mfx::PARAMETERS];
        parameters[..6].copy_from_slice(&[110, 1, 15, 15, 64, 100]);
        let nibbles: Vec<u8> = parameters
            .iter()
            .flat_map(|&value| nibbles4(value.cast_unsigned() ^ 0x8000).map(U7::get))
            .collect();
        assert_eq!(
            effect(
                Unit::Keyboard,
                Some((36, &parameters, Sends::default(), Controls::default()))
            ),
            [
                dt1([0x01, 0x00, 0x00, 0x0C], &[1]),
                dt1([0x10, 0x00, 0x00, 0x32], &[0]),
                dt1([0x10, 0x00, 0x0A, 0x00], &[36]),
                dt1([0x10, 0x00, 0x0A, 0x11], &nibbles),
                dt1([0x10, 0x00, 0x0A, 0x02], &[0, 0]),
                // No control: each source off, its sens 0 (64).
                dt1(
                    [0x10, 0x00, 0x0A, 0x05],
                    &[0, 64, 0, 64, 0, 64, 0, 64, 0, 0, 0, 0]
                ),
            ]
            .concat()
        );
        assert_eq!(&nibbles[..4], [0x8, 0x0, 0x6, 0xE], "110 + 32768");
    }

    #[test]
    fn an_effect_s_sends_follow_its_type() {
        // MFX Chorus Send and Reverb Send: the block's bytes 02 and 03, as
        // the probe wrote them, heard on a GO:KEYS.
        let parameters = [0_i16; mfx::PARAMETERS];
        let sends = Sends {
            chorus: 20,
            reverb: 90,
        };
        let bytes = effect(
            Unit::One,
            Some((36, &parameters, sends, Controls::default())),
        );
        let sends = dt1([0x10, 0x00, 0x02, 0x02], &[20, 90]);
        assert!(
            bytes.windows(sends.len()).any(|window| window == sends),
            "{bytes:02X?}"
        );
    }

    #[test]
    fn an_effect_s_controls_are_its_sources_and_sens_then_what_each_moves() {
        // The JUNO-DS MIDI Implementation, Performance MFX `05`–`10`: four
        // (source, sens 1–127) pairs, then four assigns. The red pad's CC 1
        // moving Rotary's Speed (its first control) all the way; bend its
        // Level down by half.
        let parameters = [0_i16; mfx::PARAMETERS];
        let controls = Controls {
            sources: [1, 96, 0, 0],
            targets: [1, 2, 0, 0],
            amounts: [63, -32, 0, 0],
        };
        let bytes = effect(
            Unit::Two,
            Some((21, &parameters, Sends::default(), controls)),
        );
        let want = dt1(
            [0x10, 0x00, 0x08, 0x05],
            &[1, 127, 96, 32, 0, 64, 0, 64, 1, 2, 0, 0],
        );
        assert!(bytes.ends_with(&want), "{bytes:02X?}");
    }

    #[test]
    fn an_effect_s_controls_listen_on_its_channel() {
        assert_eq!(
            effect_channel(Unit::One, Some(1)),
            dt1([0x10, 0x00, 0x00, 0x0D], &[0])
        );
        assert_eq!(
            effect_channel(Unit::Two, Some(5)),
            dt1([0x10, 0x00, 0x00, 0x35], &[4])
        );
        assert_eq!(
            effect_channel(Unit::Keyboard, None),
            dt1([0x10, 0x00, 0x00, 0x36], &[16]),
            "off"
        );
    }

    #[test]
    fn an_effect_left_to_the_sound_takes_a_part_s() {
        assert_eq!(
            effect(Unit::Keyboard, None),
            dt1([0x01, 0x00, 0x00, 0x0C], &[0]),
            "off"
        );
        assert_eq!(
            effect(Unit::Two, None),
            dt1([0x01, 0x00, 0x00, 0x0B], &[1]),
            "on"
        );
        assert_eq!(
            effect_source(Unit::One, 5),
            dt1([0x10, 0x00, 0x00, 0x30], &[5]),
            "part 5's sound"
        );
    }

    #[test]
    fn settings_side_by_side_go_as_one_data_set() {
        let edits = Edits::from([
            (Control::Level, 80),
            (Control::Pan, 30),
            (Control::CoarseTune, 2),
        ]);
        let bytes = settings(Scope::Part(1), &edits);
        assert_eq!(
            writes(&bytes),
            [([0x10, 0x00, 0x20, 0x07], Vec::from([80, 30, 66]))],
            "level, pan and coarse tune: 07, 08, 09"
        );
    }

    #[test]
    fn messages_are_keyed_by_where_a_data_set_writes() {
        let write = dt1([0x11, 0x00, 0x20, 0x49], &[90]);
        let longer = dt1([0x11, 0x00, 0x20, 0x49], &[90, 1]);
        let mut bytes = Vec::from([0xC0, 4]);
        bytes.extend(&write);
        bytes.extend([0xF0, 0x7E, 0x7F, 0x09, 0x01, 0xF7]); // GM on: not a data set
        bytes.extend(&longer);
        bytes.extend([0xB0, 1]); // cut short
        let messages = messages(&bytes);
        let places: Vec<Option<WritePlace>> =
            messages.iter().map(|message| message.place).collect();
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[1].bytes, write);
        assert_eq!(
            places,
            [
                None,
                Some([0x11, 0x00, 0x20, 0x49, 0, 15]),
                None,
                Some([0x11, 0x00, 0x20, 0x49, 0, 16]),
            ],
            "the same place, by length too"
        );
    }

    // Fixtures from goplus.py's construct_dt1_command, model "GK".

    #[test]
    fn writes_a_parts_patch() {
        let piano = Patch {
            name: "Rich Grand 1".into(),
            category: Category::Piano,
            msb: 87,
            lsb: 64,
            pc: 9,
            waves: Vec::new(),
            wave_names: Vec::new(),
            tags: Vec::new(),
            tags_text: String::new(),
        };
        assert_eq!(
            part_patch(2, &piano),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x21, 0x04, 0x57, 0x40,
                0x08, 0x2C, 0xF7
            ]
        );
    }

    #[test]
    fn writes_a_zone() {
        let lower = Zone {
            on: true,
            low: 0,
            high: 59,
            octave: -1,
        };
        let bytes = zone(1, lower);
        assert_eq!(
            bytes[..15],
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x50, 0x00, 0x3F, 0x01,
                0x60
            ],
            "octave −1, on"
        );
        assert_eq!(bytes[15], 0xF7);
        // Zone 2's range 0–59, from goplus; zone 1's differs only in the
        // address byte and so the checksum.
        assert_eq!(
            dt1(zone_address(2, 0x0C), &[0, 59]),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x51, 0x0C, 0x00, 0x3B,
                0x58, 0xF7
            ]
        );
    }

    #[test]
    fn writes_settings() {
        let part1 = |control, value| setting(Scope::Part(1), control, value);
        assert_eq!(
            part1(Control::Level, 80),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x20, 0x07, 0x50, 0x79,
                0xF7
            ]
        );
        assert_eq!(
            setting(Scope::Part(2), Control::Pan, 84),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x21, 0x08, 0x54, 0x73,
                0xF7
            ]
        );
        assert_eq!(
            part1(Control::Mono, 0),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x20, 0x0B, 0x00, 0x45,
                0xF7
            ]
        );
        assert_eq!(
            part1(Control::GlideTime, 100),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x20, 0x0F, 0x06, 0x04,
                0x37, 0xF7
            ]
        );
        assert_eq!(
            part1(Control::GlideTime, 128),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x20, 0x0F, 0x08, 0x00,
                0x39, 0xF7
            ]
        );
    }

    #[test]
    fn writes_offsets_and_sends() {
        let cases = [
            (1, Control::Cutoff, -20, [0x20, 0x11, 0x2C, 0x13]),
            (2, Control::Resonance, 30, [0x21, 0x12, 0x5E, 0x5F]),
            (1, Control::VelocitySens, -63, [0x20, 0x16, 0x01, 0x39]),
            (1, Control::ReverbSend, 40, [0x20, 0x1E, 0x28, 0x0A]),
            (2, Control::VibratoDelay, 63, [0x21, 0x24, 0x7F, 0x2C]),
            (1, Control::Decay, -64, [0x20, 0x21, 0x00, 0x2F]),
        ];
        for (part, control, value, [block, offset, data, checksum]) in cases {
            assert_eq!(
                setting(Scope::Part(part), control, value),
                [
                    0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, block, offset,
                    data, checksum, 0xF7
                ],
                "{control:?} {value}"
            );
        }
    }

    #[test]
    fn writes_the_whole_keyboards_settings() {
        // Addresses from GO:Plus's SETUP_MODEL and SYS_COMMON_MODEL; the
        // levels at the JUNO-DS's performance chorus and reverb, which a
        // GO:KEYS answers to.
        let cases = [
            (
                Control::ReverbSwitch,
                0,
                [0x01, 0x00, 0x00, 0x0E, 0x00, 0x71],
            ),
            (
                Control::ChorusSwitch,
                1,
                [0x01, 0x00, 0x00, 0x0D, 0x01, 0x71],
            ),
            (
                Control::ReverbLevel,
                100,
                [0x10, 0x00, 0x06, 0x01, 0x64, 0x05],
            ),
            (
                Control::ChorusLevel,
                40,
                [0x10, 0x00, 0x04, 0x01, 0x28, 0x43],
            ),
        ];
        for (control, value, [a, b, c, d, data, checksum]) in cases {
            assert_eq!(
                setting(Scope::Keyboard, control, value),
                [
                    0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, a, b, c, d, data, checksum,
                    0xF7
                ],
                "{control:?} {value}"
            );
        }
    }

    #[test]
    fn shifts_a_zones_octave() {
        // goplus: zone 2, octave −1 (64 − 1).
        assert_eq!(
            setting(Scope::Part(2), Control::Octave, -1),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x51, 0x00, 0x3F, 0x60,
                0xF7
            ]
        );
    }

    #[test]
    fn writes_the_tuning() {
        // goplus: coarse +7 on part 1, fine −20 on part 2, bend range 12.
        let cases = [
            (1, Control::CoarseTune, 7, [0x20, 0x09, 0x47, 0x00]),
            (2, Control::FineTune, -20, [0x21, 0x0A, 0x2C, 0x19]),
            (1, Control::BendRange, 12, [0x20, 0x0D, 0x0C, 0x37]),
        ];
        for (part, control, value, [block, offset, data, checksum]) in cases {
            assert_eq!(
                setting(Scope::Part(part), control, value),
                [
                    0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, block, offset,
                    data, checksum, 0xF7
                ]
            );
        }
        // The 12 notes' offsets (just intonation in C), from +25.
        let edits = Edits::from([(Control::Temperament, 1)]);
        assert_eq!(
            settings(Scope::Part(1), &edits),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x20, 0x25, 0x40, 0x4C,
                0x44, 0x50, 0x32, 0x3E, 0x36, 0x42, 0x4E, 0x30, 0x3C, 0x34, 0x35, 0xF7
            ]
        );
    }

    #[test]
    fn reads_and_writes_a_parts_sound() {
        // goplus: RQ1 for part 1's tone 1 (154 bytes) and part 3's mix table;
        // then part 1's common settings (80 bytes) last.
        let read = read_sound(1);
        assert_eq!(read.len(), 6 * 18);
        assert_eq!(
            read[5 * 18..],
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x11, 0x11, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x50, 0x1F, 0xF7
            ]
        );
        assert_eq!(
            read[18..36],
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x11, 0x11, 0x00, 0x20, 0x00, 0x00, 0x00,
                0x01, 0x1A, 0x34, 0xF7
            ]
        );
        assert_eq!(
            read_sound(3)[..18],
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x11, 0x11, 0x40, 0x10, 0x00, 0x00, 0x00,
                0x00, 0x29, 0x76, 0xF7
            ]
        );
        // goplus: DT1s for tone 1's cutoff on part 1, tone 3's index 133
        // (01 05) on part 2.
        assert_eq!(
            sound_bytes(1, &Bytes::from([((1, 0x49), 110)])),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x11, 0x00, 0x20, 0x49, 0x6E, 0x18,
                0xF7
            ]
        );
        assert_eq!(
            sound_bytes(2, &Bytes::from([((3, 133), 64)])),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x11, 0x20, 0x25, 0x05, 0x40, 0x65,
                0xF7
            ]
        );
        // Bytes next to each other go in one message.
        let two = sound_bytes(1, &Bytes::from([((1, 0x6E), 6), ((1, 0x6F), 4)]));
        assert_eq!(
            writes(&two),
            [([0x11, 0x00, 0x20, 0x6E], Vec::from([6, 4]))]
        );

        // What comes back: found in the part's sound, by block and index.
        let reply = dt1([0x11, 0x20, 0x25, 0x05], &[1, 2]);
        let mut noise = Vec::from([0x90, 60, 100]);
        noise.extend(&reply);
        let found = writes(&noise);
        assert_eq!(found, [([0x11, 0x20, 0x25, 0x05], Vec::from([1, 2]))]);
        assert_eq!(in_sound(2, found[0].0), Some((3, 133)));
        assert_eq!(in_sound(1, found[0].0), None);
        assert_eq!(in_sound(1, [0x11, 0x00, 0x10, 0x05]), Some((0, 5)));
        assert_eq!(
            in_sound(1, [0x11, 0x00, 0x00, 0x05]),
            Some((layer::COMMON, 5)),
            "patch common"
        );
        assert_eq!(in_sound(1, [0x11, 0x00, 0x02, 0x00]), None, "MFX");
        let mut bad = reply;
        bad[13] ^= 1;
        assert_eq!(writes(&bad), []);
    }

    #[test]
    fn switches_a_zone_on() {
        assert_eq!(
            dt1(zone_address(2, 0x01), &[1]),
            [
                0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12, 0x10, 0x00, 0x51, 0x01, 0x01, 0x1D,
                0xF7
            ]
        );
    }
}

/// Every address the app writes outside a sound or a kit, against Roland's
/// own table (invariant 32): the name Roland gives it is the setting's.
#[cfg(test)]
mod roland_addresses {
    use super::*;
    use crate::roland::{self, implementation};

    /// Roland's name for what's at `address`, its CC or RPN left off.
    fn named(address: [u8; 4]) -> Option<&'static str> {
        implementation::at(address).and_then(|name| name.split(" (").next())
    }

    /// The name at the start of each message of `bytes`.
    fn names(bytes: &[u8]) -> Vec<&'static str> {
        writes(bytes)
            .into_iter()
            .map(|(address, _)| named(address).unwrap_or("?"))
            .collect()
    }

    /// The names of `count` 4-byte parameters from `start`.
    fn parameters(start: [u8; 4], count: u8) -> Vec<&'static str> {
        (0..count)
            .map(|n| named(at_offset(start, 4 * n)).unwrap_or("?"))
            .collect()
    }

    fn at_offset(start: [u8; 4], plus: u8) -> [u8; 4] {
        seven_bit(linear(start) + u32::from(plus))
    }

    #[test]
    fn each_part_zone_and_keyboard_setting_is_where_roland_names_it() {
        let mut checked = 0;
        for control in Control::every() {
            let scopes: &[Scope] = match control.target() {
                Target::Keyboard(_) => &[Scope::Keyboard],
                Target::Part(_) | Target::Zone(_) => {
                    &[Scope::Part(1), Scope::Part(2), Scope::Part(16)]
                }
                // Checked as a sound's (`layer`), or written whole below.
                Target::Scale
                | Target::Sound(_)
                | Target::Reverb
                | Target::Chorus
                | Target::Effect(_) => continue,
            };
            for &scope in scopes {
                let name = named(address(scope, control));
                assert_eq!(name, roland::part(control), "{control:?} for {scope:?}");
                assert!(name.is_some(), "{control:?}: Roland names it");
                checked += 1;
            }
        }
        assert_eq!(checked, 76);
    }

    #[test]
    fn each_effect_is_written_where_roland_names_its_parts() {
        let chosen = (
            3,
            &[0; mfx::PARAMETERS],
            Sends::default(),
            Controls::default(),
        );
        for (unit, n) in [(Unit::One, "1"), (Unit::Two, "2"), (Unit::Keyboard, "3")] {
            let switch = format!("MFX{n} Switch");
            let source = format!("MFX{n} Source");
            assert_eq!(
                names(&effect(unit, Some(chosen))),
                [
                    switch.as_str(),
                    &source,
                    "MFX Type",
                    "MFX Parameter 1",
                    "MFX Chorus Send Level",
                    "MFX Control 1 Source"
                ],
                "{unit:?}"
            );
            assert_eq!(names(&effect(unit, None)), [switch.as_str()]);
            assert_eq!(names(&effect_source(unit, 2)), [source.as_str()]);
            assert_eq!(names(&effect_thru(unit)), [source.as_str(), "MFX Type"]);
            assert_eq!(
                names(&effect_channel(unit, Some(1))),
                [format!("MFX{n} Control Channel").as_str()]
            );
            // The block's: sends, controls, the 32 parameters 4 bytes each.
            let block = at(EFFECTS[usize::from(unit.index())], 0x00);
            let names = |from: u8, count: u8| -> Vec<&str> {
                (from..from + count)
                    .map(|offset| named(at_offset(block, offset)).unwrap_or("?"))
                    .collect()
            };
            assert_eq!(
                names(0x02, 2),
                ["MFX Chorus Send Level", "MFX Reverb Send Level"]
            );
            assert_eq!(
                names(0x05, 12),
                [
                    "MFX Control 1 Source",
                    "MFX Control 1 Sens",
                    "MFX Control 2 Source",
                    "MFX Control 2 Sens",
                    "MFX Control 3 Source",
                    "MFX Control 3 Sens",
                    "MFX Control 4 Source",
                    "MFX Control 4 Sens",
                    "MFX Control Assign 1",
                    "MFX Control Assign 2",
                    "MFX Control Assign 3",
                    "MFX Control Assign 4",
                ]
            );
            let count = u8::try_from(mfx::PARAMETERS).unwrap();
            let want: Vec<String> = (1..=count).map(|n| format!("MFX Parameter {n}")).collect();
            assert_eq!(parameters(at_offset(block, 0x11), count), want);
        }
    }

    #[test]
    fn the_chorus_reverb_tuning_and_the_rest_are_where_roland_names_them() {
        assert_eq!(
            names(&chorus(1, |_| 0)),
            ["Chorus Type", "Chorus Parameter 1"]
        );
        assert_eq!(
            names(&chorus(0, |_| 0)),
            ["Chorus Type", "Chorus Parameter 1"]
        );
        let want: Vec<String> = (1..=9).map(|n| format!("Chorus Parameter {n}")).collect();
        assert_eq!(parameters(at(CHORUS, 0x04), 9), want);
        assert_eq!(
            names(&reverb(1, 0, 0)),
            ["Reverb Type", "Reverb Parameter 1"]
        );
        let want: Vec<String> = (1..=4).map(|n| format!("Reverb Parameter {n}")).collect();
        assert_eq!(parameters(at(REVERB, 0x03), 4), want);
        assert_eq!(names(&scale(2, [0; 12])), ["Part Scale Tune for C"]);
        let notes = [
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ];
        for (n, note) in (0..).zip(notes) {
            assert_eq!(
                named(at_offset(part_address(16, 0x25), n)),
                Some(format!("Part Scale Tune for {note}").as_str())
            );
        }
        assert_eq!(
            names(&zone(16, Zone::FULL)),
            ["Zone Octave Shift", "Keyboard Range Lower"]
        );
        assert_eq!(named(zone_address(16, 0x0D)), Some("Keyboard Range Upper"));
        let catalogue = catalogue::Catalogue::builtin();
        assert_eq!(
            names(&part_patch(16, &catalogue.patches()[0])),
            ["Patch Bank Select MSB"]
        );
        let patch: Vec<_> = (5..=6).map(|n| named(part_address(16, n))).collect();
        assert_eq!(
            patch,
            [Some("Patch Bank Select LSB"), Some("Patch Program Number")]
        );
        assert_eq!(names(&shared_sources(Some(1), Some(2))), ["Chorus Source"]);
        assert_eq!(named(at(EFFECT_SOURCES, 0x34)), Some("Reverb Source"));
        assert_eq!(names(&patch_remain()), ["Patch Remain"]);
        assert_eq!(names(&solo(Some(1))), ["Solo Part Select"]);
        let preferences: Vec<_> = PREFERENCES
            .iter()
            .map(|&(address, _)| named(address))
            .collect();
        assert_eq!(
            preferences,
            [Some("Master Tune"), Some("Keyboard Velocity")]
        );
    }
}
