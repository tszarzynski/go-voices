//! The Edit panel: its tabs, the settings in groups, and the Sound tab.

#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use super::*;

/// Every one of the editor's settings and blocks, explained.
#[must_use]
pub fn texts() -> ShowTexts {
    let effect_types = Unit::ALL.map(Control::EffectType);
    let part = Control::GROUPS
        .iter()
        .chain(&Control::KEYBOARD_GROUPS)
        .flat_map(|group| group.controls)
        .chain(&effect_types)
        .map(|&control| SettingText {
            setting: Setting::Part(control),
            help: control.help().into(),
        });
    let layer = Section::iter()
        .flat_map(Section::groups)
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

/// A setting of the part being edited, or of the whole keyboard.
pub(super) fn control_view(model: &Model, control: Control) -> ControlView {
    let value = model.value(control);
    let (min, max) = control.range();
    let sound = control.sound_value();
    // A knob's Sound's sits past its values: not one to turn to.
    let max = match sound {
        Some(at) if at == max && control.choices().is_empty() => max - 1,
        _ => max,
    };
    ControlView {
        setting: Setting::Part(control),
        label: control.label().into(),
        text: control.text(value),
        value,
        min,
        max,
        edited: value != model.default_value(control),
        // The sound's own settings need the part's sound to come back to.
        active: control.active(|other| model.value(other))
            && (control.sound_s().is_none() || model.sound(model.editing()).is_some()),
        sound_value: sound,
        choices: choices(control.choices()),
        kind: kind(control.choices(), value, control.stepped()),
    }
}

/// A setting's choices, for a picker; empty for a knob.
pub(super) fn choices(choices: Choices) -> Vec<ChoiceView> {
    choices
        .iter()
        .map(|(value, label)| ChoiceView {
            value,
            label: label.into(),
        })
        .collect()
}

/// How a setting with these choices, at `value`, is set: `stepped`, a run
/// of numbers.
fn kind(choices: Choices, value: i16, stepped: bool) -> ControlKind {
    let values: Vec<i16> = choices.iter().map(|(value, _)| value).collect();
    match values[..] {
        [] => ControlKind::Knob,
        _ if stepped => ControlKind::Steps,
        [first, second] => {
            let on = value == second;
            ControlKind::Toggle {
                on,
                next: if on { first } else { second },
            }
        }
        _ => ControlKind::Choices,
    }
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
        active: layer_active(model, control),
        sound_value: None,
        choices: choices(control.choices()),
        kind: kind(control.choices(), value, false),
    }
}

