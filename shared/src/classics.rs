//! The presets the app comes with: classic sounds of electronic music,
//! remade from the GO:KEYS's own sounds (see
//! `docs/notes/plans/classic-sounds.md`).

use alloc::{string::String, vec::Vec};

use crate::{
    app::Model,
    schema,
    settings::{Factory, Preset},
};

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

/// Adds those not added before, after the person's own: each once, by its
/// id, so one deleted stays deleted and renaming one doesn't add it again.
/// A song (one with loops) only while the Looper's on: until then it's
/// neither added nor recorded (D-64). The marks of those already there
/// follow the list, by id ([`follow`]), and each takes the list's name
/// once ([`rename`]). Whether any was added, recorded or changed.
pub fn add(model: &mut Model) -> bool {
    let recorded = model.added.len();
    let classics = all();
    let changed = follow(model, &classics);
    let names: Vec<(String, String)> = classics
        .iter()
        .map(|(id, classic)| (id.clone(), classic.name.clone()))
        .collect();
    let mut new = Vec::new();
    for (id, classic) in classics {
        let song = !classic.setup.song.tracks.is_empty();
        if model.added.contains(&id) || song && !model.looper_on {
            continue;
        }
        model.added.push(id);
        // One already there (settings that lost which were added) is
        // recorded, not added again.
        let there = model.presets.iter().any(|preset| {
            preset.factory.as_ref().map(|factory| &factory.id)
                == classic.factory.as_ref().map(|factory| &factory.id)
        });
        if !there {
            new.push(classic);
        }
    }
    for mut classic in new {
        classic.id = model.next_preset_id();
        model.presets_mut().push(classic);
    }
    let renamed = rename(model, &names);
    changed || renamed || model.added.len() != recorded
}

/// Gives the app's presets in the library the name the list has for them
/// (`names`, each id's), found by id, once: when the list's name isn't the one last given
/// (`Model::named`), each still by that one, or with none given yet (kept
/// before 1.3.0) by a name the app gave it before. One the person named
/// keeps theirs, an earlier name of the app's included, at every launch
/// and switch after. Then records the names given. Whether any changed.
fn rename(model: &mut Model, names: &[(String, String)]) -> bool {
    let earlier = schema::earlier_names(CLASSICS);
    let listed = |id: &str| {
        names
            .iter()
            .find(|(classic, _)| classic == id)
            .map(|(_, name)| name.clone())
    };
    let mut renames: Vec<(usize, String)> = Vec::new();
    let mut given: Vec<(String, String)> = Vec::new();
    for (index, preset) in model.presets.iter().enumerate() {
        let Some(id) = preset.factory.as_ref().map(|factory| &factory.id) else {
            continue;
        };
        let Some(name) = listed(id) else {
            continue;
        };
        let last = model.named.get(id);
        if last == Some(&name) {
            continue;
        }
        let the_app_s = last.map_or_else(
            || {
                earlier
                    .iter()
                    .find(|(earlier, _)| earlier == id)
                    .is_some_and(|(_, was)| was.contains(&preset.name))
            },
            |last| *last == preset.name,
        );
        if the_app_s && preset.name != name {
            renames.push((index, name.clone()));
        }
        given.push((id.clone(), name));
    }
    let any = !renames.is_empty() || !given.is_empty();
    for (index, name) in renames {
        model.presets_mut()[index].name = name;
    }
    model.named.extend(given);
    any
}

/// Brings the marks of the app's presets in the library in line with the
/// list, by id: each its kind and whether a draft as the list has it now;
/// one the list doesn't have (removed, or a draft a release doesn't add,
/// invariant 34) no longer a draft. Never by name. Whether any changed.
fn follow(model: &mut Model, classics: &[(String, Preset)]) -> bool {
    let wanted = |preset: &Preset| -> Option<Factory> {
        let mark = preset.factory.as_ref()?;
        let listed = classics
            .iter()
            .find(|(id, _)| *id == mark.id)
            .and_then(|(_, classic)| classic.factory.clone());
        Some(listed.unwrap_or_else(|| Factory {
            draft: false,
            ..mark.clone()
        }))
    };
    let changes: Vec<(usize, Factory)> = model
        .presets
        .iter()
        .enumerate()
        .filter_map(|(index, preset)| {
            let mark = wanted(preset)?;
            (preset.factory.as_ref() != Some(&mark)).then_some((index, mark))
        })
        .collect();
    let any = !changes.is_empty();
    for (index, mark) in changes {
        model.presets_mut()[index].factory = Some(mark);
    }
    any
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
        use crate::settings::Kind;
        for (id, classic) in schema::classics(CLASSICS, true) {
            let Some(Factory { kind, draft, .. }) = classic.factory else {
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
        assert!(all().iter().any(|(id, _)| id == "gypsy-house-organ"));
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
            .filter(|(id, _)| {
                [
                    "808-kit-whole",
                    "909-kit-rebuilt",
                    "808-kit-long",
                    "lo-fi-kit",
                    "edm-kit-1-whole",
                    "drum-and-bs-kit-whole",
                ]
                .contains(&id.as_str())
            })
            .map(|(id, classic)| (id, classic.setup.parts[0].kit.len()))
            .collect();
        assert_eq!(
            kits,
            [
                ("808-kit-whole".into(), 91),
                ("909-kit-rebuilt".into(), 369),
                ("808-kit-long".into(), 981),
                ("lo-fi-kit".into(), 207),
                ("edm-kit-1-whole".into(), 52),
                ("drum-and-bs-kit-whole".into(), 26),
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
