//! The sound browser: lists, search, banks, favourites and recents.

use crate::shell::*;

#[test]
fn lists_every_sound_by_category() {
    let shell = Shell::with_settings(None);
    let view = shell.view();
    assert_eq!(view.count, "1,404 sounds");
    assert_eq!(view.search_prompt, "Search all sounds");
    assert_eq!(view.sections[0].title, "Acoustic piano");
    assert_eq!(view.sections[0].rows[0].name, "88StageGrand");
    assert_eq!(view.sections[0].rows[0].address, "87·64·001");
    assert_eq!(view.connection.label, "No keyboard");
}

#[test]
fn each_category_is_one_group_in_a_bank() {
    // The JUNO-DS bank ends with sounds of mixed categories (87·73·031 on):
    // each goes with its category's group, not a heading of its own.
    let mut shell = Shell::with_settings(None);
    shell.send(Event::Open(Place::Bank(Bank::JunoDs)));
    let view = shell.view();
    assert_unique(
        view.sections.iter().map(|s| &s.title),
        "a heading once each",
    );
    let trombone = view
        .sections
        .iter()
        .find(|s| s.rows.iter().any(|r| r.name == "Trombone"))
        .unwrap();
    assert_eq!(trombone.title, "Brass");
    assert!(trombone.rows.len() > 1, "with the bank's other brass");
    // Next steps through the list as shown.
    let order: Vec<String> = view
        .sections
        .iter()
        .flat_map(|s| &s.rows)
        .map(|r| r.name.clone())
        .collect();
    let first = shell.id_of(&order[0]);
    shell.send(Event::Select(first));
    shell.send(Event::Next);
    assert_eq!(
        shell.view().current.unwrap().id,
        shell
            .view()
            .sections
            .iter()
            .flat_map(|s| &s.rows)
            .nth(1)
            .unwrap()
            .id
    );
}

#[test]
fn all_sounds_lists_each_bank_s_categories_once_from_the_start() {
    let shell = Shell::with_settings(None);
    let view = shell.view();
    // A heading once in each bank (its sounds' bank select tells which).
    let mut seen: Vec<(String, String)> = Vec::new();
    for section in &view.sections {
        let bank = section.rows[0]
            .address
            .split('·')
            .next()
            .unwrap()
            .to_string();
        let key = (bank, section.title.clone());
        assert!(!seen.contains(&key), "{key:?} twice");
        seen.push(key);
    }
}

#[test]
fn presets_and_waves_are_searched_word_by_word_as_sounds_are() {
    let (mut shell, _) = with_a_preset();
    shell.send(Event::NewPreset(None));
    shell.send(Event::SavePreset {
        name: "Warm Pad Layer".into(),
    });
    shell.send(Event::Open(Place::Presets));
    shell.send(Event::NewPreset(None));
    shell.send(Event::SavePreset {
        name: "Ładny Pad".into(),
    });
    shell.send(Event::Open(Place::Presets));
    shell.send(Event::Search("pad ładny".into()));
    let found = shell.view().presets.unwrap();
    assert!(
        found.iter().any(|preset| preset.name == "Ładny Pad"),
        "any letter's case ignored"
    );
    shell.send(Event::Search("pad warm".into()));
    let names: Vec<String> = shell
        .view()
        .presets
        .unwrap()
        .into_iter()
        .map(|preset| preset.name)
        .collect();
    assert!(
        names.iter().any(|name| name == "Warm Pad Layer"),
        "{names:?}"
    );

    shell.send(Event::SearchWaves(Some("pno ac".into())));
    let picker = shell.view().waves.unwrap();
    assert!(
        picker.rows.iter().any(|row| row.name == "Ac.Pno*p A"),
        "the words in any order"
    );
}

#[test]
fn searches_names_and_categories() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::Search("warm pad".into()));
    let view = shell.view();
    assert_eq!(view.sections.len(), 1);
    assert_eq!(view.sections[0].title, "Best matches");
    let names: Vec<&str> = view.sections[0]
        .rows
        .iter()
        .map(|r| r.name.as_str())
        .collect();
    assert!(names[0].to_lowercase().starts_with("warm pad"), "{names:?}");
    // Those named warm first, then those only built on a warm wave.
    let by_name = names
        .iter()
        .take_while(|n| n.to_lowercase().contains("warm"))
        .count();
    assert!(by_name > 0);
    let catalogue = catalogue::Catalogue::builtin();
    for name in &names[by_name..] {
        let patch = catalogue
            .patches()
            .iter()
            .find(|p| p.name == *name)
            .unwrap();
        assert!(
            patch
                .wave_names
                .iter()
                .any(|w| w.to_lowercase().contains("warm")),
            "{name} by its waves"
        );
    }

    // By a wave's machine.
    shell.send(Event::Search("303".into()));
    let found: Vec<String> = shell.view().sections[0]
        .rows
        .iter()
        .map(|r| r.name.clone())
        .collect();
    assert!(found.contains(&"TB Dist Bs".to_owned()), "{found:?}");

    shell.send(Event::Search("zzzz".into()));
    let view = shell.view();
    assert!(view.sections.iter().all(|section| section.rows.is_empty()));
    assert!(view.empty.is_some(), "it says nothing matches");
}

