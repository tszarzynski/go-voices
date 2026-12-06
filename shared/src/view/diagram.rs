//! The Layers tab's diagram: the layer pads, the blocks and what moves what.

use core::borrow::Borrow;

#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use super::*;

/// The sound's layers, following the red pad or not; empty if the sound
/// has no route for it.
pub(super) fn follows(model: &Model) -> Vec<FollowView> {
    let sounds = &model.edited().layers;
    let byte = sounds.sound();
    if layer::modulation_route(byte).is_none() {
        return Vec::new();
    }
    (0..layer::LAYERS)
        .map(|layer| FollowView {
            layer,
            label: format!("Layer {}", layer + 1),
            wave: layers::wave_name(model, layer),
            on: layer::follows(layer, byte),
            plays: LayerControl::Switch.value(layer, byte) == 1,
        })
        .collect()
}

/// While the Modulation block is shown, the sound's routes but the red
/// pad's, to edit.
fn routes(model: &Model) -> Vec<RouteView> {
    if model.section != Section::Modulation {
        return Vec::new();
    }
    let sounds = &model.edited().layers;
    let byte = sounds.sound();
    layer::edited_routes(byte)
        .into_iter()
        .map(|route| {
            let view = |part| route_control(model, route, part);
            let source = layer::route_value(route, RoutePart::Source, byte);
            let targets: Vec<RouteTargetView> = (0..layer::ROUTE_TARGETS)
                .map(|target| {
                    let set = layer::route_value(route, RoutePart::Target(target), byte) != 0;
                    let active = |control: ControlView| ControlView {
                        active: set,
                        ..control
                    };
                    RouteTargetView {
                        target: view(RoutePart::Target(target)),
                        amount: active(view(RoutePart::Amount(target))),
                        layers: (0..layer::LAYERS)
                            .map(|layer| active(view(RoutePart::Switch { target, layer })))
                            .collect(),
                    }
                })
                .collect();
            let source_view = view(RoutePart::Source);
            RouteView {
                route,
                title: format!("Route {}", route + 1),
                edited: source_view.edited
                    || targets.iter().any(|target| {
                        target.target.edited
                            || target.amount.edited
                            || target.layers.iter().any(|layer| layer.edited)
                    }),
                note: if layer::source_sent(u8::try_from(source).unwrap_or_default()) {
                    String::new()
                } else {
                    "The GO:KEYS never sends this source: it does nothing here.".into()
                },
                source: source_view,
                targets,
            }
        })
        .collect()
}

/// A part of route `route`, as a setting: its source and targets as
/// choices, an amount as a knob, a layer's switch as Off, On, Reverse.
fn route_control(model: &Model, route: u8, part: RoutePart) -> ControlView {
    let sounds = &model.edited().layers;
    let value = layer::route_value(route, part, sounds.sound());
    let was = layer::route_value(route, part, |place| sounds.was(place).unwrap_or_default());
    let choice = |value: u8, label: String| ChoiceView {
        value: i16::from(value),
        label,
        group: String::new(),
    };
    // The sound's own value is kept among the choices, even one the menu
    // doesn't offer.
    let with_own = |offered: Vec<u8>, name: fn(u8) -> String| {
        let own = u8::try_from(value).unwrap_or_default();
        let mut values = offered;
        if !values.contains(&own) {
            values.insert(0, own);
        }
        values
            .into_iter()
            .map(|value| choice(value, name(value)))
            .collect::<Vec<_>>()
    };
    let (label, choices, min, max) = match part {
        RoutePart::Source => (
            "From".to_string(),
            with_own(layer::ROUTE_SOURCES.into(), layer::source_name),
            0,
            109,
        ),
        RoutePart::Target(n) => (
            format!("Target {}", n + 1),
            with_own(layer::route_target_choices().collect(), |target| {
                layer::target_name(target).into()
            }),
            0,
            33,
        ),
        RoutePart::Amount(n) => (format!("Amount {}", n + 1), Vec::new(), -63, 63),
        RoutePart::Switch { layer, .. } => (
            format!("Layer {}", layer + 1),
            ["Off", "On", "Reverse"]
                .into_iter()
                .zip(0..)
                .map(|(label, value)| choice(value, label.into()))
                .collect(),
            0,
            2,
        ),
    };
    let text = choices
        .iter()
        .find(|choice| choice.value == value)
        .map_or_else(|| codec::number(value, true), |choice| choice.label.clone());
    ControlView {
        setting: Setting::Route { route, part },
        label,
        text,
        value,
        min,
        max,
        edited: value != was,
        active: true,
        sound_value: None,
        kind: if choices.is_empty() {
            ControlKind::Knob
        } else {
            ControlKind::Choices
        },
        choices,
    }
}

