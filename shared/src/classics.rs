//! The presets the app comes with: classic sounds of electronic music,
//! remade from the GO:KEYS's own sounds (see
//! `docs/plans/classic-sounds.md`).

use alloc::vec::Vec;

use crate::{app::Model, part::Scope, settings::Preset};

/// Each one's name and setup, in the order they're added.
const CLASSICS: &str = include_str!("../data/classics.json");

/// The app's own presets, in order, without ids; each one's settings as
/// the app keeps them (in its order, none at the default), so it isn't
/// edited as soon as recalled.
fn all() -> Vec<Preset> {
    let mut classics: Vec<Preset> = serde_json::from_str(CLASSICS).unwrap_or_default();
    for classic in &mut classics {
        for (part, setup) in (1..).zip(&mut classic.setup.parts) {
            setup
                .edits
                .retain(|edit| edit.value != edit.control.default(Scope::Part(part)));
            setup.edits.sort_by_key(|edit| edit.control);
        }
        classic.setup.system_edits.sort_by_key(|edit| edit.control);
    }
    classics
}

/// Adds those not added before, after the person's own: each once, so one
/// deleted stays deleted. Nor one by a name already there: an older build
/// keeps no record of those added. Whether any was.
pub fn add(model: &mut Model) -> bool {
    let new: Vec<Preset> = all()
        .into_iter()
        .filter(|classic| {
            !model.added.contains(&classic.name)
                && !model
                    .presets
                    .iter()
                    .any(|preset| preset.name == classic.name)
        })
        .collect();
    let any = !new.is_empty();
    for mut classic in new {
        classic.id = model.presets.iter().map(|p| p.id + 1).max().unwrap_or(1);
        model.added.push(classic.name.clone());
        model.presets.push(classic);
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_one_reads() {
        assert!(
            all()
                .iter()
                .any(|classic| classic.name == "Gypsy House Organ")
        );
        assert!(all().iter().all(|classic| !classic.setup.parts.is_empty()));
    }
}
