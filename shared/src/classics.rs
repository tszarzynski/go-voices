//! The presets the app comes with: classic sounds of electronic music,
//! remade from the GO:KEYS's own sounds (see
//! `docs/notes/plans/classic-sounds.md`).

use alloc::vec::Vec;

use crate::{app::Model, schema, settings::Preset};

/// Each one's id, name and setup, in the order they're added (format 2,
/// `schema::v2::Classics`).
const CLASSICS: &str = include_str!("../data/classics.json");

/// Whether drafts (presets not yet published) are added: only in a build
/// from source, never in a release, which is built optimised (invariant
/// 34, D-67).
const DRAFTS: bool = cfg!(debug_assertions);

/// The app's own presets, in order, as this build comes with them (D-76):
/// each known by its mark's id, its settings as the app holds them (in its
/// order, none at the default), so it isn't edited as soon as recalled.
/// Drafts only in a build from source.
pub fn all() -> Vec<Preset> {
    schema::classics(CLASSICS, DRAFTS)
        .into_iter()
        .map(|(_, mut classic)| {
            classic.id = 0;
            for part in &mut classic.setup.parts {
                part.edits.sort_by_key(|edit| edit.control);
            }
            classic.setup.system_edits.sort_by_key(|edit| edit.control);
            classic
        })
        .collect()
}

/// Gives the model the app's presets, read afresh.
pub fn load(model: &mut Model) {
    model.app_presets = alloc::sync::Arc::new(all());
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use super::*;
    use crate::settings::Factory;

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
        let all = all();
        assert!(all.iter().any(|classic| {
            classic
                .factory
                .as_ref()
                .is_some_and(|f| f.id == "gypsy-house-organ")
        }));
        assert!(all.iter().all(|classic| !classic.setup.parts.is_empty()));
    }

    #[test]
    fn some_keep_a_layer_value_of_several_bytes_in_part() {
        // Those the keyboard's read makes whole (`app::update`, healed):
        // see presets' `an_app_s_preset_made_whole_by_a_read_isn_t_edited`.
        let mut partial = Vec::new();
        for classic in all() {
            for part in &classic.setup.parts {
                let kept: alloc::collections::BTreeSet<_> = part
                    .layers
                    .iter()
                    .map(|edit| (edit.block, edit.index))
                    .collect();
                for &place in &kept {
                    if !crate::layer::whole_value(place).all(|byte| kept.contains(&byte)) {
                        partial.push(classic.name.clone());
                    }
                }
            }
        }
        partial.dedup();
        assert!(
            partial.contains(&String::from("80s Ballad EP")),
            "{partial:?}"
        );
    }

    #[test]
    fn each_song_s_tracks_have_parts_and_notes() {
        let songs: Vec<Preset> = all()
            .into_iter()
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
            .filter_map(|classic| {
                let id = classic.factory.as_ref()?.id.clone();
                [
                    "808-kit-whole",
                    "909-kit-rebuilt",
                    "808-kit-long",
                    "lo-fi-kit",
                    "edm-kit-1-whole",
                    "drum-and-bs-kit-whole",
                ]
                .contains(&id.as_str())
                .then(|| (id, classic.setup.parts[0].kit.len()))
            })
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
        let classic = all()
            .into_iter()
            .find(|classic| {
                classic
                    .factory
                    .as_ref()
                    .is_some_and(|f| f.id == "lo-fi-kit")
            })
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
