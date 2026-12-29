//! The keyboard's own tempo, the panel's, brought to the app's Tempo by
//! pressing its tempo buttons (D-71).

use crate::shell::*;

/// A keyboard whose panel reads `tempo`.
fn at(tempo: i16) -> Shell {
    let mut shell = Shell::connected();
    shell.keyboard.panel_tempo = tempo;
    shell
}

#[test]
fn the_tempo_knob_brings_the_keyboard_s_own_there() {
    let mut shell = at(97);
    shell.set(Control::Tempo, 140);
    assert_eq!(shell.keyboard.panel_reads, 1, "read first");
    assert_eq!(shell.keyboard.presses, 0);
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 140);
    assert_eq!(shell.keyboard.presses, 43, "the difference, a press a bpm");
    assert_eq!(shell.keyboard.panel_reads, 2, "and read back");
    // Down as well.
    shell.set(Control::Tempo, 120);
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
    shell.set(Control::Tempo, 100);
    shell.answer_panel();
    let reads = shell.keyboard.panel_reads;
    shell.set(Control::Tempo, 100);
    assert_eq!(shell.keyboard.panel_reads, reads);
}

#[test]
fn a_preset_recalled_brings_it_to_its_tempo_though_the_panel_moved() {
    let mut shell = at(97);
    shell.set(Control::Tempo, 140);
    shell.answer_panel();
    shell.send(Event::SavePreset { name: "A".into() });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let a = shell.view().presets.unwrap()[0].id.clone();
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
        shell.set(Control::Tempo, value);
    }
    assert_eq!(shell.keyboard.panel_reads, 1, "one read out at a time");
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 130);
    assert_eq!(shell.keyboard.presses, 30);
}

#[test]
fn a_new_tempo_mid_way_is_turned_to_not_started_over() {
    let mut shell = at(100);
    shell.set(Control::Tempo, 140);
    // The first answer: 40 presses go, and a read after them.
    shell.keyboard.panel_answered = shell.keyboard.panel_reads;
    shell.receive(panel_answer(100));
    assert_eq!(shell.keyboard.presses, 40);
    shell.set(Control::Tempo, 130);
    assert_eq!(shell.keyboard.panel_reads, 2, "no read of its own");
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 130);
    assert_eq!(shell.keyboard.presses, 50, "back down from where it got");
}

#[test]
fn a_read_after_presses_is_waited_for_as_long_as_they_take_to_go_and_more() {
    let mut shell = at(100);
    shell.set(Control::Tempo, 140);
    shell.keyboard.panel_answered = shell.keyboard.panel_reads;
    shell.receive(panel_answer(100));
    // 40 presses, 10 ms apart, then 3 s for the answer.
    let wait = std::time::Duration::from_millis(3_400).into();
    assert!(
        shell
            .timers
            .iter()
            .any(|timer| timer.operation.duration == wait),
        "{:?}",
        shell
            .timers
            .iter()
            .map(|t| t.operation.duration)
            .collect::<Vec<_>>()
    );
}

#[test]
fn presses_lost_are_made_up_once_read_back() {
    let mut shell = at(100);
    shell.set(Control::Tempo, 110);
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
    shell.set(Control::Tempo, 110);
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
fn an_answer_late_behind_a_long_recall_still_brings_it_there() {
    let mut shell = at(100);
    shell.set(Control::Tempo, 110);
    // Its answer waits past the timer (the read behind a long recall):
    // read again, not given up on.
    shell.pass_time();
    assert_eq!(shell.keyboard.panel_reads, 2, "read again");
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 110);
    assert_eq!(
        shell.keyboard.presses, 10,
        "pressed once, for the last read"
    );
}

#[test]
fn a_late_answer_isn_t_taken_for_a_newer_read_s() {
    let mut shell = at(100);
    shell.set(Control::Tempo, 110);
    shell.pass_time();
    // A new tempo while two reads are out, both read at 100, before any
    // presses: the first answer is the older read's.
    shell.set(Control::Tempo, 120);
    for _ in 0..2 {
        shell.keyboard.panel_answered += 1;
        shell.receive(panel_answer(100));
    }
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120, "not past it");
    assert_eq!(shell.keyboard.presses, 20);
}

#[test]
fn a_keyboard_that_never_answers_is_given_up_on_till_the_tempo_moves() {
    let mut shell = at(100);
    shell.set(Control::Tempo, 110);
    shell.run_for(30_000_000);
    assert_eq!(shell.keyboard.panel_reads, 4, "read, then three more");
    shell.set(Control::Tempo, 120);
    assert_eq!(shell.keyboard.panel_reads, 5, "a new tempo reads again");
    // Its answer alone counts; the ones never sent are past.
    shell.keyboard.panel_answered = 4;
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120);
}

#[test]
fn a_keyboard_connected_again_is_brought_to_the_tempo_aimed_at() {
    let mut shell = at(100);
    shell.set(Control::Tempo, 110);
    shell.answer_panel();
    // Off and on: its panel back at its own.
    shell.keyboard.panel_tempo = 120;
    shell.reconnect_keyboard();
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 110);
}

/// A preset at the default tempo saved, as `A`: its id.
fn preset_at_the_default(shell: &mut Shell) -> PresetId {
    shell.send(Event::SavePreset { name: "A".into() });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    shell.view().presets.unwrap()[0].id.clone()
}

#[test]
fn a_preset_s_tempo_is_brought_back_when_the_keyboard_connects_again() {
    let mut shell = at(100);
    let a = preset_at_the_default(&mut shell);
    shell.send(Event::RecallPreset(a));
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120);
    // Off and on: its panel back at its own.
    shell.keyboard.panel_tempo = 97;
    shell.reconnect_keyboard();
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120, "the preset's, not its own");
}

