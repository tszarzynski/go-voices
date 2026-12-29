//! The presets the app comes with: classic sounds remade from the
//! GO:KEYS's own, added once to the person's presets.

use crate::shell::*;
use shared::settings::Preset;

/// The app's mark (id) on each preset kept, in order; empty for the
/// person's own.
fn marks(shell: &Shell) -> Vec<String> {
    shell
        .saved
        .as_ref()
        .unwrap()
        .presets
        .iter()
        .map(|preset| {
            preset
                .factory
                .as_ref()
                .map_or_else(String::new, |f| f.id.clone())
        })
        .collect()
}

/// The marks kept once `relaunched` started from what `before` kept:
/// `before`'s if the relaunch had nothing new to write.
fn kept_after(before: &Shell, relaunched: &Shell) -> Vec<String> {
    marks(if relaunched.saved.is_some() {
        relaunched
    } else {
        before
    })
}

/// Whether `preset` is one of the app's songs, by its mark.
fn is_song(preset: &Preset) -> bool {
    let songs = classic_ids(true);
    preset
        .factory
        .as_ref()
        .is_some_and(|f| songs.contains(&f.id))
}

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
    assert_eq!(marks(&shell), classic_ids(false));
    let names = names(&shell);
    assert_eq!(
        names[..3],
        ["90s House Organ", "Wonky Mono Lead", "UK Garage Organ"]
    );
}

#[test]
fn each_plays_as_written_nothing_dropped() {
    let mut shell = Shell::first_launch();
    // The songs too, added once the Looper's on: their clips as written.
    shell.send(Event::SwitchLooper(true));
    let presets = shell.saved.clone().unwrap().presets;
    assert_eq!(presets.len(), classics().len());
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
    assert_eq!(saved.presets.len(), 1 + classic_ids(false).len());
    assert_unique(
        saved.presets.iter().map(|preset| preset.id),
        "each its own id",
    );
}

#[test]
fn one_deleted_stays_deleted() {
    let mut shell = Shell::first_launch();
    let hoover = shell.app_preset("hoover").unwrap();
    shell.send(Event::DeletePreset(hoover));
    let relaunched = Shell::with_settings(shell.saved.clone());
    let marks = kept_after(&shell, &relaunched);
    assert!(!marks.contains(&"hoover".into()));
    assert_eq!(marks.len(), classic_ids(false).len() - 1);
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
    assert_eq!(presets, classic_ids(false).len());
}

#[test]
fn one_from_an_older_build_deleted_stays_deleted() {
    let shell = Shell::first_launch();
    let mut older = shell.saved.unwrap();
    older.added.clear();
    let mut relaunched = Shell::with_settings(Some(older));
    let hoover = relaunched.app_preset("hoover").unwrap();
    relaunched.send(Event::DeletePreset(hoover));
    let again = Shell::with_settings(relaunched.saved.clone());
    let marks = kept_after(&relaunched, &again);
    assert!(!marks.contains(&"hoover".into()));
}

#[test]
fn the_songs_come_once_the_looper_is_on_after_the_rest_once() {
    let mut shell = Shell::first_launch();
    assert_ne!(
        classic_ids(true).len(),
        0,
        "the tests below check something"
    );
    assert_eq!(marks(&shell), classic_ids(false), "none while it's off");
    shell.send(Event::SwitchLooper(true));
    let all: Vec<String> = classic_ids(false)
        .into_iter()
        .chain(classic_ids(true))
        .collect();
    assert_eq!(marks(&shell), all);
    let saved = shell.saved.clone().unwrap();
    assert!(
        saved
            .presets
            .iter()
            .filter(|preset| is_song(preset))
            .all(|song| !song.setup.song.tracks.is_empty()),
        "each with its clips"
    );
    // Off and on again, or relaunched with it on: no second copies.
    shell.send(Event::SwitchLooper(false));
    shell.send(Event::SwitchLooper(true));
    assert_eq!(marks(&shell), all);
    let relaunched = Shell::with_settings(shell.saved.clone());
    assert_eq!(kept_after(&shell, &relaunched), all);
}

#[test]
fn a_song_deleted_stays_deleted() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SwitchLooper(true));
    let id = shell.app_preset("backing-trap").unwrap();
    shell.send(Event::DeletePreset(id));
    shell.send(Event::SwitchLooper(false));
    shell.send(Event::SwitchLooper(true));
    assert_eq!(shell.app_preset("backing-trap"), None);
}

