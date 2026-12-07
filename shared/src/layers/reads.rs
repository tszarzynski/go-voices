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
    /// A kit's read asked more of: to check, a while on, that some came
    /// (its read, and how many replies it had then).
    check: Option<(u32, u32)>,
}

/// A reply still to come for a read.
#[derive(Clone, Copy, Debug)]
struct Owed {
    /// The keyboard part it was asked from.
    part: u8,
    /// The block it answers: of a sound, or of a kit.
    block: u8,
    /// A kit's block, not a sound's.
    kit: bool,
    /// The read it answers: taken only by a part still waiting for it.
    read: u32,
}

impl Owed {
    /// Where an address is in what it was asked for: its block and index,
    /// if it's this block.
    fn place(self, address: [u8; 4]) -> Option<(u8, usize)> {
        let place = if self.kit {
            go_keys::in_kit(self.part, address)
        } else {
            go_keys::in_sound(self.part, address)
        };
        place.filter(|&(block, _)| block == self.block)
    }

    /// The size of its block.
    const fn size(self) -> usize {
        if self.kit {
            crate::kit::block_size(self.block)
        } else {
            layer::block_size(self.block)
        }
    }
}

/// Asks for sounds to be read: the part being edited's (or its kit), if
/// the Layers tab shows it; and any part's whose changes hold part of a
/// value, to make them whole. Each once, unless read or being read.
pub fn reads(model: &mut Model) -> Vec<u8> {
    // Stepping through sounds: read once it stops.
    if model.midi.connected().next().is_none() || model.sound_pace.stepping {
        return Vec::new();
    }
    let editing = model.editing();
    let shown = showing(model) && !drums(model);
    let kit = kit_shown(model);
    let mut bytes = Vec::new();
    for index in 0..model.parts.len() {
        if kit && index == editing {
            bytes.extend(read_kit(model, index));
        } else if (shown && index == editing) || model.parts[index].layers.partial() {
            bytes.extend(read(model, index));
        }
    }
    bytes
}

/// Asks for part `index`'s kit, unless it's read or being read from the
/// part it plays on now: a few blocks at a time, the key shown first.
fn read_kit(model: &mut Model, index: usize) -> Vec<u8> {
    let part = parts::number(index);
    let shown = model.key;
    let kit = &mut model.parts[index].kit;
    if kit.ready() || kit.reading == Some(part) || kit.failed {
        return Vec::new();
    }
    model.reads.last += 1;
    let read = model.reads.last;
    kit.ask(part, read, shown);
    ask_more(model, index)
}

/// Asks for the next blocks of part `index`'s kit, as many as may be out.
fn ask_more(model: &mut Model, index: usize) -> Vec<u8> {
    let kit = &mut model.parts[index].kit;
    let Some(part) = kit.reading else {
        return Vec::new();
    };
    let read = kit.read_id;
    let blocks = kit.next_blocks();
    if !blocks.is_empty() {
        model.reads.check = Some((read, kit.heard));
    }
    for link in model.midi.connected() {
        model
            .reads
            .owed
            .entry(link.into())
            .or_default()
            .extend(blocks.iter().map(|&block| Owed {
                part,
                block,
                kit: true,
                read,
            }));
    }
    blocks
        .into_iter()
        .flat_map(|block| go_keys::read_kit_block(part, block))
        .collect()
}

/// A check to make of a kit's read, a while on, if more was asked of it:
/// its read and how many replies it had.
pub const fn take_kit_check(model: &mut Model) -> Option<(u32, u32)> {
    model.reads.check.take()
}

/// A while after kit read `read` was asked more of, with `heard` replies:
/// if none has come since and blocks are still out, their replies are
/// lost (the last ones, with no later reply to tell). Those blocks are
/// asked for again.
pub fn kit_check(model: &mut Model, read: u32, heard: u32) -> Vec<u8> {
    let Some(index) = model.parts.iter().position(|part| {
        let kit = &part.kit;
        kit.read_id == read && kit.reading.is_some() && kit.heard == heard && kit.waiting()
    }) else {
        return Vec::new();
    };
    let mut lost = Vec::new();
    for owed in model.reads.owed.values_mut() {
        owed.retain(|each| {
            let ours = each.kit && each.read == read;
            if ours {
                lost.push(each.block);
            }
            !ours
        });
    }
    let kit = &mut model.parts[index].kit;
    for block in lost.into_iter().rev() {
        kit.lost(block);
    }
    ask_more(model, index)
}

