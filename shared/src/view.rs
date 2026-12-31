//! The view model: what every shell draws, as values.
//!
//! The core gives the state: names, numbers, keys and settings with their
//! values written out (`C4`, `L20`, `+3`). Shells word their own chrome:
//! buttons, hints, prompts and errors.

#![allow(
    clippy::wildcard_imports,
    reason = "one module, its parts in files: each sees the others as its own"
)]

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::iter;

use catalogue::Patch;
use crux_core::macros::Operation;
use crux_midi::{
    LinkState,
    effects::{MidiDevice, MidiError, Transport},
};
use facet::Facet;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use crate::{
    app::{CHANNELS, LooperView, Model, Place, PresetGroup, is_p6_name, looper_view},
    codec::{self, Choices},
    go_keys,
    kit::KeyControl,
    layer::{self, LayerControl, RoutePart, Section},
    layers::{self, Tab},
    mfx::{Card, EffectType, Param, Scale, TypeGroup},
    part::{Control, EFFECT_CONTROLS, EffectBlock, Group, GroupName, SendControls, Unit},
    parts,
    settings::{self, PartSetup, Preset, Setup},
};

mod arrangement;
mod browser;
mod devices;
mod diagram;
mod editor;
mod effects;
mod kit;
mod types;

use arrangement::*;
pub use browser::preset_name;
use browser::*;
use devices::*;
use diagram::*;
pub use editor::texts;
use editor::*;
use effects::*;
use kit::*;
pub use types::*;

/// Part `index` as its lane names it: the editor windows' headings too.
fn part_name(model: &Model, index: usize) -> PartName {
    let sound = model.sound(index);
    PartName {
        part: u8::try_from(index).unwrap_or_default(),
        sound: sound.map(|patch| patch.name.clone()),
        category: sound
            .map(|patch| patch.category.name().into())
            .unwrap_or_default(),
    }
}

/// Compare for the part being edited: the Edit panel's and the editor
/// windows'.
fn compare_view(model: &Model) -> CompareView {
    CompareView {
        available: model.comparable(model.editing()),
        held: model.comparing == Some(model.editing()),
    }
}

/// What the shells draw, from the model.
#[must_use]
pub fn view_model(model: &Model) -> ViewModel {
    let (devices, found) = device_views(model);
    let filters = &model.filters;
    // Of the sounds listed (D-79): a favourite or recent kit not listed
    // stays kept, uncounted.
    let shown = |id: &usize| model.patch(*id).is_some_and(|patch| patch.listed);
    let total = (0..model.catalogue.patches().len()).filter(shown).count();
    let favourites = model.favourites.iter().filter(|id| shown(id)).count();
    let recents = model.recents.iter().filter(|id| shown(id)).count();
    let loaded = model.loaded();
    let presets = (filters.place.presets()).then(|| preset_views(model, loaded));
    let listed = presets.as_ref().map_or(model.results.len(), Vec::len);
    let noun = if presets.is_some() { "preset" } else { "sound" };
    ViewModel {
        connection: connection_view(&devices),
        places: [
            (Place::All, total),
            (Place::Favourites, favourites),
            (Place::Recent, recents),
        ]
        .into_iter()
        .map(|(place, count)| place_view(model, place, count))
        .collect(),
        // A group with none shown left out, but Yours, where the person's own go, and the one open, so
        // the list's place stays in the tree as its last preset goes.
        preset_groups: iter::once(place_view(
            model,
            Place::Presets,
            model.shown_presets().count(),
        ))
        .chain(
            PresetGroup::ALL
                .into_iter()
                .map(|group| {
                    let count = model.shown_presets().filter(|p| p.in_group(group)).count();
                    (group, count)
                })
                .filter(|&(group, count)| {
                    count > 0 || group == PresetGroup::Yours || filters.place == Place::Group(group)
                })
                .map(|(group, count)| place_view(model, Place::Group(group), count)),
        )
        .collect(),
        banks: bank_nodes(model),
        tags: tag_places(model),
        place_title: place_title(model, filters.place),
        query: filters.query.clone(),
        search_prompt: format!(
            "Search {}",
            crate::words::browser::search_scope(filters.place)
        ),
        sections: sections(model),
        presets,
        preset_name: preset_name(model),
        loaded: loaded.map(|(preset, edited)| LoadedView {
            id: preset.id.clone(),
            mine: preset.id.mine().cloned(),
            name: preset.name.clone(),
            edited,
        }),
        naming: model.naming,
        unsaved: model.pending.is_some() && !model.naming,
        kept: if model.stored == crate::app::Stored::Newer {
            Kept::ByNewerBuild
        } else if model.put_aside {
            Kept::PutAside
        } else if model.from_backup {
            Kept::FromBackup
        } else {
            Kept::Saved
        },
        notice: model.notice.as_ref().map(|(text, _)| text.clone()),
        undo: crate::app::can_undo(model)
            .then(|| model.history.undo_name().map(crate::words::step))
            .flatten(),
        redo: crate::app::can_undo(model)
            .then(|| model.history.redo_name().map(crate::words::step))
            .flatten(),
        count: count(filters.searching(), listed, noun),
        empty: (listed == 0).then(|| empty_text(model)),
        current: current_view(model),
        layout: layout_view(model),
        editor: model.editor.then(|| editor_view(model)),
        editing_kit: layers::drums(model),
        keyboard: model.keyboard_sheet.then(|| keyboard_groups(model)),
        effects_sheet: model.effects_sheet.then(|| effects_view(model)),
        editor_window: model.editor_window.then(|| {
            if layers::drums(model) {
                EditorWindowView::Kit(kit_window_view(model))
            } else {
                EditorWindowView::Layers(layers_window_view(model))
            }
        }),
        waves: wave_picker(model),
        channel: model.channel,
        channels: CHANNELS.collect(),
        devices,
        p6: p6_view(model),
        bluetooth: bluetooth_view(model, found),
        status: model.midi.status().cloned(),
        looper: looper_view(model),
        text_size: model.text_size,
        look: model.look,
    }
}
