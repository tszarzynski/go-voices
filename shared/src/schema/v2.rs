//! Format 2: the settings as this build keeps them, `"format": "2"`.
//!
//! **Frozen once released.** These types are the file, not the app: the
//! app's own types change freely and [`super::current`] maps between them.
//! A change to what's kept is a format 3 beside this one, with a
//! conversion from this, never an edit here (invariant 30).
//!
//! What it keeps names things by what the keyboard or music defines or by
//! a name of its own, never by a place in a list the app ordered:
//!
//! - every setting by its own name and with its value, defaults included,
//!   so a default changed later doesn't change what was kept;
//! - an effect's type by Roland's MFX number, its settings by Roland's
//!   parameter slot;
//! - sounds by address (`87.64.4`), keys by MIDI note;
//! - the person's presets by their UUIDs, the app's by their ids.
//!
//! Read leniently (invariant 6): a field of the wrong kind takes its
//! default, an entry that can't be read is skipped.

use alloc::{string::String, vec::Vec};

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value as Json;
use serde_with::{DefaultOnError, VecSkipError, serde_as};

use crate::preset_id::Uuid;

/// The settings.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    /// Starred sounds, by address.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub favourites: Vec<String>,
    /// Sounds picked, most recent first, by address.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub recents: Vec<String>,
    /// The MIDI channel to send on, 1–16.
    #[serde_as(as = "DefaultOnError")]
    pub channel: u8,
    /// What's playing.
    #[serde_as(as = "DefaultOnError")]
    pub setup: Setup,
    /// The person's presets, in the order they were saved: never the
    /// app's (D-76). Copies of the app's kept by an earlier build, with
    /// their marks, are left out.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub presets: Vec<Preset>,
    /// The preset recalled or saved last: the person's by its id, the
    /// app's by its id in the app's list.
    #[serde_as(as = "DefaultOnError")]
    pub loaded: Option<Loaded>,
    /// The Drum Kit window keeps the key shown while playing.
    #[serde_as(as = "DefaultOnError")]
    pub keys_still: bool,
    /// How early the looper's loops play, in ms.
    #[serde_as(as = "DefaultOnError")]
    pub loop_delay_ms: Option<u8>,
    /// How late the keys' notes reach the looper, in ms.
    #[serde_as(as = "DefaultOnError")]
    pub loop_input_delay_ms: Option<u8>,
    /// The looper's click.
    #[serde_as(as = "DefaultOnError")]
    pub loop_click: Option<bool>,
    /// Whether the Looper is switched on.
    #[serde_as(as = "DefaultOnError")]
    pub looper_on: Option<bool>,
}

/// Which preset was recalled or saved last: `{"mine": "3f2a…"}` or
/// `{"app": "femme-rhodes"}`. Read also as builds before UUIDs kept it:
/// a number, the person's, or a bare id, the app's.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Loaded {
    /// The person's.
    Mine(Id),
    /// The app's, by its id in the app's list.
    App(String),
}

impl<'de> Deserialize<'de> for Loaded {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "kebab-case")]
        enum Tagged {
            Mine(Id),
            App(String),
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Kept {
            Tagged(Tagged),
            Number(u32),
            App(String),
        }
        Ok(match Kept::deserialize(deserializer)? {
            Kept::Tagged(Tagged::Mine(id)) => Self::Mine(id),
            Kept::Number(number) => Self::Mine(Id(Uuid::numbered(number))),
            Kept::Tagged(Tagged::App(id)) | Kept::App(id) => Self::App(id),
        })
    }
}

/// One of the person's presets' ids, as kept: its UUID.
///
/// Read also as the number a build before UUIDs gave it, the same UUID each time; one
/// unreadable as the one numbered 0, which none was, given a new one if
/// another has it.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(transparent)]
pub struct Id(pub Uuid);

impl Default for Id {
    fn default() -> Self {
        Self(Uuid::numbered(0))
    }
}

impl<'de> Deserialize<'de> for Id {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Kept {
            Number(u32),
            Text(String),
        }
        Ok(match Kept::deserialize(deserializer)? {
            Kept::Number(number) => Self(Uuid::numbered(number)),
            Kept::Text(text) => Uuid::parse(&text).map_or_else(Self::default, Self),
        })
    }
}

