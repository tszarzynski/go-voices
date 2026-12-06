//! A drum kit in the Layers tab: its keys as pads, and the key shown's
//! settings in cards.

use super::*;
use alloc::collections::BTreeSet;

use crate::kit::{self, Kit, WAVES};

/// Why the kit can't be shown yet, if it can't: until its common settings
/// are back (its keys follow, each shown as it comes).
pub(super) fn kit_status(model: &Model) -> Option<LayersStatus> {
    if model.edited().kit.has(kit::COMMON) {
        None
    } else if model.midi.connected().next().is_none() {
        Some(LayersStatus::NotConnected)
    } else {
        Some(LayersStatus::Reading)
    }
}

/// The Drum Kit Editor: the part being edited's kit, if it plays one.
pub(super) fn kit_window_view(model: &Model) -> KitWindowView {
    let sound = model.sound(model.editing());
    let drums = layers::drums(model);
    let status = drums.then(|| kit_status(model)).flatten();
    KitWindowView {
        part: u8::try_from(model.editing()).unwrap_or_default(),
        sound: sound.map_or_else(|| "—".into(), |patch| patch.name.clone()),
        category: sound
            .map(|patch| patch.category.name().into())
            .unwrap_or_default(),
        kit: (drums && status.is_none()).then(|| kit_view(model)),
        status,
        edited: drums && !model.edited().kit.edits.is_empty(),
        compare: drums && model.comparable(model.editing()),
        comparing: model.comparing == Some(model.editing()),
        follow: model.kit_follow,
    }
}

/// A key has a drum: one of its waves plays.
fn has_drum(kit: &Kit, key: u8) -> bool {
    (0..WAVES).any(|wave| kit.value(key, wave, KeyControl::WaveSwitch) == Some(1))
}

/// Key `key` is changed from the kit's own.
fn key_edited(kit: &Kit, key: u8) -> bool {
    kit.edits.keys().any(|&(block, _)| block == key)
}

/// The part being edited's kit: its pads, and the key shown's settings.
pub(super) fn kit_view(model: &Model) -> KitView {
    let kit = &model.edited().kit;
    let key = model.key;
    let name = |key: u8| kit.key_name(key).unwrap_or_default();
    // Whole octaves, C to B, from the lowest drum (or the key shown) to the
    // highest: laid out as the keys are.
    let drums: Vec<u8> = kit::KEYS
        .filter(|&each| each == key || has_drum(kit, each))
        .collect();
    let low = drums
        .first()
        .map_or(key, |&low| low - low % 12)
        .max(*kit::KEYS.start());
    let high = drums
        .last()
        .map_or(key, |&high| high - high % 12 + 11)
        .min(*kit::KEYS.end());
    let pads = (low..=high)
        .map(|each| KeyPadView {
            key: each,
            note: go_keys::note_name(each),
            name: name(each),
            drum: has_drum(kit, each),
            black: matches!(each % 12, 1 | 3 | 6 | 8 | 10),
            selected: each == key,
            edited: key_edited(kit, each),
            choke: choke(kit, each),
        })
        .collect();
    KitView {
        name: kit.name().unwrap_or_default(),
        pads,
        title: if kit.has(key) {
            format!("{} · {}", go_keys::note_name(key), name(key))
        } else {
            format!("{} · reading…", go_keys::note_name(key))
        },
        groups: key_groups(model),
        waves: key_waves(model),
        whole: kit.ready(),
        copied: model
            .copied_key
            .as_deref()
            .map_or_else(String::new, |bytes| {
                let name = kit::key_name_of(bytes);
                if name.is_empty() {
                    "a key".into()
                } else {
                    name
                }
            }),
    }
}

