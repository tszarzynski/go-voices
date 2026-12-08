//! The parts' lanes over the keyboard.

#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use super::*;

/// `Part 2`.
pub(super) fn part_label(index: usize) -> String {
    format!("Part {}", parts::number(index))
}

/// `Remove part 2`, unless it's the only part.
pub(super) fn remove_label(model: &Model, index: usize) -> Option<String> {
    (model.parts.len() > 1).then(|| format!("Remove part {}", parts::number(index)))
}

/// The zone map: each part's keys, sound and label, and which is edited.
pub(super) fn layout_view(model: &Model) -> LayoutView {
    let editing = model.editing();
    LayoutView {
        zones: model
            .parts
            .iter()
            .enumerate()
            .map(|(index, part)| {
                let PartName {
                    part: number,
                    sound,
                    category,
                } = part_name(model, index);
                ZoneView {
                    part: number,
                    title: part_label(index),
                    remove: remove_label(model, index),
                    sound,
                    category,
                    low: part.low,
                    high: part.high,
                    keys: go_keys::keys_text(part.low, part.high),
                    octave: part.octave(),
                    editing: index == editing,
                    muted: part.silent(),
                    soloed: part.soloed,
                    midi_only: part.midi_only,
                    can_midi_only: parts::can_midi_only(model, index),
                }
            })
            .collect(),
        first: go_keys::FIRST,
        last: go_keys::LAST,
        can_add: parts::can_add(model),
        ticks: ticks(),
    }
}

/// The octaves marked on a drawn keyboard: each C's key and name.
pub(super) fn ticks() -> Vec<NoteTick> {
    go_keys::KEYS
        .filter(|note| note % 12 == 0)
        .map(|note| NoteTick {
            note,
            label: go_keys::note_name(note),
        })
        .collect()
}
