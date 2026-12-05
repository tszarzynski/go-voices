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
    let presets = shell.saved.clone().unwrap().presets;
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