/// The key shown's own settings, in cards (its waves are apart).
fn key_groups(model: &Model) -> Vec<GroupView> {
    use KeyControl::{
        AlternatePan, AmpAttack, AmpDecay, AmpLevel1, AmpLevel2, AmpRelease, AmpSustain, AmpTime3,
        AmpVelocity, AssignType, ChorusLevel, Cutoff, CutoffVelocity, DryLevel, EnvMode,
        FilterAttack, FilterDecay, FilterDepth, FilterLevel0, FilterLevel1, FilterLevel2,
        FilterLevel4, FilterRelease, FilterSustain, FilterTime3, FilterType, Fine, Level,
        MuteGroup, OneShot, Pan, Pitch, PitchAttack, PitchDecay, PitchDepth, PitchLevel0,
        PitchLevel1, PitchLevel2, PitchLevel3, PitchLevel4, PitchRelease, PitchTime3, RandomPan,
        RandomPitch, Resonance, ReverbLevel, VelocityControl,
    };
    let kit = &model.edited().kit;
    if !kit.has(model.key) {
        return Vec::new();
    }
    let group = |title: &str, controls: &[KeyControl]| key_group(model, title, controls);
    let envelope = |title, lead, times, levels| envelope_group(model, title, lead, times, levels);
    Vec::from([
        group("Sound", &[Level, Pan, Pitch, Fine]),
        group("Filter", &[FilterType, Cutoff, Resonance, CutoffVelocity]),
        envelope(
            "Amp envelope",
            &[AmpVelocity],
            [AmpAttack, AmpDecay, AmpTime3, AmpRelease],
            [
                None,
                Some(AmpLevel1),
                Some(AmpLevel2),
                Some(AmpSustain),
                None,
            ],
        ),
        envelope(
            "Filter envelope",
            &[FilterDepth],
            [FilterAttack, FilterDecay, FilterTime3, FilterRelease],
            [
                FilterLevel0,
                FilterLevel1,
                FilterLevel2,
                FilterSustain,
                FilterLevel4,
            ]
            .map(Some),
        ),
        envelope(
            "Pitch envelope",
            &[PitchDepth],
            [PitchAttack, PitchDecay, PitchTime3, PitchRelease],
            [
                PitchLevel0,
                PitchLevel1,
                PitchLevel2,
                PitchLevel3,
                PitchLevel4,
            ]
            .map(Some),
        ),
        GroupView {
            note: choked_with(model),
            ..group(
                "Hits",
                &[MuteGroup, AssignType, OneShot, EnvMode, VelocityControl],
            )
        },
        group("Random", &[RandomPitch, RandomPan, AlternatePan]),
        group("Sends", &[DryLevel, ChorusLevel, ReverbLevel]),
    ])
}

/// A card of the key shown's settings.
/// Key `key`'s choke group, 0 if none or it isn't back.
fn choke(kit: &kit::Kit, key: u8) -> u8 {
    kit.value(key, 0, KeyControl::MuteGroup)
        .and_then(|group| u8::try_from(group).ok())
        .unwrap_or_default()
}

/// The keys the key shown chokes and is choked by: `Choke group 1, with
/// F#2 Closed Hat and A#2 Open Hat.` Empty if it's in none.
fn choked_with(model: &Model) -> String {
    let kit = &model.edited().kit;
    let group = choke(kit, model.key);
    if group == 0 {
        return String::new();
    }
    let others: Vec<String> = kit::KEYS
        .filter(|&key| key != model.key && has_drum(kit, key) && choke(kit, key) == group)
        .map(|key| {
            format!(
                "{} {}",
                go_keys::note_name(key),
                kit.key_name(key).unwrap_or_default()
            )
        })
        .collect();
    match others.as_slice() {
        [] => format!("Choke group {group}: no other key in it yet."),
        [one] => format!("Choke group {group}, with {one}."),
        [rest @ .., last] => format!("Choke group {group}, with {} and {last}.", rest.join(", ")),
    }
}

fn key_group(model: &Model, title: &str, controls: &[KeyControl]) -> GroupView {
    GroupView {
        lines: Vec::new(),
        title: title.into(),
        note: String::new(),
        controls: controls
            .iter()
            .map(|&control| key_control_view(model, 0, control))
            .collect(),
        envelope: Vec::new(),
        steps: Vec::new(),
        steps_from: 0,
    }
}

