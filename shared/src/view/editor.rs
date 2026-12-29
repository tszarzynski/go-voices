//! The Edit panel: its tabs, the settings in groups, and the Sound tab.

use super::*;
#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use crate::words;
use crate::{kit, roland};

/// Every one of the editor's settings and blocks, explained.
#[must_use]
pub fn texts() -> ShowTexts {
    let part = Control::in_panel_order(Control::every()).map(|control| SettingText {
        setting: Setting::Part(control),
        help: roland::with_name(control.help(), roland::part(control)),
    });
    let layer = Section::iter()
        .flat_map(Section::groups)
        .flat_map(|&(_, controls)| controls)
        .map(|&control| SettingText {
            setting: Setting::Layer(control),
            help: roland::with_name(control.help(), Some(roland::layer(control))),
        });
    // A kit key's: a wave's for each of its waves.
    let key = KeyControl::iter()
        .filter(|control| !control.help().is_empty())
        .flat_map(|control| {
            let waves = if control.of_wave() {
                0..kit::WAVES
            } else {
                0..1
            };
            waves.map(move |wave| SettingText {
                setting: Setting::Key { wave, control },
                help: roland::with_name(control.help(), control.roland()),
            })
        });
    ShowTexts {
        settings: part.chain(layer).chain(key).collect(),
        blocks: Section::iter()
            .map(|section| BlockText {
                section,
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
    // A knob's From sound sits past its values: not one to turn to.
    let max = match sound {
        Some(at) if at == max && control.choices().is_empty() => max - 1,
        _ => max,
    };
    ControlView {
        setting: Setting::Part(control),
        label: control.label().into(),
        about: String::new(),
        text: match control {
            Control::Effect if model.chained() => {
                effects::route_name(Unit::routed(value), true).into()
            }
            _ => control.text(value),
        },
        value,
        min,
        max,
        edited: value != model.default_value(control),
        // The sound's own settings need the part's sound to come back to.
        // Nor what the P-6 sets while it leads (the tempo).
        active: control.active(|other| model.value(other))
            && (control.sound_s().is_none() || model.sound(model.editing()).is_some())
            && !model.led_by_p6(control),
        sound_value: sound,
        choices: match control {
            Control::EffectType(_) => type_choices(control.choices()),
            // In a chain, where the part joins it.
            Control::Effect if model.chained() => Unit::ALL
                .into_iter()
                .zip(0..)
                .map(|(unit, value)| ChoiceView {
                    value,
                    label: effects::route_name(unit, true).into(),
                    group: String::new(),
                })
                .collect(),
            _ => choices(control.choices()),
        },
        kind: kind(control.choices(), value, control.stepped()),
    }
}

/// An effect's types, each under its group, the groups in the menu's
/// order and each alphabetical; From sound or Off first, on its own. Their values are
/// Roland's type numbers, which presets keep.
fn type_choices(all: Choices) -> Vec<ChoiceView> {
    let mut listed: Vec<(Option<TypeGroup>, ChoiceView)> = choices(all)
        .into_iter()
        .map(|choice| {
            let group = Unit::kind(choice.value).map(|kind| kind.group);
            let view = ChoiceView {
                group: group.map(TypeGroup::title).unwrap_or_default().into(),
                ..choice
            };
            (group, view)
        })
        .collect();
    listed.sort_by_cached_key(|(group, choice)| {
        // From sound and Off (no group) as they come, ahead of the rest.
        let name = group.map_or_else(String::new, |_| choice.label.to_lowercase());
        (*group, name)
    });
    listed.into_iter().map(|(_, choice)| choice).collect()
}

/// A setting's choices, for a picker; empty for a knob.
pub(super) fn choices(choices: Choices) -> Vec<ChoiceView> {
    choices
        .iter()
        .map(|(value, label)| ChoiceView {
            value,
            label: label.into(),
            group: String::new(),
        })
        .collect()
}

/// How a setting with these choices, at `value`, is set: `stepped`, a run
/// of numbers.
pub(super) fn kind(choices: Choices, value: i16, stepped: bool) -> ControlKind {
    let values: Vec<i16> = choices.iter().map(|(value, _)| value).collect();
    match values[..] {
        [] => ControlKind::Knob,
        _ if stepped => ControlKind::Steps,
        // A switch only for off and on; two of anything else, a menu.
        [first, second] if choices.is_switch() => {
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
        about: words::about(&control.text(value)).into(),
        text: control.text(value),
        value,
        min,
        max,
        edited: edited(model, control),
        active: layer_active(model, control),
        sound_value: None,
        choices: choices(control.choices()),
        kind: if control.is_velocity_curve() {
            ControlKind::Curves
        } else {
            kind(control.choices(), value, false)
        },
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
            icon: CardIcon::None,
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
            steps_from: 0,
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
    if model.edited().layers.ready() {
        None
    } else if model.keyboards().next().is_none() {
        Some(LayersStatus::NotConnected)
    } else if model.edited().layers.failed() {
        Some(LayersStatus::Failed)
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
        kit: changed_kit(model),
    });
    let edited = match &changed {
        Some(list) => !list.part.is_empty() || !list.layers.is_empty() || !list.kit.is_empty(),
        None if model.tab == Tab::Part => Control::part_controls()
            .any(|control| model.value(control) != model.default_value(control)),
        None => !model.edited().layers.edits.is_empty() || !model.edited().kit.edits.is_empty(),
    };
    EditorView {
        title,
        // The effect and sends are in the Effects sheet, a line opening it.
        groups: if model.tab == Tab::Part {
            groups(
                model,
                &Control::GROUPS
                    .into_iter()
                    .filter(|group| group.name != GroupName::EffectSends)
                    .collect::<Vec<_>>(),
            )
        } else {
            Vec::new()
        },
        edited,
        compare: compare_view(model),
        tabs: [Tab::Part, Tab::Layers, Tab::Changed]
            .into_iter()
            // On the Mac, layers and kits have their own windows.
            .filter(|&tab| tab != Tab::Layers || model.platform != crate::Platform::Mac)
            .map(|tab| TabView {
                tab,
                selected: model.tab == tab,
            })
            .collect(),
        layers: (model.tab == Tab::Layers && !layers::drums(model)).then(|| layers_view(model)),
        drum_kit: (model.tab == Tab::Layers && layers::drums(model)).then(|| {
            let status = kit_status(model);
            KitTabView {
                kit: status.is_none().then(|| kit_view(model)),
                status,
            }
        }),
        kit: layers::drums(model),
        changed,
        effects: if model.tab == Tab::Part {
            effects_line(model)
        } else {
            String::new()
        },
        layers_line: if model.tab == Tab::Part && !layers::drums(model) {
            changes_line(changed_layers(model).len(), "the sound")
        } else {
            String::new()
        },
        kit_line: if model.tab == Tab::Part && layers::drums(model) {
            changes_line(changed_kit(model).len(), "the kit")
        } else {
            String::new()
        },
    }
}

/// How many settings are changed, for the lines that open the editor
/// windows: `As the sound was made`, `1 setting changed`.
fn changes_line(count: usize, what: &str) -> String {
    match count {
        0 => format!("As {what} was made"),
        1 => "1 setting changed".into(),
        _ => format!("{count} settings changed"),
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
            words::MODULATION.into(),
        )))
        .collect();
    let row = |change: Change, label: String| {
        let (layer, control) = match change {
            Change::Layer { layer, control } => (layer, control),
            Change::Sound(control) => (0, control),
            Change::Part(_)
            | Change::Wave(_)
            | Change::Route(_)
            | Change::Key { .. }
            | Change::KeyName(_) => {
                return None;
            }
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
    own_rows
        .chain(sound_rows)
        .chain(changed_routes(model))
        .collect()
}

/// The sound's other routes changed, each whole: `Modulation · Route 4`,
/// what drives it and what it moves now (`Velocity → Cutoff`, or
/// `Removed`).
fn changed_routes(model: &Model) -> Vec<ChangedView> {
    let layers = &model.edited().layers;
    let byte = layers.sound();
    // The red pad's, unless it's only the first free one: a route removed
    // may have become that.
    let pad = layer::modulation_route(byte).filter(|&route| byte(layer::route_source(route)) != 0);
    (0..layer::ROUTE_COUNT)
        .filter(|&route| Some(route) != pad)
        .filter(|&route| layer::route_changed(route, byte, |place| layers.was(place)))
        .map(|route| {
            let source = byte(layer::route_source(route));
            let targets: Vec<&str> = (0..layer::ROUTE_TARGETS)
                .map(|target| layer::route_value(route, RoutePart::Target(target), byte))
                .filter(|&target| target != 0)
                .map(|target| layer::target_name(u8::try_from(target).unwrap_or_default()))
                .collect();
            ChangedView {
                change: Change::Route(route),
                label: format!("Modulation · Route {}", route + 1),
                text: if source == 0 {
                    "Removed".into()
                } else if targets.is_empty() {
                    layer::source_name(source)
                } else {
                    format!("{} → {}", layer::source_name(source), targets.join(", "))
                },
            }
        })
        .collect()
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

/// The keyboard sheet's cards: the tempo and the keys (the effects have
/// their own sheet).
pub(super) fn keyboard_groups(model: &Model) -> Vec<GroupView> {
    [
        (GroupName::Tempo, CardIcon::Tempo),
        (GroupName::Keys, CardIcon::Keys),
    ]
    .into_iter()
    .flat_map(|(name, icon)| {
        groups(model, &[Control::group(name)])
            .into_iter()
            .map(move |group| GroupView { icon, ..group })
    })
    .collect()
}

/// Settings in their groups.
pub(super) fn groups(model: &Model, groups: &[Group]) -> Vec<GroupView> {
    // A kit's part: only what does something on drums.
    let kit = layers::drums(model);
    groups
        .iter()
        .map(|group| GroupView {
            icon: CardIcon::None,
            title: group.title.into(),
            note: if group
                .controls
                .iter()
                .any(|&control| model.led_by_p6(control))
            {
                "The P-6 sets it while it's connected: the keyboard follows its tempo.".into()
            } else if model.looper_on && group.controls.contains(&Control::Tempo) {
                format!("The Looper's too, with no P-6. {}", group.note)
            } else {
                group.note.into()
            },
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
                .filter(|control| !kit || control.on_kit())
                .map(|&control| control_view(model, control))
                .collect(),
            envelope: Vec::new(),
            steps: Vec::new(),
            steps_from: 0,
        })
        .filter(|group| !group.controls.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part::Control;

    #[test]
    fn every_filter_type_says_what_it_does() {
        let filter = [words::LOW_PASS, words::HIGH_PASS];
        for choice in [
            LayerControl::FilterType.choices(),
            crate::kit::KeyControl::FilterType.choices(),
        ]
        .into_iter()
        .flat_map(choices)
        .filter(|choice| choice.label != words::OFF)
        {
            assert_ne!(words::about(&choice.label), "", "{}", choice.label);
        }
        // The effects' filters: each setting whose choices include one.
        let mut found = 0;
        for kind in &crate::mfx::TYPES {
            for param in kind
                .settings
                .iter()
                .filter(|p| p.names().iter().any(|n| filter.contains(n)))
            {
                found += 1;
                let (min, max) = param.range();
                for value in min..=max {
                    if param.text(value) != words::OFF {
                        assert_ne!(
                            param.about_value(value),
                            "",
                            "{} {}",
                            kind.name,
                            param.text(value)
                        );
                    }
                }
            }
        }
        assert!(found > 3, "the effects' filters found");
        // Auto Wah's are the wah's width, not low and band pass.
        let wah = crate::mfx::TYPES
            .iter()
            .find(|kind| kind.name == words::AUTO_WAH)
            .unwrap();
        assert_ne!(
            wah.settings[0].about_value(0),
            words::about(words::LOW_PASS)
        );
    }

    #[test]
    fn the_effect_types_are_alphabetical_in_each_group() {
        let listed = type_choices(Control::EffectType(Unit::One).choices());
        for group in TypeGroup::ALL.map(TypeGroup::title) {
            let names: Vec<String> = listed
                .iter()
                .filter(|choice| choice.group == group)
                .map(|choice| choice.label.to_lowercase())
                .collect();
            assert!(names.is_sorted(), "{group}: {names:?}");
            assert!(!names.is_empty(), "{group}");
        }
        assert!(listed[0].group.is_empty(), "the sound's own first");
    }

    #[test]
    fn only_a_switch_is_a_toggle_two_other_choices_are_both_shown() {
        let off_on = Choices::Switch(&["Off", "On"]);
        assert_eq!(
            kind(off_on, 1, false),
            ControlKind::Toggle { on: true, next: 0 }
        );
        let noise = Choices::Named(&["White", "Pink"]);
        assert_eq!(kind(noise, 1, false), ControlKind::Choices);
    }
}
