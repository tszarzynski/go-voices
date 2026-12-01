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
            velocity_layers: false,
            pairs: Vec::new(),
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
    let short = |control: LayerControl| control.short_text(control.value(model.layer, byte));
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
        pairs: [LayerControl::Structure12, LayerControl::Structure34]
            .map(short)
            .into(),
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
    let block =
        |section: Section, summary: String, detail: String, link: String, targets| BlockView {
            section,
            name: section.title().into(),
            summary,
            detail,
            link,
            targets,
            selected: model.section == section,
            edited: edited(section),
        };
    let fxm = if value(LayerControl::FxmSwitch) == 1 {
        "on"
    } else {
        "off"
    };
    let path = Vec::from([
        block(
            Section::Wave,
            if varies(&|each| layer::wave(each, byte) != layer::wave(layer, byte)) {
                VARIES.into()
            } else {
                layers::wave_name(model, layer)
            },
            format!("gain {} · FXM {fxm}", text(LayerControl::WaveGain)),
            String::new(),
            Vec::new(),
        ),
        block(
            Section::Pitch,
            format!(
                "Coarse {} · Fine {}",
                text(LayerControl::Coarse),
                text(LayerControl::Fine)
            ),
            format!(
                "env {} · follow {}",
                text(LayerControl::PitchDepth),
                text(LayerControl::PitchKeyfollow)
            ),
            moved_by(Section::Pitch),
            Vec::new(),
        ),
        block(
            Section::Filter,
            format!(
                "{} · {}",
                text(LayerControl::FilterType),
                text(LayerControl::Cutoff)
            ),
            format!(
                "reso {} · env {}",
                text(LayerControl::Resonance),
                text(LayerControl::FilterDepth)
            ),
            moved_by(Section::Filter),
            Vec::new(),
        ),
        block(
            Section::Amp,
            format!(
                "Level {} · Pan {}",
                text(LayerControl::Level),
                text(LayerControl::Pan)
            ),
            format!(
                "A{} D{} S{} R{}",
                text(LayerControl::AmpAttack),
                text(LayerControl::AmpDecay),
                text(LayerControl::AmpSustain),
                text(LayerControl::AmpRelease)
            ),
            moved_by(Section::Amp),
            Vec::new(),
        ),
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
            format!("{} · rate {}", text(lfo.wave), text(lfo.rate)),
            String::new(),
            if names.is_empty() {
                "moves nothing yet".into()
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
    let movers = LFOS
        .iter()
        .map(lfo_block)
        .chain([block(
            Section::Step,
            format!("16 steps · {}", text(LayerControl::StepType)),
            String::new(),
            if stepping.is_empty() {
                "no LFO plays it".into()
            } else {
                let names: Vec<&str> = stepping.iter().map(|lfo| lfo.section.title()).collect();
                format!("played by {}", names.join(" and "))
            },
            stepping.iter().map(|lfo| lfo.section).collect(),
        )])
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
            format!("3 & 4 {}", short(LayerControl::Structure34)),
            format!(
                "velocity layers {}",
                text(LayerControl::VelocityControl).to_lowercase()
            ),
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
            String::new(),
            if pad_targets.is_empty() {
                "moves nothing yet".into()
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