/// A setup kept under a name.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Preset {
    /// Never reused while it's kept.
    #[serde_as(as = "DefaultOnError")]
    pub id: Id,
    /// What the user called it.
    #[serde_as(as = "DefaultOnError")]
    pub name: String,
    /// What it plays.
    #[serde_as(as = "DefaultOnError")]
    pub setup: Setup,
    /// Marked `factory` by a build that copied the app's presets into the
    /// library: a copy of one of the app's, never the person's, ignored
    /// when read (D-76). Never written.
    #[serde(rename = "factory", deserialize_with = "present", skip_serializing)]
    pub app_copy: bool,
}

/// Whether a field is there at all, whatever it holds.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    serde::de::IgnoredAny::deserialize(deserializer).map(|_| true)
}

/// What a preset that came with the app is (D-69).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A sound to play.
    #[default]
    Sound,
    /// A backing track, for the Looper.
    Backing,
}

/// What plays: the parts, the keyboard's settings and the looper's song.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Setup {
    /// The parts, part 1's first.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub parts: Vec<Part>,
    /// Every setting of the whole keyboard's: its effects, chorus, reverb.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub keyboard: Vec<Value>,
    /// The looper's clips and scenes; empty without loops.
    #[serde_as(as = "DefaultOnError")]
    #[serde(skip_serializing_if = "Song::is_empty")]
    pub song: Song,
}

/// One part.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Part {
    /// Its sound, by address; none for the default.
    #[serde_as(as = "DefaultOnError")]
    pub sound: Option<String>,
    /// Its lowest key, a MIDI note.
    #[serde_as(as = "DefaultOnError")]
    pub low: u8,
    /// Its highest key, a MIDI note.
    #[serde(deserialize_with = "or_high")]
    pub high: u8,
    /// Muted: silent, its level kept.
    #[serde_as(as = "DefaultOnError")]
    pub muted: bool,
    /// Played only from MIDI, not the keys.
    #[serde_as(as = "DefaultOnError")]
    pub midi_only: bool,
    /// Every setting of the part's.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub values: Vec<Value>,
    /// Its sound's changed layer bytes.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub layers: Vec<LayerByte>,
    /// Its kit's changed bytes, when its sound is a kit.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub kit: Vec<KitByte>,
}

impl Default for Part {
    fn default() -> Self {
        Self {
            sound: None,
            low: 0,
            high: 127,
            muted: false,
            midi_only: false,
            values: Vec::new(),
            layers: Vec::new(),
            kit: Vec::new(),
        }
    }
}

/// A part's highest key: 127 (every key up) unless it reads as a number.
fn or_high<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    let value = Json::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or(127))
}

/// A setting and its value.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value {
    /// Which.
    pub setting: Setting,
    /// Its value: the keyboard's (Roland's numbers), or the one the
    /// setting's choice is pinned to (invariant 30).
    pub value: i16,
}

/// An effect.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Unit {
    /// Roland's MFX1.
    #[serde(rename = "effect-1")]
    Effect1,
    /// MFX2.
    #[serde(rename = "effect-2")]
    Effect2,
    /// MFX3, after the others.
    KeyboardEffect,
}

/// Every setting format 2 keeps, by its own name.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Setting {
    Level,
    Pan,
    Mono,
    Legato,
    Glide,
    GlideTime,
    VelocitySensitivity,
    Cutoff,
    Resonance,
    Attack,
    Decay,
    Release,
    VibratoRate,
    VibratoDepth,
    VibratoDelay,
    ReverbSend,
    ChorusSend,
    ReverbSwitch,
    ChorusSwitch,
    ReverbLevel,
    ChorusLevel,
    Octave,
    CoarseTune,
    FineTune,
    BendRange,
    Temperament,
    TuningKey,
    ReverbType,
    ReverbTime,
    ReverbFeedback,
    Tempo,
    ChorusType,
    ChorusDepth,
    ChorusRate,
    ChorusFeedback,
    AnalogFeel,
    StretchTune,
    LegatoRetrigger,
    GlideMode,
    GlideType,
    GlideStart,
    /// Which effect the part plays through: Roland's Output MFX Select.
    Effect,
    /// An effect's type: Roland's MFX number; 0 the sound's own, or off.
    EffectType {
        unit: Unit,
    },
    /// An effect's setting at Roland's parameter `slot`.
    EffectSetting {
        unit: Unit,
        slot: u8,
    },
    EffectReverb {
        unit: Unit,
    },
    EffectChorus {
        unit: Unit,
    },
    /// One of an effect's four controls (Roland's 1–4 as 0–3).
    EffectControlSource {
        unit: Unit,
        control: u8,
    },
    EffectControlTarget {
        unit: Unit,
        control: u8,
    },
    EffectControlAmount {
        unit: Unit,
        control: u8,
    },
    EffectChain,
    JunoDepth,
    JunoPreDelay,
    JunoRate,
}

