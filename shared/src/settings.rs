//! What the app keeps between launches, and the effects that keep it.
//!
//! | operation        | kind    | output             |
//! |------------------|---------|--------------------|
//! | [`LoadSettings`] | request | [`StoredSettings`] |
//! | [`SaveSettings`] | notify  |                    |

use alloc::{collections::BTreeSet, format, string::String, sync::Arc, vec::Vec};

use crux_core::{
    Command, Request,
    command::{NotificationBuilder, RequestBuilder},
    macros::Operation,
};
use facet::Facet;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use serde_with::{DefaultOnError, DeserializeAs, Same, SerializeAs, VecSkipError, serde_as};

use catalogue::Patch;
use looper::clip::{Note, Notes};

use crate::{
    app::{CHANNELS, DEFAULT_SOUND, Model, RECENTS},
    go_keys,
    kit::{self, Kit},
    layer::{self, Place},
    layers::Layers,
    part::{self, Edit, Scope},
    parts::{self, Part},
};

/// The user's choices. Patches are kept by address (`87.64.4`), which
/// stays the same when the catalogue changes order.
///
/// Kept as JSON ([`Settings::to_json`]) so that they survive the app
/// changing: a field added later takes its default when older settings
/// lack it, and a setting the app no longer has is skipped.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    /// Starred patches.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub favourites: Vec<String>,
    /// Patches picked, most recent first.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub recents: Vec<String>,
    /// The MIDI channel to send on, 1–16.
    #[serde_as(as = "DefaultOnError")]
    pub channel: u8,
    /// What's playing.
    #[serde(flatten)]
    pub setup: Setup,
    /// The presets, in the order they were saved.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub presets: Vec<Preset>,
    /// The preset recalled or saved last.
    #[serde_as(as = "DefaultOnError")]
    pub loaded: Option<u32>,
    /// The app's own presets added so far, by name: each added once.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub added: Vec<String>,
    /// The Drum Kit window keeps the key shown while playing (Follow Keys
    /// off); by default it follows.
    #[serde_as(as = "DefaultOnError")]
    pub keys_still: bool,
    /// How early the looper's loops play, in ms, set by ear for the
    /// Bluetooth. None, the default.
    #[serde_as(as = "DefaultOnError")]
    pub loop_delay_ms: Option<u8>,
    /// How late the keys' notes reach the looper, in ms, set by ear. None,
    /// the default.
    #[serde_as(as = "DefaultOnError")]
    pub loop_input_delay_ms: Option<u8>,
    /// The looper's click, on or off; none, off.
    #[serde_as(as = "DefaultOnError")]
    pub loop_click: Option<bool>,
    /// Whether the Looper is switched on; none, off.
    #[serde_as(as = "DefaultOnError")]
    pub looper_on: Option<bool>,
}

/// What the keyboard plays: its parts, and every changed setting.
///
/// Settings from before parts (one sound, a split or a layer of an upper
/// and a lower half) are read as the parts they were; those from before
/// [`EFFECT_TYPES`], with each effect type as Roland's number.
#[derive(Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(from = "RawSetup")]
pub struct Setup {
    /// The parts, 1 to 4.
    pub parts: Vec<PartSetup>,
    /// The whole keyboard's changed settings.
    pub system_edits: Vec<Edit>,
    /// The looper's clips and scenes, if any: a preset with them is a song.
    #[serde(skip_serializing_if = "Song::is_empty")]
    pub song: Song,
}

/// The looper's session, as kept: what's recorded and how it's laid out,
/// not what's playing. Empty for a setup without loops.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Song {
    /// Launch quantise in beats (2, 4 or 8); 0 for the usual, a bar.
    #[serde_as(as = "DefaultOnError")]
    pub quantise: u8,
    /// The scenes' names, scene 1's first; "" for none. Trailing ones
    /// without a name are left out.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub scenes: Vec<String>,
    /// The tracks, part 1's first. Trailing ones as new are left out.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub tracks: Vec<TrackSong>,
}

impl Song {
    /// Whether it has nothing: no loops, as a setup without them.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A track of the looper, as kept.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct TrackSong {
    /// Whether it's muted.
    #[serde_as(as = "DefaultOnError")]
    pub muted: bool,
    /// Whether it records its part of the GO:KEYS, not the P-6.
    #[serde_as(as = "DefaultOnError")]
    pub from_keys: bool,
    /// The length it records, in bars; 0 until Record is pressed again.
    #[serde_as(as = "DefaultOnError")]
    pub length: u8,
    /// Its clips, scene 1's first. Trailing empty ones are left out.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub clips: Vec<ClipSong>,
}

