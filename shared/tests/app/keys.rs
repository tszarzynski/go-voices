//! The keyboard's own playing preferences: key touch, master tune and
//! transpose. Read from it on connect, written only when changed here, and
//! not kept in presets (its menu sets them too).

use crate::shell::*;

/// System Common's master tune (4 nibbles, cents in tenths + 1024) and key
/// shift (+64); System Controller's velocity (0 real) and curve (1–3).
const TUNE: [u8; 4] = [0x02, 0x00, 0x00, 0x00];
const SHIFT: [u8; 4] = [0x02, 0x00, 0x00, 0x04];
const TOUCH: [u8; 4] = [0x02, 0x00, 0x40, 0x02];

/// Whether anything sent writes the keyboard's system settings.
fn writes_any(shell: &Shell) -> bool {
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    go_keys::writes(&sent)
        .iter()
        // Not Patch Remain, which every connect switches on.
        .any(|(address, _)| address[0] == 0x02 && *address != [0x02, 0x00, 0x00, 0x07])
}

fn sheet(shell: &mut Shell) -> Vec<ControlView> {
    shell.send(Event::ShowKeyboard(true));
    shell
        .view()
        .keyboard
        .unwrap()
        .into_iter()
        .flat_map(|group| group.controls)
        .collect()
}

fn shown(shell: &mut Shell, control: Control) -> ControlView {
    sheet(shell)
        .into_iter()
        .find(|shown| shown.setting == Setting::Part(control))
        .unwrap_or_else(|| panic!("{control:?}"))
}

/// The keyboard's answers: tune +12.5 cents, transpose −3, velocity real,
/// curve heavy.
fn answers() -> Vec<u8> {
    let mut bytes = dt1(TUNE, &[0, 4, 7, 13, 61]);
    bytes.extend(dt1(TOUCH, &[0, 3]));
    bytes
}

#[test]
fn connecting_asks_the_keyboard_and_shows_what_it_has() {
    let shell = Shell::connected();
    for ask in [go_keys::rq1(TUNE, 5), go_keys::rq1(TOUCH, 2)] {
        assert!(sent_contains(&shell, &ask), "{ask:02X?}");
    }
    let mut shell = shell;
    shell.receive(answers());
    assert_eq!(shown(&mut shell, Control::MasterTune).text, "+12.5 ¢");
    assert_eq!(shown(&mut shell, Control::Transpose).text, "−3");
    assert_eq!(shown(&mut shell, Control::KeyVelocity).text, "Real");
    assert_eq!(shown(&mut shell, Control::KeyCurve).text, "Heavy");
}

#[test]
fn a_change_is_written_alone_and_never_again() {
    let mut shell = Shell::connected();
    shell.receive(answers());
    shell.sent.clear();
    shell.set(Control::Transpose, 2);
    shell.assert_sent(dt1(SHIFT, &[66]));
    shell.sent.clear();
    shell.set(Control::MasterTune, -50);
    shell.assert_sent(dt1(TUNE, &[0, 3, 12, 14]));
    shell.sent.clear();
    shell.set(Control::KeyVelocity, 100);
    shell.assert_sent(dt1(TOUCH, &[100]));
    assert_eq!(shown(&mut shell, Control::KeyVelocity).text, "Fixed 100");

    // Not kept: a relaunch asks the keyboard again, and writes none.
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    relaunched.connect_keyboard();
    assert!(!writes_any(&relaunched));
    assert!(sent_contains(&relaunched, &go_keys::rq1(TUNE, 5)));
}

#[test]
fn a_preset_leaves_them_as_the_keyboard_has_them() {
    let (mut shell, id) = with_a_preset();
    shell.receive(answers());
    shell.sent.clear();
    shell.send(Event::RecallPreset(id));
    assert!(!writes_any(&shell));
}

#[test]
fn opening_the_sheet_asks_again_for_what_the_menu_may_have_changed() {
    let mut shell = Shell::connected();
    shell.receive(answers());
    shell.sent.clear();
    shell.send(Event::ShowKeyboard(true));
    assert!(sent_contains(&shell, &go_keys::rq1(TUNE, 5)));
    assert!(sent_contains(&shell, &go_keys::rq1(TOUCH, 2)));
    // The keyboard's transpose moved to +2 from its own buttons.
    shell.receive(dt1(TUNE, &[0, 4, 7, 13, 66]));
    assert_eq!(shown(&mut shell, Control::Transpose).text, "+2");
}

#[test]
fn an_answer_older_than_a_change_here_is_ignored() {
    let mut shell = Shell::connected();
    shell.set(Control::KeyCurve, 3);
    // The answer to the connect's ask, from before: Medium.
    shell.receive(dt1(TOUCH, &[0, 2]));
    assert_eq!(shown(&mut shell, Control::KeyCurve).text, "Heavy");
    // Out of range: kept within it.
    shell.receive(dt1(TUNE, &[0, 4, 7, 13, 120]));
    assert_eq!(shown(&mut shell, Control::Transpose).text, "+24");
}

#[test]
fn the_keyboard_sheet_s_cards_wear_the_tempo_s_and_the_keys_icons() {
    let mut shell = Shell::connected();
    shell.send(Event::ShowKeyboard(true));
    let icons: Vec<String> = shell
        .view()
        .keyboard
        .unwrap()
        .iter()
        .map(|group| format!("{:?}", group.icon))
        .collect();
    assert_eq!(icons, ["Tempo", "Keys"]);
}
