//! Format 1: the settings Go:Voices 1.2.0 and earlier keep, under
//! [`super::LEGACY_KEY`], with no `format` field.
//!
//! **Frozen.** It reads what those builds wrote and nothing else, so it
//! never changes: not when the app's own types do, nor when a newer format
//! comes. Its only way out is [`into_v2`], with the tables it needs frozen
//! beside it (`v1_tables.json`: that build's defaults, effect types and
//! effect settings' slots).
//!
//! Read leniently, as those builds did (invariant 6): a field of the wrong
//! kind takes its default, an entry that can't be read is skipped.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};

use serde::{Deserialize, Deserializer};
use serde_json::Value;
use serde_with::{DefaultOnError, VecSkipError, serde_as};

use super::v2;

/// The settings.
#[serde_as]
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    favourites: Vec<String>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    recents: Vec<String>,
    #[serde_as(as = "DefaultOnError")]
    channel: u8,
    #[serde(flatten)]
    setup: Setup,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    presets: Vec<Preset>,
    #[serde_as(as = "DefaultOnError")]
    loaded: Option<u32>,
    /// The app's own presets added, by name.
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    added: Vec<String>,
    #[serde_as(as = "DefaultOnError")]
    keys_still: bool,
    #[serde_as(as = "DefaultOnError")]
    loop_delay_ms: Option<u8>,
    #[serde_as(as = "DefaultOnError")]
    loop_input_delay_ms: Option<u8>,
    #[serde_as(as = "DefaultOnError")]
    loop_click: Option<bool>,
    #[serde_as(as = "DefaultOnError")]
    looper_on: Option<bool>,
}

/// A setup: parts, or the upper and lower halves of builds before parts.
#[serde_as]
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Setup {
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    parts: Vec<Part>,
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
    upper_layers: Vec<Byte>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    lower_layers: Vec<Byte>,
    #[serde_as(as = "DefaultOnError")]
    song: v2::Song,
}

#[serde_as]
#[derive(Deserialize)]
#[serde(default)]
struct Part {
    #[serde_as(as = "DefaultOnError")]
    sound: Option<String>,
    #[serde_as(as = "DefaultOnError")]
    low: u8,
    #[serde(deserialize_with = "or_high")]
    high: u8,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    edits: Vec<Edit>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    layers: Vec<Byte>,
    #[serde_as(as = "DefaultOnError<VecSkipError<_>>")]
    kit: Vec<Byte>,
    #[serde_as(as = "DefaultOnError")]
    muted: bool,
    #[serde_as(as = "DefaultOnError")]
    midi_only: bool,
}

impl Default for Part {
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

/// A part's highest key: 127 (every key up) unless it reads as a number.
fn or_high<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    let value = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or(127))
}

#[serde_as]
#[derive(Deserialize, Default)]
#[serde(default)]
struct Preset {
    #[serde_as(as = "DefaultOnError")]
    id: u32,
    #[serde_as(as = "DefaultOnError")]
    name: String,
    #[serde(flatten)]
    setup: Setup,
}

/// A changed setting: the setting and its value. Only those changed from
/// that build's default were kept.
#[derive(Deserialize)]
struct Edit {
    control: Control,
    value: i16,
}

/// A changed byte of a sound's layers (block 0 the tone mix table, 1–4 a
/// tone, 5 the common settings) or of a kit (block 0 its common settings,
/// else a key's MIDI note).
#[derive(Deserialize, Clone, Copy)]
struct Byte {
    block: u8,
    index: u8,
    value: u8,
    was: u8,
}

/// An effect, as format 1 named it.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Unit {
    One,
    Two,
    Keyboard,
}

/// The settings, as format 1 named them: the app's own names at 1.2.0.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Control {
    Level,
    Pan,
    Mono,
    Legato,
    Glide,
    GlideTime,
    VelocitySens,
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
    Effect,
    /// Its type: 0 the sound's own (or off), else its place (from 1) in
    /// that build's list of types.
    EffectType(Unit),
    /// Its `n`th setting in that build's list of its type's.
    EffectSetting(Unit, u8),
    EffectReverb(Unit),
    EffectChorus(Unit),
    EffectControlSource(Unit, u8),
    EffectControlTarget(Unit, u8),
    EffectControlAmount(Unit, u8),
    EffectChain,
    JunoDepth,
    JunoPreDelay,
    JunoRate,
    KeyVelocity,
    KeyCurve,
    MasterTune,
    Transpose,
}