/// A clip, as kept: its length and notes; with none, an empty slot.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct ClipSong {
    /// Its name, "" for none.
    #[serde_as(as = "DefaultOnError")]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Its length, in bars.
    #[serde_as(as = "DefaultOnError")]
    pub bars: u8,
    /// Its notes in the order played, kept as [tick from its start (24 a
    /// beat), note, velocity (0 for a note off)]: the clip's own, shared.
    #[serde_as(as = "DefaultOnError<NoteTriples>")]
    pub notes: Notes,
    /// Whether it's a one-shot: launched, it plays through once.
    #[serde_as(as = "DefaultOnError")]
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub once: bool,
}

impl Default for ClipSong {
    fn default() -> Self {
        Self {
            name: String::new(),
            bars: 1,
            notes: Notes::default(),
            once: false,
        }
    }
}

/// A clip's notes kept as [tick, note, velocity] each; any that can't be
/// read are skipped.
struct NoteTriples;

impl SerializeAs<Notes> for NoteTriples {
    fn serialize_as<S: Serializer>(notes: &Notes, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(notes.iter().map(|n| (n.tick, n.note, n.velocity)))
    }
}

impl<'de> DeserializeAs<'de, Notes> for NoteTriples {
    fn deserialize_as<D: Deserializer<'de>>(deserializer: D) -> Result<Notes, D::Error> {
        let triples: Vec<(u32, u8, u8)> = VecSkipError::<Same>::deserialize_as(deserializer)?;
        Ok(Arc::new(
            triples
                .into_iter()
                .map(|(tick, note, velocity)| Note {
                    tick,
                    note,
                    velocity,
                })
                .collect(),
        ))
    }
}

impl Setup {
    /// What New starts again from: one part on every key playing
    /// [`DEFAULT_SOUND`], nothing changed.
    #[must_use]
    pub fn clean() -> Self {
        let (msb, lsb, pc) = DEFAULT_SOUND;
        Self {
            parts: Vec::from([PartSetup {
                sound: Some(format!("{msb}.{lsb}.{pc}")),
                ..PartSetup::default()
            }]),
            system_edits: Vec::new(),
            song: Song::default(),
        }
    }
}

/// One part: its sound, keys, and changes.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct PartSetup {
    /// Its sound.
    #[serde_as(as = "DefaultOnError")]
    pub sound: Option<String>,
    /// Its lowest key (0: every key down).
    #[serde_as(as = "DefaultOnError")]
    pub low: u8,
    /// Its highest key (127: every key up).
    #[serde(deserialize_with = "or_high")]
    pub high: u8,
    /// Its changed settings.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub edits: Vec<Edit>,
    /// Its sound's changed layers.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub layers: Vec<LayerEdit>,
    /// Its kit's changed keys, when its sound is a kit.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub kit: Vec<KitEdit>,
    /// It's muted: silent on the keyboard, its level kept.
    #[serde_as(as = "DefaultOnError")]
    pub muted: bool,
    /// It's played only from MIDI, not the keys.
    #[serde_as(as = "DefaultOnError")]
    pub midi_only: bool,
}

impl Default for PartSetup {
    fn default() -> Self {
        Self {
            sound: None,
            low: 0,
            high: 127,
            edits: Vec::new(),
            layers: Vec::new(),
            kit: Vec::new(),
            muted: false,
            midi_only: false,
        }
    }
}

/// How a kept setup gives an effect's type: by Roland's number. Setups
/// without it gave the type's place in the app's list (`mfx::number_at_old_place`).
pub const EFFECT_TYPES: &str = "roland";

/// A setup as kept: its fields, and how it gives effect types.
#[derive(Serialize)]
struct KeptSetup<'a> {
    parts: &'a [PartSetup],
    system_edits: &'a [Edit],
    #[serde(skip_serializing_if = "Song::is_empty")]
    song: &'a Song,
    effect_types: &'static str,
}

impl Serialize for Setup {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        KeptSetup {
            parts: &self.parts,
            system_edits: &self.system_edits,
            song: &self.song,
            effect_types: EFFECT_TYPES,
        }
        .serialize(serializer)
    }
}

/// Each effect type in `edits`, kept as its place in the app's first list,
/// as Roland's number; one that names no type is dropped.
fn effect_types_by_number(edits: &mut Vec<Edit>) {
    edits.retain_mut(|edit| {
        if !matches!(edit.control, part::Control::EffectType(_)) {
            return true;
        }
        crate::mfx::number_at_old_place(edit.value)
            .map(|number| edit.value = number)
            .is_some()
    });
}