#[test]
fn the_tree_lists_banks_and_their_categories_with_counts() {
    let mut shell = Shell::with_settings(None);
    let view = shell.view();
    let places: Vec<(&str, &str, bool)> = view
        .places
        .iter()
        .map(|p| (p.label.as_str(), p.count.as_str(), p.selected))
        .collect();
    assert_eq!(
        places,
        [
            ("All sounds", "1,404", true),
            ("Favourites", "0", false),
            ("Recent", "0", false),
        ]
    );
    // The presets in a section of their own: with none of the person's,
    // Yours, empty, where theirs go, and the app's own (D-76).
    let presets: Vec<(&str, &str)> = view
        .preset_groups
        .iter()
        .map(|p| (p.label.as_str(), p.count.as_str()))
        .collect();
    let labels: Vec<&str> = presets.iter().map(|(label, _)| *label).collect();
    assert_eq!(
        labels,
        ["All Presets", "Yours", "Demo", "Backing Tracks", "Drafts"]
    );
    assert_eq!(presets[1].1, "0", "none of the person's yet");
    let count = |at: usize| presets[at].1.parse::<usize>().unwrap();
    assert_eq!(count(0), count(2) + count(3), "the app's are all");
    let banks: Vec<&str> = view.banks.iter().map(|b| b.bank.label.as_str()).collect();
    assert_eq!(banks, ["JUNO-DS", "JUNO-DS Drums", "GM2", "GM2 Drums"]);
    assert_eq!(view.banks[1].bank.count, "20");
    let drums = &view.banks[3];
    assert_eq!(drums.bank.count, "9"); // eight drum kits and an SFX kit
    assert!(!drums.holds_selection);

    let organ = Place::Category {
        bank: Bank::JunoDs,
        category: Category::Organ,
    };
    shell.send(Event::Open(organ));
    let view = shell.view();
    assert_eq!(view.place_title, "JUNO-DS › Organ");
    assert_eq!(view.search_prompt, "Search Organ");
    assert!(view.banks[0].holds_selection);
    let node = view.banks[0]
        .categories
        .iter()
        .find(|c| c.place == organ)
        .unwrap();
    assert!(node.selected);
    assert_eq!(node.label, "Organ");
    assert_eq!(view.count, format!("{} sounds", node.count));
    assert_eq!(view.sections.len(), 1);
    assert_eq!(view.sections[0].title, "", "the place header names it");
    assert_eq!(
        view.sections[0].rows[0].category, "",
        "grouped: no category"
    );
    shell.send(Event::Search("organ".into()));
    assert_eq!(shell.view().sections[0].rows[0].category, "Organ");
    shell.send(Event::Search(String::new()));

    shell.send(Event::Open(Place::Bank(Bank::Gm2Drums)));
    assert_eq!(shell.view().count, "9 sounds");
}

#[test]
fn the_kits_with_silent_keys_are_played_only_through_their_presets() {
    // D-79: 808, 909, EDM Kit 1 and Drum&Bs play waves the GO:KEYS lacks.
    let mut shell = Shell::with_settings(None);
    let catalogue = catalogue::Catalogue::builtin();
    let id = |pc| u32::try_from(catalogue.id(86, 65, pc).unwrap()).unwrap();
    let gapped = [id(4), id(5), id(6), id(8)];
    let none_listed = |shell: &Shell| {
        let listed = shell.listed();
        assert!(gapped.iter().all(|id| !listed.contains(id)), "{listed:?}");
    };
    none_listed(&shell);
    for search in ["808", "909", "EDM", "Drum&Bs", "kit"] {
        shell.send(Event::Search(search.into()));
        none_listed(&shell);
    }
    shell.send(Event::Search(String::new()));
    shell.send(Event::Open(Place::Bank(Bank::JunoDsDrums)));
    assert_eq!(shell.view().count, "20 sounds", "19 preset kits, EDM Kit 2");
    none_listed(&shell);

    // Its preset still plays it, its keys filled.
    shell.send(Event::RecallPreset(PresetId::App("808-kit-whole".into())));
    assert_eq!(shell.view().current.unwrap().id, id(4));
    // Starred or played, it's kept but not listed, nor counted.
    shell.send(Event::ToggleFavourite(id(4)));
    for place in [Place::Favourites, Place::Recent] {
        shell.send(Event::Open(place));
        none_listed(&shell);
    }
    let view = shell.view();
    let counts: Vec<&str> = view.places.iter().map(|p| p.count.as_str()).collect();
    assert_eq!(counts, ["1,404", "0", "0"]);
    assert!(shell.view().current.unwrap().favourite, "kept starred");
}

