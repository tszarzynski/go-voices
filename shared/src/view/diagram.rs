//! The Layers tab's diagram: the layer pads, the blocks and what moves what.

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
/// pad's.
fn routes(model: &Model) -> Vec<RouteView> {
    if model.section != Section::Modulation {
        return Vec::new();
    }
    layer::other_routes(model.edited().layers.sound())
        .into_iter()
        // Only what can move: a source the GO:KEYS never sends does nothing.
        .filter(|route| layer::source_sent(route.source))
        .map(|route| RouteView {
            source: layer::source_name(route.source),
            moves: route
                .moves
                .into_iter()
                .map(|(target, amount, layers)| MoveView {
                    target: layer::target_name(target).into(),
                    amount,
                    layers,
                })
                .collect(),
        })
        .collect()
}

/// The sound's layers, for the chips over the Layers tab's diagram.
pub(super) fn layer_cards(model: &Model) -> Vec<LayerCardView> {
    let reached = layers::reached(model);
    let sounds = &model.edited().layers;
    let byte = sounds.sound();
    let key =
        |control: LayerControl, layer| u8::try_from(control.value(layer, byte)).unwrap_or_default();
    (0..layer::LAYERS)
        .map(|layer| LayerCardView {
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
            low: key(LayerControl::KeyLow, layer),
            high: key(LayerControl::KeyHigh, layer),
            keys: go_keys::keys_text(
                key(LayerControl::KeyLow, layer),
                key(LayerControl::KeyHigh, layer),
            ),
            fade_low: key(LayerControl::KeyFadeLow, layer),
            fade_high: key(LayerControl::KeyFadeHigh, layer),
            velocity_low: key(LayerControl::VelocityLow, layer),
            velocity_high: key(LayerControl::VelocityHigh, layer),
            velocity_fade_low: key(LayerControl::VelocityFadeLow, layer),
            velocity_fade_high: key(LayerControl::VelocityFadeHigh, layer),
            detail: [
                go_keys::keys_text(
                    key(LayerControl::KeyLow, layer),
                    key(LayerControl::KeyHigh, layer),
                ),
                layer::velocity_text(
                    key(LayerControl::VelocityLow, layer),
                    key(LayerControl::VelocityHigh, layer),
                ),
            ]
            .into_iter()
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join(" · "),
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

/// The Layers tab.
pub(super) fn layers_view(model: &Model) -> LayersView {
    let status = sound_status(model);
    if status.is_some() {
        return LayersView {
            status,
            cards: Vec::new(),
            wave: None,
            all: model.all_layers,
            flow: String::new(),
            path: Vec::new(),
            movers: Vec::new(),
            shared: Vec::new(),
            section: model.section,
            note: String::new(),
            groups: Vec::new(),
            follows: Vec::new(),
            routes: Vec::new(),
            velocity_layers: false,
            pairs: Vec::new(),
            part: part_keys(model),
            paste: None,
            first: go_keys::FIRST,
            last: go_keys::LAST,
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
#[expect(
    clippy::too_many_lines,
    reason = "a summary for each block, read as a table"
)]
pub(super) fn blocks(model: &Model) -> (Vec<BlockView>, Vec<BlockView>, Vec<BlockView>) {
    let sounds = &model.edited().layers;
    let byte = sounds.sound();
    let layer = model.layer;
    let value = |control: LayerControl| control.value(layer, byte);
    // A setting that's not the same on each layer an edit reaches says so.
    let reached = layers::reached(model);
    let varies = |differs: &dyn Fn(u8) -> bool| reached.iter().any(|&each| differs(each));
    let text = |control: LayerControl| {
        let own = value(control);
        if varies(&|each| control.value(each, byte) != own) {
            VARIES.into()
        } else {
            control.text(own)
        }
    };
    let edited = |section: Section| {
        section
            .groups()
            .iter()
            .flat_map(|&(_, controls)| controls)
            .any(|&control| edited(model, control))
            || (section == Section::Wave
                && layer::wave_places(layer).any(|place| sounds.edits.contains_key(&place)))
            || (section == Section::Modulation
                && sounds
                    .edits
                    .keys()
                    .any(|&place| layer::in_modulation(place)))
    };
    // What the LFOs move: the blocks their depths move.
    let moved = |lfo: &Lfo| -> Vec<Section> {
        let mut sections: Vec<Section> = DEPTH_TARGETS
            .into_iter()
            .zip(lfo.depths)
            .filter(|&(_, depth)| value(depth) != 0)
            .map(|(section, _)| section)
            .collect();
        sections.dedup();
        sections
    };
    let moved_by = |section: Section| {
        let names: Vec<&str> = LFOS
            .iter()
            .filter(|lfo| moved(lfo).contains(&section))
            .map(|lfo| lfo.section.title())
            .collect();
        if names.is_empty() {
            String::new()
        } else {
            format!("moved by {}", names.join(" · "))
        }
    };
    // One main value, then at most two more (the most telling first).
    let block = |section: Section,
                 summary: String,
                 details: Vec<String>,
                 link: String,
                 targets: Vec<Section>| BlockView {
        section,
        name: section.title().into(),
        summary,
        detail: details.into_iter().take(2).collect::<Vec<_>>().join(" · "),
        link,
        targets,
        shape: Vec::new(),
        selected: model.section == section,
        edited: edited(section),
    };
    // Only what isn't neutral: `name value` for each setting not at `plain`.
    let notable = |settings: &[(&str, LayerControl, &str)]| -> Vec<String> {
        settings
            .iter()
            .map(|&(name, control, plain)| (name, text(control), plain))
            .filter(|(_, shown, plain)| shown != plain)
            .map(|(name, shown, _)| format!("{name} {shown}"))
            .collect()
    };
    let drawn = |points: Vec<(u16, u16)>| -> Vec<PointView> {
        points
            .into_iter()
            .map(|(x, y)| PointView { x, y })
            .collect()
    };
    let (coarse, fine) = (text(LayerControl::Coarse), text(LayerControl::Fine));
    let path = Vec::from([
        block(
            Section::Wave,
            if varies(&|each| layer::wave(each, byte) != layer::wave(layer, byte)) {
                VARIES.into()
            } else {
                layers::wave_name(model, layer)
            },
            notable(&[("Gain", LayerControl::WaveGain, "0 dB")])
                .into_iter()
                .chain((value(LayerControl::FxmSwitch) == 1).then(|| "FXM on".into()))
                .collect(),
            String::new(),
            Vec::new(),
        ),
        block(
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
                .chain(notable(&[
                    ("Env", LayerControl::PitchDepth, "0"),
                    ("Key follow", LayerControl::PitchKeyfollow, "+100"),
                ]))
                .collect(),
            moved_by(Section::Pitch),
            Vec::new(),
        ),
        block(
            Section::Filter,
            text(LayerControl::FilterType),
            if value(LayerControl::FilterType) == 0 {
                Vec::new()
            } else {
                notable(&[
                    ("Cutoff", LayerControl::Cutoff, ""),
                    ("Reso", LayerControl::Resonance, "0"),
                    ("Env", LayerControl::FilterDepth, "0"),
                ])
            },
            moved_by(Section::Filter),
            Vec::new(),
        ),
        // Its envelope drawn: what A·D·S·R numbers say less plainly.
        BlockView {
            shape: drawn(layer::envelope(layer, true, byte)),
            ..block(
                Section::Amp,
                format!("Level {}", text(LayerControl::Level)),
                notable(&[("Pan", LayerControl::Pan, "C")]),
                moved_by(Section::Amp),
                Vec::new(),
            )
        },
    ]);
    let lfo_block = |lfo: &Lfo| {
        let names: Vec<&str> = DEPTH_NAMES
            .into_iter()
            .zip(lfo.depths)
            .filter(|&(_, depth)| value(depth) != 0)
            .map(|(name, _)| name)
            .collect();
        block(
            lfo.section,
            text(lfo.wave),
            notable(&[("Rate", lfo.rate, "")]),
            if names.is_empty() {
                String::new()
            } else {
                format!("moves {}", names.join(" · "))
            },
            moved(lfo),
        )
    };
    // The LFOs that play the step LFO: those whose wave is Step.
    let stepping: Vec<&Lfo> = LFOS
        .iter()
        .filter(|lfo| value(lfo.wave) == layer::STEP_WAVE)
        .collect();
    // The step LFO's pattern, drawn: each step held (Jumps) or sloping to
    // the next (Slopes), −36 to +36 bottom to top.
    let steps: Vec<i16> = LayerControl::iter()
        .filter(|control| control.is_step())
        .map(value)
        .collect();
    let height = |step: i16| u16::try_from((i32::from(step) + 36) * 1000 / 72).unwrap_or_default();
    let jumps = value(LayerControl::StepType) == 0;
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
    let movers = LFOS
        .iter()
        .map(lfo_block)
        .chain([BlockView {
            shape: drawn(pattern),
            ..block(
                Section::Step,
                text(LayerControl::StepType),
                Vec::from(["16 steps".into()]),
                if stepping.is_empty() {
                    String::new()
                } else {
                    let names: Vec<&str> = stepping.iter().map(|lfo| lfo.section.title()).collect();
                    format!("played by {}", names.join(" and "))
                },
                stepping.iter().map(|lfo| lfo.section).collect(),
            )
        }])
        .collect();
    // Where the layers meet: the mix, and the red pad (its targets with an
    // amount, and the layers that follow it).
    let route = layer::modulation_route(byte);
    let pad_targets: Vec<String> = [
        (LayerControl::ModTarget1, LayerControl::ModAmount1),
        (LayerControl::ModTarget2, LayerControl::ModAmount2),
        (LayerControl::ModTarget3, LayerControl::ModAmount3),
        (LayerControl::ModTarget4, LayerControl::ModAmount4),
    ]
    .into_iter()
    .filter(|&(target, amount)| route.is_some() && value(target) != 0 && value(amount) != 0)
    .map(|(target, _)| target.short_text(value(target)))
    .collect();
    let following: Vec<String> = (0..layer::LAYERS)
        .filter(|&layer| layer::follows(layer, byte))
        .map(|layer| (layer + 1).to_string())
        .collect();
    let short = |control: LayerControl| control.short_text(value(control));
    let shared = Vec::from([
        block(
            Section::Mix,
            format!("1 & 2 {}", short(LayerControl::Structure12)),
            // How layers are picked, unless they all play.
            core::iter::once(format!("3 & 4 {}", short(LayerControl::Structure34)))
                .chain(
                    match value(LayerControl::VelocityControl) {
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
        block(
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
            if pad_targets.is_empty() {
                String::new()
            } else {
                format!("moves {}", pad_targets.join(" · "))
            },
            Vec::new(),
        ),
    ]);
    (path, movers, shared)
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
    let current = layers::wave(model);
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
    })
}
