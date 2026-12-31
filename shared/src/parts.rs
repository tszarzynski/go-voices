//! The parts the keyboard plays: up to seven whole sounds, each on its own
//! keys (Loop Mix takes part 8 on). Keys that two parts share play both (a layer); parts side by side
//! split the keyboard. Each part's keys are set on their own.
//!
//! Part `i` (from 0) is the keyboard's part `i + 1`. Notes still sounding
//! keep their sound when it gets a new one: the keyboard's Patch Remain,
//! which the app switches on (heard, 5 December 2026).

use alloc::vec::Vec;
use core::ops::RangeInclusive;

use crate::{
    app::{DEFAULT_SOUND, Model},
    go_keys::{self, Zone},
    kit::Kit,
    layers::Layers,
    part::{Control, Edits, Scope},
};

/// The most parts the app plays: parts 1–7, the run Loop Mix leaves free
/// (it takes parts 8, 9 and 11–16).
pub const MOST: usize = 7;

/// The parts the app switches off when it doesn't play them: its own
/// seven, and part 8, which an earlier version took turns with (seamless
/// switching) and a keyboard may still have on.
const USED: RangeInclusive<u8> = 1..=8;

/// One part: its sound, keys, settings and layers.
#[derive(Clone, Debug)]
pub struct Part {
    /// The sound picked, by patch id.
    pub sound: Option<usize>,
    /// Its lowest key, as a MIDI note: 0 at the keyboard's end, every key
    /// past it too.
    pub low: u8,
    /// Its highest key: 127 at the keyboard's end.
    pub high: u8,
    /// Its changed settings.
    pub edits: Edits,
    /// Its sound in the Layers tab.
    pub layers: Layers,
    /// Its drum kit, when its sound is one.
    pub kit: Kit,
    /// Silenced: its level is 0 on the keyboard, whatever its setting.
    /// Kept between launches and in presets, as its other settings are.
    pub muted: bool,
    /// The only part heard: every other is silent while it's soloed. One
    /// at most; not kept between launches or in presets.
    pub soloed: bool,
    /// Played only by MIDI on its channel, not by the keys: its zone over
    /// note 0 alone (a zone filters only the keys). Its keys are kept for
    /// when the keys play it again. Kept, as muted is.
    pub midi_only: bool,
}

impl Part {
    /// A part playing `sound` on every key.
    pub fn new(sound: Option<usize>) -> Self {
        Self {
            sound,
            low: 0,
            high: 127,
            edits: Edits::new(),
            layers: Layers::default(),
            kit: Kit::default(),
            muted: false,
            soloed: false,
            midi_only: false,
        }
    }

    /// Silent on the keyboard: muted, and not soloed (a solo plays it).
    pub const fn silent(&self) -> bool {
        self.muted && !self.soloed
    }

    /// Its octave shift.
    pub fn octave(&self) -> i8 {
        self.edits
            .get(&Control::Octave)
            .and_then(|&shift| i8::try_from(shift).ok())
            .unwrap_or_default()
    }

    /// Its zone: on, its keys and its octave shift. Off the keys (played
    /// only from MIDI), on over note 0 alone, which no key reaches:
    /// switched off, the keys may play part 1 anyway (heard, 4 December
    /// 2026).
    fn zone(&self, keys: bool) -> Zone {
        let (low, high) = if keys { (self.low, self.high) } else { (0, 0) };
        Zone {
            on: true,
            low,
            high,
            octave: self.octave(),
        }
    }
}

/// The keyboard part that part `index` is: 1 for the first.
pub fn number(index: usize) -> u8 {
    u8::try_from(index + 1).unwrap_or(1)
}

/// Part `index`'s settings, for defaults.
pub fn scope(index: usize) -> Scope {
    Scope::Part(number(index))
}

/// Whether `AddPart` can add one: there's room for another.
pub const fn can_add(model: &Model) -> bool {
    model.parts.len() < MOST
}

/// Adds a part on every key, layered over the others, which stay as they
/// are: a fresh start, [`DEFAULT_SOUND`] with nothing changed, as New's
/// (31 Dec 2026, "A fresh start", D-84); Duplicate copies a part. Edited next.
/// False if there's no room for one.
pub fn add(model: &mut Model) -> bool {
    if !can_add(model) {
        return false;
    }
    let (msb, lsb, pc) = DEFAULT_SOUND;
    let sound = model.catalogue.id(msb, lsb, pc);
    model.parts.push(Part::new(sound));
    model.editing = model.parts.len() - 1;
    true
}

/// Adds a copy of part `index` after the others: its sound, settings,
/// layers and kit, on its keys (MIDI only, if it is), heard. It's then the part edited. False
/// with no room, or no such part.
pub fn duplicate(model: &mut Model, index: usize) -> bool {
    if !can_add(model) || index >= model.parts.len() {
        return false;
    }
    copy(model, index);
    true
}

/// Part `index` copied after the others, heard, and edited next.
fn copy(model: &mut Model, index: usize) -> &mut Part {
    let at = model.parts.len();
    let own = placed(model, index);
    let mut new = model.parts[index].clone();
    new.muted = false;
    new.soloed = false;
    model.parts.push(new);
    keep_placed(model, at, own);
    model.editing = at;
    &mut model.parts[at]
}

