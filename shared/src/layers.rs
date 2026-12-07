//! The Layers editor: each part's sound as read from the keyboard, the
//! changes made to it, soloing a layer, and choosing waves.
//!
//! What each setting is lives in [`crate::layer`]; this is what the app does
//! with them. Changes belong to the sound: picking another one forgets them,
//! as the keyboard does.

#![allow(
    clippy::wildcard_imports,
    reason = "one module, its parts in files: each sees the others as its own"
)]

use alloc::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    format,
    string::String,
    vec::Vec,
};

use catalogue::{Patch, Wave};
use facet::Facet;
use serde::{Deserialize, Serialize};

use crate::{
    app::Model,
    browse, go_keys,
    layer::{
        self, Bytes, COMMON, LAYERS, LayerControl, Place, ROUTE_COUNT, ROUTE_TARGETS, RoutePart,
        Section, Sound,
    },
    parts,
};

mod edit;
mod reads;
mod waves;

pub use edit::*;
pub use reads::*;
pub use waves::*;

/// Where a tone's chorus send (to the MFX) is.
const CHORUS_SEND: u8 = 0x0D;

/// The Edit panel's tabs.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum Tab {
    /// The part's settings, kept with it when its sound changes.
    #[default]
    Part,
    /// The sound's layers, a part of one at a time as the sound flows,
    /// and where they meet: the mix and the red pad.
    Layers,
    /// What's changed of both, each to put back on its own.
    Changed,
}

/// A part's sound in the editor.
#[derive(Clone, Debug, Default)]
pub struct Layers {
    /// As read from the keyboard, once all of it has come back.
    read: Option<Sound>,
    /// Coming back: what has so far, and which blocks are whole.
    incoming: Sound,
    /// By block: the tone mix table, the tones, the common settings.
    received: [bool; layer::COMMON as usize + 1],
    /// Asked for from this keyboard part, not all back yet.
    reading: Option<u8>,
    /// Which read it asked for ([`Reads`]): a reply to any other is
    /// another sound's.
    read_id: u32,
    /// Bytes changed: each one's value, and what it was.
    pub(crate) edits: BTreeMap<Place, (u8, u8)>,
    /// Some change holds only part of a value ([`Self::restore`]), until
    /// the sound is read and it's made whole.
    partial: bool,
    /// Times read again, a reply lost.
    tries: u8,
    /// Read again [`RETRIES`] times and still a reply lost: not asked again
    /// until it's picked again, shown again or a keyboard connects.
    failed: bool,
}

/// How many times a read is asked again, a reply lost, before it fails:
/// on a busy link, more would only lose more.
pub const RETRIES: u8 = 2;

impl Layers {
    /// A byte as it is now: changed, or as read.
    pub(crate) fn byte(&self, place: Place) -> Option<u8> {
        self.edits
            .get(&place)
            .map(|&(value, _)| value)
            .or_else(|| self.read.as_ref()?.get(place))
    }

    /// A byte as it is now, or 0 if it isn't known yet.
    pub(crate) fn byte_or_zero(&self, place: Place) -> u8 {
        self.byte(place).unwrap_or_default()
    }

