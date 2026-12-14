//! The presets the app comes with: classic sounds remade from the
//! GO:KEYS's own, added once to the person's presets.

use crate::shell::*;

fn names(shell: &Shell) -> Vec<String> {
    shell
        .saved
        .as_ref()
        .unwrap()
        .presets
        .iter()
        .map(|preset| preset.name.clone())
        .collect()
}

#[test]
fn a_first_launch_comes_with_them_the_person_s_picks_first() {
    let shell = Shell::first_launch();
    let names = names(&shell);
    assert_eq!(names, classic_names());
    assert_eq!(
        names[..3],
        ["Gypsy House Organ", "Hide Lead", "Rip Groove Bass"]
    );
}

#[test]
fn each_plays_as_written_nothing_dropped() {
    let mut shell = Shell::first_launch();
    // The songs too, added once the Looper's on: their clips as written.
    shell.send(Event::SwitchLooper(true));
    let presets = shell.saved.clone().unwrap().presets;
    assert_eq!(presets.len(), classic_names().len() + song_names().len());
    for preset in presets {
        shell.send(Event::RecallPreset(preset.id));
        let playing = shell.saved.clone().unwrap().setup;
        assert_eq!(playing, preset.setup, "{}", preset.name);
        assert!(
            !shell.view().loaded.unwrap().edited,
            "{} not edited as soon as recalled",
            preset.name
        );
    }
}

#[test]
fn they_come_after_the_person_s_own_once() {
    let (shell, own) = with_a_preset();
    // Settings from before them: the person's own preset only.
    let mut before = shell.saved.unwrap();
    before.presets.retain(|preset| preset.id == own);
    before.added.clear();
    let shell = Shell::with_settings(Some(before));
    let saved = shell.saved.unwrap();
    assert_eq!(saved.presets[0].id, own, "theirs first");
    assert_eq!(saved.presets.len(), 1 + classic_names().len());
    let mut ids: Vec<u32> = saved.presets.iter().map(|preset| preset.id).collect();
    ids.dedup();
    assert_eq!(ids.len(), saved.presets.len(), "each its own id");
}

#[test]
fn one_deleted_stays_deleted() {
    let mut shell = Shell::first_launch();
    let hoover = shell
        .saved
        .as_ref()
        .unwrap()
        .presets
        .iter()
        .find(|p| p.name == "Hoover")
        .unwrap()
        .id;
    shell.send(Event::DeletePreset(hoover));
    let relaunched = Shell::with_settings(shell.saved.clone());
    let names = relaunched
        .saved
        .as_ref()
        .map_or_else(|| names(&shell), |_| names(&relaunched));
    assert!(!names.contains(&"Hoover".into()));
    assert_eq!(names.len(), classic_names().len() - 1);
}

#[test]
fn settings_from_an_older_build_get_no_second_copies() {
    let shell = Shell::first_launch();
    // An older build kept the presets but not which were added.
    let mut older = shell.saved.unwrap();
    older.added.clear();
    let relaunched = Shell::with_settings(Some(older.clone()));
    let presets = relaunched
        .saved
        .map_or(older.presets.len(), |s| s.presets.len());
    assert_eq!(presets, classic_names().len());
}

#[test]
fn one_from_an_older_build_deleted_stays_deleted() {
    let shell = Shell::first_launch();
    let mut older = shell.saved.unwrap();
    older.added.clear();
    let mut relaunched = Shell::with_settings(Some(older));
    let hoover = relaunched
        .saved
        .as_ref()
        .unwrap()
        .presets
        .iter()
        .find(|p| p.name == "Hoover")
        .unwrap()
        .id;
    relaunched.send(Event::DeletePreset(hoover));
    let again = Shell::with_settings(relaunched.saved.clone());
    let names = again
        .saved
        .as_ref()
        .map_or_else(|| names(&relaunched), |_| names(&again));
    assert!(!names.contains(&"Hoover".into()));
}

#[test]
fn the_songs_come_once_the_looper_is_on_after_the_rest_once() {
    let mut shell = Shell::first_launch();
    assert_ne!(song_names().len(), 0, "the tests below check something");
    assert_eq!(names(&shell), classic_names(), "none while it's off");
    shell.send(Event::SwitchLooper(true));
    let all: Vec<String> = classic_names().into_iter().chain(song_names()).collect();
    assert_eq!(names(&shell), all);
    let saved = shell.saved.clone().unwrap();
    assert!(
        saved
            .presets
            .iter()
            .filter(|preset| song_names().contains(&preset.name))
            .all(|song| !song.setup.song.tracks.is_empty()),
        "each with its clips"
    );
    // Off and on again, or relaunched with it on: no second copies.
    shell.send(Event::SwitchLooper(false));
    shell.send(Event::SwitchLooper(true));
    assert_eq!(names(&shell), all);
    let relaunched = Shell::with_settings(shell.saved.clone());
    assert_eq!(
        relaunched
            .saved
            .as_ref()
            .map_or_else(|| names(&shell), |_| names(&relaunched)),
        all
    );
}

#[test]
fn a_song_deleted_stays_deleted() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SwitchLooper(true));
    let song = song_names()[0].clone();
    let id = shell
        .saved
        .as_ref()
        .unwrap()
        .presets
        .iter()
        .find(|p| p.name == song)
        .unwrap()
        .id;
    shell.send(Event::DeletePreset(id));
    shell.send(Event::SwitchLooper(false));
    shell.send(Event::SwitchLooper(true));
    assert!(!names(&shell).contains(&song));
}

#[test]
fn a_launch_with_the_looper_already_on_adds_the_songs() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SwitchLooper(true));
    // As a build before the songs kept it: the Looper on, the rest added.
    let mut before = shell.saved.clone().unwrap();
    before
        .presets
        .retain(|preset| !song_names().contains(&preset.name));
    before.added.retain(|id| !song_ids().contains(id));
    let relaunched = Shell::with_settings(Some(before));
    let names = names(&relaunched);
    assert!(
        song_names().iter().all(|song| names.contains(song)),
        "{names:?}"
    );
}

#[test]
fn switching_the_looper_on_is_no_step_and_undo_keeps_the_songs() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 70,
    });
    shell.send(Event::SwitchLooper(true));
    assert_eq!(
        shell.view().undo.as_deref(),
        Some("Change Level"),
        "the level still the last step"
    );
    shell.send(Event::Undo);
    let names = names(&shell);
    assert!(
        song_names().iter().all(|song| names.contains(song)),
        "{names:?}"
    );
    let mut ids: Vec<u32> = shell.saved.unwrap().presets.iter().map(|p| p.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), names.len(), "each its own id");
}

/// What a release comes with: each published preset's id, the release it
/// first came with and its name. Any change here is one users get, so the
/// commit says why (`Published:`, invariant 32): marking a draft
/// published, renaming or removing one.
#[test]
fn the_published_presets_are_as_snapshotted() {
    let file: schema::v2::Classics = serde_json::from_value({
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../../data/classics.json")).unwrap();
        value.as_object_mut().unwrap().remove("format");
        value
    })
    .unwrap();
    let published: Vec<String> = file
        .presets
        .iter()
        .filter(|classic| !classic.published.is_empty())
        .map(|classic| format!("{} {} {}", classic.published, classic.id, classic.name))
        .collect();
    insta::assert_snapshot!(published.join("\n"));
}
