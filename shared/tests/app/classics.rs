//! The presets the app comes with (D-76): read from `classics.json` at
//! each launch, never kept with the person's, never changed. A changed one
//! saved is the person's own.

use crate::shell::*;

/// The app's presets as it comes with them, drafts included (a build from
/// source), its settings in the app's order.
fn the_app_s() -> Vec<shared::settings::Preset> {
    let mut all = shared::schema::classics(include_str!("../../data/classics.json"), true);
    for preset in &mut all {
        for part in &mut preset.setup.parts {
            part.edits.sort_by_key(|edit| edit.control);
        }
        preset.setup.system_edits.sort_by_key(|edit| edit.control);
    }
    all
}

/// The names the list shows, in `place`.
fn listed(shell: &mut Shell, place: Place) -> Vec<String> {
    shell.send(Event::Open(place));
    let view = shell.view();
    view.presets
        .unwrap()
        .into_iter()
        .map(|preset| preset.name)
        .collect()
}

/// The groups the tree shows under Presets.
fn groups(shell: &Shell) -> Vec<String> {
    shell
        .view()
        .preset_groups
        .into_iter()
        .map(|place| place.label)
        .collect()
}

#[test]
fn a_launch_lists_the_app_s_presets_by_the_list_s_names_and_keeps_none() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::SwitchLooper(true));
    shell.send(Event::Open(Place::Presets));
    let shown = shell.view().presets.unwrap();
    for preset in the_app_s() {
        let row = shown
            .iter()
            .find(|row| row.id == preset.id)
            .unwrap_or_else(|| panic!("{:?} listed", preset.id));
        assert_eq!(row.name, preset.name, "{:?}: the list's name", preset.id);
    }
    assert_eq!(shown.len(), the_app_s().len(), "nothing else");
    shell.send(Event::SavePreset { name: "Gig".into() });
    let kept = shell.saved.clone().unwrap().presets;
    let names: Vec<&str> = kept.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Gig"], "only the person's kept");
}