/// A layer block, Roland's tone mix table, tones or common settings.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum LayerBlock {
    Mix,
    #[serde(rename = "tone-1")]
    Tone1,
    #[serde(rename = "tone-2")]
    Tone2,
    #[serde(rename = "tone-3")]
    Tone3,
    #[serde(rename = "tone-4")]
    Tone4,
    Common,
}

/// One changed byte of a sound's layers, at Roland's offset in its block.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerByte {
    pub block: LayerBlock,
    pub index: u8,
    pub value: u8,
    /// What the sound had.
    pub was: u8,
}

/// A kit block: its common settings or a key's, by MIDI note.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum KitBlock {
    Common,
    Key(u8),
}

/// One changed byte of a kit, at Roland's offset in its block.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitByte {
    pub block: KitBlock,
    pub index: u8,
    pub value: u8,
    /// What the kit had.
    pub was: u8,
}

/// The looper's session: what's recorded and how it's laid out.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Song {
    /// Launch quantise in beats (2, 4 or 8); 0 for a bar.
    #[serde_as(as = "DefaultOnError")]
    pub quantise: u8,
    /// The scenes' names, scene 1's first.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub scenes: Vec<String>,
    /// The tracks, part 1's first.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub tracks: Vec<Track>,
}

impl Song {
    /// Whether it has nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A looper track.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Track {
    #[serde_as(as = "DefaultOnError")]
    pub muted: bool,
    /// It records its part of the GO:KEYS, not the P-6.
    #[serde_as(as = "DefaultOnError")]
    pub from_keys: bool,
    /// The length it records, in bars; 0 until Record is pressed again.
    #[serde_as(as = "DefaultOnError")]
    pub length: u8,
    /// Its clips, scene 1's first.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub clips: Vec<Clip>,
}

/// A clip: its length and notes; with none, an empty slot.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Clip {
    #[serde_as(as = "DefaultOnError")]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Its length, in bars.
    #[serde_as(as = "DefaultOnError")]
    pub bars: u8,
    /// Its notes in the order played: [tick from its start (24 a beat),
    /// MIDI note, velocity (0 for a note off)].
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    pub notes: Vec<(u32, u8, u8)>,
    /// A one-shot: launched, it plays through once.
    #[serde_as(as = "DefaultOnError")]
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub once: bool,
    /// A one-shot that stops its track when it's played, instead of going
    /// back: an ending.
    #[serde_as(as = "DefaultOnError")]
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub stops: bool,
}

impl Default for Clip {
    fn default() -> Self {
        Self {
            name: String::new(),
            bars: 1,
            notes: Vec::new(),
            once: false,
            stops: false,
        }
    }
}

/// The app's own presets, as `data/classics.json` keeps them.
#[serde_as]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Classics {
    /// In the order they're added.
    pub presets: Vec<Classic>,
}

/// One of the app's own presets.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Classic {
    /// Its id, which the app knows it by (`lo-fi-kit`). Never changed:
    /// renaming it changes only its name.
    pub id: String,
    /// What it's called.
    pub name: String,
    /// Where it comes from (the record, the gear, how it was made), kept
    /// for the docs and never shown in the app.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub about: String,
    /// The release it first came with (`1.0.1`); none, a draft, which only
    /// a build from source adds, never a release (invariant 34, D-67).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub published: String,
    /// What it is (D-69).
    pub kind: Kind,
    /// What it plays.
    pub setup: Setup,
}
