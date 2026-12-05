//! Soloing a part: the only part heard (Performance Common's Solo Part
//! Select), one at most, not kept.

use crate::shell::*;

fn zones(shell: &Shell) -> Vec<bool> {
    shell
        .view()
        .layout
        .zones
        .iter()
        .map(|zone| zone.soloed)
        .collect()
}

fn two_parts() -> Shell {
    let mut shell = Shell::connected();
    shell.send(Event::AddPart);
    shell.sent.clear();
    shell
}

#[test]
fn soloing_a_part_hears_only_it_and_again_hears_every_part() {
    let mut shell = two_parts();
    shell.send(Event::SoloPart(1));
    shell.assert_sent(go_keys::solo(Some(2)));
    assert_eq!(zones(&shell), [false, true]);

    // Another part: the only one soloed.
    shell.sent.clear();
    shell.send(Event::SoloPart(0));
    shell.assert_sent(go_keys::solo(Some(1)));
    assert_eq!(zones(&shell), [true, false]);

    // Again: every part heard.
    shell.sent.clear();
    shell.send(Event::SoloPart(0));
    shell.assert_sent(go_keys::solo(None));
    assert_eq!(zones(&shell), [false, false]);
}

#[test]
fn a_soloed_part_removed_lets_every_part_be_heard() {
    let mut shell = two_parts();
    shell.send(Event::SoloPart(1));
    shell.sent.clear();
    shell.send(Event::RemovePart(1));
    assert!(sent_contains(&shell, &go_keys::solo(None)));
}

#[test]
fn a_soloed_part_follows_its_sound_to_the_spare() {
    let mut shell = two_parts();
    shell.send(Event::SetSeamless(true));
    shell.send(Event::EditPart(0));
    shell.send(Event::SoloPart(0));
    shell.sent.clear();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    assert!(sent_contains(&shell, &go_keys::solo(Some(5))));
}

#[test]
fn solo_is_written_again_on_a_reconnect_and_not_kept() {
    let mut shell = two_parts();
    shell.send(Event::SoloPart(0));
    shell.sent.clear();
    shell.reconnect_keyboard();
    assert!(sent_contains(&shell, &go_keys::solo(Some(1))));

    let relaunched = Shell::with_settings(shell.saved.clone());
    assert!(zones(&relaunched).iter().all(|soloed| !soloed));
}

#[test]
fn nothing_is_written_until_a_part_is_soloed() {
    let mut shell = Shell::connected();
    shell.send(Event::AddPart);
    assert!(!sent_contains(&shell, &go_keys::solo(None)));
}