/// The sound's layers, for the chips over the Layers tab's diagram.
pub(super) fn layer_cards(model: &Model) -> Vec<LayerCardView> {
    let reached = layers::reached(model);
    let sounds = &model.edited().layers;
    let byte = sounds.sound();
    let key =
        |control: LayerControl, layer| u8::try_from(control.value(layer, byte)).unwrap_or_default();
    (0..layer::LAYERS)
        .map(|layer| {
            let (low, high) = (
                key(LayerControl::KeyLow, layer),
                key(LayerControl::KeyHigh, layer),
            );
            let (velocity_low, velocity_high) = (
                key(LayerControl::VelocityLow, layer),
                key(LayerControl::VelocityHigh, layer),
            );
            LayerCardView {
                layer,
                label: format!("Layer {}", layer + 1),
                wave: layers::wave_name(model, layer),
                on: LayerControl::Switch.value(layer, byte) == 1,
                level: LayerControl::Level.value(layer, byte).to_string(),
                follows: layer::follows(layer, byte),
                // With every layer edited at once, each that plays is.
                selected: reached.contains(&layer),
                chosen: !model.all_layers && layer == model.layer,
                soloed: model.solo == Some(layer),
                edited: sounds
                    .edits
                    .keys()
                    .any(|&place| layer::is_own_setting(layer, place)),
                low,
                high,
                keys: go_keys::keys_text(low, high),
                fade_low: key(LayerControl::KeyFadeLow, layer),
                fade_high: key(LayerControl::KeyFadeHigh, layer),
                velocity_low,
                velocity_high,
                velocity_fade_low: key(LayerControl::VelocityFadeLow, layer),
                velocity_fade_high: key(LayerControl::VelocityFadeHigh, layer),
                detail: [
                    go_keys::keys_text(low, high),
                    layer::velocity_text(velocity_low, velocity_high),
                ]
                .into_iter()
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
            }
        })
        .collect()
}

/// How each pair of layers combines, and whether only one of it plays
/// some notes.
fn pairs(model: &Model) -> Vec<PairView> {
    let byte = model.edited().layers.sound();
    let value = |control: LayerControl, layer| control.value(layer, byte);
    let velocities = value(LayerControl::VelocityControl, 0) == 1;
    // Where a layer plays: its keys within the part's (a note sounds only
    // where both meet), its velocities if they count; `None` if nowhere.
    let part = part_keys(model);
    let plays = |layer| {
        let range = |low, high| (value(low, layer), value(high, layer));
        let (low, high) = range(LayerControl::KeyLow, LayerControl::KeyHigh);
        let keys = (low.max(i16::from(part.low)), high.min(i16::from(part.high)));
        (value(LayerControl::Switch, layer) == 1 && keys.0 <= keys.1).then(|| {
            let velocity = if velocities {
                range(LayerControl::VelocityLow, LayerControl::VelocityHigh)
            } else {
                (0, 0)
            };
            (keys, velocity)
        })
    };
    [
        (LayerControl::Structure12, 0),
        (LayerControl::Structure34, 2),
    ]
    .map(|(structure, first)| {
        let combines = value(structure, first);
        let (one, other) = (plays(first), plays(first + 1));
        PairView {
            layers: Vec::from([first, first + 1]),
            label: structure.short_text(combines),
            partly_apart: combines != 0 && (one.is_some() || other.is_some()) && one != other,
        }
    })
    .into()
}

/// The keys of the part edited.
fn part_keys(model: &Model) -> KeysView {
    model
        .parts
        .get(model.editing())
        .map_or(KeysView { low: 0, high: 127 }, |part| KeysView {
            low: part.low,
            high: part.high,
        })
}

