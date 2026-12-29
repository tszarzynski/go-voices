//! The app's types to and from the newest format ([`v2`]): the one place
//! they meet what's kept.
//!
//! Both directions match every case, with no catch-all, so a setting added
//! to or renamed in the app stops the build here until it's given its name
//! in the file. The file's names never follow the app's.
//!
//! The app holds only what differs from each setting's default (invariant
//! 7); the file holds every value. Saving fills the defaults in; reading
//! leaves out those still at today's default, so a default changed later
//! leaves a kept value as it was.

use alloc::{string::String, sync::Arc, vec::Vec};

use looper::clip::{Note, Playback};

use super::v2;
use crate::{
    mfx::Slot,
    part::{Control, Edit, Scope, Unit},
    parts,
    settings::{
        ClipSong, Factory, Kind, KitEdit, LayerEdit, PartSetup, Preset, Settings, Setup, Song,
        TrackSong,
    },
};

/// The settings in the newest format.
#[must_use]
pub fn to_v2(settings: &Settings) -> v2::Settings {
    v2::Settings {
        favourites: settings.favourites.clone(),
        recents: settings.recents.clone(),
        channel: settings.channel,
        setup: setup_to_v2(&settings.setup),
        presets: settings
            .presets
            .iter()
            .map(|preset| v2::Preset {
                id: preset.id,
                name: preset.name.clone(),
                factory: preset.factory.clone().map(factory_to_v2),
                setup: setup_to_v2(&preset.setup),
            })
            .collect(),
        loaded: settings.loaded,
        added: settings.added.clone(),
        named: settings.named.clone(),
        keys_still: settings.keys_still,
        loop_delay_ms: settings.loop_delay_ms,
        loop_input_delay_ms: settings.loop_input_delay_ms,
        loop_click: settings.loop_click,
        looper_on: settings.looper_on,
    }
}

/// The settings kept in the newest format, as the app holds them.
#[must_use]
pub fn from_v2(kept: v2::Settings) -> Settings {
    Settings {
        favourites: kept.favourites,
        recents: kept.recents,
        channel: kept.channel,
        setup: setup_from_v2(kept.setup),
        presets: kept
            .presets
            .into_iter()
            .map(|preset| Preset {
                id: preset.id,
                name: preset.name,
                factory: preset.factory.and_then(factory_from_v2),
                setup: setup_from_v2(preset.setup),
            })
            .collect(),
        loaded: kept.loaded,
        added: kept.added,
        named: kept.named,
        keys_still: kept.keys_still,
        loop_delay_ms: kept.loop_delay_ms,
        loop_input_delay_ms: kept.loop_input_delay_ms,
        loop_click: kept.loop_click,
        looper_on: kept.looper_on,
    }
}

/// A setup in the newest format: every setting with its value.
#[must_use]
pub fn setup_to_v2(setup: &Setup) -> v2::Setup {
    v2::Setup {
        parts: setup
            .parts
            .iter()
            .enumerate()
            .map(|(index, part)| v2::Part {
                sound: part.sound.clone(),
                low: part.low,
                high: part.high,
                muted: part.muted,
                midi_only: part.midi_only,
                values: every_value(&part.edits, Control::part_controls(), parts::scope(index)),
                layers: part
                    .layers
                    .iter()
                    .filter_map(|&edit| layer_to_v2(edit))
                    .collect(),
                kit: part.kit.iter().map(|&edit| kit_to_v2(edit)).collect(),
            })
            .collect(),
        keyboard: keyboard_to_v2(&setup.system_edits),
        song: song_to_v2(&setup.song),
    }
}

/// A setup kept in the newest format, as the app holds it: each setting
/// that differs from its default.
#[must_use]
pub fn setup_from_v2(kept: v2::Setup) -> Setup {
    Setup {
        parts: kept
            .parts
            .into_iter()
            .enumerate()
            .map(|(index, part)| PartSetup {
                edits: changed(&part.values, &[], parts::scope(index)),
                sound: part.sound,
                low: part.low,
                high: part.high,
                muted: part.muted,
                midi_only: part.midi_only,
                layers: part
                    .layers
                    .iter()
                    .map(|&byte| layer_from_v2(byte))
                    .collect(),
                kit: part
                    .kit
                    .iter()
                    .filter_map(|&byte| kit_from_v2(byte))
                    .collect(),
            })
            .collect(),
        system_edits: changed(&kept.keyboard, &kept.keyboard, Scope::Keyboard),
        song: song_from_v2(kept.song),
    }
}

