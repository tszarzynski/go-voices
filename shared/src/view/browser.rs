//! The sound browser's views: places, banks, the list and its rows, presets.

#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use super::*;
use crate::words::browser as words;

/// The selected part's sound.
pub(super) fn current_view(model: &Model) -> Option<CurrentView> {
    let id = model.picked(model.editing())?;
    model.patch(id)?;
    Some(CurrentView {
        id: row_id(id),
        favourite: model.favourites.contains(&id),
    })
}

/// `1 sound`, `1,383 sounds`, `3 presets`, `12 matches`.
pub(super) fn count(searching: bool, listed: usize, noun: &str) -> String {
    let n = thousands(listed);
    if searching {
        crate::words::browser::matches(&n, listed == 1)
    } else {
        crate::words::browser::counted(&n, listed == 1, noun)
    }
}

/// The presets the list shows.
pub(super) fn preset_views(model: &Model, loaded: Option<(&Preset, bool)>) -> Vec<PresetView> {
    let loaded = loaded.map(|(preset, edited)| (preset.id.clone(), edited));
    // All of them: each group under its name.
    let headed = model.filters.place == Place::Presets;
    let in_drafts = model.filters.place == Place::Group(PresetGroup::Drafts);
    let listed = model.listed_presets();
    listed
        .iter()
        .enumerate()
        .map(|(i, preset)| {
            let id = preset.id.clone();
            let current = loaded.as_ref().is_some_and(|(loaded, _)| *loaded == id);
            let first = i == 0 || listed[i - 1].group() != preset.group();
            PresetView {
                mine: preset.id.mine().cloned(),
                id,
                // Said in every list but Drafts, where all are.
                draft: !in_drafts && preset.draft,
                heading: if headed && first {
                    words::group_name(preset.group()).into()
                } else {
                    String::new()
                },
                name: preset.name.clone(),
                detail: describe(model, &preset.setup),
                current,
                edited: current && loaded.as_ref().is_some_and(|(_, edited)| *edited),
                loops: model.looper_on && preset.setup.song.has_loops(),
                zones: preset
                    .setup
                    .parts
                    .iter()
                    .map(|part| KeysView {
                        low: part.low,
                        high: part.high,
                    })
                    .collect(),
            }
        })
        .collect()
}

/// What a setup plays: `Single · JUNO Piano 1`, `Split C4 · Fretless /
/// JUNO Piano 1`, `Layer · …`, `3 parts · …` (lowest keys first).
pub(super) fn describe(model: &Model, setup: &Setup) -> String {
    let mut parts: Vec<&PartSetup> = setup.parts.iter().collect();
    parts.sort_by_key(|part| (part.low, part.high));
    let names = parts
        .iter()
        .map(|part| {
            part.sound
                .as_deref()
                .and_then(|key| settings::patch(model, key))
                .map_or("—", |patch| patch.name.as_str())
        })
        .collect::<Vec<_>>()
        .join(" / ");
    let full = |part: &&PartSetup| part.low == 0 && part.high == 127;
    let split_at = match parts.as_slice() {
        [lower, upper] if u16::from(lower.high) + 1 == u16::from(upper.low) => {
            Some(go_keys::note_name(upper.low))
        }
        _ => None,
    };
    let layer = parts.iter().all(full);
    crate::words::browser::arrangement(parts.len(), split_at.as_deref(), layer, &names)
}

/// The parts' indexes, lowest keys first, as on the keyboard.
pub(super) fn by_keys(model: &Model) -> Vec<usize> {
    let mut order: Vec<usize> = (0..model.parts.len()).collect();
    order.sort_by_key(|&index| {
        let part = &model.parts[index];
        (part.low, part.high, index)
    });
    order
}

/// What Save new suggests calling a preset: the app's preset's name if
/// one of the app's is loaded; else its sounds, lowest keys first.
pub fn preset_name(model: &Model) -> String {
    // Saved from one of the app's, it starts with that one's name (D-76).
    if let Some((preset, _)) = model.loaded()
        && preset.id.mine().is_none()
    {
        return preset.name.clone();
    }
    let names: Option<Vec<String>> = by_keys(model)
        .into_iter()
        .map(|index| model.sound(index).map(|patch| patch.name.clone()))
        .collect();
    names.map_or_else(
        || crate::words::browser::numbered_preset(model.presets.len() + 1),
        |names| names.join(" / "),
    )
}

/// `1383` as `1,383`.
pub(super) fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// Patch ids fit easily: the catalogue has fewer than 2,000.
#[expect(clippy::cast_possible_truncation, reason = "ids are catalogue indices")]
pub(super) const fn row_id(id: usize) -> u32 {
    id as u32
}