#[test]
fn next_and_previous_step_through_the_list_and_wrap() {
    let mut shell = Shell::with_settings(None);
    shell.send(Event::Search("grand".into()));
    let ids = shell.listed();
    assert!(ids.len() > 2);

    shell.send(Event::Next);
    assert_eq!(shell.view().current.unwrap().id, ids[0]);
    shell.send(Event::Next);
    assert_eq!(shell.view().current.unwrap().id, ids[1]);
    shell.send(Event::Previous);
    shell.send(Event::Previous);
    assert_eq!(shell.view().current.unwrap().id, *ids.last().unwrap());
}

#[test]
fn favourites_and_recents_have_their_tabs() {
    let mut shell = Shell::with_settings(None);
    let piano = shell.id_of("JUNO Piano 1");
    let grand = shell.id_of("88StageGrand");
    shell.send(Event::ToggleFavourite(piano));
    shell.send(Event::Select(grand));
    shell.send(Event::Select(piano));

    shell.send(Event::Open(Place::Favourites));
    assert_eq!(shell.listed(), [piano]);
    shell.send(Event::Open(Place::Recent));
    assert_eq!(shell.listed(), [piano, grand], "most recent first");
    // Picked from Recent, the list reorders at once.
    shell.send(Event::Select(grand));
    assert_eq!(shell.listed(), [grand, piano], "reordered as it's played");

    shell.send(Event::ToggleFavourite(piano));
    shell.send(Event::Open(Place::Favourites));
    assert_eq!(shell.listed(), [0_u32; 0]);
    assert_eq!(
        shell.view().empty.as_deref(),
        Some("Star a sound to keep it here")
    );
}

#[test]
fn a_tag_in_the_tree_lists_the_sounds_built_on_its_waves() {
    let mut shell = Shell::with_settings(None);
    let tags = shell.view().tags;
    let tb = tags
        .iter()
        .find(|place| place.label == "TB-303")
        .unwrap()
        .clone();
    assert_eq!(tags[0].label, "TB-303", "machines first");
    shell.send(Event::Open(tb.place));
    let view = shell.view();
    assert_eq!(view.place_title, "Tags › TB-303");
    let rows: Vec<&RowView> = view.sections.iter().flat_map(|s| &s.rows).collect();
    assert_eq!(rows.len().to_string(), tb.count);
    let catalogue = catalogue::Catalogue::builtin();
    for row in &rows {
        let patch = catalogue
            .patches()
            .iter()
            .find(|p| p.name == row.name)
            .unwrap();
        assert!(patch.tags.contains(&catalogue::Tag::Tb303), "{}", row.name);
        assert!(!row.tags.contains("TB-303"), "not the tag shown");
        assert_ne!(row.first_tag, "TB-303", "nor first");
    }
    // Elsewhere, a row names its tags.
    shell.send(Event::Open(Place::All));
    shell.send(Event::Search("TB Dist Bs".into()));
    let row = shell.view().sections[0].rows[0].clone();
    assert!(row.tags.starts_with("TB-303"), "{}", row.tags);
    assert_eq!(row.first_tag, "TB-303", "the first, for a narrow list");
}

#[test]
fn more_like_this_lists_the_sounds_sharing_its_waves_the_most_alike_first() {
    // Fairy Piano: one sound sharing more of its waves, though it plays
    // more of them, comes before one sharing fewer.
    for (address, name) in [((87, 66, 124), "Acid Punch"), ((87, 64, 9), "Fairy Piano")] {
        listed_most_alike_first(address, name);
    }
}

