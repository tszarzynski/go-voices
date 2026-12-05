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
                let sound = model.sound(index);
                ZoneView {
                    part: u8::try_from(index).unwrap_or_default(),
                    title: part_label(index),
                    remove: remove_label(model, index),
                    sound: sound.map_or_else(|| "—".into(), |patch| patch.name.clone()),
                    category: sound
                        .map(|patch| patch.category.name().into())
                        .unwrap_or_default(),
                    low: part.low,
                    high: part.high,
                    keys: go_keys::keys_text(part.low, part.high),
                    octave: part.octave(),
                    editing: index == editing,
                    muted: part.muted,
                    soloed: part.soloed,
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