/// That build's tables, frozen with it.
#[derive(Deserialize)]
struct Tables {
    /// Each part setting's default on parts 1–7, by its format-1 name as
    /// JSON (`"\"Level\""`).
    part: BTreeMap<String, Vec<i16>>,
    /// Each keyboard setting's default, likewise (`"{\"EffectType\":\"One\"}"`).
    keyboard: BTreeMap<String, i16>,
    /// The effect types in that build's order: place 1 first.
    effect_types: Vec<EffectType>,
}

#[derive(Deserialize)]
struct EffectType {
    /// Roland's number for it.
    number: i16,
    /// Each of its settings' slot (Roland's), in that build's order.
    slots: Vec<u8>,
    /// Each one's default, likewise.
    defaults: Vec<i16>,
}

const TABLES: &str = include_str!("v1_tables.json");

/// The app's own presets as format 1 recorded them added (by name), and
/// the id format 2 gives each.
const CLASSIC_IDS: &[(&str, &str)] = &super::CLASSIC_IDS;

/// Reads format-1 settings; `None` if they aren't settings at all.
#[must_use]
pub fn read(json: &str) -> Option<Settings> {
    serde_json::from_str(json).ok()
}

/// The same settings in format 2.
///
/// Each setting by its own name and with its value (those left at that
/// build's default given it), each effect type by Roland's number and each
/// of its settings by Roland's slot, the app's own presets added by their
/// ids.
///
/// # Panics
///
/// If the frozen tables don't read, which their tests rule out.
#[must_use]
#[expect(
    clippy::expect_used,
    reason = "built-in data, checked by its tests: not input from outside"
)]
pub fn into_v2(settings: Settings) -> v2::Settings {
    let tables: Tables = serde_json::from_str(TABLES).expect("the frozen tables");
    v2::Settings {
        favourites: settings.favourites,
        recents: settings.recents,
        channel: settings.channel,
        setup: setup(&tables, settings.setup),
        presets: {
            // Format 1 recorded the app's presets added by name alone, the
            // one data that holds no id (D-69): the first preset still by
            // that name came with the app, a published sound, as all of
            // them were; any other by it is the person's.
            let mut claimed: Vec<&str> = Vec::new();
            settings
                .presets
                .into_iter()
                .map(|preset| v2::Preset {
                    id: preset.id,
                    factory: CLASSIC_IDS
                        .iter()
                        .find(|(name, _)| {
                            *name == preset.name
                                && settings.added.contains(&preset.name)
                                && !claimed.contains(name)
                        })
                        .map(|(name, id)| {
                            claimed.push(name);
                            v2::Factory {
                                kind: v2::Kind::Sound,
                                id: (*id).into(),
                                draft: false,
                            }
                        }),
                    name: preset.name,
                    setup: setup(&tables, preset.setup),
                })
                .collect()
        },
        loaded: settings.loaded,
        added: settings
            .added
            .iter()
            .filter_map(|name| {
                CLASSIC_IDS
                    .iter()
                    .find(|(classic, _)| classic == name)
                    .map(|(_, id)| (*id).to_string())
            })
            .collect(),
        // 1.2.0 kept no names given: each still by an earlier one takes
        // the list's.
        named: BTreeMap::new(),
        keys_still: settings.keys_still,
        loop_delay_ms: settings.loop_delay_ms,
        loop_input_delay_ms: settings.loop_input_delay_ms,
        loop_click: settings.loop_click,
        looper_on: settings.looper_on,
    }
}