/// A setup as read: parts, or the halves of older settings.
#[serde_as]
#[derive(Deserialize, Default)]
#[serde(default)]
struct RawSetup {
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    parts: Vec<PartSetup>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    system_edits: Vec<Edit>,
    /// Before parts: `Single`, `Split` or `Layer`.
    #[serde_as(as = "DefaultOnError")]
    mode: String,
    #[serde_as(as = "DefaultOnError")]
    upper: Option<String>,
    #[serde_as(as = "DefaultOnError")]
    lower: Option<String>,
    #[serde_as(as = "DefaultOnError")]
    split: Option<u8>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    upper_edits: Vec<Edit>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    lower_edits: Vec<Edit>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    upper_layers: Vec<LayerEdit>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    lower_layers: Vec<LayerEdit>,
    #[serde_as(as = "DefaultOnError")]
    song: Song,
    /// [`EFFECT_TYPES`], or empty in settings from before it.
    #[serde_as(as = "DefaultOnError")]
    effect_types: String,
}

impl From<RawSetup> for Setup {
    fn from(mut raw: RawSetup) -> Self {
        if raw.effect_types != EFFECT_TYPES {
            for edits in raw.parts.iter_mut().map(|part| &mut part.edits).chain([
                &mut raw.system_edits,
                &mut raw.upper_edits,
                &mut raw.lower_edits,
            ]) {
                effect_types_by_number(edits);
            }
        }
        let halves = !raw.mode.is_empty() || raw.upper.is_some();
        let parts = if raw.parts.is_empty() && halves {
            // The upper half was part 1, the lower part 2.
            let mut upper = PartSetup {
                sound: raw.upper,
                edits: raw.upper_edits,
                layers: raw.upper_layers,
                ..PartSetup::default()
            };
            let mut lower = PartSetup {
                sound: raw.lower,
                edits: raw.lower_edits,
                layers: raw.lower_layers,
                ..PartSetup::default()
            };
            match raw.mode.as_str() {
                "Split" => {
                    // The upper half's lowest key: any but the keyboard's
                    // lowest.
                    let split = raw
                        .split
                        .filter(|split| (go_keys::FIRST + 1..=go_keys::LAST).contains(split))
                        .unwrap_or(parts::SPLIT);
                    upper.low = split;
                    lower.high = split - 1;
                    Vec::from([upper, lower])
                }
                "Layer" => Vec::from([upper, lower]),
                _ => Vec::from([upper]),
            }
        } else {
            // Parts, or nothing kept yet: one part, every key.
            raw.parts
        };
        Self {
            parts,
            system_edits: raw.system_edits,
            song: raw.song,
        }
    }
}

/// One changed byte of a kit.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitEdit {
    /// The common settings (0) or a key's (its MIDI note, 21–108).
    pub block: u8,
    /// Where in it.
    pub index: u8,
    /// Its value.
    pub value: u8,
    /// What the kit had.
    pub was: u8,
}

impl KitEdit {
    /// In its block and of 7 bits: not corrupt.
    fn is_valid(self) -> bool {
        (self.block == kit::COMMON || kit::KEYS.contains(&self.block))
            && usize::from(self.index) < kit::block_size(self.block)
            && self.value < 0x80
            && self.was < 0x80
    }
}

/// One changed byte of a sound's layers.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerEdit {
    /// The tone mix table (0), a tone (1–4) or the common settings (5).
    pub block: u8,
    /// Where in it.
    pub index: u8,
    /// Its value.
    pub value: u8,
    /// What the sound had.
    pub was: u8,
}

impl LayerEdit {
    /// In its block and of 7 bits: not corrupt.
    fn is_valid(self) -> bool {
        self.block <= layer::COMMON
            && usize::from(self.index) < layer::block_size(self.block)
            && self.value < 0x80
            && self.was < 0x80
    }
}

impl From<(Place, (u8, u8))> for LayerEdit {
    /// A changed byte as a part's `Layers` keep it: where, its value and what it
    /// was.
    fn from(((block, index), (value, was)): (Place, (u8, u8))) -> Self {
        Self {
            block,
            index,
            value,
            was,
        }
    }
}

impl From<LayerEdit> for (Place, (u8, u8)) {
    /// As a part's `Layers` keep it.
    fn from(edit: LayerEdit) -> Self {
        ((edit.block, edit.index), (edit.value, edit.was))
    }
}