/// The Layers Editor: the part being edited's layers.
pub(super) fn layers_window_view(model: &Model) -> LayersWindowView {
    let sound = model.sound(model.editing());
    LayersWindowView {
        part: u8::try_from(model.editing()).unwrap_or_default(),
        sound: sound.map_or_else(|| "—".into(), |patch| patch.name.clone()),
        category: sound
            .map(|patch| patch.category.name().into())
            .unwrap_or_default(),
        layers: layers_view(model),
        edited: !model.edited().layers.edits.is_empty(),
        compare: model.comparable(model.editing()),
        comparing: model.comparing == Some(model.editing()),
    }
}

/// The Layers tab.
pub(super) fn layers_view(model: &Model) -> LayersView {
    let status = sound_status(model);
    if layers::drums(model) {
        return LayersView {
            status,
            kit: status.is_none().then(|| kit_view(model)),
            first: go_keys::FIRST,
            last: go_keys::LAST,
            ..Default::default()
        };
    }
    if status.is_some() {
        return LayersView {
            status,
            all: model.all_layers,
            section: model.section,
            part: part_keys(model),
            first: go_keys::FIRST,
            last: go_keys::LAST,
            ..Default::default()
        };
    }
    let cards = layer_cards(model);
    let wave = layers::wave(model).map(|(group, number)| {
        let stereo = model
            .waves
            .get(group, number)
            .and_then(|wave| model.waves.right_of(wave));
        WaveView {
            name: layers::wave_name(model, model.layer),
            detail: stereo.map_or_else(
                || format!("Group {group} · {number}"),
                |right| format!("Group {group} · {number}–{} stereo", right.number),
            ),
        }
    });
    // The part shown's groups. A layer's keys and velocities are its own:
    // not edited for every layer at once, and named for the layer.
    let section = model.section;
    let ranges = |group: &GroupView| {
        group
            .controls
            .iter()
            .any(|control| control.setting == Setting::Layer(LayerControl::KeyFadeLow))
    };
    let groups: Vec<GroupView> = layer_groups(model)
        .into_iter()
        .filter(|group| !(model.all_layers && ranges(group)))
        .map(|group| {
            if ranges(&group) {
                GroupView {
                    title: format!("Layer {} · {}", model.layer + 1, group.title.to_lowercase()),
                    ..group
                }
            } else {
                group
            }
        })
        .collect();
    let byte = model.edited().layers.sound();
    let (path, movers, shared) = blocks(model);
    LayersView {
        status: None,
        kit: None,
        cards,
        // The wave is a layer's own: not changed for every layer at once.
        wave: wave.filter(|_| section == Section::Wave && !model.all_layers),
        all: model.all_layers,
        flow: if model.all_layers {
            "All playing layers · how the sound flows".into()
        } else {
            format!("Layer {} · how the sound flows", model.layer + 1)
        },
        path,
        movers,
        shared,
        section,
        note: if model.all_layers && section == Section::Mix {
            "Each layer's keys and velocities are its own: pick a layer to set them.".into()
        } else {
            String::new()
        },
        groups,
        velocity_layers: LayerControl::VelocityControl.value(0, byte) == 1,
        pairs: pairs(model),
        part: part_keys(model),
        routes: routes(model),
        route_free: model.section == Section::Modulation
            && layer::free_route(model.edited().layers.sound()).is_some(),
        follows: if section == Section::Modulation {
            follows(model)
        } else {
            Vec::new()
        },
        paste: model.copied.as_ref().map(|copied| PasteView {
            layer: copied.layer,
            sound: copied.sound.clone(),
        }),
        first: go_keys::FIRST,
        last: go_keys::LAST,
    }
}

/// The diagram's blocks: the selected layer's path (wave, pitch, filter,
/// amp), what moves it (the LFOs, the step LFO) and its range; then the
/// whole sound's, where the layers meet (the mix, the red pad).
pub(super) fn blocks(model: &Model) -> (Vec<BlockView>, Vec<BlockView>, Vec<BlockView>) {
    let diagram = Diagram::new(model);
    (diagram.path(), diagram.movers(), diagram.shared())
}

/// What the diagram's blocks are made from: the sound edited, its selected
/// layer, and the layers an edit reaches.
struct Diagram<'a> {
    model: &'a Model,
    sounds: &'a layers::Layers,
    layer: u8,
    reached: Vec<u8>,
}

impl<'a> Diagram<'a> {
    /// The blocks of the part being edited's sound.
    fn new(model: &'a Model) -> Self {
        Self {
            model,
            sounds: &model.edited().layers,
            layer: model.layer,
            reached: layers::reached(model),
        }
    }

