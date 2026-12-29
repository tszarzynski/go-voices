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
use serde::{Deserialize, Serialize};

use catalogue::Patch;
use looper::clip::{Notes, Playback};

use crate::{
    app::{CHANNELS, DEFAULT_SOUND, Model, RECENTS},
    go_keys,
    kit::{self, Kit},
    layer::{self, Place},
    layers::Layers,
    part::{self, Edit, Scope},
    parts::{self, Part},
};

/// The user's choices, as the app holds them. Patches by address
/// (`87.64.4`), which stays the same when the catalogue changes order.
///
/// Not the file: [`crate::schema`] keeps them in a format of its own, so
/// this type changes freely ([`Settings::to_json`], [`Settings::from_json`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Starred patches.
    pub favourites: Vec<String>,
    /// Patches picked, most recent first.
    pub recents: Vec<String>,
    /// The MIDI channel to send on, 1–16.
    pub channel: u8,
    /// What's playing.
    pub setup: Setup,
    /// The person's presets, in the order they were saved: never the
    /// app's, which come with it (D-76).
    pub presets: Vec<Preset>,
    /// The preset recalled or saved last, either kind.
    pub loaded: Option<PresetId>,
    /// The Drum Kit window keeps the key shown while playing (Follow Keys
    /// off); by default it follows.
    pub keys_still: bool,
    /// How early the looper's loops play, in ms, set by ear for the
    /// Bluetooth. None, the default.
    pub loop_delay_ms: Option<u8>,
    /// How late the keys' notes reach the looper, in ms, set by ear. None,
    /// the default.
    pub loop_input_delay_ms: Option<u8>,
    /// The looper's click, on or off; none, off.
    pub loop_click: Option<bool>,
    /// Whether the Looper is switched on; none, off.
    pub looper_on: Option<bool>,
}

/// What the keyboard plays: its parts, and every changed setting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Setup {
    /// The parts, 1 to 4.
    pub parts: Vec<PartSetup>,
    /// The whole keyboard's changed settings.
    pub system_edits: Vec<Edit>,
    /// The looper's clips and scenes, if any: a preset with them is a song.
    pub song: Song,
}

/// The looper's session, as kept: what's recorded and how it's laid out,
/// not what's playing. Empty for a setup without loops.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Song {
    /// Launch quantise in beats (2, 4 or 8); 0 for the usual, a bar.
    pub quantise: u8,
    /// The scenes' names, scene 1's first; "" for none. Trailing ones
    /// without a name are left out.
    pub scenes: Vec<String>,
    /// The tracks, part 1's first. Trailing ones as new are left out.
    pub tracks: Vec<TrackSong>,
}

/// A track of the looper, as kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrackSong {
    /// Whether it's muted.
    pub muted: bool,
    /// Whether it records its part of the GO:KEYS, not the P-6.
    pub from_keys: bool,
    /// The length it records, in bars; 0 until Record is pressed again.
    pub length: u8,
    /// Its clips, scene 1's first. Trailing empty ones are left out.
    pub clips: Vec<ClipSong>,
}

/// A clip, as kept: its length and notes; with none, an empty slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipSong {
    /// Its name, "" for none.
    pub name: String,
    /// Its length, in bars.
    pub bars: u8,
    /// Its notes in the order played, kept as [tick from its start (24 a
    /// beat), note, velocity (0 for a note off)]: the clip's own, shared.
    pub notes: Notes,
    /// Whether, launched, it loops, or plays through once and then its
    /// track goes back (a fill) or stops (an ending).
    pub playback: Playback,
}

