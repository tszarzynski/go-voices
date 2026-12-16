//! The presets the app comes with: classic sounds of electronic music,
//! remade from the GO:KEYS's own sounds (see
//! `docs/notes/plans/classic-sounds.md`).

use alloc::{string::String, vec::Vec};

use crate::{app::Model, schema, settings::Preset};

/// Each one's id, name and setup, in the order they're added (format 2,
/// `schema::v2::Classics`).
const CLASSICS: &str = include_str!("../data/classics.json");

/// Whether drafts (presets not yet published) are added: only in a build
/// from source, never in a release, which is built optimised (invariant
/// 34, D-67).
const DRAFTS: bool = cfg!(debug_assertions);

/// The app's own presets, in order, without ids of the person's: each one's
/// own id, and its settings as the app holds them (in its order, none at
/// the default), so it isn't edited as soon as recalled. Drafts only in a
/// build from source.
fn all() -> Vec<(String, Preset)> {
    let mut classics = schema::classics(CLASSICS, DRAFTS);
    for (_, classic) in &mut classics {
        for part in &mut classic.setup.parts {
            part.edits.sort_by_key(|edit| edit.control);
        }
        classic.setup.system_edits.sort_by_key(|edit| edit.control);
    }
    classics
}

/// Adds those not added before, after the person's own: each once (by its
/// id, so renaming one doesn't add it again), so one deleted stays deleted.
/// Nor one by a name already there: recorded instead. A song (one with
/// loops) only while the Looper's on: until then it's neither added nor
/// recorded (D-64). The app's presets that lost their mark get it back by
/// name ([`mark_again`]). A Draft mark kept from before is taken off unless a
/// draft by that name is still in the list: published since, removed, or
/// opened by a release (invariant 34). Whether any was added, recorded or
/// unmarked.
pub fn add(model: &mut Model) -> bool {
    let recorded = model.added.len();
    let classics = all();
    let marked = mark_again(model, &classics);
    let unmarked = unmark_drafts(model, &classics);
    let mut new = Vec::new();
    for (id, classic) in classics {
        let song = !classic.setup.song.tracks.is_empty();
        if model.added.contains(&id) || song && !model.looper_on {
            continue;
        }
        model.added.push(id);
        // One by a name already there is recorded, not added: deleted, it
        // stays deleted.
        if !model
            .presets
            .iter()
            .any(|preset| preset.name == classic.name)
        {
            new.push(classic);
        }
    }
    for mut classic in new {
        // Above any a step to undo keeps too.
        let most = model.presets.iter().map(|p| p.id).max();
        classic.id = most
            .max(model.history.most_preset_id())
            .map_or(1, |id| id + 1);
        model.presets_mut().push(classic);
    }
    marked || unmarked || model.added.len() != recorded
}

/// Marks again, by name, the app's presets that lost their mark (D-69): a
/// build without marks (`main`'s before `presets` merges, or 1.2.0) drops
/// it when it saves the same settings. One unmarked, named as one the app
/// has added, is taken as that one, as the 1.2.0 settings are. Whether
/// any was.
fn mark_again(model: &mut Model, classics: &[(String, Preset)]) -> bool {
    let added = &model.added;
    let factory = |preset: &Preset| {
        classics
            .iter()
            .find(|(id, classic)| classic.name == preset.name && added.contains(id))
            .and_then(|(_, classic)| classic.factory)
    };
    let lost: Vec<usize> = model
        .presets
        .iter()
        .enumerate()
        .filter(|(_, preset)| preset.factory.is_none() && factory(preset).is_some())
        .map(|(index, _)| index)
        .collect();
    if lost.is_empty() {
        return false;
    }
    let marks: Vec<_> = lost
        .iter()
        .map(|&index| factory(&model.presets[index]))
        .collect();
    for (index, mark) in lost.into_iter().zip(marks) {
        model.presets_mut()[index].factory = mark;
    }
    true
}