/// A setup kept under a name, to bring back with one tap.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Preset {
    /// For the preset events. Never reused while it's kept.
    #[serde_as(as = "DefaultOnError")]
    pub id: u32,
    /// What the user called it.
    #[serde_as(as = "DefaultOnError")]
    pub name: String,
    /// What it plays.
    #[serde(flatten)]
    pub setup: Setup,
}

impl Settings {
    /// As kept.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Read from what was kept, or `None` if it isn't settings at all.
    #[must_use]
    pub fn from_json(json: &str) -> Option<Self> {
        serde_json::from_str(json).ok()
    }
}

/// The model's settings, to keep.
pub(crate) fn snapshot(model: &Model) -> Settings {
    let key_of = |id: &usize| model.patch(*id).map(key);
    Settings {
        favourites: model.favourites.iter().filter_map(key_of).collect(),
        recents: model.recents.iter().filter_map(key_of).collect(),
        channel: model.channel,
        setup: setup(model),
        presets: model.presets.to_vec(),
        loaded: model.loaded,
        added: model.added.clone(),
        keys_still: !model.kit_follow,
        loop_delay_ms: Some(model.loop_delay_ms),
        loop_input_delay_ms: Some(model.loop_input_delay_ms),
        loop_click: Some(model.loop_click),
        looper_on: Some(model.looper_on),
    }
}

/// What the model plays.
pub(crate) fn setup(model: &Model) -> Setup {
    let key_of = |id: Option<usize>| id.and_then(|id| model.patch(id)).map(key);
    Setup {
        parts: model
            .parts
            .iter()
            .map(|part| PartSetup {
                sound: key_of(part.sound),
                low: part.low,
                high: part.high,
                muted: part.muted,
                midi_only: part.midi_only,
                edits: part::to_list(&part.edits),
                layers: part
                    .layers
                    .edits
                    .iter()
                    .map(|(&place, &byte)| LayerEdit::from((place, byte)))
                    .collect(),
                kit: part
                    .kit
                    .edits
                    .iter()
                    .map(|(&(block, index), &(value, was))| KitEdit {
                        block,
                        index,
                        value,
                        was,
                    })
                    .collect(),
            })
            .collect(),
        system_edits: part::to_list(&model.system),
        song: crate::app::loops_song(model),
    }
}

/// The clean slate New starts from, playing `sound` (with none,
/// [`DEFAULT_SOUND`]'s).
pub(crate) fn clean(model: &Model, sound: Option<usize>) -> Setup {
    let mut setup = Setup::clean();
    if let Some(patch) = sound.and_then(|id| model.patch(id)) {
        setup.parts[0].sound = Some(key(patch));
    }
    setup
}

/// Puts kept settings back into the model, leaving out what's no longer
/// valid. A sound picked while they loaded stays, and presets saved
/// meanwhile come after the kept ones: true if there were any, to keep
/// them.
pub(crate) fn restore(model: &mut Model, settings: &Settings) -> bool {
    model.favourites = settings
        .favourites
        .iter()
        .filter_map(|key| id(model, key))
        .collect();
    model.recents = settings
        .recents
        .iter()
        .filter_map(|key| id(model, key))
        .take(RECENTS)
        .collect();
    if CHANNELS.contains(&settings.channel) {
        model.channel = settings.channel;
    }
    let early = core::mem::take(model.presets_mut());
    model.presets = Arc::new(kept_presets(model, &settings.presets));
    let saved_early = !early.is_empty();
    for preset in early {
        let id = next_id(&model.presets);
        model.presets_mut().push(Preset { id, ..preset });
    }
    model.added.clone_from(&settings.added);
    model.kit_follow = !settings.keys_still;
    let delay = |ms: Option<u8>| {
        ms.map_or(crate::app::LOOP_DELAY_MS, |ms| {
            ms.min(crate::app::MOST_DELAY_MS)
        })
    };
    model.loop_delay_ms = delay(settings.loop_delay_ms);
    model.loop_input_delay_ms = delay(settings.loop_input_delay_ms);
    model.loop_click = settings.loop_click.unwrap_or(false);
    model.looper_on = settings.looper_on.unwrap_or(false);
    crate::app::set_delays(model);
    model.loaded = settings
        .loaded
        .filter(|&id| model.presets.iter().any(|p| p.id == id));
    let picked = model.parts[0].sound;
    apply(model, &settings.setup);
    crate::app::load_song(model, &settings.setup.song);
    // A sound picked while they loaded stays, without the kept sound's
    // layer changes.
    if picked.is_some() && picked != model.parts[0].sound {
        model.parts[0].sound = picked;
        model.parts[0].layers = Layers::default();
        model.parts[0].kit = Kit::default();
    }
    model.refresh();
    saved_early
}