fn listed_most_alike_first((msb, lsb, pc): (u8, u8, u8), name: &str) {
    let mut shell = Shell::with_settings(None);
    let catalogue = catalogue::Catalogue::builtin();
    let id = catalogue.id(msb, lsb, pc).unwrap();
    let sound = catalogue.get(id).unwrap();
    assert_eq!(sound.name, name);
    shell.send(Event::Open(Place::Like(u32::try_from(id).unwrap())));
    let view = shell.view();
    assert_eq!(view.place_title, format!("More like {name}"));
    assert_eq!(view.sections.len(), 1);
    assert_eq!(view.sections[0].title, "Most alike first");
    let rows = &view.sections[0].rows;
    assert_eq!(rows[0].name, name, "it leads");
    assert!(rows.len() > 1);
    for row in rows {
        let patch = catalogue.get(row.id as usize).unwrap();
        assert!(
            patch.waves.iter().any(|wave| sound.waves.contains(wave)),
            "{} shares a wave",
            row.name
        );
    }
    // Most alike first: the waves both play over those either plays.
    let alike = |id: u32| {
        let waves = &catalogue.get(id as usize).unwrap().waves;
        let both = waves
            .iter()
            .filter(|wave| sound.waves.contains(wave))
            .count();
        let either = waves.len() + sound.waves.len() - both;
        (both, either)
    };
    // Each share as a fraction, compared without rounding.
    let scores: Vec<(usize, usize)> = rows[1..].iter().map(|row| alike(row.id)).collect();
    let at_least = |(a, b): (usize, usize), (c, d): (usize, usize)| a * d >= c * b;
    assert!(
        scores.windows(2).all(|pair| at_least(pair[0], pair[1])),
        "{name}: {scores:?}"
    );
    assert!(
        !at_least(scores[scores.len() - 1], scores[0]),
        "{name}: not all alike"
    );
}

/// Each program change sent, in order.
fn program_changes(shell: &Shell) -> Vec<u8> {
    let bytes: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    go_keys::messages(&bytes)
        .into_iter()
        .filter_map(|m| match m.bytes[..] {
            [0xC0, program] => Some(program),
            _ => None,
        })
        .collect()
}

/// The program change of the sound picked now.
fn current_program(shell: &Shell) -> u8 {
    let view = shell.view();
    let id = view.current.unwrap().id;
    let row = view
        .sections
        .iter()
        .flat_map(|s| &s.rows)
        .find(|r| r.id == id);
    *patch(&row.unwrap().name).select_bytes(1).last().unwrap()
}

#[test]
fn stepping_fast_sends_the_first_sound_then_only_the_newest_once_the_pace_allows() {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    shell.sounds_fast = true;
    shell.sent.clear();
    shell.send(Event::Next);
    let first = current_program(&shell);
    for _ in 0..5 {
        shell.send(Event::Next);
    }
    assert_eq!(program_changes(&shell), vec![first], "the ones passed wait");
    shell.pass_time();
    assert_eq!(
        program_changes(&shell),
        vec![first, current_program(&shell)]
    );
    // Nothing more held back: the pace runs out, sending nothing.
    shell.pass_time();
    assert_eq!(program_changes(&shell).len(), 2);
    assert!(shell.timers.is_empty(), "the pace ran out");
    // A pick after it goes at once.
    shell.send(Event::Next);
    assert_eq!(
        program_changes(&shell).last(),
        Some(&current_program(&shell))
    );
}

#[test]
fn stepping_fast_with_the_layers_tab_open_reads_only_the_sound_stopped_on() {
    let mut shell = layers_read();
    shell.sounds_fast = true;
    shell.send(Event::Next);
    assert!(
        contains(&flat(&shell), &go_keys::read_sound(1)),
        "one pick is read at once"
    );
    shell.receive(sound_replies(1));
    shell.sent.clear();
    for _ in 0..5 {
        shell.send(Event::Next);
    }
    shell.pass_time();
    assert!(
        !contains(&flat(&shell), &go_keys::read_sound(1)),
        "not while stepping"
    );
    shell.pass_time();
    assert_eq!(
        flat(&shell)
            .windows(go_keys::read_sound(1).len())
            .filter(|w| *w == go_keys::read_sound(1))
            .count(),
        1,
        "once, when it stops"
    );
}

fn flat(shell: &Shell) -> Vec<u8> {
    shell.sent.iter().flat_map(|(_, b)| b.clone()).collect()
}