/// A setup in format 2, halves read as the parts they were.
fn setup(tables: &Tables, raw: Setup) -> v2::Setup {
    let halves = !raw.mode.is_empty() || raw.upper.is_some();
    let parts = if raw.parts.is_empty() && halves {
        // The upper half was part 1, the lower part 2.
        let mut upper = Part {
            sound: raw.upper,
            edits: raw.upper_edits,
            layers: raw.upper_layers,
            ..Part::default()
        };
        let mut lower = Part {
            sound: raw.lower,
            edits: raw.lower_edits,
            layers: raw.lower_layers,
            ..Part::default()
        };
        // That build's keyboard: C2 (36) to C7 (96); a split at C4 (60)
        // unless kept.
        match raw.mode.as_str() {
            "Split" => {
                let split = raw
                    .split
                    .filter(|split| (37..=96).contains(split))
                    .unwrap_or(60);
                upper.low = split;
                lower.high = split - 1;
                Vec::from([upper, lower])
            }
            "Layer" => Vec::from([upper, lower]),
            _ => Vec::from([upper]),
        }
    } else {
        raw.parts
    };
    v2::Setup {
        parts: parts
            .into_iter()
            .enumerate()
            .map(|(index, part)| v2::Part {
                values: part_values(tables, index, &part.edits),
                sound: part.sound,
                low: part.low,
                high: part.high,
                muted: part.muted,
                midi_only: part.midi_only,
                layers: part.layers.iter().filter_map(|byte| layer(*byte)).collect(),
                kit: part.kit.iter().map(|byte| kit(*byte)).collect(),
            })
            .collect(),
        keyboard: keyboard_values(tables, &raw.system_edits),
        song: raw.song,
    }
}

/// Part `index`'s every setting: as changed, else that build's default.
fn part_values(tables: &Tables, index: usize, edits: &[Edit]) -> Vec<v2::Value> {
    tables
        .part
        .iter()
        .filter_map(|(name, defaults)| {
            let control: Control = serde_json::from_str(name).ok()?;
            let value = edited(edits, control).or_else(|| defaults.get(index).copied())?;
            Some(v2::Value {
                setting: setting(control)?,
                value,
            })
        })
        .collect()
}

/// The keyboard's every setting: as changed, else that build's default;
/// each effect's type as Roland's number and, with a type, its every
/// setting by Roland's slot.
fn keyboard_values(tables: &Tables, edits: &[Edit]) -> Vec<v2::Value> {
    let mut values: Vec<v2::Value> = Vec::new();
    for (name, &default) in &tables.keyboard {
        let Ok(control) = serde_json::from_str::<Control>(name) else {
            continue;
        };
        let mut value = edited(edits, control).unwrap_or(default);
        if let Control::EffectType(unit) = control {
            // Its place in that build's list, from 1; 0 the sound's own.
            let kind = usize::try_from(value - 1)
                .ok()
                .and_then(|index| tables.effect_types.get(index));
            value = kind.map_or(0, |kind| kind.number);
            if let Some(kind) = kind {
                values.extend(effect_settings(kind, unit, edits));
            }
        }
        if let Some(setting) = setting(control) {
            values.push(v2::Value { setting, value });
        }
    }
    values
}

/// An effect's every setting by Roland's slot: as changed, else that
/// build's default for its type.
fn effect_settings<'a>(
    kind: &'a EffectType,
    unit: Unit,
    edits: &'a [Edit],
) -> impl Iterator<Item = v2::Value> + 'a {
    kind.slots
        .iter()
        .zip(&kind.defaults)
        .zip(0..)
        .map(move |((&slot, &default), n)| v2::Value {
            setting: v2::Setting::EffectSetting {
                unit: v2_unit(unit),
                slot,
            },
            value: edited(edits, Control::EffectSetting(unit, n)).unwrap_or(default),
        })
}

/// `control`'s value among `edits`, if it was changed.
fn edited(edits: &[Edit], control: Control) -> Option<i16> {
    edits
        .iter()
        .find(|edit| edit.control == control)
        .map(|edit| edit.value)
}

const fn v2_unit(unit: Unit) -> v2::Unit {
    match unit {
        Unit::One => v2::Unit::Effect1,
        Unit::Two => v2::Unit::Effect2,
        Unit::Keyboard => v2::Unit::KeyboardEffect,
    }
}