/// A place in the tree, with how many sounds it holds.
pub(super) fn place_view(model: &Model, place: Place, count: usize) -> PlaceView {
    PlaceView {
        place,
        label: words::place(place).into(),
        count: thousands(count),
        selected: model.filters.place == place,
    }
}

/// The tree's banks, each with its categories.
pub(super) fn bank_nodes(model: &Model) -> Vec<BankNode> {
    model
        .tree
        .iter()
        .map(|&(bank, count, ref categories)| BankNode {
            bank: place_view(model, Place::Bank(bank), count),
            categories: categories
                .iter()
                .map(|&(category, count)| {
                    place_view(model, Place::Category { bank, category }, count)
                })
                .collect(),
            holds_selection: model.filters.place.bank() == Some(bank),
        })
        .collect()
}

/// Where the list is: the place, with its bank in front for a category.
pub(super) fn place_title(model: &Model, place: Place) -> String {
    let like = match place {
        Place::Like(id) => model.patch(id as usize).map(|patch| patch.name.as_str()),
        _ => None,
    };
    words::place_title(place, like.unwrap_or("this"))
}

/// The tags in the tree, machines first, each with how many sounds carry
/// it.
pub(super) fn tag_places(model: &Model) -> Vec<PlaceView> {
    catalogue::Tag::ALL
        .into_iter()
        .map(|tag| place_view(model, Place::Tag(tag), model.catalogue.tag_count(tag)))
        .collect()
}

/// Sections by category while browsing; one section while searching (the
/// best matches first) or for the recents (the latest first), or without a
/// title for one category.
pub(super) fn sections(model: &Model) -> Vec<SectionView> {
    let recent = model.filters.place == Place::Recent;
    let alike = matches!(model.filters.place, Place::Like(_));
    let ungrouped = model.filters.place.ordered() || model.filters.searching();
    let shown = model.filters.place.tag();
    let row = |id: usize, patch: &Patch| RowView {
        id: row_id(id),
        name: patch.name.clone(),
        address: patch.address(),
        // Not the tag the list shows: every row has it.
        tags: match shown {
            Some(shown) if patch.tags.contains(&shown) => {
                catalogue::Tag::text(patch.tags.iter().filter(|&&tag| tag != shown))
            }
            _ => patch.tags_text.clone(),
        },
        first_tag: patch
            .tags
            .iter()
            .find(|&&tag| Some(tag) != shown)
            .map(|tag| tag.name().into())
            .unwrap_or_default(),
        category: if ungrouped {
            patch.category.name().into()
        } else {
            String::new()
        },
        favourite: model.favourites.contains(&id),
    };
    let title = if ungrouped {
        Some(if recent {
            words::RECENT
        } else if alike && !model.filters.searching() {
            words::MOST_ALIKE_FIRST
        } else {
            words::BEST_MATCHES
        })
    } else {
        // One category: the place says what it is, so no heading.
        model.filters.place.category().map(|_| "")
    };
    if let Some(title) = title {
        let rows: Vec<RowView> = model
            .results
            .iter()
            .filter_map(|&id| Some(row(id, model.patch(id)?)))
            .collect();
        if rows.is_empty() {
            return Vec::new();
        }
        return Vec::from([SectionView {
            title: title.into(),
            rows,
        }]);
    }
    let mut sections: Vec<SectionView> = Vec::new();
    // Each row under its own patch's category: a new one, a new section
    // (by the category, not its heading).
    let mut last = None;
    for (row, category) in model.results.iter().filter_map(|&id| {
        let patch = model.patch(id)?;
        Some((row(id, patch), patch.category))
    }) {
        match sections.last_mut() {
            Some(section) if last == Some(category) => section.rows.push(row),
            _ => sections.push(SectionView {
                title: category.name().into(),
                rows: Vec::from([row]),
            }),
        }
        last = Some(category);
    }
    sections
}

/// What the list says when it's empty: no match for the search, or how
/// to fill the place shown.
pub(super) fn empty_text(model: &Model) -> String {
    let query = model.filters.query.trim();
    let presets = model.filters.place.presets();
    if !query.is_empty() {
        return words::no_match(query, presets);
    }
    let text = match model.filters.place {
        _ if presets => words::NO_PRESETS_YET,
        Place::Favourites if model.favourites.is_empty() => words::NO_FAVOURITES_YET,
        Place::Recent if model.recents.is_empty() => words::NO_RECENTS_YET,
        // A drum kit: no layers' waves read to compare.
        Place::Like(_) => words::KIT_NOT_ALIKE,
        _ => words::NO_SOUNDS,
    };
    text.into()
}