#[test]
fn a_launch_with_the_looper_already_on_adds_the_songs() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SwitchLooper(true));
    // As a build before the songs kept it: the Looper on, the rest added.
    let mut before = shell.saved.clone().unwrap();
    before.presets.retain(|preset| !is_song(preset));
    before.added.retain(|id| !classic_ids(true).contains(id));
    let relaunched = Shell::with_settings(Some(before));
    let marks = marks(&relaunched);
    assert!(
        classic_ids(true).iter().all(|song| marks.contains(song)),
        "{marks:?}"
    );
}

#[test]
fn switching_the_looper_on_is_no_step_and_undo_keeps_the_songs() {
    let mut shell = Shell::first_launch();
    shell.set(Control::Level, 70);
    shell.send(Event::SwitchLooper(true));
    assert_eq!(
        shell.view().undo.as_deref(),
        Some("Change Level"),
        "the level still the last step"
    );
    shell.send(Event::Undo);
    let marks = marks(&shell);
    assert!(
        classic_ids(true).iter().all(|song| marks.contains(song)),
        "{marks:?}"
    );
    assert_unique(
        shell.saved.unwrap().presets.iter().map(|p| p.id),
        "each its own id",
    );
}

/// What a release comes with: each published preset's id, the release it
/// first came with and its name. Any change here is one users get, so the
/// commit says why (`Published:`, invariant 34): marking a draft
/// published, renaming or removing one.
#[test]
fn the_published_presets_are_as_snapshotted() {
    let published: Vec<String> = classics()
        .iter()
        .filter(|classic| !classic.published.is_empty())
        .map(|classic| format!("{} {} {}", classic.published, classic.id, classic.name))
        .collect();
    insta::assert_snapshot!(published.join("\n"));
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
fn the_looper_s_groups_show_only_once_its_songs_are_added() {
    let mut shell = Shell::first_launch();
    assert_eq!(
        groups(&shell),
        ["All Presets", "Yours", "Sound Presets", "Drafts"],
        "the Looper off"
    );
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
}

#[test]
fn a_group_open_as_its_last_preset_goes_stays_in_the_tree() {
    let mut shell = Shell::first_launch();
    shell.send(Event::Open(Place::Group(PresetGroup::Drafts)));
    for preset in shell.view().presets.unwrap() {
        shell.send(Event::DeletePreset(preset.id));
    }
    assert_eq!(shell.view().presets.unwrap().len(), 0);
    assert!(groups(&shell).contains(&"Drafts".into()), "still open");
    shell.send(Event::Open(Place::Presets));
    assert!(!groups(&shell).contains(&"Drafts".into()), "then gone");
}

#[test]
fn with_the_looper_off_its_songs_are_hidden_everywhere_kept_and_a_copy_of_one_stays() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SwitchLooper(true));
    let all = listed(&mut shell, Place::Presets);
    let songs: Vec<String> = shell
        .saved
        .clone()
        .unwrap()
        .presets
        .into_iter()
        .filter(|preset| preset.group() == PresetGroup::Backing)
        .map(|preset| preset.name)
        .collect();
    assert!(songs.len() > 25, "{songs:?}");
    // A copy of a backing track is the person's own.
    let track = shell.app_preset("backing-trap").unwrap();
    shell.send(Event::RecallPreset(track));
    shell.send(Event::SavePreset {
        name: "My Trap".into(),
    });
    shell.send(Event::Open(Place::Group(PresetGroup::Backing)));
    shell.send(Event::SwitchLooper(false));
    assert_eq!(
        shell.view().presets.unwrap().len(),
        all.len() + 1 - songs.len(),
        "the list left its hidden group for All Presets"
    );
    assert_eq!(
        groups(&shell),
        ["All Presets", "Yours", "Sound Presets", "Drafts"]
    );
    let counts: Vec<String> = shell
        .view()
        .preset_groups
        .into_iter()
        .map(|place| place.count)
        .collect();
    assert_eq!(counts[0], (all.len() + 1 - songs.len()).to_string());
    for place in [
        Place::Presets,
        Place::Group(PresetGroup::Drafts),
        Place::Group(PresetGroup::Yours),
    ] {
        let shown = listed(&mut shell, place);
        assert!(shown.iter().all(|name| !songs.contains(name)), "{place:?}");
    }
    assert_eq!(
        listed(&mut shell, Place::Group(PresetGroup::Yours)),
        ["My Trap"]
    );
    shell.send(Event::Open(Place::Presets));
    shell.send(Event::Search("Backing".into()));
    assert_eq!(shell.view().presets.unwrap().len(), 0, "nor found");
    shell.send(Event::Search(String::new()));
    // Kept, and back as they were.
    shell.send(Event::SwitchLooper(true));
    assert_eq!(listed(&mut shell, Place::Presets).len(), all.len() + 1);
}