/// Whether the selected layer's setting changes the sound, by the sound's
/// other settings.
fn layer_active(model: &Model, control: LayerControl) -> bool {
    control.applies(model.layer, model.edited().layers.sound())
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
    let route = layer::modulation_route(byte);
    groups
        .iter()
        .map(|&(title, controls)| GroupView {
            lines: Vec::new(),
            title: title.into(),
            note: group_note(
                controls,
                route,
                LayerControl::VelocityControl.value(0, byte),
            )
            .into(),
            // The keys' and velocities' ends are dragged on the mix's lanes,
            // not turned; the modulation route's settings only if the sound
            // has one.
            controls: controls
                .iter()
                .filter(|&&control| {
                    !matches!(
                        control,
                        LayerControl::KeyLow
                            | LayerControl::KeyHigh
                            | LayerControl::VelocityLow
                            | LayerControl::VelocityHigh
                    ) && !control.is_step()
                        && (route.is_some() || !control.is_modulation())
                })
                .map(|&control| layer_control_view(model, control))
                .collect(),
            steps: controls
                .iter()
                .filter(|control| control.is_step())
                .map(|&control| layer_control_view(model, control))
                .collect(),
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
            "Hold the red pad and its modulation (CC 1) builds up, wherever you touch: it moves \
             these by up to their amounts (negative the other way), on the layers that follow. \
             Sliding along it bends the pitch, as the silver pad does (Part › Bend range)."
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

/// The Edit panel: its title, its tabs and the tab showing.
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
    let title = match model.tab {
        Tab::Part => format!("Part · {part} · {sound}"),
        Tab::Layers => format!("Layers · {whose}"),
        Tab::Changed => format!("Changed · {whose}"),
    };
    let changed = (model.tab == Tab::Changed).then(|| ChangesView {
        part: changed_part(model),
        layers: changed_layers(model),
    });
    let edited = match &changed {
        Some(list) => !list.part.is_empty() || !list.layers.is_empty(),
        None if model.tab == Tab::Part => Control::part_controls()
            .any(|control| model.value(control) != model.default_value(control)),
        None => !model.edited().layers.edits.is_empty(),
    };
    EditorView {
        title,
        groups: if model.tab == Tab::Part {
            groups(model, &Control::GROUPS)
        } else {
            Vec::new()
        },
        edited,
        compare: model.comparable(model.editing()),
        comparing: model.comparing == Some(model.editing()),
        tabs: [Tab::Part, Tab::Layers, Tab::Changed]
            .into_iter()
            .map(|tab| TabView {
                tab,
                selected: model.tab == tab,
            })
            .collect(),
        layers: (model.tab == Tab::Layers).then(|| layers_view(model)),
        changed,
    }
}

/// The part being edited's changed settings, in the Part tab's order.
fn changed_part(model: &Model) -> Vec<ChangedView> {
    let edits = &model.edited().edits;
    Control::part_controls()
        .filter_map(|control| {
            let &value = edits.get(&control)?;
            Some(ChangedView {
                change: Change::Part(control),
                label: control.name().into(),
                text: control.text(value),
            })
        })
        .collect()
}

/// The changed settings of the part being edited's sound, in the Layers
/// tab's order: each layer's, then the whole sound's.
fn changed_layers(model: &Model) -> Vec<ChangedView> {
    let layers = &model.edited().layers;
    if layers.edits.is_empty() || !layers.ready() {
        return Vec::new();
    }
    // Every setting, named where it is: its block, and whether the layer
    // follows the red pad. Its switch and its wave come first.
    let settings: Vec<(LayerControl, String)> = Section::iter()
        .flat_map(|section| {
            section.groups().iter().flat_map(move |&(group, controls)| {
                controls
                    .iter()
                    .map(move |&control| (control, place_name(section, group, control)))
            })
        })
        .chain(iter::once((
            LayerControl::FollowsModulation,
            "Modulation".into(),
        )))
        .collect();
    let row = |change: Change, label: String| {
        let (layer, control) = match change {
            Change::Layer { layer, control } => (layer, control),
            Change::Sound(control) => (0, control),
            Change::Part(_) | Change::Wave(_) => return None,
        };
        let value = layers::value_of_layer(model, control, layer)?;
        (layers::original_of(model, control, layer)? != value).then(|| ChangedView {
            change,
            label,
            text: control.text(value),
        })
    };
    // A layer's own, and whether it follows the red pad, which is its own
    // too.
    let own = |control: LayerControl| {
        !control.is_whole_sound() || control == LayerControl::FollowsModulation
    };
    let own_rows = (0..layer::LAYERS).flat_map(|layer| {
        let name = format!("Layer {}", layer + 1);
        let switch = row(
            Change::Layer {
                layer,
                control: LayerControl::Switch,
            },
            name.clone(),
        );
        let wave = changed_wave(model, layer, &name);
        let rest = settings
            .iter()
            .filter(|&&(control, _)| own(control))
            .filter_map(move |&(control, ref place)| {
                row(
                    Change::Layer { layer, control },
                    format!("{name} · {place}"),
                )
            });
        switch.into_iter().chain(wave).chain(rest)
    });
    let sound_rows = settings
        .iter()
        .filter(|&&(control, _)| !own(control))
        .filter_map(|(control, place)| row(Change::Sound(*control), place.clone()));
    own_rows.chain(sound_rows).collect()
}

/// Layer `layer`'s wave, if it's changed: named `Layer 2 · Wave`.
fn changed_wave(model: &Model, layer: u8, name: &str) -> Option<ChangedView> {
    layers::wave_changed(model, layer).then(|| ChangedView {
        change: Change::Wave(layer),
        label: format!("{name} · {}", Section::Wave.title()),
        text: layers::wave_name(model, layer),
    })
}

/// A layer setting's place, named for the Changed tab: its block, and its
/// group where the block has two of its label (`Amp · Bias · Level`). A
/// structure's label names only its layers, so it takes its group's name
/// first (`Mix · Combining 1 & 2`).
fn place_name(section: Section, group: &str, control: LayerControl) -> String {
    let label = control.label();
    let twice = section
        .groups()
        .iter()
        .flat_map(|&(_, controls)| controls)
        .filter(|other| other.label() == label)
        .count()
        > 1;
    let block = section.title();
    if matches!(
        control,
        LayerControl::Structure12 | LayerControl::Structure34
    ) {
        format!("{block} · {group} {label}")
    } else if twice {
        format!("{block} · {group} · {label}")
    } else {
        format!("{block} · {label}")
    }
}

/// The keyboard sheet's cards: the reverb and chorus, the three effects,
/// then the tempo.
pub(super) fn keyboard_groups(model: &Model) -> Vec<GroupView> {
    let (reverb_and_chorus, rest) = Control::KEYBOARD_GROUPS.split_at(2);
    let mut views = groups(model, reverb_and_chorus);
    views.extend(Unit::ALL.map(|unit| effect_group(model, unit)));
    views.extend(groups(model, rest));
    views
}

/// An effect's card: its type, then that type's own settings.
fn effect_group(model: &Model, unit: Unit) -> GroupView {
    let settings = model.effect(unit).map_or(&[][..], |kind| kind.settings);
    let setting = |n: usize| Control::EffectSetting(unit, u8::try_from(n).unwrap_or_default());
    GroupView {
        title: unit.title().into(),
        note: match unit {
            Unit::Keyboard => "After Effect 1 and 2, on every part.",
            Unit::One | Unit::Two => {
                "For the parts whose Effect is this one. Sound's: the effect the first such part's sound comes with."
            }
        }
        .into(),
        // The type's settings under its type.
        lines: (!settings.is_empty())
            .then(|| Setting::Part(setting(0)))
            .into_iter()
            .collect(),
        controls: iter::once(control_view(model, Control::EffectType(unit)))
            .chain(
                settings
                    .iter()
                    .enumerate()
                    .map(|(n, param)| effect_setting_view(model, setting(n), param)),
            )
            .collect(),
        envelope: Vec::new(),
        steps: Vec::new(),
    }
}

/// An effect's setting, as its type has it.
fn effect_setting_view(model: &Model, control: Control, param: &Param) -> ControlView {
    let value = model.value(control);
    let (min, max) = param.range();
    let named = Choices::Named(param.names());
    ControlView {
        setting: Setting::Part(control),
        label: param.label.into(),
        text: param.text(value),
        value,
        min,
        max,
        edited: value != model.default_value(control),
        active: true,
        sound_value: None,
        choices: choices(named),
        kind: kind(named, value, false),
    }
}

/// Settings in their groups.
pub(super) fn groups(model: &Model, groups: &[Group]) -> Vec<GroupView> {
    groups
        .iter()
        .map(|group| GroupView {
            title: group.title.into(),
            note: group.note.into(),
            lines: group
                .lines
                .iter()
                .map(|&control| Setting::Part(control))
                .collect(),
            // Only those that do something as the others are set.
            controls: group
                .controls
                .iter()
                .filter(|control| control.applies(|other| model.value(other)))
                .map(|&control| control_view(model, control))
                .collect(),
            envelope: Vec::new(),
            steps: Vec::new(),
        })
        .collect()
}