/// The presets kept, each as this build would save it, so loading it
/// leaves out nothing and it isn't changed by being recalled; any without
/// an id of its own (unreadable, or another's) given a new one.
fn kept_presets(model: &mut Model, kept: &[Preset]) -> Vec<Preset> {
    let mut presets: Vec<Preset> = kept
        .iter()
        .map(|preset| Preset {
            setup: normalized(model, &preset.setup),
            ..preset.clone()
        })
        .collect();
    let mut used = BTreeSet::new();
    let mut next = next_id(&presets);
    for preset in &mut presets {
        if preset.id == 0 || !used.insert(preset.id) {
            preset.id = next;
            next += 1;
        }
    }
    presets
}

/// An id no preset has: one past the highest, from 1.
pub(crate) fn next_id(presets: &[Preset]) -> u32 {
    presets
        .iter()
        .map(|preset| preset.id + 1)
        .max()
        .unwrap_or(1)
}

/// `setup` as this build plays and saves it: applied, then read back, with
/// the model left as it was.
fn normalized(model: &mut Model, setup: &Setup) -> Setup {
    let parts = model.parts.clone();
    let (editing, system) = (model.editing, model.system.clone());
    apply(model, setup);
    let normalized = Setup {
        song: setup.song.clone(),
        ..self::setup(model)
    };
    (model.parts, model.editing, model.system) = (parts, editing, system);
    normalized
}

/// How many parts [`apply`] makes of `setup`: those the app plays, one at
/// least.
pub(crate) fn parts_in(setup: &Setup) -> usize {
    setup.parts.len().clamp(1, parts::MOST)
}

/// Makes the model play `setup`, leaving out what's no longer valid. Each
/// part plays on its own part.
pub(crate) fn apply(model: &mut Model, setup: &Setup) {
    let mut kept: Vec<Part> = setup
        .parts
        .iter()
        .take(parts::MOST)
        .enumerate()
        .map(|(index, kept)| restored_part(model, index, kept))
        .collect();
    if kept.is_empty() {
        kept.push(Part::new(None));
    }
    model.parts = kept;
    model.editing = model.editing();
    parts::keep_keys(model);
    model.system = part::from_list(&setup.system_edits, Scope::Keyboard);
}

/// Part `index` as kept, leaving out what's no longer valid.
///
/// A sound kept that's no longer in the catalogue (one dropped as silent
/// on the GO:KEYS) comes back as [`DEFAULT_SOUND`], muted, without its
/// layer or kit edits: as silent as it was, and the keyboard is told a
/// sound, so it doesn't keep the last setup's on that part.
fn restored_part(model: &Model, index: usize, kept: &PartSetup) -> Part {
    let sound = kept.sound.as_ref().map(|key| id(model, key));
    let gone = matches!(sound, Some(None));
    let sound = if gone {
        let (msb, lsb, pc) = DEFAULT_SOUND;
        model.catalogue.id(msb, lsb, pc)
    } else {
        sound.flatten()
    };
    let mut part = Part::new(sound);
    if kept.low <= kept.high && kept.high <= 127 {
        (part.low, part.high) = go_keys::to_ends(kept.low, kept.high);
    }
    part.edits = part::from_list(&kept.edits, parts::scope(index));
    part.muted = kept.muted || gone;
    part.midi_only = kept.midi_only;
    if gone {
        return part;
    }
    part.layers.restore(
        kept.layers
            .iter()
            .copied()
            // A byte as it was stays with a value of several bytes changed
            // elsewhere: those are written whole. Only bytes in their
            // block, of 7 bits (corrupt ones dropped).
            .filter(|&edit| edit.is_valid())
            .map(Into::into)
            .collect(),
    );
    part.kit.restore(
        kept.kit
            .iter()
            .filter(|edit| edit.is_valid())
            .map(|edit| ((edit.block, edit.index), (edit.value, edit.was)))
            .collect(),
    );
    part
}

/// The patch with this key.
pub(crate) fn patch<'a>(model: &'a Model, key: &str) -> Option<&'a Patch> {
    id(model, key).and_then(|id| model.patch(id))
}

