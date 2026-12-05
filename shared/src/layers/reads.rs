//! Reading sounds from the keyboard: the reads asked, their replies matched per link, and asking again.

use super::*;
use crate::parts::Part;

/// Every read asked of the keyboard, by link (a keyboard may be
/// connected over Bluetooth and USB at once, answering each): each link
/// answers in the order asked, whichever part asked.
#[derive(Clone, Debug, Default)]
pub struct Reads {
    /// The replies still to come over each link, in order: each read's
    /// keyboard part and blocks.
    owed: BTreeMap<String, VecDeque<Owed>>,
    /// The last read asked for.
    last: u32,
}

/// A reply still to come for a read.
#[derive(Clone, Copy, Debug)]
struct Owed {
    /// The keyboard part it was asked from.
    part: u8,
    /// The block it answers.
    block: u8,
    /// The read it answers: taken only by a part still waiting for it.
    read: u32,
}

/// Asks for sounds to be read: the part being edited's, if the Sound or
/// Layers tab shows it; and any part's whose changes hold part of a value,
/// to make them whole. Each once, unless read or being read.
pub fn reads(model: &mut Model) -> Vec<u8> {
    if model.midi.connected().next().is_none() {
        return Vec::new();
    }
    let editing = model.editing();
    let shown = showing(model) && !drums(model);
    let mut bytes = Vec::new();
    for index in 0..model.parts.len() {
        if (shown && index == editing) || model.parts[index].layers.partial() {
            bytes.extend(read(model, index));
        }
    }
    bytes
}

/// Asks for part `index`'s sound, unless it's read or being read from the
/// part it plays on now.
pub(super) fn read(model: &mut Model, index: usize) -> Vec<u8> {
    let part = parts::number(index);
    let layers = &mut model.parts[index].layers;
    if layers.ready() || layers.reading == Some(part) {
        return Vec::new();
    }
    model.reads.last += 1;
    let read = model.reads.last;
    layers.reading = Some(part);
    layers.read_id = read;
    layers.received = Default::default();
    for link in model.midi.connected() {
        model
            .reads
            .owed
            .entry(link.into())
            .or_default()
            .extend(go_keys::sound_blocks().map(|block| Owed { part, block, read }));
    }
    go_keys::read_sound(part)
}

/// Takes what a keyboard sent: the replies to the reads asked for, each
/// matched to its request in order (one reply a block, maybe in several
/// messages), and taken only by the part still waiting for that read: a
/// late reply for a sound since replaced, or a part since removed, isn't
/// taken as another's.
pub fn receive(model: &mut Model, link: &str, bytes: &[u8]) -> Received {
    let mut whole = false;
    let mut writes = Vec::new();
    // Parts whose read lost a reply: asked again once these are taken.
    let mut again: Vec<usize> = Vec::new();
    if let Some(owed) = model.reads.owed.get_mut(link) {
        for (address, data) in go_keys::writes(bytes) {
            let Some((asked, (block, index), unanswered)) = answer(owed, address, data.len())
            else {
                continue;
            };
            for index in waiting(&model.parts, unanswered) {
                if !again.contains(&index) {
                    again.push(index);
                }
            }
            let Some(layers) = model
                .parts
                .iter_mut()
                .map(|part| &mut part.layers)
                .find(|layers| layers.read_id == asked.read && layers.reading == Some(asked.part))
            else {
                continue;
            };
            if layers.receive(block, index, &data) {
                whole = true;
                let healed = layers.heal();
                if !healed.is_empty() {
                    writes.extend(go_keys::sound_bytes(asked.part, &healed));
                }
            }
        }
    }
    let mut asks = Vec::new();
    for index in again {
        model.parts[index].layers.reading = None;
        asks.extend(read(model, index));
    }
    Received {
        whole,
        healed: writes,
        asks,
    }
}

/// The read a reply of `len` bytes at `address` answers, among those
/// still owed over its link, and where in the sound it goes: taken off
/// with any before it, which went unanswered (returned too). A reply
/// that ends its block is the last its read gets of it.
fn answer(
    owed: &mut VecDeque<Owed>,
    address: [u8; 4],
    len: usize,
) -> Option<(Owed, (u8, usize), Vec<Owed>)> {
    let (at, (block, index)) = owed.iter().enumerate().find_map(|(at, owed)| {
        go_keys::in_sound(owed.part, address)
            .filter(|&(block, _)| block == owed.block)
            .map(|place| (at, place))
    })?;
    let asked = owed[at];
    let unanswered = owed.drain(..at).collect();
    if index + len >= layer::block_size(block) {
        owed.pop_front();
    }
    Some((asked, (block, index), unanswered))
}

/// The parts whose read still waits for a block one of these lost replies
/// was to bring: it can't finish now, so it's asked again.
fn waiting(parts: &[Part], lost: Vec<Owed>) -> impl Iterator<Item = usize> + '_ {
    lost.into_iter().filter_map(|lost| {
        parts.iter().position(|part| {
            let layers = &part.layers;
            layers.read_id == lost.read
                && layers.reading == Some(lost.part)
                && !layers.received[usize::from(lost.block)]
        })
    })
}

/// What replies did.
pub struct Received {
    /// A sound is now whole.
    pub whole: bool,
    /// With it, bytes of older saved changes made whole: changes, to keep
    /// and write.
    pub healed: Vec<u8>,
    /// Reads asked again, a reply lost: to send, nothing changed.
    pub asks: Vec<u8>,
}

/// The part being edited's read, if it hasn't finished, asked again on
/// coming back to it: the keyboard may have dropped the request, and its
/// replies would never come. Its requests still waiting are dropped, so
/// the new read's replies aren't taken as theirs.
pub fn ask_again(model: &mut Model) {
    let layers = &mut model.edited_mut().layers;
    if layers.ready() || layers.reading.is_none() {
        return;
    }
    layers.reading = None;
    let read = layers.read_id;
    for owed in model.reads.owed.values_mut() {
        owed.retain(|owed| owed.read != read);
    }
}

/// Forgets what was asked for, so it's asked again: the keyboard went, or
/// a new one came.
pub fn forget_reads(model: &mut Model) {
    model.reads.owed.clear();
    for part in &mut model.parts {
        part.layers.reading = None;
    }
}
