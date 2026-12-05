//! A drum kit in the Layers tab: its keys as pads, and the key shown's
//! settings in cards.

use super::*;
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

/// The Kit window: the part being edited's kit, if it plays one.
pub(super) fn kit_window_view(model: &Model) -> KitWindowView {
    let part = part_label(model.editing());
    let sound = model
        .sound(model.editing())
        .map_or("the keyboard's sound", |patch| patch.name.as_str());
    let drums = layers::drums(model);
    let status = drums.then(|| kit_status(model)).flatten();
    KitWindowView {
        title: format!("{part} · {sound}"),
        kit: (drums && status.is_none()).then(|| kit_view(model)),
        status,
        edited: drums && !model.edited().kit.edits.is_empty(),
        compare: drums && model.comparable(model.editing()),
        comparing: model.comparing == Some(model.editing()),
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
    let pads = kit::KEYS
        .filter(|&each| each == key || has_drum(kit, each))
        .map(|each| KeyPadView {
            key: each,
            note: go_keys::note_name(each),
            name: name(each),
            selected: each == key,
            edited: key_edited(kit, each),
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
        RandomPitch, Resonance, ReverbLevel,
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
        group("Hits", &[MuteGroup, AssignType, OneShot, EnvMode]),
        group("Random", &[RandomPitch, RandomPan, AlternatePan]),
        group("Sends", &[DryLevel, ChorusLevel, ReverbLevel]),
    ])
}

/// A card of the key shown's settings.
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

/// The key shown's four waves, each with its settings.
fn key_waves(model: &Model) -> Vec<KeyWaveView> {
    use KeyControl::{WaveCoarse, WaveFine, WaveLevel, WavePan, WaveSwitch};
    let kit = &model.edited().kit;
    if !kit.has(model.key) {
        return Vec::new();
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
                    controls: [WaveSwitch, WaveLevel, WaveCoarse, WaveFine, WavePan]
                        .into_iter()
                        .map(|control| key_control_view(model, wave, control))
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
    let Some((group, number)) = kit::wave(model, wave) else {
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