/// An envelope's card: what leads it, its times, then its levels on a line
/// of their own, drawn as a shape. Levels are 0–127, or −63 to +63 for the
/// pitch's; the amp's first and last are none (silence).
fn envelope_group(
    model: &Model,
    title: &str,
    lead: &[KeyControl],
    times: [KeyControl; 4],
    levels: [Option<KeyControl>; 5],
) -> GroupView {
    let kit = &model.edited().kit;
    let value = |control| i32::from(kit.value(model.key, 0, control).unwrap_or_default());
    let level = |control: Option<KeyControl>| {
        control.map_or(0, |control: KeyControl| {
            let value = value(control);
            let value = if control.range().0 < 0 {
                (value + 63) * 127 / 126
            } else {
                value
            };
            u16::try_from(value.clamp(0, 127) * 1000 / 127).unwrap_or_default()
        })
    };
    let time =
        |control| u16::try_from(value(control).clamp(0, 127) * 200 / 127).unwrap_or_default();
    let shown: Vec<KeyControl> = lead
        .iter()
        .copied()
        .chain(times)
        .chain(levels.into_iter().flatten())
        .collect();
    GroupView {
        lines: levels
            .into_iter()
            .flatten()
            .take(1)
            .map(|control| Setting::Key { wave: 0, control })
            .collect(),
        envelope: crate::layer::shape(levels.map(level), times.map(time))
            .into_iter()
            .map(|(x, y)| PointView { x, y })
            .collect(),
        ..key_group(model, title, &shown)
    }
}

/// The key shown's four waves, each with its settings; with Waves by
/// velocity on, the softest and hardest hit each plays at too.
fn key_waves(model: &Model) -> Vec<KeyWaveView> {
    use KeyControl::{
        VelocityControl, WaveCoarse, WaveFine, WaveLevel, WavePan, WaveSwitch, WaveVelocityHigh,
        WaveVelocityLow,
    };
    let kit = &model.edited().kit;
    if !kit.has(model.key) {
        return Vec::new();
    }
    let by_velocity = kit.value(model.key, 0, VelocityControl) == Some(1);
    let mut controls = Vec::from([WaveSwitch, WaveLevel, WaveCoarse, WaveFine, WavePan]);
    if by_velocity {
        controls.extend([WaveVelocityLow, WaveVelocityHigh]);
    }
    (0..WAVES)
        .map(|wave| {
            let (name, detail) = wave_name(model, wave);
            KeyWaveView {
                wave,
                title: format!("Wave {}", wave + 1),
                name,
                detail,
                on: kit.value(model.key, wave, WaveSwitch) == Some(1),
                edited: kit::wave_changed(model, wave),
                group: GroupView {
                    lines: Vec::new(),
                    title: format!("Wave {} sound", wave + 1),
                    note: String::new(),
                    controls: controls
                        .iter()
                        .map(|&control| key_control_view(model, wave, control))
                        .collect(),
                    envelope: Vec::new(),
                    steps: Vec::new(),
                    steps_from: 0,
                },
            }
        })
        .collect()
}

/// Wave `wave` of the key shown: its name and where it is. By number where
/// the app has no name for it (most likely a wave the GO:KEYS hasn't,
/// which is silent).
fn wave_name(model: &Model, wave: u8) -> (String, String) {
    wave_name_of(model, model.key, wave)
}

/// Wave `wave` of key `key`: its name and where it is.
fn wave_name_of(model: &Model, key: u8, wave: u8) -> (String, String) {
    let Some((group, number)) = kit::wave_of(model, key, wave) else {
        return (String::new(), String::new());
    };
    match model.waves.get(group, number) {
        Some(found) => (
            found.shown_name().into(),
            model.waves.right_of(found).map_or_else(
                || format!("Group {group} · {number}"),
                |right| format!("Group {group} · {number}–{} stereo", right.number),
            ),
        ),
        None if number == 0 => ("No wave".into(), format!("Group {group} · 0")),
        None => (
            format!("Wave {number}"),
            format!("Group {group} · {number}, not on the GO:KEYS"),
        ),
    }
}

/// A setting of the key shown (for wave `wave`).
fn key_control_view(model: &Model, wave: u8, control: KeyControl) -> ControlView {
    let kit = &model.edited().kit;
    let value = kit.value(model.key, wave, control).unwrap_or_default();
    let (min, max) = control.range();
    ControlView {
        setting: Setting::Key { wave, control },
        label: control.label().into(),
        text: control.text(value),
        value,
        min,
        max,
        edited: kit.value_was(model.key, wave, control) != Some(value),
        active: true,
        sound_value: None,
        choices: choices(control.choices()),
        kind: kind(control.choices(), value, false),
    }
}