impl Default for ClipSong {
    fn default() -> Self {
        Self {
            name: String::new(),
            bars: 1,
            notes: Notes::default(),
            playback: Playback::Loops,
        }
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartSetup {
    /// Its sound.
    pub sound: Option<String>,
    /// Its lowest key (0: every key down).
    pub low: u8,
    /// Its highest key (127: every key up).
    pub high: u8,
    /// Its changed settings.
    pub edits: Vec<Edit>,
    /// Its sound's changed layers.
    pub layers: Vec<LayerEdit>,
    /// Its kit's changed keys, when its sound is a kit.
    pub kit: Vec<KitEdit>,
    /// It's muted: silent on the keyboard, its level kept.
    pub muted: bool,
    /// It's played only from MIDI, not the keys.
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

/// One changed byte of a kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// Which preset, and whose (D-76): the person's by its number, the app's
/// by its id in the app's list (`femme-rhodes`). Never by name.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub enum PresetId {
    /// One of the person's, which they can rename, update and delete.
    Mine(u32),
    /// One of the app's, as it comes with it: recalled, never changed.
    App(String),
}

impl PresetId {
    /// The person's preset's number; `None` for one of the app's.
    #[must_use]
    pub const fn mine(&self) -> Option<u32> {
        match self {
            Self::Mine(id) => Some(*id),
            Self::App(_) => None,
        }
    }
}

/// A setup kept under a name, to bring back with one tap.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preset {
    /// The person's preset's number, never reused while it's kept; 0 for
    /// one of the app's, which goes by its mark's id ([`Preset::key`]).
    pub id: u32,
    /// Its name: the person's, or the app's as it comes with it.
    pub name: String,
    /// The app's, and as what; `None`, the person's own (D-69, D-76).
    pub factory: Option<Factory>,
    /// What it plays.
    pub setup: Setup,
}

impl Settings {
    /// As kept, in the newest format ([`crate::schema`]).
    #[must_use]
    pub fn to_json(&self) -> String {
        crate::schema::save(self)
    }

    /// Read from what was kept, in any format this build knows; `None` if
    /// it isn't settings, or is a newer build's.
    #[must_use]
    pub fn from_json(json: &str) -> Option<Self> {
        match crate::schema::read(json) {
            crate::schema::Read::Settings { settings, .. } => Some(*settings),
            crate::schema::Read::Newer | crate::schema::Read::Unreadable => None,
        }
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
        loaded: model.loaded.clone(),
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

/// A preset that came with the app (D-69): what it is, and which of the
/// app's it is, by id, never by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factory {
    /// What it is.
    pub kind: Kind,
    /// Its id in the app's list (`good-life-stab`), never empty: a mark
    /// kept without one is read as none, the person's own.
    pub id: String,
    /// Not published yet (D-67): only a build from source has drafts.
    pub draft: bool,
}

/// What a preset that came with the app is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A sound to play.
    Sound,
    /// A backing track, for the Looper.
    Backing,
}

impl Preset {
    /// Which it is: the app's by its id, the person's by its number.
    #[must_use]
    pub fn key(&self) -> PresetId {
        self.factory
            .as_ref()
            .map_or(PresetId::Mine(self.id), |factory| {
                PresetId::App(factory.id.clone())
            })
    }

    /// The group it's listed under in All Presets: its kind's, or Yours.
    #[must_use]
    pub const fn group(&self) -> crate::app::PresetGroup {
        use crate::app::PresetGroup;
        match &self.factory {
            None => PresetGroup::Yours,
            Some(Factory { kind, .. }) => match kind {
                Kind::Sound => PresetGroup::Sounds,
                Kind::Backing => PresetGroup::Backing,
            },
        }
    }

    /// Whether it's one of the app's backing tracks, shown
    /// only while the Looper's on. A copy saved is the person's own, shown
    /// always.
    #[must_use]
    pub const fn for_looper(&self) -> bool {
        matches!(
            self.factory,
            Some(Factory {
                kind: Kind::Backing,
                ..
            })
        )
    }