/// The part whose kit is being read by `read` from keyboard part `part`.
fn reading_kit(parts: &[Part], part: u8, read: u32) -> Option<usize> {
    parts
        .iter()
        .position(|each| each.kit.read_id == read && each.kit.reading == Some(part))
}

/// Asks for part `index`'s sound, unless it's read or being read from the
/// part it plays on now.
pub(super) fn read(model: &mut Model, index: usize) -> Vec<u8> {
    let part = parts::number(index);
    let layers = &mut model.parts[index].layers;
    if layers.ready() || layers.reading == Some(part) || layers.failed {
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
            .extend(go_keys::sound_blocks().map(|block| Owed {
                part,
                block,
                kit: false,
                read,
            }));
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
    // Parts whose sound's read lost a reply: asked again once these are
    // taken.
    let mut again: Vec<usize> = Vec::new();
    // Parts whose kit has blocks to ask for: a reply came, or one was lost.
    let mut more: Vec<usize> = Vec::new();
    if let Some(owed) = model.reads.owed.get_mut(link) {
        for (address, data) in go_keys::writes(bytes) {
            let Some((asked, (block, index), unanswered)) = answer(owed, address, data.len())
            else {
                continue;
            };
            for lost in unanswered.iter().filter(|lost| lost.kit) {
                // A kit's lost block, asked for again alone.
                if let Some(at) = reading_kit(&model.parts, lost.part, lost.read) {
                    model.parts[at].kit.lost(lost.block);
                    more.push(at);
                }
            }
            for index in waiting(&model.parts, unanswered) {
                if !again.contains(&index) {
                    again.push(index);
                }
            }
            if asked.kit {
                if let Some(at) = reading_kit(&model.parts, asked.part, asked.read) {
                    // A key back is shown as it comes, and the next asked for.
                    if model.parts[at].kit.receive(block, index, &data) {
                        more.push(at);
                    }
                    whole = true;
                }
                continue;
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
        let layers = &mut model.parts[index].layers;
        layers.reading = None;
        // A busy link: asking again would only lose more.
        if layers.tries >= RETRIES {
            layers.failed = true;
            continue;
        }
        layers.tries += 1;
        asks.extend(read(model, index));
    }
    more.sort_unstable();
    more.dedup();
    for index in more {
        asks.extend(ask_more(model, index));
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
    let (at, (block, index)) = owed
        .iter()
        .enumerate()
        .find_map(|(at, owed)| owed.place(address).map(|place| (at, place)))?;
    let asked = owed[at];
    let unanswered = owed.drain(..at).collect();
    if index + len >= asked.size() {
        owed.pop_front();
    }
    Some((asked, (block, index), unanswered))
}

/// The parts whose sound's read still waits for a block one of these lost
/// replies was to bring: it can't finish now, so it's asked again. (A
/// kit's lost blocks are asked for again alone.)
fn waiting(parts: &[Part], lost: Vec<Owed>) -> impl Iterator<Item = usize> + '_ {
    lost.into_iter()
        .filter(|lost| !lost.kit)
        .filter_map(|lost| {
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
    /// A sound is now whole, or a kit's key came back: something to show.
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
    let part = model.edited_mut();
    // A read given up on is tried afresh.
    part.layers.failed = false;
    part.layers.tries = 0;
    part.kit.retry();
    let read = if !part.layers.ready() && part.layers.reading.is_some() {
        part.layers.reading = None;
        part.layers.read_id
    } else if !part.kit.ready() && part.kit.reading.is_some() {
        part.kit.reading = None;
        part.kit.read_id
    } else {
        return;
    };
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
        part.layers.failed = false;
        part.layers.tries = 0;
        part.kit.reading = None;
        part.kit.retry();
    }
}