#[test]
fn a_preset_recalled_with_no_keyboard_sets_its_tempo_once_one_connects() {
    let mut shell = Shell::with_settings(None);
    let a = preset_at_the_default(&mut shell);
    shell.send(Event::RecallPreset(a));
    shell.keyboard.panel_tempo = 97;
    shell.connect_keyboard();
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120);
}

#[test]
fn a_second_link_dropped_reads_the_tempo_aimed_at_again_over_the_first() {
    let mut shell = Shell::with_settings(None);
    shell.keyboard.panel_tempo = 100;
    shell.connect_keyboards(&["go", "go-usb"]);
    // A preset at the default tempo recalled: it's aimed at though the
    // Tempo wasn't set here. Dropped with its read out.
    shell.send(Event::SavePreset { name: "A".into() });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let a = shell.view().presets.unwrap()[0].id.clone();
    shell.send(Event::RecallPreset(a));
    let reads = shell.keyboard.panel_reads;
    let mut usb = shell.connects.remove("go-usb").unwrap();
    let effects = shell.core.resolve(&mut usb, Connection::Lost).unwrap();
    shell.handle(effects);
    assert!(
        shell.keyboard.panel_reads > reads,
        "read again over the first"
    );
    shell.answer_panel();
    assert_eq!(shell.keyboard.panel_tempo, 120);
}

/// Effect 1 set to Delay, both its times at `time` (a note value past
/// 1300).
pub fn delay(shell: &mut Shell, time: i16) {
    let kind = crate::effects::type_value(shell, Unit::One, "Delay");
    for (control, value) in [
        (Control::EffectType(Unit::One), kind),
        (Control::EffectSetting(Unit::One, mfx::Slot(1)), time),
        (Control::EffectSetting(Unit::One, mfx::Slot(4)), time),
    ] {
        shell.set(control, value);
    }
}

/// A quarter note, as a delay's time holds it.
pub const QUARTER: i16 = 1300 + 1 + 12;

/// Effect 1's parameter `slot` (from 0) on the simulated keyboard.
pub fn effect_1(shell: &Shell, slot: u32) -> i16 {
    // MFX1's parameters from `10 00 02 11`, four nibbles each, plus 32768.
    let start = (0x10 << 21 | 0x02 << 7 | 0x11) + 4 * slot;
    let nibbles = (0..4).map(|n| u16::from(shell.keyboard.get(start + n).unwrap_or_default()));
    let value = nibbles.fold(0_u16, |value, nibble| value << 4 | nibble);
    (value ^ 0x8000).cast_signed()
}

#[test]
fn an_effect_s_note_value_is_written_as_its_time_at_the_tempo() {
    let mut shell = at(120);
    delay(&mut shell, QUARTER);
    assert_eq!(
        [
            effect_1(&shell, 0),
            effect_1(&shell, 1),
            effect_1(&shell, 2)
        ],
        [0, 500, 12],
        "a quarter at 120: 500 ms, the switch off, the note kept"
    );
    shell.set(Control::Tempo, 70);
    assert_eq!(effect_1(&shell, 1), 857, "at 70");
    assert_eq!(effect_1(&shell, 4), 857, "both sides");
    assert_eq!(effect_1(&shell, 0), 0);
}

#[test]
fn a_new_tempo_rewrites_only_the_note_values_so_the_effect_plays_on() {
    let mut shell = at(120);
    delay(&mut shell, QUARTER);
    shell.sent.clear();
    shell.set(Control::Tempo, 70);
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let writes = go_keys::writes(&sent);
    let effect = |address: &[u8; 4]| address[..3] == [0x10, 0x00, 0x02];
    let mut written: Vec<[u8; 4]> = writes
        .iter()
        .map(|(address, _)| *address)
        .filter(effect)
        .collect();
    written.sort_unstable();
    assert_eq!(
        written,
        [[0x10, 0x00, 0x02, 0x11], [0x10, 0x00, 0x02, 0x1D]],
        "each time's switch and value, not the type"
    );
}

#[test]
fn an_effect_in_ms_isn_t_written_again_for_a_new_tempo() {
    // 1300, the longest in ms, is still a time of its own.
    for ms in [450, 1300] {
        let mut shell = at(120);
        delay(&mut shell, ms);
        shell.sent.clear();
        shell.set(Control::Tempo, 70);
        let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
        assert!(
            go_keys::writes(&sent)
                .iter()
                .all(|(address, _)| address[..3] != [0x10, 0x00, 0x02]),
            "{ms}"
        );
        assert_eq!(effect_1(&shell, 1), ms);
    }
}

#[test]
fn presets_stepped_through_fast_write_no_times_into_another_effect() {
    let mut shell = at(90);
    shell.set(Control::Tempo, 90);
    shell.send(Event::SavePreset { name: "A".into() });
    delay(&mut shell, QUARTER);
    shell.set(Control::Tempo, 120);
    shell.send(Event::SavePreset { name: "B".into() });
    shell.send(Event::Open(Place::Group(PresetGroup::Yours)));
    let presets = shell.view().presets.unwrap();
    let id = |name: &str| presets.iter().find(|p| p.name == name).unwrap().id.clone();
    let (a, b) = (id("A"), id("B"));
    shell.sounds_fast = true;
    shell.send(Event::RecallPreset(a));
    shell.sent.clear();
    // B within the pace: held back, the keyboard's Effect 1 still A's.
    shell.send(Event::RecallPreset(b));
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(
        go_keys::writes(&sent)
            .iter()
            .all(|(address, _)| address[..3] != [0x10, 0x00, 0x02]),
        "nothing written to Effect 1 till B goes"
    );
    shell.pass_time();
    assert_eq!(
        effect_1(&shell, 1),
        500,
        "B's delay, at its 120, once it goes"
    );
}