/// The kit's changed settings, key by key: each named with its key and
/// where it's shown (`D2 Snare · Amp envelope · Decay`), a wave by name.
pub(super) fn changed_kit(model: &Model) -> Vec<ChangedView> {
    let kit = &model.edited().kit;
    let keys: BTreeSet<u8> = kit.edits.keys().map(|&(block, _)| block).collect();
    keys.into_iter()
        .filter(|&key| key != kit::COMMON && kit.has(key))
        .flat_map(|key| {
            let drum = format!(
                "{} {}",
                go_keys::note_name(key),
                kit.key_name(key).unwrap_or_default()
            );
            let named = (0..kit::NAME_SIZE)
                .filter_map(|index| u8::try_from(index).ok())
                .any(|index| kit.byte((key, index)) != kit.was((key, index)));
            let name = named.then(|| ChangedView {
                change: Change::KeyName(key),
                label: format!("{} · Name", go_keys::note_name(key)),
                text: kit.key_name(key).unwrap_or_default(),
            });
            name.into_iter()
                .chain(
                    KeyControl::iter()
                        .filter(|control| {
                            !matches!(
                                control,
                                KeyControl::WaveGroup
                                    | KeyControl::WaveRight
                                    | KeyControl::WaveGroupType
                            )
                        })
                        .flat_map(move |control| {
                            let waves = if control.of_wave() { 0..WAVES } else { 0..1 };
                            waves.map(move |wave| (control, wave))
                        })
                        .filter_map(move |(control, wave)| {
                            let changed = if control == KeyControl::Wave {
                                kit::wave_of(model, key, wave) != was_wave(model, key, wave)
                            } else {
                                kit.value(key, wave, control) != kit.value_was(key, wave, control)
                            };
                            if !changed {
                                return None;
                            }
                            let value = kit.value(key, wave, control)?;
                            let (label, text) = if control == KeyControl::Wave {
                                (
                                    format!("{drum} · Wave {}", wave + 1),
                                    wave_name_of(model, key, wave).0,
                                )
                            } else if control.of_wave() {
                                (
                                    format!("{drum} · Wave {} · {}", wave + 1, control.label()),
                                    control.text(value),
                                )
                            } else {
                                (
                                    format!("{drum} · {} · {}", card_of(control), control.label()),
                                    control.text(value),
                                )
                            };
                            Some(ChangedView {
                                change: Change::Key { key, wave, control },
                                label,
                                text,
                            })
                        }),
                )
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Wave `wave` of key `key` as the kit had it.
fn was_wave(model: &Model, key: u8, wave: u8) -> Option<(u16, u16)> {
    let kit = &model.edited().kit;
    let value = |control| {
        kit.value_was(key, wave, control)
            .and_then(|value| u16::try_from(value).ok())
    };
    Some((value(KeyControl::WaveGroup)?, value(KeyControl::Wave)?))
}

/// The card a key's setting is in.
const fn card_of(control: KeyControl) -> &'static str {
    use KeyControl as K;
    match control {
        K::FilterType | K::Cutoff | K::Resonance | K::CutoffVelocity => "Filter",
        K::AmpVelocity
        | K::AmpAttack
        | K::AmpDecay
        | K::AmpTime3
        | K::AmpRelease
        | K::AmpLevel1
        | K::AmpLevel2
        | K::AmpSustain => "Amp envelope",
        K::FilterDepth
        | K::FilterAttack
        | K::FilterDecay
        | K::FilterTime3
        | K::FilterRelease
        | K::FilterLevel0
        | K::FilterLevel1
        | K::FilterLevel2
        | K::FilterSustain
        | K::FilterLevel4 => "Filter envelope",
        K::PitchDepth
        | K::PitchAttack
        | K::PitchDecay
        | K::PitchTime3
        | K::PitchRelease
        | K::PitchLevel0
        | K::PitchLevel1
        | K::PitchLevel2
        | K::PitchLevel3
        | K::PitchLevel4 => "Pitch envelope",
        K::MuteGroup | K::AssignType | K::OneShot | K::EnvMode | K::VelocityControl => "Hits",
        K::RandomPitch | K::RandomPan | K::AlternatePan => "Random",
        K::DryLevel | K::ChorusLevel | K::ReverbLevel => "Sends",
        _ => "Sound",
    }
}