/// Takes part `index` away, with its Looper track. A neighbour it touched
/// takes over its keys; the parts after it move down one, their tracks
/// with them, and are written again. False if it's the only one.
pub fn remove(model: &mut Model, index: usize) -> bool {
    if model.parts.len() <= 1 || index >= model.parts.len() {
        return false;
    }
    // Each part's own as they are, not its new place's defaults.
    let mut own: Vec<[i16; PLACED.len()]> = (0..model.parts.len())
        .map(|part| placed(model, part))
        .collect();
    own.remove(index);
    let gone = model.parts.remove(index);
    // Its track and loops go too; the tracks after move down with their
    // parts, what they let go sent as the change is.
    model.looper.remove_track(index, 0, &mut model.loop_out);
    let below = model
        .parts
        .iter_mut()
        .find(|part| u16::from(part.high) + 1 == u16::from(gone.low));
    if let Some(part) = below {
        part.high = gone.high;
    } else if let Some(part) = model
        .parts
        .iter_mut()
        .find(|part| u16::from(part.low) == u16::from(gone.high) + 1)
    {
        part.low = gone.low;
    }
    // The same part edited as before, now a place lower if it came after.
    let editing = model.editing;
    model.editing = if editing > index {
        editing - 1
    } else {
        model.part_index(editing)
    };
    for (part, own) in own.into_iter().enumerate() {
        keep_placed(model, part, own);
    }
    keep_keys(model);
    true
}

/// Whether part `index` can be played only from MIDI: another part is
/// played from the keys.
pub fn can_midi_only(model: &Model, index: usize) -> bool {
    model
        .parts
        .iter()
        .enumerate()
        .any(|(at, part)| at != index && !part.midi_only)
}

/// Plays part `index` only from MIDI, or from the keys again. False if
/// it's the last part the keys play: they'd play part 1 anyway.
pub fn toggle_midi_only(model: &mut Model, index: usize) -> bool {
    let Some(part) = model.parts.get(index) else {
        return false;
    };
    if !part.midi_only && !can_midi_only(model, index) {
        return false;
    }
    model.parts[index].midi_only = !model.parts[index].midi_only;
    true
}

/// The keys play a part: the one edited, if none did (one taken away, or
/// kept so).
pub fn keep_keys(model: &mut Model) {
    if model.parts.iter().all(|part| part.midi_only) {
        let editing = model.editing();
        model.parts[editing].midi_only = false;
    }
}

/// The settings whose default depends on a part's place: the effect it
/// goes through, and its reverb send (as the keyboard's own parts have
/// them).
const PLACED: [Control; 2] = [Control::Effect, Control::ReverbSend];

/// Part `index`'s [`PLACED`] settings as they are.
fn placed(model: &Model, index: usize) -> [i16; PLACED.len()] {
    PLACED.map(|control| model.part_value(index, control))
}

/// Part `index` with its [`PLACED`] settings as `own`, wherever it now is:
/// a part that moves or is copied keeps them, each a change unless it's
/// its new place's default. So a setup has one form: no change equals its
/// part's default.
fn keep_placed(model: &mut Model, index: usize, own: [i16; PLACED.len()]) {
    let scope = scope(index);
    let edits = &mut model.parts[index].edits;
    for (control, value) in PLACED.into_iter().zip(own) {
        if value == control.default(scope) {
            edits.remove(&control);
        } else {
            edits.insert(control, value);
        }
    }
}

/// Sets part `index`'s keys, on its own: other parts stay where they are,
/// so parts can overlap (layered there) or leave keys unplayed. At the
/// keyboard's ends they take in every key past them.
pub fn set_keys(model: &mut Model, index: usize, low: u8, high: u8) -> bool {
    let Some(part) = model.parts.get_mut(index) else {
        return false;
    };
    let (low, high) = go_keys::to_ends(low.min(127), high.min(127));
    let keys = (low.min(high), high.max(low));
    let changed = keys != (part.low, part.high);
    (part.low, part.high) = keys;
    changed
}

/// Which keys each part plays: none for a part played only from MIDI.
/// While a Looper track is armed for the keys, they play its part alone,
/// to be heard and recorded on its own; MIDI-only is as set, for after.
pub fn zones(model: &Model) -> Vec<u8> {
    let keys = on_keys(model);
    model
        .parts
        .iter()
        .enumerate()
        .flat_map(|(index, part)| go_keys::zone(number(index), part.zone(keys[index])))
        .collect()
}

/// Whether the keys play each part: not one played only from MIDI; while
/// a Looper track is armed for the keys, its part alone.
pub fn on_keys(model: &Model) -> Vec<bool> {
    let armed = armed_for_keys(model);
    (0..model.parts.len())
        .map(|index| {
            if armed.is_empty() {
                !model.parts[index].midi_only
            } else {
                armed.contains(&index)
            }
        })
        .collect()
}

/// The parts whose Looper track is armed to record the keys: the keys
/// play those alone while there are any.
pub fn armed_for_keys(model: &Model) -> Vec<usize> {
    let looper = &model.looper;
    (0..model.parts.len())
        .filter(|&index| looper.armed(index) && looper.records_keys(index))
        .collect()
}

/// Every part of [`USED`] that no part plays on, switched off: after parts
/// move, or when a keyboard connects. The app's own are silenced too
/// (level 0): a zone only keeps the keys from a part, and MIDI on its
/// channel would still play the sound a preset left there. One played
/// again is written whole, its level with it. Part 8 is Loop Mix's: only
/// its keys go.
pub fn others_off(model: &Model) -> Vec<u8> {
    let playing = model.parts.len();
    USED.filter(|&part| usize::from(part) > playing)
        .flat_map(|part| {
            let mut bytes = go_keys::zone(part, Zone::OFF);
            if usize::from(part) <= MOST {
                bytes.extend(go_keys::setting(Scope::Part(part), Control::Level, 0));
            }
            bytes
        })
        .collect()
}