    /// Whether it's in `group`'s list: a draft in Drafts as well as its
    /// kind's.
    #[must_use]
    pub fn in_group(&self, group: crate::app::PresetGroup) -> bool {
        match group {
            crate::app::PresetGroup::Drafts => {
                self.factory.as_ref().is_some_and(|factory| factory.draft)
            }
            group => self.group() == group,
        }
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
        let id = model.next_preset_id();
        model.presets_mut().push(Preset { id, ..preset });
    }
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
        .clone()
        .filter(|id| model.preset(id).is_some());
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
        // Every one kept is the person's own (D-76).
        .map(|preset| Preset {
            setup: normalized(model, &preset.setup),
            factory: None,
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

/// An id none of `presets` has: one past the highest, from 1. For a list
/// not yet the model's; the model's own take [`Model::next_preset_id`].
fn next_id(presets: &[Preset]) -> u32 {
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

/// The answer to [`LoadSettings`]: what [`SaveSettings`] kept under its
/// key, nothing if nothing was.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct StoredSettings(pub Option<String>);

/// Read what [`SaveSettings`] kept last under `key`.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(request, output = StoredSettings)]
pub struct LoadSettings {
    /// Where they're kept: the core names it ([`crate::schema::KEY`]).
    pub key: String,
}

/// Keep `value` (settings as JSON, see [`crate::schema`]) under `key`,
/// replacing what was there.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(notify)]
pub struct SaveSettings {
    /// Where.
    pub key: String,
    /// What.
    pub value: String,
}

/// Asks for [`LoadSettings`] under `key`.
#[must_use]
pub fn load<Effect, Event>(
    key: &str,
) -> RequestBuilder<Effect, Event, impl Future<Output = StoredSettings>>
where
    Effect: From<Request<LoadSettings>> + Send + 'static,
    Event: Send + 'static,
{
    Command::request_from_shell(LoadSettings { key: key.into() })
}

/// Sends [`SaveSettings`]: the settings, in the newest format, under
/// [`crate::schema::KEY`].
#[must_use]
pub fn save<Effect, Event>(
    settings: &Settings,
) -> NotificationBuilder<Effect, Event, impl Future<Output = ()> + use<Effect, Event>>
where
    Effect: From<Request<SaveSettings>> + Send + 'static,
    Event: Send + 'static,
{
    keep(crate::schema::KEY, settings.to_json())
}

/// Sends [`SaveSettings`]: `value` under `key`.
#[must_use]
pub fn keep<Effect, Event>(
    key: &str,
    value: String,
) -> NotificationBuilder<Effect, Event, impl Future<Output = ()> + use<Effect, Event>>
where
    Effect: From<Request<SaveSettings>> + Send + 'static,
    Event: Send + 'static,
{
    Command::notify_shell(SaveSettings {
        key: key.into(),
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part::Control;

    #[test]
    fn a_layer_byte_kept_outside_its_block_or_of_8_bits_is_dropped() {
        let edit = |block, index, value, was| LayerEdit {
            block,
            index,
            value,
            was,
        };
        let last = |block| u8::try_from(layer::block_size(block) - 1).unwrap();
        for block in 0..=layer::COMMON {
            assert!(edit(block, last(block), 0x7F, 0x7F).is_valid());
            assert!(
                !edit(block, last(block) + 1, 0, 0).is_valid(),
                "past its block"
            );
        }
        assert!(!edit(0, 0, 0x80, 0).is_valid(), "a value of 8 bits");
        assert!(!edit(0, 0, 0, 0x80).is_valid(), "a byte as was of 8 bits");
        assert!(
            !edit(layer::COMMON + 1, 0, 0, 0).is_valid(),
            "no such block"
        );
    }

    #[test]
    fn a_kit_byte_kept_outside_its_block_or_of_8_bits_is_dropped() {
        let edit = |block, index, value, was| KitEdit {
            block,
            index,
            value,
            was,
        };
        let last = |block| u8::try_from(kit::block_size(block) - 1).unwrap();
        // In its block and of 7 bits, at each edge.
        for block in [kit::COMMON, *kit::KEYS.start(), *kit::KEYS.end()] {
            assert!(edit(block, 0, 0, 0).is_valid());
            assert!(edit(block, last(block), 0x7F, 0x7F).is_valid());
            assert!(
                !edit(block, last(block) + 1, 0, 0).is_valid(),
                "past its block"
            );
        }
        let key = *kit::KEYS.start();
        assert!(!edit(key, 0, 0x80, 0).is_valid(), "a value of 8 bits");
        assert!(!edit(key, 0, 0, 0x80).is_valid(), "a byte as was of 8 bits");
        // No block between the common one and the first key's, nor past the last.
        assert!(!edit(kit::COMMON + 1, 0, 0, 0).is_valid());
        assert!(!edit(*kit::KEYS.start() - 1, 0, 0, 0).is_valid());
        assert!(!edit(*kit::KEYS.end() + 1, 0, 0, 0).is_valid());
    }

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