    /// The selected layer's value of `control`.
    fn value(&self, control: LayerControl) -> i16 {
        control.value(self.layer, self.sounds.sound())
    }

    /// Whether a setting is not the same on each layer an edit reaches:
    /// `differs` on any of them.
    fn varies(&self, differs: impl Fn(u8) -> bool) -> bool {
        self.reached.iter().any(|&each| differs(each))
    }

    /// The selected layer's setting, in words; or that it varies.
    fn text(&self, control: LayerControl) -> String {
        let own = self.value(control);
        let byte = self.sounds.sound();
        if self.varies(|each| control.value(each, byte) != own) {
            VARIES.into()
        } else {
            control.text(own)
        }
    }

    /// Whether a block's settings are changed from the sound's.
    fn edited(&self, section: Section) -> bool {
        let edits = &self.sounds.edits;
        section
            .groups()
            .iter()
            .flat_map(|&(_, controls)| controls)
            .any(|&control| edited(self.model, control))
            || (section == Section::Wave
                && layer::wave_places(self.layer).any(|place| edits.contains_key(&place)))
            || (section == Section::Modulation
                && edits.keys().any(|&place| layer::in_modulation(place)))
    }

    /// What an LFO moves: the blocks its depths move.
    fn moved(&self, lfo: &Lfo) -> Vec<Section> {
        let mut sections: Vec<Section> = DEPTH_TARGETS
            .into_iter()
            .zip(lfo.depths)
            .filter(|&(_, depth)| self.value(depth) != 0)
            .map(|(section, _)| section)
            .collect();
        sections.dedup();
        sections
    }

    /// The LFOs that move a block: `moved by LFO 1 · LFO 2`, or empty.
    fn moved_by(&self, section: Section) -> String {
        let names: Vec<&str> = LFOS
            .iter()
            .filter(|lfo| self.moved(lfo).contains(&section))
            .map(|lfo| lfo.section.title())
            .collect();
        listed("moved by", &names, " · ")
    }

    /// A block: one main value, then at most two more (the most telling
    /// first).
    fn block(
        &self,
        section: Section,
        summary: String,
        details: Vec<String>,
        link: String,
        targets: Vec<Section>,
    ) -> BlockView {
        BlockView {
            section,
            name: section.title().into(),
            summary,
            detail: details.into_iter().take(2).collect::<Vec<_>>().join(" · "),
            link,
            targets,
            shape: Vec::new(),
            selected: self.model.section == section,
            edited: self.edited(section),
        }
    }

    /// Only what isn't neutral: `name value` for each setting not at
    /// `plain`.
    fn notable(&self, settings: &[(&str, LayerControl, &str)]) -> Vec<String> {
        settings
            .iter()
            .map(|&(name, control, plain)| (name, self.text(control), plain))
            .filter(|(_, shown, plain)| shown != plain)
            .map(|(name, shown, _)| format!("{name} {shown}"))
            .collect()
    }

    /// The selected layer's path: wave, pitch, filter, amp.
    fn path(&self) -> Vec<BlockView> {
        let (layer, byte) = (self.layer, self.sounds.sound());
        let (coarse, fine) = (
            self.text(LayerControl::Coarse),
            self.text(LayerControl::Fine),
        );
        Vec::from([
            self.block(
                Section::Wave,
                if self.varies(|each| layer::wave(each, byte) != layer::wave(layer, byte)) {
                    VARIES.into()
                } else {
                    layers::wave_name(self.model, layer)
                },
                self.notable(&[("Gain", LayerControl::WaveGain, "0 dB")])
                    .into_iter()
                    .chain((self.value(LayerControl::FxmSwitch) == 1).then(|| "FXM on".into()))
                    .collect(),
                String::new(),
                Vec::new(),
            ),
            self.block(
                Section::Pitch,
                // The main line: in tune, or how far it's tuned off (fine,
                // when coarse isn't: then fine leads the rest).
                match (coarse.as_str(), fine.as_str()) {
                    ("0", "0") => "In tune".into(),
                    ("0", _) => format!("Fine {fine}"),
                    _ => format!("Coarse {coarse}"),
                },
                (coarse != "0" && fine != "0")
                    .then(|| format!("Fine {fine}"))
                    .into_iter()
                    .chain(self.notable(&[
                        ("Env", LayerControl::PitchDepth, "0"),
                        ("Key follow", LayerControl::PitchKeyfollow, "+100"),
                    ]))
                    .collect(),
                self.moved_by(Section::Pitch),
                Vec::new(),
            ),
            self.block(
                Section::Filter,
                self.text(LayerControl::FilterType),
                if self.value(LayerControl::FilterType) == 0 {
                    Vec::new()
                } else {
                    self.notable(&[
                        ("Cutoff", LayerControl::Cutoff, ""),
                        ("Reso", LayerControl::Resonance, "0"),
                        ("Env", LayerControl::FilterDepth, "0"),
                    ])
                },
                self.moved_by(Section::Filter),
                Vec::new(),
            ),
            // Its envelope drawn: what A·D·S·R numbers say less plainly.
            BlockView {
                shape: drawn(layer::envelope(layer, true, byte)),
                ..self.block(
                    Section::Amp,
                    format!("Level {}", self.text(LayerControl::Level)),
                    self.notable(&[("Pan", LayerControl::Pan, "C")]),
                    self.moved_by(Section::Amp),
                    Vec::new(),
                )
            },
        ])
    }

