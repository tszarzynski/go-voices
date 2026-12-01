//! The Edit panel: its tabs, the settings in groups, and the Sound tab.

#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use super::*;

/// Every one of the editor's settings and blocks, explained.
#[must_use]
pub fn texts() -> ShowTexts {
    let part = Control::GROUPS
        .iter()
        .chain(&Control::KEYBOARD_GROUPS)
        .flat_map(|group| group.controls)
        .map(|&control| SettingText {
            setting: Setting::Part(control),
            help: control.help().into(),
        });
    let layer = Section::iter()
        .flat_map(Section::groups)
        .chain(&layer::WHOLE_SOUND_GROUPS)
        .flat_map(|&(_, controls)| controls)
        .map(|&control| SettingText {
            setting: Setting::Layer(control),
            help: control.help().into(),
        });
    ShowTexts {
        settings: part.chain(layer).collect(),
        blocks: Section::iter()
            .map(|section| BlockText {
                name: section.title().into(),
                what: section.what().into(),
            })
            .collect(),
    }
}

pub(super) fn control_view(model: &Model, control: Control) -> ControlView {
    let value = model.value(control);
    let (min, max) = control.range();
    ControlView {
        setting: Setting::Part(control),
        label: control.label().into(),
        text: control.text(value),
        value,
        min,
        max,
        edited: value != model.default_value(control),
        choices: choices(control.choices()),
    }
}

pub(super) fn choices(choices: Choices) -> Vec<ChoiceView> {
    choices
        .iter()
        .map(|(value, label)| ChoiceView {
            value,
            label: label.into(),
        })
        .collect()
}

/// A setting of the selected layer.
pub(super) fn layer_control_view(model: &Model, control: LayerControl) -> ControlView {
    let value = layers::value(model, control).unwrap_or_default();
    let (min, max) = control.range();
    ControlView {
        setting: Setting::Layer(control),
        label: control.label().into(),
        text: control.text(value),
        value,
        min,
        max,
        edited: edited(model, control),
        choices: choices(control.choices()),
    }
}

/// Whether the selected layer's setting is changed from the sound's.
pub(super) fn edited(model: &Model, control: LayerControl) -> bool {
    layers::original(model, control) != layers::value(model, control)
}

/// The selected layer's settings, in groups.
pub(super) fn layer_groups(model: &Model) -> Vec<GroupView> {
    groups_of(model, model.section.groups())
}

/// These layer settings, in groups.
pub(super) fn groups_of(model: &Model, groups: &[(&str, &[LayerControl])]) -> Vec<GroupView> {
    let sounds = &model.edited().layers;
    let byte = sounds.sound();
    let key =
        |control: LayerControl| u8::try_from(control.value(model.layer, byte)).unwrap_or_default();
    let route = layer::modulation_route(byte);
    groups
        .iter()
        .map(|&(title, controls)| GroupView {
            title: title.into(),
            note: group_note(
                controls,
                route,
                LayerControl::VelocityControl.value(0, byte),
            )
            .into(),
            // The keys' ends are dragged on the keyboard, not turned; the
            // modulation route's settings only if the sound has one.
            controls: controls
                .iter()
                .filter(|&&control| {
                    !matches!(control, LayerControl::KeyLow | LayerControl::KeyHigh)
                        && !control.is_step()
                        && (route.is_some() || !control.is_modulation())
                })
                .map(|&control| layer_control_view(model, control))
                .collect(),
            steps: controls
                .iter()
                .filter(|control| control.is_step())
                .map(|&control| layer_control_view(model, control))
                .collect(),
            keys: controls
                .contains(&LayerControl::KeyLow)
                .then(|| KeyRangeView {
                    low: layer_control_view(model, LayerControl::KeyLow),
                    high: layer_control_view(model, LayerControl::KeyHigh),
                    fade_low: key(LayerControl::KeyFadeLow),
                    fade_high: key(LayerControl::KeyFadeHigh),
                    text: go_keys::keys_text(key(LayerControl::KeyLow), key(LayerControl::KeyHigh)),
                }),
            // The envelopes' groups, by their attack: drawn as a shape.
            envelope: [
                LayerControl::FilterAttack,
                LayerControl::AmpAttack,
                LayerControl::PitchAttack,
            ]
            .into_iter()
            .find(|attack| controls.contains(attack))
            .map(|attack| {
                match attack {
                    LayerControl::PitchAttack => layer::pitch_envelope(model.layer, byte),
                    _ => layer::envelope(model.layer, attack == LayerControl::AmpAttack, byte),
                }
                .into_iter()
                .map(|(x, y)| PointView { x, y })
                .collect()
            })
            .unwrap_or_default(),
        })
        .collect()
}

