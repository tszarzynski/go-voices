//! The presets the app comes with: classic sounds of electronic music,
//! remade from the GO:KEYS's own sounds (see
//! `docs/plans/classic-sounds.md`).

use alloc::vec::Vec;

use crate::{app::Model, settings::Preset};

/// Each one's name and setup, in the order they're added.
const CLASSICS: &str = include_str!("../data/classics.json");

/// The app's own presets, in order, without ids; each one's settings in
/// the order the app keeps them, so it isn't edited as soon as recalled.
fn all() -> Vec<Preset> {
    let mut classics: Vec<Preset> = serde_json::from_str(CLASSICS).unwrap_or_default();
    for classic in &mut classics {
        for part in &mut classic.setup.parts {
            part.edits.sort_by_key(|edit| edit.control);
        }
        classic.setup.system_edits.sort_by_key(|edit| edit.control);
    }
    classics
}

/// Adds those not added before, after the person's own: each once, so one
/// deleted stays deleted. Whether any was.
pub fn add(model: &mut Model) -> bool {
    let new: Vec<Preset> = all()
        .into_iter()
        .filter(|classic| !model.added.contains(&classic.name))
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
        assert_eq!(all().len(), 28);
        assert!(all().iter().all(|classic| !classic.setup.parts.is_empty()));
    }
}
