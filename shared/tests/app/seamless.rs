//! Seamless switching: new sounds on a spare part.

use crate::shell::*;

#[test]
fn seamless_switching_is_off_until_turned_on_and_kept() {
    let mut shell = Shell::with_settings(None);
    assert!(!shell.view().seamless);
    shell.send(Event::SetSeamless(true));
    assert!(shell.view().seamless);
    let relaunched = Shell::with_settings(shell.saved.clone());
    assert!(relaunched.view().seamless);
}

#[test]
fn seamless_switching_plays_a_new_sound_on_the_spare_part() {
    let mut shell = seamless();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));

    // The sound and every setting go to part 5, then part 5's keys go on
    // and part 1 is parked, its keys on but none in its range: notes held
    // on it ring on. (Switched off, with no part 1–4 on, the GO:KEYS plays
    // part 1 anyway: heard, 4 December 2026.)
    let mut expected = go_keys::part_patch(5, &patch("JUNO Piano 1"));
    expected.extend(part_defaults(5, 1));
    // Effect 1 plays the new sound's own effect, from part 5.
    expected.extend(go_keys::effect_source(Unit::One, 5));
    expected.extend(go_keys::zone(5, Zone::FULL));
    expected.extend(go_keys::zone(1, Zone::PARKED));
    shell.assert_sent(expected);

    // Settings now go to part 5; the next sound goes back to part 1.
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::Level,
        value: 80,
    });
    shell.assert_sent(go_keys::setting(Scope::Part(5), Control::Level, 80));
    shell.sent.clear();
    shell.send(Event::Next);
    let bytes = &shell.sent[0].1;
    assert!(bytes.starts_with(&go_keys::part_patch(1, &patch("JUNO Piano 2"))));
    assert!(
        sets(bytes, &go_keys::setting(Scope::Part(1), Control::Level, 80)),
        "the level follows the sound"
    );
}

#[test]
fn seamless_switching_keeps_spares_quiet_as_parts_come_and_go() {
    let mut shell = seamless();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano)); // part 1 now sounds on its spare, 5

    // Added: the new part plays on part 2, and its spare (6) is parked.
    shell.sent.clear();
    shell.send(Event::AddPart);
    let bytes = &shell.sent[0].1;
    assert!(contains(bytes, &go_keys::zone(6, Zone::PARKED)));
    assert!(bytes.starts_with(&go_keys::part_patch(2, &patch("JUNO Piano 1"))));

    // Part 1 removed: part 2 becomes part 1 and takes every key; nothing
    // is left sounding on 2, 5 or 6: 5, its spare, parked, the others off.
    shell.sent.clear();
    shell.send(Event::RemovePart(0));
    let bytes = &shell.sent[0].1;
    assert!(contains(bytes, &go_keys::zone(1, Zone::FULL)));
    assert!(contains(bytes, &go_keys::zone(5, Zone::PARKED)));
    for quiet in [2, 6] {
        assert!(
            contains(bytes, &go_keys::zone(quiet, Zone::OFF)),
            "part {quiet} off"
        );
    }
}

#[test]
fn turning_seamless_switching_off_goes_back_to_part_1() {
    let mut shell = seamless();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano)); // now on part 5
    shell.sent.clear();

    shell.send(Event::SetSeamless(false));
    let bytes = &shell.sent[0].1;
    assert!(bytes.starts_with(&go_keys::part_patch(1, &patch("JUNO Piano 1"))));
    for zone in [go_keys::zone(1, Zone::FULL), go_keys::zone(5, Zone::OFF)] {
        assert!(contains(bytes, &zone), "{zone:02X?}");
    }
    // Back to program changes on the channel.
    shell.sent.clear();
    shell.send(Event::Select(piano));
    shell.assert_sent(JUNO_PIANO_ON_1.to_vec());
}

#[test]
fn seamless_switching_in_a_split_uses_part_6_for_the_lower_part() {
    let mut shell = seamless();
    shell.send(Event::StartLayout(Layout::Split)); // editing part 2
    shell.sent.clear();
    let bass = shell.id_of("88StageGrand");
    shell.send(Event::Select(bass));
    let bytes = &shell.sent[0].1;
    assert!(bytes.starts_with(&go_keys::part_patch(6, &patch("88StageGrand"))));
    let lower = go_keys::zone(
        6,
        Zone {
            high: 59,
            ..Zone::FULL
        },
    );
    assert!(contains(bytes, &lower));
}