#[test]
fn each_group_lists_its_own_in_the_order_added() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SwitchLooper(true));
    let presets = shell.saved.clone().unwrap().presets;
    let all = listed(&mut shell, Place::Presets);
    assert_eq!(all.len(), presets.len(), "All Presets lists them all");
    let mut seen = 0;
    for group in [
        PresetGroup::Yours,
        PresetGroup::Sounds,
        PresetGroup::Backing,
    ] {
        let own: Vec<String> = presets
            .iter()
            .filter(|preset| preset.group() == group)
            .map(|preset| preset.name.clone())
            .collect();
        assert_eq!(listed(&mut shell, Place::Group(group)), own, "{group:?}");
        // Its count in the tree.
        let count = shell
            .view()
            .preset_groups
            .into_iter()
            .find(|place| place.place == Place::Group(group))
            .map(|place| place.count);
        assert_eq!(count, Some(own.len().to_string()), "{group:?}");
        seen += own.len();
    }
    assert_eq!(seen, presets.len(), "each in one group");
    // Each as marked with the app.
    let sounds = listed(&mut shell, Place::Group(PresetGroup::Sounds));
    assert!(sounds.contains(&"Hoover".into()));
    let app_s = classic_ids(false);
    assert!(
        presets
            .iter()
            .filter(|preset| preset.group() == PresetGroup::Sounds)
            .all(|preset| preset
                .factory
                .as_ref()
                .is_some_and(|f| app_s.contains(&f.id)))
    );
    let backing = listed(&mut shell, Place::Group(PresetGroup::Backing));
    assert!(backing.contains(&"Trap in F minor, 140 bpm".into()));
    assert_eq!(
        listed(&mut shell, Place::Group(PresetGroup::Yours)),
        Vec::<String>::new()
    );
}

#[test]
fn one_saved_as_new_is_yours_and_one_saved_over_or_renamed_stays_where_it_was() {
    let mut shell = Shell::first_launch();
    shell.send(Event::Open(Place::Group(PresetGroup::Sounds)));
    let hoover = shell.app_preset("hoover").unwrap();
    shell.send(Event::RecallPreset(hoover));
    shell.set(Control::Level, 30);
    shell.send(Event::UpdatePreset(hoover));
    shell.send(Event::RenamePreset {
        id: hoover,
        name: "My Hoover".into(),
    });
    assert!(
        listed(&mut shell, Place::Group(PresetGroup::Sounds)).contains(&"My Hoover".into()),
        "saved over and renamed, still one of the sounds"
    );
    shell.send(Event::SavePreset {
        name: "Quieter Hoover".into(),
    });
    assert_eq!(
        shell.view().place_title,
        "Presets › Yours",
        "the list goes where it went"
    );
    assert_eq!(
        listed(&mut shell, Place::Group(PresetGroup::Yours)),
        ["Quieter Hoover"]
    );
    // Kept so, as saved and read back.
    let kept = Settings::from_json(&shell.saved.clone().unwrap().to_json()).unwrap();
    let group = |name: &str| {
        kept.presets
            .iter()
            .find(|preset| preset.name == name)
            .unwrap()
            .group()
    };
    assert_eq!(group("Quieter Hoover"), PresetGroup::Yours);
    assert_eq!(group("My Hoover"), PresetGroup::Sounds);
}

#[test]
fn all_presets_lists_them_group_by_group_each_under_its_name() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SwitchLooper(true));
    // One of the person's own, saved after the app's were added.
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
    // Stepping goes as listed.
    let names: Vec<String> = listed.iter().map(|preset| preset.name.clone()).collect();
    let id = |name: &str| listed.iter().find(|preset| preset.name == name).unwrap().id;
    shell.send(Event::RecallPreset(id("Gig")));
    shell.send(Event::Next);
    assert_eq!(names[1], "90s House Organ");
    assert_eq!(shell.view().loaded.unwrap().name, names[1]);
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
    let mut shell = Shell::first_launch();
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
    let sounds = {
        shell.send(Event::Open(Place::Group(PresetGroup::Sounds)));
        shell.view().presets.unwrap()
    };
    let marked = |id: &str| {
        let id = shell.app_preset(id).unwrap();
        sounds.iter().find(|p| p.id == id).unwrap().draft
    };
    assert!(marked("good-life-stab"));
    assert!(!marked("hoover"));
    // Saved as new, a copy of a draft is the person's, no draft.
    let stab = shell.app_preset("good-life-stab").unwrap();
    shell.send(Event::RecallPreset(stab));
    shell.send(Event::SavePreset {
        name: "My Stab".into(),
    });
    let kept = Settings::from_json(&shell.saved.clone().unwrap().to_json()).unwrap();
    let copy = kept.presets.iter().find(|p| p.name == "My Stab").unwrap();
    assert_eq!(copy.factory, None, "mine: no kind, no draft");
    let mine = listed(&mut shell, Place::Group(PresetGroup::Yours));
    assert_eq!(mine, ["My Stab"]);
    assert!(!listed(&mut shell, Place::Group(PresetGroup::Drafts)).contains(&"My Stab".into()));
}

