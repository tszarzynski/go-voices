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
        whole: kit.ready(),
    }
}

/// The key shown's settings: the key's own cards, then a card for each
/// wave that plays (the first always).
fn key_groups(model: &Model) -> Vec<GroupView> {
    use KeyControl::{
        AmpAttack, AmpDecay, AmpRelease, AmpVelocity, AssignType, ChorusLevel, CutoffVelocity,
        DryLevel, EnvMode, FilterType, Fine, Level, MuteGroup, OneShot, Pan, Pitch, PitchAttack,
        PitchDecay, PitchDepth, RandomPitch, Resonance, ReverbLevel, WaveCoarse, WaveLevel,
        WavePan, WaveSwitch,
    };
    let kit = &model.edited().kit;
    if !kit.has(model.key) {
        return Vec::new();
    }
    let group = |title: &str, controls: &[KeyControl]| GroupView {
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
    };
    let mut groups = Vec::from([
        group("Sound", &[Level, Pan, Pitch, Fine]),
        group("Amp", &[AmpAttack, AmpDecay, AmpRelease, AmpVelocity]),
        group(
            "Filter",
            &[FilterType, KeyControl::Cutoff, Resonance, CutoffVelocity],
        ),
        group("Pitch envelope", &[PitchDepth, PitchAttack, PitchDecay]),
        group(
            "Hits",
            &[MuteGroup, AssignType, OneShot, EnvMode, RandomPitch],
        ),
        group("Sends", &[DryLevel, ChorusLevel, ReverbLevel]),
    ]);
    for wave in 0..WAVES {
        if wave > 0 && kit.value(model.key, wave, WaveSwitch) != Some(1) {
            continue;
        }
        groups.push(GroupView {
            lines: Vec::new(),
            title: format!("Wave {} · {}", wave + 1, wave_name(model, wave)),
            note: String::new(),
            controls: [WaveSwitch, WaveLevel, WaveCoarse, WavePan]
                .into_iter()
                .map(|control| key_control_view(model, wave, control))
                .collect(),
            envelope: Vec::new(),
            steps: Vec::new(),
            steps_from: 0,
        });
    }
    groups
}

/// Wave `wave` of the key shown, by name: by number where the app has no
/// name for it (most likely a wave the GO:KEYS hasn't, which is silent).
fn wave_name(model: &Model, wave: u8) -> String {
    let kit = &model.edited().kit;
    let value = |control| kit.value(model.key, wave, control).unwrap_or_default();
    let group = u16::try_from(value(KeyControl::WaveGroup)).unwrap_or_default();
    let number = u16::try_from(value(KeyControl::Wave)).unwrap_or_default();
    model.waves.get(group, number).map_or_else(
        || format!("{number}, not on the GO:KEYS"),
        |wave| wave.shown_name().into(),
    )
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