/// What a group says, if anything: the Velocity range's that the sound
/// doesn't pick layers by velocity, or the modulation's.
pub(super) fn group_note(
    controls: &[LayerControl],
    route: Option<u8>,
    velocity: i16,
) -> &'static str {
    if controls.contains(&LayerControl::VelocityLow) && velocity != 1 {
        return "This sound doesn't pick its layers by velocity: set Velocity layers to On, in \
                the Mix block, for these to work.";
    }
    modulation_note(controls, route)
}

/// What the Modulation group says: what moves it, or that the sound has no
/// route for it. Nothing for the other groups.
pub(super) fn modulation_note(controls: &[LayerControl], route: Option<u8>) -> &'static str {
    match (
        controls.iter().any(|control| control.is_modulation()),
        route,
    ) {
        (false, _) => "",
        (true, Some(_)) => {
            "What the keyboard's red pad (modulation, CC 1) moves as you press it, and how far. \
             The silver pad bends the pitch instead (Bend range, in Part)."
        }
        (true, None) => "This sound uses all four of its modulation routes for other things.",
    }
}

/// Why the sound can't be edited yet, if it can't.
pub(super) fn sound_status(model: &Model) -> Option<LayersStatus> {
    if layers::drums(model) {
        Some(LayersStatus::Drums)
    } else if model.edited().layers.ready() {
        None
    } else if model.midi.connected().next().is_none() {
        Some(LayersStatus::NotConnected)
    } else {
        Some(LayersStatus::Reading)
    }
}

/// The Sound tab.
pub(super) fn sound_view(model: &Model) -> SoundView {
    let status = sound_status(model);
    SoundView {
        whole: if status.is_some() {
            Vec::new()
        } else {
            groups_of(model, &layer::WHOLE_SOUND_GROUPS)
        },
        status,
    }
}

pub(super) fn editor_view(model: &Model) -> EditorView {
    let sound = model
        .sound(model.editing())
        .map_or("the keyboard's sound", |patch| patch.name.as_str());
    let part = part_label(model.editing());
    // With several parts, which one's sound: two may play the same.
    let whose = if model.parts.len() > 1 {
        format!("{part} · {sound}")
    } else {
        sound.to_string()
    };
    let (title, scope) = match model.tab {
        Tab::Part => (
            format!("Part · {part} · {sound}"),
            format!("{part} · kept when you pick another sound"),
        ),
        Tab::Sound => (
            format!("Sound · {whose}"),
            format!("{whose} · the whole sound · reset when you pick another sound"),
        ),
        Tab::Layers => (
            format!("Layers · {whose}"),
            format!("{whose} · its layers · reset when you pick another sound"),
        ),
    };
    let edits = &model.edited().layers.edits;
    let edited = match model.tab {
        Tab::Part => Control::part_controls()
            .any(|control| model.value(control) != model.default_value(control)),
        Tab::Sound => edits.keys().any(|&place| layer::in_sound_tab(place)),
        Tab::Layers => edits.keys().any(|&place| !layer::in_sound_tab(place)),
    };
    EditorView {
        title,
        scope,
        groups: if model.tab == Tab::Part {
            groups(model, &Control::GROUPS)
        } else {
            Vec::new()
        },
        edited,
        tabs: [Tab::Part, Tab::Sound, Tab::Layers]
            .into_iter()
            .map(|tab| TabView {
                tab,
                selected: model.tab == tab,
            })
            .collect(),
        layers: (model.tab == Tab::Layers).then(|| layers_view(model)),
        sound: (model.tab == Tab::Sound).then(|| sound_view(model)),
    }
}

/// Settings in their groups.
pub(super) fn groups(model: &Model, groups: &[Group]) -> Vec<GroupView> {
    groups
        .iter()
        .map(|group| GroupView {
            title: group.title.into(),
            note: group.note.into(),
            // Only those that do something as the others are set.
            controls: group
                .controls
                .iter()
                .filter(|control| control.applies(|other| model.value(other)))
                .map(|&control| control_view(model, control))
                .collect(),
            envelope: Vec::new(),
            keys: None,
            steps: Vec::new(),
        })
        .collect()
}
