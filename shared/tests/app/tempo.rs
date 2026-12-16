//! The keyboard's own tempo, the panel's, brought to the app's Tempo by
//! pressing its tempo buttons (D-71).

use crate::shell::*;

/// A keyboard whose panel reads `tempo`.
fn at(tempo: i16) -> Shell {
    let mut shell = Shell::connected();
    shell.keyboard.panel_tempo = tempo;
    shell
}

fn set_tempo(shell: &mut Shell, value: i16) {
    shell.send(Event::SetControl {
        control: Control::Tempo,
        value,
    });
}

#[test]
fn the_tempo_knob_brings_the_keyboard_s_own_there() {
    let mut shell = at(97);
    set_tempo(&mut shell, 140);
    assert_eq!(shell.keyboard.panel_reads, 1, "read first");
    assert_eq!(shell.keyboard.presses, 0);
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 140);
    assert_eq!(shell.keyboard.presses, 43, "the difference, a press a bpm");
    assert_eq!(shell.keyboard.panel_reads, 2, "and read back");
    // Down as well.
    set_tempo(&mut shell, 120);
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120);
    assert_eq!(shell.keyboard.presses, 63);
}

#[test]
fn the_keyboard_s_own_tempo_is_left_alone_till_the_app_s_is_set() {
    let mut shell = at(97);
    shell.reconnect_keyboard();
    assert_eq!(shell.keyboard.panel_reads, 0);
    // Set to what it was aimed at: nothing more.
    set_tempo(&mut shell, 100);
    shell.answer_panel();
    let reads = shell.keyboard.panel_reads;
    set_tempo(&mut shell, 100);
    assert_eq!(shell.keyboard.panel_reads, reads);
}

#[test]
fn a_preset_recalled_brings_it_to_its_tempo_though_the_panel_moved() {
    let mut shell = at(97);
    set_tempo(&mut shell, 140);
    shell.answer_panel();
    shell.send(Event::SavePreset { name: "A".into() });
    shell.send(Event::Open(Place::Presets));
    let a = shell.view().presets.unwrap()[0].id;
    // Turned down on the keyboard since.
    shell.keyboard.panel_tempo = 100;
    shell.send(Event::RecallPreset(a));
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 140);
}

#[test]
fn a_knob_turned_in_steps_ends_there_with_no_presses_to_spare() {
    let mut shell = at(100);
    for value in 101..=130 {
        set_tempo(&mut shell, value);
    }
    assert_eq!(shell.keyboard.panel_reads, 1, "one read out at a time");
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 130);
    assert_eq!(shell.keyboard.presses, 30);
}

#[test]
fn a_new_tempo_mid_way_is_turned_to_not_started_over() {
    let mut shell = at(100);
    set_tempo(&mut shell, 140);
    // The first answer: 40 presses go, and a read after them.
    shell.keyboard.panel_answered = shell.keyboard.panel_reads;
    shell.receive(panel_answer(100));
    assert_eq!(shell.keyboard.presses, 40);
    set_tempo(&mut shell, 130);
    assert_eq!(shell.keyboard.panel_reads, 2, "no read of its own");
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 130);
    assert_eq!(shell.keyboard.presses, 50, "back down from where it got");
}

#[test]
fn presses_lost_are_made_up_once_read_back() {
    let mut shell = at(100);
    set_tempo(&mut shell, 110);
    shell.keyboard.panel_answered = shell.keyboard.panel_reads;
    shell.receive(panel_answer(100));
    // Five of the ten lost on the way.
    shell.keyboard.panel_tempo = 105;
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 110);
    assert_eq!(shell.keyboard.presses, 15);
}

#[test]
fn a_keyboard_that_takes_no_presses_is_given_up_on() {
    let mut shell = at(100);
    set_tempo(&mut shell, 110);
    for _ in 0..5 {
        if shell.keyboard.panel_answered == shell.keyboard.panel_reads {
            break;
        }
        shell.keyboard.panel_answered = shell.keyboard.panel_reads;
        shell.receive(panel_answer(100));
    }
    assert_eq!(
        shell.keyboard.panel_reads, 3,
        "two rounds that moved nothing"
    );
}

#[test]
fn a_read_never_answered_is_asked_again_for_the_next_tempo() {
    let mut shell = at(100);
    set_tempo(&mut shell, 110);
    shell.run_for(5_000_000);
    set_tempo(&mut shell, 120);
    assert_eq!(shell.keyboard.panel_reads, 2);
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120);
}

#[test]
fn a_keyboard_connected_again_is_brought_to_the_tempo_aimed_at() {
    let mut shell = at(100);
    set_tempo(&mut shell, 110);
    shell.answer_panel();
    // Off and on: its panel back at its own.
    shell.keyboard.panel_tempo = 120;
    shell.reconnect_keyboard();
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 110);
}