#[test]
fn sounds_picked_fast_on_two_parts_both_go_once_the_pace_allows() {
    let mut shell = Shell::connected();
    split(&mut shell);
    shell.send(Event::EditPart(0));
    let names: Vec<String> = shell
        .view()
        .sections
        .iter()
        .flat_map(|s| &s.rows)
        .take(3)
        .map(|r| r.name.clone())
        .collect();
    shell.sounds_fast = true;
    shell.send(Event::Select(shell.id_of(&names[0])));
    shell.send(Event::EditPart(1));
    shell.send(Event::Select(shell.id_of(&names[1])));
    shell.send(Event::EditPart(0));
    shell.send(Event::Select(shell.id_of(&names[2])));
    assert!(
        !contains(&flat(&shell), &go_keys::part_patch(2, &patch(&names[1]))),
        "held back"
    );
    shell.sent.clear();
    shell.pass_time();
    let sent = flat(&shell);
    assert!(contains(&sent, &go_keys::part_patch(1, &patch(&names[2]))));
    assert!(contains(&sent, &go_keys::part_patch(2, &patch(&names[1]))));
}

#[test]
fn stepping_fast_through_presets_sends_the_newest_once_and_reads_when_it_stops() {
    let (mut shell, _) = with_a_preset();
    shell.send(Event::NewPreset(None));
    shell.send(Event::SavePreset { name: "b".into() });
    shell.send(Event::NewPreset(None));
    shell.send(Event::SavePreset { name: "c".into() });
    shell.send(Event::Open(Place::Presets));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    shell.receive(sound_replies(1));
    shell.sounds_fast = true;
    shell.send(Event::Next);
    shell.receive(sound_replies(1));
    shell.sent.clear();
    shell.send(Event::Next);
    shell.send(Event::Next);
    assert!(
        !contains(
            &flat(&shell),
            &go_keys::part_patch(1, &patch("JUNO Piano 1"))
        ) && !contains(&flat(&shell), &go_keys::read_sound(1)),
        "held back"
    );
    shell.pass_time();
    assert!(!flat(&shell).is_empty(), "the newest goes");
    assert!(
        !contains(&flat(&shell), &go_keys::read_sound(1)),
        "not read yet"
    );
    shell.pass_time();
    assert!(
        contains(&flat(&shell), &go_keys::read_sound(1)),
        "read once it stops"
    );
}

#[test]
fn each_place_says_what_its_search_looks_through_and_what_an_empty_list_means() {
    let mut shell = Shell::with_settings(None);
    let kit = shell.id_of("Analog Kit");
    let mut said = |place: Place| {
        shell.send(Event::Open(place));
        let view = shell.view();
        (view.place_title, view.search_prompt, view.empty)
    };
    let some = |text: &str| Some(text.to_owned());
    assert_eq!(
        said(Place::Recent),
        (
            "Recent".into(),
            "Search recent sounds".into(),
            some("Sounds you pick show up here")
        )
    );
    assert_eq!(
        said(Place::Favourites),
        (
            "Favourites".into(),
            "Search favourites".into(),
            some("Star a sound to keep it here")
        )
    );
    assert_eq!(
        said(Place::Presets),
        ("All Presets".into(), "Search presets".into(), None),
        "never empty: the app's are always there"
    );
    assert_eq!(
        said(Place::Group(PresetGroup::Yours)).2,
        some("Save what you're playing to keep it here")
    );
    for (group, title, scope) in [
        (PresetGroup::Yours, "Presets › Yours", "Search your presets"),
        (PresetGroup::Sounds, "Presets › Demo", "Search demo presets"),
        (
            PresetGroup::Backing,
            "Presets › Backing Tracks",
            "Search backing tracks",
        ),
        (PresetGroup::Drafts, "Presets › Drafts", "Search drafts"),
    ] {
        let (shown, prompt, _) = said(Place::Group(group));
        assert_eq!((shown.as_str(), prompt.as_str()), (title, scope));
    }
    assert_eq!(
        said(Place::Like(kit)),
        (
            "More like Analog Kit".into(),
            "Search similar sounds".into(),
            some("A drum kit has no waves to compare")
        )
    );
    shell.send(Event::Open(Place::Presets));
    shell.send(Event::Search("zzzz".into()));
    assert_eq!(shell.view().empty, some("No presets match “zzzz”"));
    shell.send(Event::Open(Place::All));
    shell.send(Event::Search("zzzz".into()));
    let view = shell.view();
    assert_eq!(view.empty, some("No sounds match “zzzz”"));
    assert_eq!(view.place_title, "All sounds");
}