/// `controls`' every value, from `edits` or its default in `scope`, and
/// any other edit besides.
fn every_value(
    edits: &[Edit],
    controls: impl Iterator<Item = Control>,
    scope: Scope,
) -> Vec<v2::Value> {
    let mut all: Vec<Control> = controls.collect();
    let others: Vec<Control> = edits
        .iter()
        .map(|edit| edit.control)
        .filter(|control| !all.contains(control))
        .collect();
    all.extend(others);
    let values = all
        .into_iter()
        .filter_map(|control| {
            let value = edits
                .iter()
                .find(|edit| edit.control == control)
                .map_or_else(|| control.default(scope), |edit| edit.value);
            Some(v2::Value {
                setting: setting(control)?,
                value,
            })
        })
        .collect::<Vec<_>>();
    in_format_order(values)
}

/// Values in the format's own order (its settings' as `v2` lists them),
/// never the app's: a change to the Edit panel changes no file.
fn in_format_order(mut values: Vec<v2::Value>) -> Vec<v2::Value> {
    values.sort_by_key(|value| value.setting);
    values
}

/// The keyboard's every value; each effect's settings, with a type, by
/// Roland's slot.
fn keyboard_to_v2(edits: &[Edit]) -> Vec<v2::Value> {
    let mut values = every_value(edits, Control::keyboard_controls(), Scope::Keyboard);
    for unit in Unit::ALL {
        let Some(kind) = edits
            .iter()
            .find(|edit| edit.control == Control::EffectType(unit))
            .and_then(|edit| Unit::kind(edit.value))
        else {
            continue;
        };
        for param in kind.settings {
            let value = edits
                .iter()
                .find(|edit| edit.control == Control::EffectSetting(unit, param.slot))
                .map_or(param.default, |edit| edit.value);
            values.push(v2::Value {
                setting: v2::Setting::EffectSetting {
                    unit: unit_to_v2(unit),
                    slot: param.slot.0,
                },
                value,
            });
        }
    }
    in_format_order(values)
}

/// The values that differ from their default in `scope`: an effect's
/// setting from its type's, the type found among `keyboard`.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other setting through `control`, itself exhaustive"
)]
fn changed(values: &[v2::Value], keyboard: &[v2::Value], scope: Scope) -> Vec<Edit> {
    values
        .iter()
        .filter_map(|kept| {
            let (control, default) = match kept.setting {
                v2::Setting::EffectSetting { unit, slot } => {
                    let unit = unit_from_v2(unit);
                    let kind = keyboard
                        .iter()
                        .find(|value| {
                            value.setting
                                == v2::Setting::EffectType {
                                    unit: unit_to_v2(unit),
                                }
                        })
                        .and_then(|value| Unit::kind(value.value))?;
                    let param = kind.setting(Slot(slot))?;
                    (Control::EffectSetting(unit, Slot(slot)), param.default)
                }
                setting => {
                    let control = control(setting)?;
                    (control, control.default(scope))
                }
            };
            (kept.value != default).then_some(Edit {
                control,
                value: kept.value,
            })
        })
        .collect()
}

const fn unit_to_v2(unit: Unit) -> v2::Unit {
    match unit {
        Unit::One => v2::Unit::Effect1,
        Unit::Two => v2::Unit::Effect2,
        Unit::Keyboard => v2::Unit::KeyboardEffect,
    }
}

const fn unit_from_v2(unit: v2::Unit) -> Unit {
    match unit {
        v2::Unit::Effect1 => Unit::One,
        v2::Unit::Effect2 => Unit::Two,
        v2::Unit::KeyboardEffect => Unit::Keyboard,
    }
}

