//! Compare: while held, the part plays its sound as it was made; on
//! release, its edits again. Nothing kept changes.

use shared::LoopEvent;

use crate::shell::*;

/// JUNO Piano 1 on part 1, its cutoff at +10, nothing sent yet.
fn edited_piano() -> Shell {
    let mut shell = editing_piano();
    shell.send(Event::SetControl {
        control: Control::Cutoff,
        value: 10,
    });
    shell.sent.clear();
    shell
}

/// The piano written to part 1 with these settings and octave 0.
fn piano_with(settings: Vec<u8>) -> Vec<u8> {
    let mut bytes = go_keys::part_patch(1, &patch("JUNO Piano 1"));
    bytes.extend(settings);
    bytes.extend(go_keys::setting(Scope::Part(1), Control::Octave, 0));
    bytes
}

/// Part 1's settings at the keyboard's own, but its effect: another effect
/// may be playing another part's sound's own.
fn as_made() -> Vec<u8> {
    let every: Edits = Control::part_controls()
        .filter(|&control| !matches!(control, Control::Octave | Control::Effect))
        .map(|control| (control, control.default(Scope::Part(1))))
        .collect();
    go_keys::settings(Scope::Part(1), &every)
}

/// The piano as edited: every setting, the cutoff at +10.
fn piano_edited() -> Vec<u8> {
    let every: Edits = Control::part_controls()
        .filter(|&control| control != Control::Octave)
        .map(|control| {
            let value = if control == Control::Cutoff {
                10
            } else {
                control.default(Scope::Part(1))
            };
            (control, value)
        })
        .collect();
    piano_with(go_keys::settings(Scope::Part(1), &every))
}

fn comparing(shell: &Shell) -> (bool, bool) {
    let editor = shell.view().editor.unwrap();
    (editor.compare.available, editor.compare.held)
}

#[test]
fn holding_writes_the_plain_sound() {
    let mut shell = edited_piano();
    assert_eq!(comparing(&shell), (true, false), "available, not on");
    shell.send(Event::Compare(true));
    shell.assert_sent(piano_with(as_made()));
    assert_eq!(comparing(&shell), (true, true));
    shell.sent.clear();
    shell.send(Event::Compare(true));
    assert_eq!(shell.sent, [], "held already");
}

#[test]
fn releasing_writes_the_edits_back() {
    let mut shell = edited_piano();
    shell.send(Event::Compare(true));
    shell.sent.clear();
    shell.send(Event::Compare(false));
    shell.assert_sent(piano_edited());
    assert_eq!(comparing(&shell), (true, false));
    shell.sent.clear();
    shell.send(Event::Compare(false));
    assert_eq!(shell.sent, [], "released already");
}

#[test]
fn comparing_changes_nothing_kept() {
    let (mut shell, _) = with_a_preset();
    shell.send(Event::ToggleEditor);
    let saved = shell.saved.clone();
    shell.send(Event::Compare(true));
    assert!(!shell.view().loaded.unwrap().edited, "held: not edited");
    shell.send(Event::Compare(false));
    assert!(!shell.view().loaded.unwrap().edited, "released: not edited");
    assert_eq!(shell.saved, saved, "nothing saved");
    let level = find_control(
        shell.view().editor.unwrap().groups,
        Setting::Part(Control::Level),
    );
    assert_eq!(level.text, "80", "the edit kept");
}

#[test]
fn an_edit_while_comparing_ends_the_compare() {
    let mut shell = edited_piano();
    shell.send(Event::Compare(true));
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::Resonance,
        value: 5,
    });
    let mut expected = piano_edited();
    expected.extend(go_keys::setting(Scope::Part(1), Control::Resonance, 5));
    shell.assert_sent(expected);
    assert_eq!(comparing(&shell), (true, false));
    shell.sent.clear();
    shell.send(Event::Compare(false));
    assert_eq!(shell.sent, [], "ended already");
}

#[test]
fn nothing_to_compare_without_edits() {
    let mut shell = editing_piano();
    assert_eq!(comparing(&shell), (false, false));
    shell.send(Event::Compare(true));
    assert_eq!(shell.sent, []);
    assert_eq!(comparing(&shell), (false, false));
}

#[test]
fn a_sound_held_back_lands_as_made_while_comparing() {
    let mut shell = edited_piano();
    shell.sounds_fast = true;
    shell.send(Event::Next);
    // Held back by the pace.
    shell.send(Event::Next);
    shell.send(Event::Compare(true));
    shell.sent.clear();
    shell.pass_time();
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(!sent.is_empty(), "the newest sound goes");
    assert!(
        !sets(
            &sent,
            &go_keys::setting(Scope::Part(1), Control::Cutoff, 10)
        ),
        "not its edits"
    );
    assert_eq!(comparing(&shell), (true, true));
}

#[test]
fn a_message_from_the_keyboard_leaves_the_compare_held() {
    // Only what's asked ends one: the keyboard talks all the time.
    let mut shell = edited_piano();
    shell.send(Event::Compare(true));
    shell.sent.clear();
    shell.receive(vec![0x90, 60, 100]);
    shell.receive(vec![0x80, 60, 0]);
    assert_eq!(comparing(&shell), (true, true));
    assert_eq!(shell.sent, [], "the edits not written back");
}

#[test]
fn a_looper_control_leaves_the_compare_held() {
    let mut shell = edited_piano();
    shell.send(Event::Compare(true));
    shell.sent.clear();
    shell.send(Event::Loop(LoopEvent::Arm {
        track: 1,
        add: false,
    }));
    assert_eq!(comparing(&shell), (true, true));
    assert!(
        !sets(
            &shell
                .sent
                .iter()
                .flat_map(|(_, b)| b.clone())
                .collect::<Vec<_>>(),
            &go_keys::setting(Scope::Part(1), Control::Cutoff, 10)
        ),
        "the edits not written back"
    );
}

#[test]
fn only_what_the_user_does_ends_a_compare() {
    // The app's own: a kit read's check, and the looper's clock ticking.
    let mut shell = edited_piano();
    shell.send(Event::SwitchLooper(true));
    shell.send(Event::Compare(true));
    shell.send(Event::CheckKitRead { read: 0, heard: 0 });
    assert_eq!(comparing(&shell), (true, true), "a kit read's check");
    shell.send(Event::Loop(LoopEvent::Play(true)));
    let asked = shell.asked_now;
    shell.run_for(500_000);
    assert!(shell.asked_now > asked, "the clock ticked");
    assert_eq!(comparing(&shell), (true, true), "the looper's clock");
    // Something asked still ends it.
    shell.send(Event::Next);
    assert!(!comparing(&shell).1, "let go");
}