#[test]
fn each_plays_as_written_nothing_dropped() {
    let mut shell = Shell::with_settings(None);
    // The backing tracks too, listed once the Looper's on.
    shell.send(Event::SwitchLooper(true));
    for preset in the_app_s() {
        shell.send(Event::RecallPreset(preset.id.clone()));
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
fn the_app_s_are_never_renamed_updated_or_deleted() {
    let mut shell = Shell::with_settings(None);
    let rhodes = app_preset("femme-rhodes").unwrap();
    shell.send(Event::RecallPreset(rhodes.clone()));
    shell.set(Control::Level, 30);
    let undo = shell.view().undo;
    shell.send(Event::UpdatePreset(rhodes.clone()));
    shell.send(Event::RenamePreset {
        id: rhodes.clone(),
        name: "Mine".into(),
    });
    shell.send(Event::DeletePreset(rhodes.clone()));
    assert_eq!(shell.view().undo, undo, "nothing done: no step");
    shell.send(Event::Open(Place::Group(PresetGroup::Sounds)));
    let row = shell
        .view()
        .presets
        .unwrap()
        .into_iter()
        .find(|row| row.id == rhodes)
        .expect("still listed");
    assert_eq!(row.name, "Phaser Rhodes");
    assert!(row.edited, "what plays changed, the preset not");
    assert_eq!(
        shell.saved.clone().unwrap().presets,
        [] as [shared::settings::Preset; 0]
    );
}

#[test]
fn one_of_the_app_s_changed_and_saved_is_a_new_one_of_yours() {
    let mut shell = Shell::with_settings(None);
    let rhodes = app_preset("femme-rhodes").unwrap();
    shell.send(Event::RecallPreset(rhodes.clone()));
    shell.set(Control::Level, 30);
    // Save asks for a name, the app's suggested.
    shell.send(Event::Save);
    let view = shell.view();
    assert!(view.naming);
    assert_eq!(view.preset_name, "Phaser Rhodes");
    shell.send(Event::SavePreset {
        name: String::new(),
    });
    let yours = shell.yours();
    assert_eq!(yours.len(), 1);
    assert_eq!(yours[0].name, "Phaser Rhodes");
    assert!(matches!(yours[0].id, PresetId::Mine(_)));
    assert!(yours[0].current, "the new one loaded");
    // The app's as it comes: recalled again, not the change.
    shell.send(Event::RecallPreset(rhodes));
    assert_ne!(
        shell.saved.clone().unwrap().setup,
        shell.saved.clone().unwrap().presets[0].setup
    );
}

#[test]
fn unsaved_changes_to_one_of_the_app_s_saved_first_go_to_a_new_one() {
    let mut shell = Shell::with_settings(None);
    let rhodes = app_preset("femme-rhodes").unwrap();
    let hoover = app_preset("hoover").unwrap();
    shell.send(Event::RecallPreset(rhodes));
    shell.set(Control::Level, 30);
    shell.send(Event::RecallPreset(hoover.clone()));
    assert!(shell.view().unsaved, "asked first");
    shell.send(Event::Unsaved(Answer::Save));
    assert!(shell.view().naming, "named first: the app's isn't changed");
    shell.send(Event::SavePreset {
        name: "My Rhodes".into(),
    });
    let names: Vec<String> = shell.yours().into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["My Rhodes"]);
    assert_eq!(shell.view().loaded.unwrap().id, hoover, "then recalled");
}

#[test]
fn copies_of_the_app_s_an_earlier_build_kept_are_ignored() {
    // Kept by a build that copied the app's presets into the library,
    // each marked with its id: the app's, never the person's (29 Dec,
    // "yes ignore them").
    let json = serde_json::json!({
        "format": "2",
        "presets": [
            {"id": 3, "name": "Femme Rhodes",
             "factory": {"kind": "sound", "id": "femme-rhodes"}, "setup": {}},
            {"id": 4, "name": "Gig", "setup": {}}
        ],
        "added": ["femme-rhodes"],
        "loaded": 4
    });
    let mut shell = Shell::with_json(Some(json.to_string()));
    let yours: Vec<(PresetId, String)> =
        shell.yours().into_iter().map(|p| (p.id, p.name)).collect();
    assert_eq!(yours, [(PresetId::Mine(Uuid::numbered(4)), "Gig".into())]);
    assert_eq!(
        shell.view().loaded.unwrap().id,
        PresetId::Mine(Uuid::numbered(4))
    );
    // The app's own still listed, by its name.
    assert!(
        listed(&mut shell, Place::Group(PresetGroup::Sounds)).contains(&"Phaser Rhodes".into())
    );
    // Gone from what's kept at the next save.
    shell.send(Event::RenamePreset {
        id: PresetId::Mine(Uuid::numbered(4)),
        name: "Gig 2".into(),
    });
    let kept = shell.saved.clone().unwrap();
    assert_eq!(kept.presets.len(), 1);
}

#[test]
fn the_app_s_preset_last_recalled_is_still_loaded_after_a_relaunch() {
    let mut shell = Shell::with_settings(None);
    let rhodes = app_preset("femme-rhodes").unwrap();
    shell.send(Event::RecallPreset(rhodes.clone()));
    let json = shell.saved.clone().unwrap().to_json();
    let shell = Shell::with_json(Some(json));
    assert_eq!(shell.view().loaded.unwrap().id, rhodes);
}

#[test]
fn the_published_presets_are_as_snapshotted() {
    let published: Vec<String> = classics()
        .iter()
        .filter(|classic| !classic.published.is_empty())
        .map(|classic| format!("{} {} {}", classic.published, classic.id, classic.name))
        .collect();
    insta::assert_snapshot!(published.join("\n"));
}

#[test]
fn the_looper_s_group_shows_only_while_it_s_on_and_switching_is_no_step() {
    let mut shell = Shell::with_settings(None);
    assert_eq!(
        groups(&shell),
        ["All Presets", "Yours", "Sound Presets", "Drafts"],
        "the Looper off"
    );
    let backing = |shell: &mut Shell| {
        listed(shell, Place::Presets)
            .iter()
            .any(|name| name.starts_with("Modal Jazz in D"))
    };
    assert!(!backing(&mut shell), "hidden while it's off");
    shell.send(Event::SwitchLooper(true));
    assert_eq!(
        groups(&shell),
        [
            "All Presets",
            "Yours",
            "Sound Presets",
            "Backing Tracks",
            "Drafts"
        ]
    );
    assert!(backing(&mut shell));
    assert_eq!(shell.view().undo, None, "the switch is no step");
    shell.send(Event::SwitchLooper(false));
    assert!(!backing(&mut shell));
}

#[test]
fn all_presets_lists_them_group_by_group_each_under_its_name() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::SwitchLooper(true));
    shell.send(Event::SavePreset { name: "Gig".into() });
    shell.send(Event::Open(Place::Presets));
    let listed = shell.view().presets.unwrap();
    let headings: Vec<(&str, &str)> = listed
        .iter()
        .filter(|preset| !preset.heading.is_empty())
        .map(|preset| (preset.heading.as_str(), preset.name.as_str()))
        .collect();
    assert_eq!(
        headings,
        [
            ("Yours", "Gig"),
            ("Sound Presets", "90s House Organ"),
            ("Backing Tracks", "Modal Jazz in D, 132 bpm"),
        ]
    );
    // Stepping goes as listed, from the person's into the app's.
    let id = |name: &str| {
        listed
            .iter()
            .find(|preset| preset.name == name)
            .unwrap()
            .id
            .clone()
    };
    shell.send(Event::RecallPreset(id("Gig")));
    shell.send(Event::Next);
    assert_eq!(shell.view().loaded.unwrap().name, "90s House Organ");
    // A group's own list, no headings.
    shell.send(Event::Open(Place::Group(PresetGroup::Backing)));
    assert!(
        shell
            .view()
            .presets
            .unwrap()
            .iter()
            .all(|preset| preset.heading.is_empty())
    );
}