/// Each effect setting a built-in preset writes is one its effect type has,
/// by the app's slot (a rate or time that can be a note is one slot, not
/// Roland's three): one the type hasn't is dropped, and the sound isn't what
/// the preset was made to be.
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

#[test]
fn a_draft_mark_no_draft_in_the_list_answers_to_is_taken_off() {
    let shell = Shell::first_launch();
    let mut kept = shell.saved.unwrap();
    // One kept as a draft, since published or removed (as a release finds
    // every one): no draft in the list has its name.
    let stab = kept
        .presets
        .iter_mut()
        .find(|p| p.factory.as_ref().is_some_and(|f| f.id == "good-life-stab"))
        .unwrap();
    stab.name = "Old Stab".into();
    stab.factory.as_mut().unwrap().id = "since-removed".into();
    let shell = Shell::with_settings(Some(kept));
    let saved = shell.saved.unwrap();
    let draft = |id: &str| {
        saved
            .presets
            .iter()
            .find_map(|p| p.factory.as_ref().filter(|f| f.id == id))
            .unwrap()
            .draft
    };
    assert!(!draft("since-removed"), "unmarked, and kept so");
    assert!(draft("bossa-split"), "a draft still in the list stays one");
}

#[test]
fn a_demo_song_kept_from_before_is_the_person_s_own() {
    let (shell, own) = with_a_preset();
    // Kept while the app had demo songs: marked one.
    let json = shell.saved.unwrap().to_json();
    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    let preset = value["presets"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["id"] == own)
        .unwrap();
    let name = preset["name"].as_str().unwrap().to_owned();
    preset["factory"] = serde_json::json!({ "kind": "demo", "id": "a-song", "draft": true });
    let mut shell = Shell::with_json(Some(value.to_string()));
    shell.send(Event::SwitchLooper(true));
    assert!(
        listed(&mut shell, Place::Group(PresetGroup::Yours)).contains(&name),
        "the person's own, in Yours"
    );
    assert!(!listed(&mut shell, Place::Group(PresetGroup::Drafts)).contains(&name));
}

/// Settings JSON with `change` made to each preset's mark, reloaded.
fn with_marks(shell: Shell, change: impl Fn(&mut serde_json::Value)) -> Shell {
    let json = shell.saved.unwrap().to_json();
    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    for preset in value["presets"].as_array_mut().unwrap() {
        change(preset);
    }
    Shell::with_json(Some(value.to_string()))
}

#[test]
fn the_app_s_presets_carry_their_id_and_keep_their_place_renamed() {
    let shell = Shell::first_launch();
    let saved = shell.saved.as_ref().unwrap();
    assert!(
        saved
            .presets
            .iter()
            .all(|p| p.factory.as_ref().is_some_and(|f| !f.id.is_empty())),
        "each of the app's marked with its id"
    );
    // Renamed by the person: still the app's, still a draft.
    let mut shell = with_marks(shell, |preset| {
        if preset["factory"]["id"] == "good-life-stab" {
            preset["name"] = "My Stab".into();
        }
    });
    assert!(listed(&mut shell, Place::Group(PresetGroup::Drafts)).contains(&"My Stab".into()));
    assert!(!listed(&mut shell, Place::Group(PresetGroup::Yours)).contains(&"My Stab".into()));
}

#[test]
fn a_mark_kept_without_its_id_is_the_person_s_never_guessed_by_name() {
    let shell = Shell::first_launch();
    // Kept before marks had ids: which of the app's it is, unknown.
    let mut shell = with_marks(shell, |preset| {
        if let Some(factory) = preset.get_mut("factory") {
            factory.as_object_mut().unwrap().remove("id");
        }
    });
    let yours = listed(&mut shell, Place::Group(PresetGroup::Yours));
    assert!(yours.contains(&"Detuned Piano Stab".into()), "{yours:?}");
    assert_eq!(
        listed(&mut shell, Place::Group(PresetGroup::Drafts)),
        Vec::<String>::new()
    );
}