    /// What moves the selected layer: the LFOs, then the step LFO.
    fn movers(&self) -> Vec<BlockView> {
        LFOS.iter()
            .map(|lfo| self.lfo_block(lfo))
            .chain([self.step_block()])
            .collect()
    }

    /// An LFO's block: its wave and rate, and what its depths move.
    fn lfo_block(&self, lfo: &Lfo) -> BlockView {
        let names: Vec<&str> = DEPTH_NAMES
            .into_iter()
            .zip(lfo.depths)
            .filter(|&(_, depth)| self.value(depth) != 0)
            .map(|(name, _)| name)
            .collect();
        self.block(
            lfo.section,
            self.text(lfo.wave),
            self.notable(&[("Rate", lfo.rate, "")]),
            listed("moves", &names, " · "),
            self.moved(lfo),
        )
    }

    /// The step LFO's block: its pattern drawn, each step held (Jumps) or
    /// sloping to the next (Slopes), −36 to +36 bottom to top; and the LFOs
    /// that play it, those whose wave is Step.
    fn step_block(&self) -> BlockView {
        let stepping: Vec<&Lfo> = LFOS
            .iter()
            .filter(|lfo| self.value(lfo.wave) == layer::STEP_WAVE)
            .collect();
        let steps: Vec<i16> = LayerControl::iter()
            .filter(|control| control.is_step())
            .map(|control| self.value(control))
            .collect();
        let height =
            |step: i16| u16::try_from((i32::from(step) + 36) * 1000 / 72).unwrap_or_default();
        let jumps = self.value(LayerControl::StepType) == 0;
        let pattern: Vec<(u16, u16)> = steps
            .iter()
            .enumerate()
            .flat_map(|(n, &step)| {
                let at = |x: usize| u16::try_from(x * 1000 / 16).unwrap_or_default();
                let y = height(step);
                if jumps {
                    Vec::from([(at(n), y), (at(n + 1), y)])
                } else {
                    Vec::from([(at(n) + 31, y)])
                }
            })
            .collect();
        let names: Vec<&str> = stepping.iter().map(|lfo| lfo.section.title()).collect();
        BlockView {
            shape: drawn(pattern),
            ..self.block(
                Section::Step,
                self.text(LayerControl::StepType),
                Vec::from(["16 steps".into()]),
                listed("played by", &names, " and "),
                stepping.iter().map(|lfo| lfo.section).collect(),
            )
        }
    }