/// The file's name for an app setting; none for the keyboard's own playing
/// preferences, which are read from it, never kept, nor for an effect's
/// setting, kept by slot ([`keyboard_to_v2`]).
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
            unit: unit_to_v2(unit),
        },
        Control::EffectReverb(unit) => S::EffectReverb {
            unit: unit_to_v2(unit),
        },
        Control::EffectChorus(unit) => S::EffectChorus {
            unit: unit_to_v2(unit),
        },
        Control::EffectControlSource(unit, control) => S::EffectControlSource {
            unit: unit_to_v2(unit),
            control,
        },
        Control::EffectControlTarget(unit, control) => S::EffectControlTarget {
            unit: unit_to_v2(unit),
            control,
        },
        Control::EffectControlAmount(unit, control) => S::EffectControlAmount {
            unit: unit_to_v2(unit),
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

/// The app's setting for a name in the file; none for an effect's setting,
/// which needs its type ([`changed`]).
const fn control(setting: v2::Setting) -> Option<Control> {
    use v2::Setting as S;
    Some(match setting {
        S::Level => Control::Level,
        S::Pan => Control::Pan,
        S::Mono => Control::Mono,
        S::Legato => Control::Legato,
        S::Glide => Control::Glide,
        S::GlideTime => Control::GlideTime,
        S::VelocitySensitivity => Control::VelocitySens,
        S::Cutoff => Control::Cutoff,
        S::Resonance => Control::Resonance,
        S::Attack => Control::Attack,
        S::Decay => Control::Decay,
        S::Release => Control::Release,
        S::VibratoRate => Control::VibratoRate,
        S::VibratoDepth => Control::VibratoDepth,
        S::VibratoDelay => Control::VibratoDelay,
        S::ReverbSend => Control::ReverbSend,
        S::ChorusSend => Control::ChorusSend,
        S::ReverbSwitch => Control::ReverbSwitch,
        S::ChorusSwitch => Control::ChorusSwitch,
        S::ReverbLevel => Control::ReverbLevel,
        S::ChorusLevel => Control::ChorusLevel,
        S::Octave => Control::Octave,
        S::CoarseTune => Control::CoarseTune,
        S::FineTune => Control::FineTune,
        S::BendRange => Control::BendRange,
        S::Temperament => Control::Temperament,
        S::TuningKey => Control::TuningKey,
        S::ReverbType => Control::ReverbType,
        S::ReverbTime => Control::ReverbTime,
        S::ReverbFeedback => Control::ReverbFeedback,
        S::Tempo => Control::Tempo,
        S::ChorusType => Control::ChorusType,
        S::ChorusDepth => Control::ChorusDepth,
        S::ChorusRate => Control::ChorusRate,
        S::ChorusFeedback => Control::ChorusFeedback,
        S::AnalogFeel => Control::AnalogFeel,
        S::StretchTune => Control::StretchTune,
        S::LegatoRetrigger => Control::LegatoRetrigger,
        S::GlideMode => Control::GlideMode,
        S::GlideType => Control::GlideType,
        S::GlideStart => Control::GlideStart,
        S::Effect => Control::Effect,
        S::EffectType { unit } => Control::EffectType(unit_from_v2(unit)),
        S::EffectReverb { unit } => Control::EffectReverb(unit_from_v2(unit)),
        S::EffectChorus { unit } => Control::EffectChorus(unit_from_v2(unit)),
        S::EffectControlSource { unit, control } => {
            Control::EffectControlSource(unit_from_v2(unit), control)
        }
        S::EffectControlTarget { unit, control } => {
            Control::EffectControlTarget(unit_from_v2(unit), control)
        }
        S::EffectControlAmount { unit, control } => {
            Control::EffectControlAmount(unit_from_v2(unit), control)
        }
        S::EffectChain => Control::EffectChain,
        S::JunoDepth => Control::JunoDepth,
        S::JunoPreDelay => Control::JunoPreDelay,
        S::JunoRate => Control::JunoRate,
        S::EffectSetting { .. } => return None,
    })
}

/// A layer byte in the file; none for a block the app doesn't have.
const fn layer_to_v2(edit: LayerEdit) -> Option<v2::LayerByte> {
    let block = match edit.block {
        0 => v2::LayerBlock::Mix,
        1 => v2::LayerBlock::Tone1,
        2 => v2::LayerBlock::Tone2,
        3 => v2::LayerBlock::Tone3,
        4 => v2::LayerBlock::Tone4,
        crate::layer::COMMON => v2::LayerBlock::Common,
        _ => return None,
    };
    Some(v2::LayerByte {
        block,
        index: edit.index,
        value: edit.value,
        was: edit.was,
    })
}

const fn layer_from_v2(byte: v2::LayerByte) -> LayerEdit {
    LayerEdit {
        block: match byte.block {
            v2::LayerBlock::Mix => 0,
            v2::LayerBlock::Tone1 => 1,
            v2::LayerBlock::Tone2 => 2,
            v2::LayerBlock::Tone3 => 3,
            v2::LayerBlock::Tone4 => 4,
            v2::LayerBlock::Common => crate::layer::COMMON,
        },
        index: byte.index,
        value: byte.value,
        was: byte.was,
    }
}

const fn kit_to_v2(edit: KitEdit) -> v2::KitByte {
    v2::KitByte {
        block: if edit.block == crate::kit::COMMON {
            v2::KitBlock::Common
        } else {
            v2::KitBlock::Key(edit.block)
        },
        index: edit.index,
        value: edit.value,
        was: edit.was,
    }
}

/// A kit byte as the app holds it; none for a key the app's kits can't
/// have (its block would read as the common settings).
const fn kit_from_v2(byte: v2::KitByte) -> Option<KitEdit> {
    let block = match byte.block {
        v2::KitBlock::Common => crate::kit::COMMON,
        v2::KitBlock::Key(note) if note == crate::kit::COMMON => return None,
        v2::KitBlock::Key(note) => note,
    };
    Some(KitEdit {
        block,
        index: byte.index,
        value: byte.value,
        was: byte.was,
    })
}

fn song_to_v2(song: &Song) -> v2::Song {
    v2::Song {
        quantise: song.quantise,
        scenes: song.scenes.clone(),
        tracks: song
            .tracks
            .iter()
            .map(|track| v2::Track {
                muted: track.muted,
                from_keys: track.from_keys,
                length: track.length,
                clips: track
                    .clips
                    .iter()
                    .map(|clip| v2::Clip {
                        name: clip.name.clone(),
                        bars: clip.bars,
                        notes: clip
                            .notes
                            .iter()
                            .map(|note| (note.tick, note.note, note.velocity))
                            .collect(),
                        once: clip.playback != Playback::Loops,
                        stops: clip.playback == Playback::Stops,
                    })
                    .collect(),
            })
            .collect(),
    }
}

/// What a clip kept as `once` and `stops` does when it's launched: only a
/// one-shot stops; `stops` alone, as no build saves, loops.
const fn playback(once: bool, stops: bool) -> Playback {
    match (once, stops) {
        (false, _) => Playback::Loops,
        (true, false) => Playback::GoesBack,
        (true, true) => Playback::Stops,
    }
}

fn song_from_v2(song: v2::Song) -> Song {
    Song {
        quantise: song.quantise,
        scenes: song.scenes,
        tracks: song
            .tracks
            .into_iter()
            .map(|track| TrackSong {
                muted: track.muted,
                from_keys: track.from_keys,
                length: track.length,
                clips: track
                    .clips
                    .into_iter()
                    .map(|clip| ClipSong {
                        name: clip.name,
                        bars: clip.bars,
                        notes: Arc::new(
                            clip.notes
                                .into_iter()
                                .map(|(tick, note, velocity)| Note {
                                    tick,
                                    note,
                                    velocity,
                                })
                                .collect(),
                        ),
                        playback: playback(clip.once, clip.stops),
                    })
                    .collect(),
            })
            .collect(),
    }
}

/// A preset that came with the app, as format 2 keeps it.
fn factory_to_v2(factory: Factory) -> v2::Factory {
    v2::Factory {
        kind: match factory.kind {
            Kind::Sound => v2::Kind::Sound,
            Kind::Backing => v2::Kind::Backing,
        },
        id: factory.id,
        draft: factory.draft,
    }
}

/// A preset that came with the app, as format 2 kept it. The person's own,
/// unmarked: a demo song, which the app no longer has (16 Dec 2026), and a
/// mark without the id that says which of the app's it is (kept only by
/// builds from source before 16 Dec 2026): never guessed by name.
pub(super) fn factory_from_v2(factory: v2::Factory) -> Option<Factory> {
    factory_of(factory.kind, factory.id, factory.draft)
}

/// The mark of one of the app's own presets, of `kind`, by `id`: none
/// without an id, nor for a demo.
fn factory_of(kind: v2::Kind, id: String, draft: bool) -> Option<Factory> {
    if id.is_empty() {
        return None;
    }
    let kind = match kind {
        v2::Kind::Sound => Kind::Sound,
        v2::Kind::Backing => Kind::Backing,
        v2::Kind::Demo => return None,
    };
    Some(Factory { kind, id, draft })
}

/// One of the app's own presets from `data/classics.json`: its id, and
/// the preset as the app holds it, with no preset id till it's added; a
/// draft if it isn't published.
pub(super) fn classic_from_v2(classic: v2::Classic) -> (String, Preset) {
    let draft = classic.published.is_empty();
    let preset = Preset {
        id: 0,
        name: classic.name,
        factory: factory_of(classic.kind, classic.id.clone(), draft),
        setup: setup_from_v2(classic.setup),
    };
    (classic.id, preset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mfx;

    #[test]
    fn mfx_types_have_their_settings_by_slot() {
        // Each slot once in a type, so reading by slot is one setting.
        for kind in &mfx::TYPES {
            let mut slots: Vec<u8> = kind.settings.iter().map(|param| param.slot.0).collect();
            slots.dedup();
            assert_eq!(slots.len(), kind.settings.len(), "{}", kind.name);
        }
    }

    #[test]
    fn a_clip_s_playback_is_kept_as_once_and_stops() {
        let kept = |playback| {
            let clip = ClipSong {
                playback,
                ..ClipSong::default()
            };
            let song = song_to_v2(&Song {
                tracks: vec![TrackSong {
                    clips: vec![clip],
                    ..TrackSong::default()
                }],
                ..Song::default()
            });
            let clip = &song.tracks[0].clips[0];
            (clip.once, clip.stops)
        };
        assert_eq!(kept(Playback::Loops), (false, false));
        assert_eq!(kept(Playback::GoesBack), (true, false));
        assert_eq!(kept(Playback::Stops), (true, true));
        assert_eq!(
            playback(false, true),
            Playback::Loops,
            "only a one-shot stops"
        );
    }
}