    /// The sound as it is now, a byte at a time (0 where unknown): what
    /// settings are read from.
    pub(crate) fn sound(&self) -> impl Fn(Place) -> u8 + Copy + '_ {
        move |place| self.byte_or_zero(place)
    }

    /// Read from the keyboard: there's something to edit.
    pub(crate) const fn ready(&self) -> bool {
        self.read.is_some()
    }

    /// The changed bytes, to write after the sound: each value whole. A
    /// part of one (from settings saved before values were kept whole) the
    /// keyboard would ignore: it waits for the sound's read to be made
    /// whole ([`Self::partial`]).
    pub(crate) fn bytes(&self) -> Bytes {
        self.edits
            .iter()
            .filter(|&(&place, _)| !self.partial || self.is_whole(place))
            .map(|(&place, &(value, _))| (place, value))
            .collect()
    }

    /// Changes kept from before (settings saved): some may hold part of a
    /// value, from a build before values were kept whole.
    /// Not those the Part tab now sets (analog feel, stretch tuning, legato
    /// retrigger, the glide's): kept as layer edits by older builds, they'd
    /// be written over the part's.
    pub(crate) fn restore(&mut self, mut edits: BTreeMap<Place, (u8, u8)>) {
        for place in crate::part::Control::sound_places() {
            edits.remove(&place);
        }
        self.edits = edits;
        self.partial = self.edits.keys().any(|&place| !self.is_whole(place));
    }

    /// Whether every byte of `place`'s value is among the changes.
    fn is_whole(&self, place: Place) -> bool {
        layer::whole_value(place).all(|place| self.edits.contains_key(&place))
    }

    /// Some change holds only part of a value: the sound must be read to
    /// make it whole. Known when changes are restored, until healed.
    pub(crate) const fn partial(&self) -> bool {
        self.partial
    }

    /// Its read failed ([`RETRIES`]).
    pub(crate) const fn failed(&self) -> bool {
        self.failed
    }

    /// These bytes, each with the rest of its value as it is now: the
    /// keyboard takes a value of several bytes only whole.
    fn whole(&self, bytes: &[(Place, u8)]) -> Bytes {
        bytes
            .iter()
            .flat_map(|&(place, _)| layer::whole_value(place))
            .filter_map(|place| Some((place, self.byte(place)?)))
            .chain(bytes.iter().copied())
            .collect()
    }

    /// The layers (1–4) whose chorus send isn't changed here: those a
    /// part's chorus opens.
    pub(crate) fn chorus_unset(&self) -> Vec<u8> {
        (1..=LAYERS)
            .filter(|&tone| !self.edits.contains_key(&(tone, CHORUS_SEND)))
            .collect()
    }

    /// Those layers opened to the chorus on the keyboard: so they read,
    /// until the sound is read again.
    pub(crate) fn chorus_opened(&mut self) {
        let unset = self.chorus_unset();
        if let Some(read) = &mut self.read {
            for tone in unset {
                read.tones[usize::from(tone - 1)][usize::from(CHORUS_SEND)] = 127;
            }
        }
    }

    /// A new sound: nothing read, nothing changed. Replies still to come
    /// answer a read it no longer waits for.
    pub(crate) fn forget(&mut self) {
        *self = Self::default();
    }

    /// Bytes of values of several bytes that a change (from settings saved
    /// before they were kept whole) holds only part of, now the sound is
    /// read: the rest as the sound has them, kept and to be written.
    fn heal(&mut self) -> Bytes {
        let Some(read) = &self.read else {
            return Bytes::new();
        };
        let missing: Vec<(Place, u8)> = self
            .edits
            .keys()
            .flat_map(|&place| layer::whole_value(place))
            .filter(|place| !self.edits.contains_key(place))
            .filter_map(|place| Some((place, read.get(place)?)))
            .collect();
        for &(place, byte) in &missing {
            self.edits.insert(place, (byte, byte));
        }
        self.partial = false;
        // Each such value whole, as changed.
        self.whole(&missing)
    }

    /// Changes these bytes, remembering what each was. A value back at what
    /// it was is no longer a change. A value of several bytes is kept
    /// whole while any of its bytes is changed, so it's written whole.
    fn change(&mut self, bytes: &[(Place, u8)]) {
        for &(place, value) in bytes {
            let Some(was) = self.was(place) else { continue };
            self.edits.insert(place, (value, was));
        }
        // Each value touched, by where it starts.
        let touched: BTreeSet<Place> = bytes
            .iter()
            .map(|&(place, _)| layer::whole_start(place).0)
            .collect();
        for first in touched {
            let changed = layer::whole_value(first)
                .any(|place| self.edits.get(&place).is_some_and(|&(now, was)| now != was));
            for place in layer::whole_value(first) {
                if changed {
                    if let Some(was) = self.was(place) {
                        self.edits.entry(place).or_insert((was, was));
                    }
                } else {
                    self.edits.remove(&place);
                }
            }
        }
    }

    /// A route given CC 1 as its source that's no longer used for anything
    /// changed (a target or amount, or a layer's switch turned on): its
    /// source back as it was, and the switches turned off when it was
    /// given it.
    fn stale_routes(&self) -> Vec<(Place, u8)> {
        let changed = |place: Place| {
            self.edits
                .get(&place)
                .filter(|&&(now, was)| now != was)
                .copied()
        };
        (0..ROUTE_COUNT)
            .filter_map(|route| {
                let source = layer::route_source(route);
                let (now, was) = changed(source)?;
                // Only CC 1, given for the red pad: a source set for a
                // route of the sound's own stays.
                if now != layer::CC1_SOURCE {
                    return None;
                }
                let used = layer::route_places(route).any(|place| {
                    changed(place).is_some_and(|(now, _)| place.0 == COMMON || now != 0)
                });
                (!used).then(|| {
                    core::iter::once((source, was)).chain(
                        layer::route_places(route)
                            .filter_map(|place| Some((place, changed(place)?.1))),
                    )
                })
            })
            .flatten()
            .collect()
    }

    /// The TMT Control Switch as the routes need it: on while one moves
    /// "Layer switch", else as the sound had it. Nothing if it's that.
    fn layer_switching(&self) -> Vec<(Place, u8)> {
        let place = layer::TMT_CONTROL;
        let want = if layer::switches_layers(self.sound()) {
            1
        } else {
            self.was(place).unwrap_or_default()
        };
        (self.sound()(place) != want)
            .then_some((place, want))
            .into_iter()
            .collect()
    }

    /// What a byte was before any change.
    pub(crate) fn was(&self, place: Place) -> Option<u8> {
        self.edits
            .get(&place)
            .map(|&(_, was)| was)
            .or_else(|| self.read.as_ref()?.get(place))
    }

    /// What these bytes were before any change.
    fn originals(&self, places: impl IntoIterator<Item = Place>) -> Vec<(Place, u8)> {
        places
            .into_iter()
            .filter_map(|place| Some((place, self.edits.get(&place)?.1)))
            .collect()
    }

    /// Part of the sound came back. True once all of it has.
    fn receive(&mut self, block: u8, index: usize, data: &[u8]) -> bool {
        self.incoming.fill(block, index, data);
        if index + data.len() >= layer::block_size(block) {
            self.received[usize::from(block)] = true;
        }
        if self.received.iter().all(|&whole| whole) {
            self.read = Some(core::mem::take(&mut self.incoming));
            self.received = Default::default();
            self.reading = None;
            self.tries = 0;
            return true;
        }
        false
    }
}

/// A layer copied, to paste onto another (of this sound or another one).
#[derive(Clone, Debug)]
pub struct Copied {
    /// Its tone, as it was when copied.
    tone: [u8; layer::TONE_SIZE],
    /// Its layer, from 0.
    pub(crate) layer: u8,
    /// Its sound's name, if it had one.
    pub(crate) sound: Option<String>,
}

/// The part being edited's sound.
fn current(model: &Model) -> &Layers {
    &model.edited().layers
}

/// The part being edited's sound, to change.
fn current_mut(model: &mut Model) -> &mut Layers {
    &mut model.edited_mut().layers
}

/// The part being edited plays a drum kit, which has no layers.
pub fn drums(model: &Model) -> bool {
    model.sound(model.editing()).is_some_and(Patch::kit)
}

/// The part being edited's kit is shown: in the Layers tab or the Sound
/// window.
pub fn kit_shown(model: &Model) -> bool {
    drums(model) && showing(model)
}

/// The part being edited's sound is shown: in the Layers tab or the Sound
/// window.
pub const fn showing(model: &Model) -> bool {
    model.editor_window || (model.editor && matches!(model.tab, Tab::Layers))
}