/// Format 2's name for a format-1 setting; none for the keyboard's own
/// playing preferences, which format 1 never kept, nor for effect
/// settings, which go by slot ([`effect_settings`]).
const fn setting(control: Control) -> Option<v2::Setting> {
    use v2::Setting as S;
    Some(match control {
        Control::Level => S::Level,
        Control::Pan => S::Pan,
        Control::Mono => S::Mono,
        Control::Legato => S::Legato,
        Control::Glide => S::Glide,
        Control::GlideTime => S::GlideTime,
        Control::VelocitySens => S::VelocitySensitivity,
        Control::Cutoff => S::Cutoff,
        Control::Resonance => S::Resonance,
        Control::Attack => S::Attack,
        Control::Decay => S::Decay,
        Control::Release => S::Release,
        Control::VibratoRate => S::VibratoRate,
        Control::VibratoDepth => S::VibratoDepth,
        Control::VibratoDelay => S::VibratoDelay,
        Control::ReverbSend => S::ReverbSend,
        Control::ChorusSend => S::ChorusSend,
        Control::ReverbSwitch => S::ReverbSwitch,
        Control::ChorusSwitch => S::ChorusSwitch,
        Control::ReverbLevel => S::ReverbLevel,
        Control::ChorusLevel => S::ChorusLevel,
        Control::Octave => S::Octave,
        Control::CoarseTune => S::CoarseTune,
        Control::FineTune => S::FineTune,
        Control::BendRange => S::BendRange,
        Control::Temperament => S::Temperament,
        Control::TuningKey => S::TuningKey,
        Control::ReverbType => S::ReverbType,
        Control::ReverbTime => S::ReverbTime,
        Control::ReverbFeedback => S::ReverbFeedback,
        Control::Tempo => S::Tempo,
        Control::ChorusType => S::ChorusType,
        Control::ChorusDepth => S::ChorusDepth,
        Control::ChorusRate => S::ChorusRate,
        Control::ChorusFeedback => S::ChorusFeedback,
        Control::AnalogFeel => S::AnalogFeel,
        Control::StretchTune => S::StretchTune,
        Control::LegatoRetrigger => S::LegatoRetrigger,
        Control::GlideMode => S::GlideMode,
        Control::GlideType => S::GlideType,
        Control::GlideStart => S::GlideStart,
        Control::Effect => S::Effect,
        Control::EffectType(unit) => S::EffectType {
            unit: v2_unit(unit),
        },
        Control::EffectReverb(unit) => S::EffectReverb {
            unit: v2_unit(unit),
        },
        Control::EffectChorus(unit) => S::EffectChorus {
            unit: v2_unit(unit),
        },
        Control::EffectControlSource(unit, control) => S::EffectControlSource {
            unit: v2_unit(unit),
            control,
        },
        Control::EffectControlTarget(unit, control) => S::EffectControlTarget {
            unit: v2_unit(unit),
            control,
        },
        Control::EffectControlAmount(unit, control) => S::EffectControlAmount {
            unit: v2_unit(unit),
            control,
        },
        Control::EffectChain => S::EffectChain,
        Control::JunoDepth => S::JunoDepth,
        Control::JunoPreDelay => S::JunoPreDelay,
        Control::JunoRate => S::JunoRate,
        Control::EffectSetting(..)
        | Control::KeyVelocity
        | Control::KeyCurve
        | Control::MasterTune
        | Control::Transpose => return None,
    })
}

/// A layer byte in format 2: block 0 the tone mix table, 1–4 a tone, 5
/// the common settings; none for another block.
const fn layer(byte: Byte) -> Option<v2::LayerByte> {
    let block = match byte.block {
        0 => v2::LayerBlock::Mix,
        1 => v2::LayerBlock::Tone1,
        2 => v2::LayerBlock::Tone2,
        3 => v2::LayerBlock::Tone3,
        4 => v2::LayerBlock::Tone4,
        5 => v2::LayerBlock::Common,
        _ => return None,
    };
    Some(v2::LayerByte {
        block,
        index: byte.index,
        value: byte.value,
        was: byte.was,
    })
}

/// A kit byte in format 2: block 0 the common settings, else a key's MIDI
/// note.
const fn kit(byte: Byte) -> v2::KitByte {
    v2::KitByte {
        block: if byte.block == 0 {
            v2::KitBlock::Common
        } else {
            v2::KitBlock::Key(byte.block)
        },
        index: byte.index,
        value: byte.value,
        was: byte.was,
    }
}