/// Takes the Draft mark off presets that no draft in `classics` is named
/// as: whether any was.
fn unmark_drafts(model: &mut Model, classics: &[(String, Preset)]) -> bool {
    let still = |name: &str| {
        classics.iter().any(|(_, classic)| {
            classic.name == name && classic.factory.is_some_and(|factory| factory.draft)
        })
    };
    let stale = |preset: &Preset| {
        preset.factory.is_some_and(|factory| factory.draft) && !still(&preset.name)
    };
    if !model.presets.iter().any(stale) {
        return false;
    }
    for preset in model.presets_mut() {
        if stale(preset)
            && let Some(factory) = &mut preset.factory
        {
            factory.draft = false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_leaves_the_drafts_out() {
        let ids = |drafts| -> Vec<String> {
            schema::classics(CLASSICS, drafts)
                .into_iter()
                .map(|(id, _)| id)
                .collect()
        };
        let (released, built) = (ids(false), ids(true));
        assert!(released.contains(&"lo-fi-kit".into()));
        assert!(
            built.contains(&"backing-trap".into()),
            "a draft, from source"
        );
        assert!(
            !released.contains(&"backing-trap".into()),
            "never in a release"
        );
        assert!(released.iter().all(|id| built.contains(id)));
    }

    #[test]
    fn every_one_comes_marked_as_the_app_s_its_kind_and_whether_a_draft() {
        use crate::settings::{Factory, Kind};
        for (id, classic) in schema::classics(CLASSICS, true) {
            let Some(Factory { kind, draft }) = classic.factory else {
                panic!("{id}: not marked as the app's");
            };
            let song = !classic.setup.song.tracks.is_empty();
            assert_eq!(
                song,
                kind != Kind::Sound,
                "{id}: a song is a backing track or a demo, the rest sounds"
            );
            let published = schema::classics(CLASSICS, false)
                .iter()
                .any(|(released, _)| *released == id);
            assert_eq!(draft, !published, "{id}");
        }
    }

    #[test]
    fn every_one_reads() {
        assert!(
            all()
                .iter()
                .any(|(_, classic)| classic.name == "Gypsy House Organ")
        );
        assert!(
            all()
                .iter()
                .all(|(_, classic)| !classic.setup.parts.is_empty())
        );
    }

    #[test]
    fn each_song_s_tracks_have_parts_and_notes() {
        let songs: Vec<Preset> = all()
            .into_iter()
            .map(|(_, classic)| classic)
            .filter(|classic| !classic.setup.song.tracks.is_empty())
            .collect();
        assert_ne!(songs.len(), 0, "the checks below check something");
        for song in songs {
            let tracks = &song.setup.song.tracks;
            // A clip on a part the app doesn't play is silent (invariant 4).
            assert!(tracks.len() <= song.setup.parts.len(), "{}", song.name);
            assert!(
                tracks
                    .iter()
                    .flat_map(|track| &track.clips)
                    .all(|clip| clip.notes.is_empty() || clip.notes.len() % 2 == 0),
                "{}: every note let go",
                song.name
            );
        }
    }

    #[test]
    fn the_whole_kits_come_with_their_silent_keys_given_waves() {
        let kits: Vec<(String, usize)> = all()
            .into_iter()
            .map(|(_, classic)| classic)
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
        let (_, classic) = all()
            .into_iter()
            .find(|(_, classic)| classic.name == "Lo-fi Kit")
            .unwrap();
        let edits = &classic.setup.system_edits;
        // Its type and three settings: the fourth it was given, the post
        // filter's 1 (low pass), is the type's own default.
        assert_eq!(edits.len(), 4, "every setting read: none dropped");
        let kind = edits
            .iter()
            .find(|edit| edit.control == crate::part::Control::EffectType(crate::part::Unit::One))
            .and_then(|edit| crate::part::Unit::kind(edit.value))
            .unwrap();
        assert_eq!(kind.name, "Lo-fi compress");
    }
}