    /// Where the layers meet: the mix, and the red pad (its targets with an
    /// amount, and the layers that follow it).
    fn shared(&self) -> Vec<BlockView> {
        let byte = self.sounds.sound();
        let route = layer::modulation_route(byte);
        let pad_targets: Vec<String> = [
            (LayerControl::ModTarget1, LayerControl::ModAmount1),
            (LayerControl::ModTarget2, LayerControl::ModAmount2),
            (LayerControl::ModTarget3, LayerControl::ModAmount3),
            (LayerControl::ModTarget4, LayerControl::ModAmount4),
        ]
        .into_iter()
        .filter(|&(target, amount)| {
            route.is_some() && self.value(target) != 0 && self.value(amount) != 0
        })
        .map(|(target, _)| target.short_text(self.value(target)))
        .collect();
        let following: Vec<String> = (0..layer::LAYERS)
            .filter(|&layer| layer::follows(layer, byte))
            .map(|layer| (layer + 1).to_string())
            .collect();
        let short = |control: LayerControl| control.short_text(self.value(control));
        Vec::from([
            self.block(
                Section::Mix,
                format!("1 & 2 {}", short(LayerControl::Structure12)),
                // How layers are picked, unless they all play.
                core::iter::once(format!("3 & 4 {}", short(LayerControl::Structure34)))
                    .chain(
                        match self.value(LayerControl::VelocityControl) {
                            1 => Some("By velocity"),
                            2 => Some("Random layer"),
                            3 => Some("Layers in turn"),
                            _ => None,
                        }
                        .map(Into::into),
                    )
                    .collect(),
                String::new(),
                Vec::new(),
            ),
            self.block(
                Section::Modulation,
                if route.is_none() {
                    "No free route".into()
                } else if following.is_empty() {
                    "No layer follows".into()
                } else if following.len() == usize::from(layer::LAYERS) {
                    "All layers follow".into()
                } else {
                    format!("Layers {} follow", following.join(" · "))
                },
                Vec::new(),
                listed("moves", &pad_targets, " · "),
                Vec::new(),
            ),
        ])
    }
}

/// These points, to draw a block's shape with.
fn drawn(points: Vec<(u16, u16)>) -> Vec<PointView> {
    points
        .into_iter()
        .map(|(x, y)| PointView { x, y })
        .collect()
}

/// `prefix` then the names joined by `separator` (`moves Pitch · Amp`), or
/// empty with no names.
fn listed<S: Borrow<str>>(prefix: &str, names: &[S], separator: &str) -> String {
    if names.is_empty() {
        String::new()
    } else {
        format!("{prefix} {}", names.join(separator))
    }
}

/// An LFO, for the diagram: its block, its wave and rate, and its depths
/// on pitch, filter, amp and pan.
struct Lfo {
    section: Section,
    wave: LayerControl,
    rate: LayerControl,
    depths: [LayerControl; 4],
}

/// The layer's two LFOs.
const LFOS: [Lfo; 2] = [
    Lfo {
        section: Section::Lfo1,
        wave: LayerControl::Lfo1Wave,
        rate: LayerControl::Lfo1Rate,
        depths: [
            LayerControl::Lfo1Pitch,
            LayerControl::Lfo1Filter,
            LayerControl::Lfo1Amp,
            LayerControl::Lfo1Pan,
        ],
    },
    Lfo {
        section: Section::Lfo2,
        wave: LayerControl::Lfo2Wave,
        rate: LayerControl::Lfo2Rate,
        depths: [
            LayerControl::Lfo2Pitch,
            LayerControl::Lfo2Filter,
            LayerControl::Lfo2Amp,
            LayerControl::Lfo2Pan,
        ],
    },
];

/// What an LFO's depths move, in their order: the block, and in words (its
/// pan is the amp's block).
const DEPTH_TARGETS: [Section; 4] = [Section::Pitch, Section::Filter, Section::Amp, Section::Amp];

const DEPTH_NAMES: [&str; 4] = ["Pitch", "Filter", "Amp", "Pan"];

/// What a block says of a setting that's not the same on every layer
/// edited at once.
const VARIES: &str = "varies";

/// The wave picker, while it's showing.
pub(super) fn wave_picker(model: &Model) -> Option<WavePickerView> {
    let query = model.wave_query.as_deref()?;
    let current = model
        .key_wave
        .map_or_else(|| layers::wave(model), |wave| crate::kit::wave(model, wave));
    let rows: Vec<WaveRowView> = layers::listed_waves(model, query)
        .map(|wave| WaveRowView {
            group: wave.group,
            number: wave.number,
            name: wave.shown_name().into(),
            detail: format!("{} · {}", wave.group, wave.number),
            current: current == Some((wave.group, wave.number)),
        })
        .collect();
    Some(WavePickerView {
        query: query.into(),
        prompt: format!(
            "Search {} waves",
            thousands(layers::choosable(model).count())
        ),
        empty: rows
            .is_empty()
            .then(|| format!("No waves match “{}”", query.trim())),
        rows,
        kit: model.key_wave.is_some(),
    })
}
