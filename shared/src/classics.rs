//! The presets the app comes with: classic sounds of electronic music,
//! remade from the GO:KEYS's own sounds (see
//! `docs/notes/plans/classic-sounds.md`).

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
/// keeps no record of those added (recorded now). Whether any was, or
/// recorded.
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
    // Those skipped for a name already there are recorded too: deleted,
    // they stay deleted.
    let recorded = model.added.len();
    for classic in all() {
        if !model.added.contains(&classic.name)
            && model
                .presets
                .iter()
                .any(|preset| preset.name == classic.name)
        {
            model.added.push(classic.name);
        }
    }
    let any = !new.is_empty() || model.added.len() != recorded;
    for mut classic in new {
        classic.id = model.presets.iter().map(|p| p.id + 1).max().unwrap_or(1);
        model.added.push(classic.name.clone());
        model.presets_mut().push(classic);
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

    #[test]
    fn the_whole_kits_come_with_their_silent_keys_given_waves() {
        let kits: Vec<(String, usize)> = all()
            .into_iter()
            .filter(|classic| {
                classic.name.ends_with(" Whole")
                    || classic.name.ends_with(" Rebuilt")
                    || classic.name.ends_with(" Long")
                    || classic.name == "Lo-fi Kit"
            })
            .map(|classic| (classic.name, classic.setup.parts[0].kit.len()))
            .collect();
        assert_eq!(
            kits,
            [
                ("808 Kit Whole".into(), 91),
                ("909 Kit Rebuilt".into(), 369),
                ("808 Kit Long".into(), 981),
                ("Lo-fi Kit".into(), 207),
                ("EDM Kit 1 Whole".into(), 52),
                ("Drum&Bs Kit Whole".into(), 26),
            ],
            "every byte read: none dropped as corrupt"
        );
    }

    #[test]
    fn the_lo_fi_kit_plays_through_lo_fi_compress() {
        let classic = all()
            .into_iter()
            .find(|classic| classic.name == "Lo-fi Kit")
            .unwrap();
        let edits = &classic.setup.system_edits;
        assert_eq!(edits.len(), 5, "every setting read: none dropped");
        let kind = edits
            .iter()
            .find(|edit| edit.control == crate::part::Control::EffectType(crate::part::Unit::One))
            .and_then(|edit| crate::part::Unit::kind(edit.value))
            .unwrap();
        assert_eq!(kind.name, "Lo-fi compress");
    }
}