#[test]
fn a_preset_without_a_mark_stays_the_person_s_whatever_its_name() {
    let shell = Shell::first_launch();
    // Unmarked, by one of the app's names: the person's own.
    let mut shell = with_marks(shell, |preset| {
        if preset["factory"]["id"] == "hoover" {
            preset.as_object_mut().unwrap().remove("factory");
        }
    });
    assert_eq!(
        listed(&mut shell, Place::Group(PresetGroup::Yours)),
        ["Hoover"]
    );
}

#[test]
fn the_app_s_presets_kind_and_draft_follow_the_list_by_id() {
    let mut shell = Shell::first_launch();
    shell.send(Event::SwitchLooper(true));
    // Kept with a kind and a draft the list no longer says.
    let mut shell = with_marks(shell, |preset| {
        let id = preset["factory"]["id"].clone();
        if id == "backing-trap" {
            preset["factory"]["kind"] = "sound".into();
        }
        if id == "good-life-stab" {
            preset["factory"].as_object_mut().unwrap().remove("draft");
        }
    });
    shell.send(Event::SwitchLooper(true));
    let trap = shell.app_preset("backing-trap").unwrap();
    let stab = shell.app_preset("good-life-stab").unwrap();
    let factory = |id: u32| {
        shell
            .saved
            .as_ref()
            .unwrap()
            .presets
            .iter()
            .find(|p| p.id == id)
            .unwrap()
            .factory
            .clone()
            .unwrap()
    };
    assert_eq!(factory(trap).kind, shared::settings::Kind::Backing);
    assert!(factory(stab).draft, "a draft again, as the list has it");
}

/// Settings kept by a build from before the renames (1.3.0): each preset
/// changed by `change`, and no record of the names the app gave.
fn before_renames(shell: Shell, change: impl Fn(&mut serde_json::Value)) -> Shell {
    let json = shell.saved.unwrap().to_json();
    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("named");
    for preset in value["presets"].as_array_mut().unwrap() {
        change(preset);
    }
    Shell::with_json(Some(value.to_string()))
}

/// The name the presets list shows for the library's preset `id`.
fn shown_name(shell: &mut Shell, id: u32) -> String {
    shell.send(Event::Open(Place::Presets));
    let presets = shell.view().presets.unwrap();
    presets.into_iter().find(|p| p.id == id).unwrap().name
}

#[test]
fn the_app_s_presets_take_the_list_s_new_names_by_id_but_one_the_person_renamed() {
    // Kept from before the renames: the old names, one renamed by the
    // person.
    let mut shell = before_renames(Shell::first_launch(), |preset| {
        let id = preset["factory"]["id"].clone();
        if id == "femme-rhodes" {
            preset["name"] = "Femme Rhodes".into();
        }
        if id == "good-life-stab" {
            preset["name"] = "My Stab".into();
        }
    });
    let rhodes = shell.app_preset("femme-rhodes").unwrap();
    let stab = shell.app_preset("good-life-stab").unwrap();
    assert_eq!(shown_name(&mut shell, rhodes), "Phaser Rhodes");
    assert_eq!(
        shown_name(&mut shell, stab),
        "My Stab",
        "the person's name kept"
    );
}

#[test]
fn the_list_s_new_name_is_given_once_so_an_earlier_one_chosen_after_stays() {
    let mut shell = before_renames(Shell::first_launch(), |preset| {
        if preset["factory"]["id"] == "femme-rhodes" {
            preset["name"] = "Femme Rhodes".into();
        }
    });
    let id = shell.app_preset("femme-rhodes").unwrap();
    assert_eq!(
        shown_name(&mut shell, id),
        "Phaser Rhodes",
        "renamed at the first launch"
    );
    // The person gives it its earlier name back, then switches the Looper
    // on, then launches again: theirs stays.
    shell.send(Event::RenamePreset {
        id,
        name: "Femme Rhodes".into(),
    });
    shell.send(Event::SwitchLooper(true));
    assert_eq!(
        shown_name(&mut shell, id),
        "Femme Rhodes",
        "not at the Looper switched on"
    );
    let mut shell = Shell::with_json(Some(shell.saved.unwrap().to_json()));
    assert_eq!(
        shown_name(&mut shell, id),
        "Femme Rhodes",
        "nor at the next launch"
    );
}