/// The id of the patch with this key: its address read once, then
/// compared without writing out each patch's.
fn id(model: &Model, key: &str) -> Option<usize> {
    let mut parts = key.split('.').map(str::parse::<u8>);
    let (Some(Ok(msb)), Some(Ok(lsb)), Some(Ok(pc)), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    model.catalogue.id(msb, lsb, pc)
}

/// How settings name a patch: its address, e.g. `87.64.4`.
fn key(patch: &Patch) -> String {
    format!("{}.{}.{}", patch.msb, patch.lsb, patch.pc)
}

/// A part's highest key, or every key up if it can't be read.
fn or_high<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    let value = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or(127))
}

/// The answer to [`LoadSettings`]: what [`SaveSettings`] kept, nothing on
/// the first launch.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct StoredSettings(pub Option<String>);

/// Read what [`SaveSettings`] kept last.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(request, output = StoredSettings)]
pub struct LoadSettings;

/// Keep these settings (JSON, see [`Settings`]), replacing the last ones.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(notify)]
pub struct SaveSettings(pub String);

/// Asks for [`LoadSettings`].
#[must_use]
pub fn load<Effect, Event>() -> RequestBuilder<Effect, Event, impl Future<Output = StoredSettings>>
where
    Effect: From<Request<LoadSettings>> + Send + 'static,
    Event: Send + 'static,
{
    Command::request_from_shell(LoadSettings)
}

/// Sends [`SaveSettings`].
#[must_use]
pub fn save<Effect, Event>(
    settings: &Settings,
) -> NotificationBuilder<Effect, Event, impl Future<Output = ()> + use<Effect, Event>>
where
    Effect: From<Request<SaveSettings>> + Send + 'static,
    Event: Send + 'static,
{
    Command::notify_shell(SaveSettings(settings.to_json()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part::Control;

    #[test]
    fn older_or_newer_settings_still_load() {
        // Older: halves, no `upper`. Newer: a setting this app doesn't
        // know, and a field it doesn't have.
        let json = r#"{"favourites":["87.64.1"],"channel":2,"mode":"Teleport",
            "upper_edits":[{"control":"Level","value":80},{"control":"Wobble","value":3}],
            "colour":"red"}"#;
        let settings = Settings::from_json(json).unwrap();
        assert_eq!(settings.favourites, ["87.64.1"]);
        assert_eq!(settings.channel, 2);
        assert_eq!(
            settings.setup.parts,
            [PartSetup {
                edits: Vec::from([Edit {
                    control: Control::Level,
                    value: 80
                }]),
                ..PartSetup::default()
            }]
        );
        assert_eq!(Settings::from_json(&settings.to_json()), Some(settings));
        assert_eq!(Settings::from_json("not json"), None);
    }

    #[test]
    fn a_split_or_layer_of_halves_reads_as_two_parts() {
        let split = r#"{"mode":"Split","upper":"87.64.1","lower":"87.70.3","split":55,
            "lower_edits":[{"control":"Level","value":80}],
            "presets":[{"id":1,"name":"Duo","mode":"Layer","upper":"87.64.1","lower":"87.70.3"}]}"#;
        let settings = Settings::from_json(split).unwrap();
        let parts = &settings.setup.parts;
        assert_eq!(parts.len(), 2);
        assert_eq!(
            (parts[0].sound.as_deref(), parts[0].low, parts[0].high),
            (Some("87.64.1"), 55, 127)
        );
        assert_eq!(
            (parts[1].sound.as_deref(), parts[1].low, parts[1].high),
            (Some("87.70.3"), 0, 54)
        );
        assert_eq!(parts[1].edits.len(), 1);
        let layer = &settings.presets[0].setup.parts;
        assert_eq!((layer.len(), layer[1].low, layer[1].high), (2, 0, 127));
        // Kept again as parts only.
        let json = settings.to_json();
        assert!(!json.contains("upper") && json.contains("\"parts\""));
        assert_eq!(Settings::from_json(&json), Some(settings));
    }

    #[test]
    fn a_value_the_app_can_t_read_takes_its_default_and_keeps_the_rest() {
        let json = r#"{"channel":300,"seamless":"yes","loaded":"x","favourites":["87.64.1",7],
            "parts":[{"sound":5,"low":"C4","edits":[]}],
            "presets":[{"id":1,"name":"Gig"}]}"#;
        let settings = Settings::from_json(json).unwrap();
        assert_eq!(settings.presets.len(), 1);
        assert_eq!(settings.favourites, ["87.64.1"]);
        assert_eq!(settings.loaded, None);
        assert_eq!(settings.setup.parts, [PartSetup::default()]);
    }
}
