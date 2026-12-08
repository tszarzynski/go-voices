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

fn muted(shell: &Shell) -> Vec<bool> {
    shell
        .view()
        .layout
        .zones
        .iter()
        .map(|zone| zone.muted)
        .collect()
}

fn level(part: u8, value: i16) -> Vec<u8> {
    go_keys::setting(Scope::Part(part), Control::Level, value)
}

#[test]
fn soloing_a_muted_part_plays_it_until_the_solo_ends_then_mutes_it_again() {
    let mut shell = two_parts();
    shell.send(Event::MutePart(1));
    shell.sent.clear();
    shell.send(Event::SoloPart(1));
    assert!(sent_contains(&shell, &go_keys::solo(Some(2))));
    assert!(sent_contains(&shell, &level(2, 100)), "heard while soloed");
    assert_eq!(muted(&shell), [false, false]);

    // Soloing another: muted again.
    shell.sent.clear();
    shell.send(Event::SoloPart(0));
    assert!(sent_contains(&shell, &level(2, 0)));
    assert_eq!(muted(&shell), [false, true]);

    // Soloed again, then unsoloed: muted again.
    shell.send(Event::SoloPart(1));
    shell.sent.clear();
    shell.send(Event::SoloPart(1));
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let muting = level(2, 0);
    let times = sent
        .windows(muting.len())
        .filter(|w| *w == muting.as_slice())
        .count();
    assert_eq!(times, 1, "once");
    assert_eq!(muted(&shell), [false, true]);
}

#[test]
fn muting_a_soloed_part_ends_its_solo() {
    let mut shell = two_parts();
    shell.send(Event::SoloPart(1));
    shell.sent.clear();
    shell.send(Event::MutePart(1));
    assert!(sent_contains(&shell, &go_keys::solo(None)));
    assert!(sent_contains(&shell, &level(2, 0)));
    assert_eq!(zones(&shell), [false, false]);
    assert_eq!(muted(&shell), [false, true]);
}

#[test]
fn stop_all_releases_every_channel_s_controllers_and_silences_it() {
    let mut shell = two_parts();
    shell.send(Event::StopAll);
    let expected: Vec<u8> = (0..16u8)
        .flat_map(|channel| [0xB0 | channel, 121, 0, 0xB0 | channel, 120, 0])
        .collect();
    shell.assert_sent(expected);
    assert_eq!(go_keys::stop_all().len(), 16 * 6);
}