#[test]
fn drafts_are_marked_and_listed_together_and_a_copy_of_one_is_yours_alone() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::SwitchLooper(true));
    shell.send(Event::Open(Place::Group(PresetGroup::Drafts)));
    let drafts = shell.view().presets.unwrap();
    let names: Vec<&str> = drafts.iter().map(|preset| preset.name.as_str()).collect();
    // A build from source has them: each the app's, not published.
    assert!(names.contains(&"Detuned Piano Stab"));
    assert!(names.contains(&"Trap in F minor, 140 bpm"));
    assert!(!names.contains(&"Hoover"), "published");
    assert!(
        drafts.iter().all(|preset| !preset.draft),
        "no label where all are drafts"
    );
    // Marked in their kind's list too, the published not.
    shell.send(Event::Open(Place::Group(PresetGroup::Sounds)));
    let sounds = shell.view().presets.unwrap();
    let marked = |id: &str| {
        let id = PresetId::App(id.into());
        sounds.iter().find(|p| p.id == id).unwrap().draft
    };
    assert!(marked("good-life-stab"));
    assert!(!marked("hoover"));
    // Saved as new, a copy of a draft is the person's, no draft.
    shell.send(Event::RecallPreset(PresetId::App("good-life-stab".into())));
    shell.send(Event::SavePreset {
        name: "My Stab".into(),
    });
    let mine = listed(&mut shell, Place::Group(PresetGroup::Yours));
    assert_eq!(mine, ["My Stab"]);
    assert!(!listed(&mut shell, Place::Group(PresetGroup::Drafts)).contains(&"My Stab".into()));
}

#[test]
fn each_effect_setting_written_is_one_its_type_has() {
    let file = classics_json();
    let mut wrong = Vec::new();
    for preset in file["presets"].as_array().unwrap() {
        let keyboard = preset["setup"]["keyboard"].as_array().unwrap();
        for (at, value) in kept(keyboard, "effect-setting") {
            let unit = &at["unit"];
            let number = kept(keyboard, "effect-type")
                .find(|(of_type, _)| of_type["unit"] == *unit)
                .and_then(|(_, number)| number.as_u64());
            let Some(kind) =
                number.and_then(|number| shared::mfx::find(u8::try_from(number).ok()?))
            else {
                continue; // the sound's own, or off
            };
            let slot = at["slot"].as_u64().unwrap();
            if !kind
                .settings
                .iter()
                .any(|param| u64::from(param.slot.0) == slot)
            {
                wrong.push(format!(
                    "{} {unit} {} slot {slot} = {value}",
                    preset["id"], kind.name
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Each `(setting's address, value)` a preset keeps of setting `name`.
fn kept<'a>(
    keyboard: &'a [serde_json::Value],
    name: &'a str,
) -> impl Iterator<Item = (&'a serde_json::Value, &'a serde_json::Value)> {
    keyboard
        .iter()
        .filter_map(move |kept| Some((kept["setting"].get(name)?, &kept["value"])))
}
