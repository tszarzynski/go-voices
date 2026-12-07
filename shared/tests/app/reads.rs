//! Reading a sound from the keyboard: replies matched, lost ones asked again, values written whole.

use crate::shell::*;

#[test]
fn a_late_reply_for_a_removed_part_isn_t_taken_by_the_next_on_its_keyboard_part() {
    let mut shell = Shell::connected();
    shell.send(Event::StartLayout(Layout::Split));
    shell.send(Event::EditPart(1));
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(sent_contains(&shell, &go_keys::read_sound(2)));
    // Removed before its sound came back; a new part on the same keyboard
    // part reads its own.
    shell.send(Event::RemovePart(1));
    shell.send(Event::AddPart);
    shell.send(Event::EditPart(1));
    shell.send(Event::ShowTab(Tab::Layers));
    // The old read's reply (another wave), then the new one's.
    shell.receive(sound_replies_tweaked(
        2,
        [98, 99, 100, 101],
        |layer, tone| {
            if layer == 0 {
                tone[0x2F] = 0x07;
            }
        },
    ));
    shell.receive(sound_replies(2));
    assert_eq!(layers(&shell).path[0].summary, "Fng.EB1 mf A");
}

#[test]
fn a_reply_over_a_second_link_isn_t_taken_by_the_next_read() {
    // One keyboard over two links: every reply comes twice.
    let mut shell = Shell::with_settings(None);
    shell.connect_keyboards(&["go", "go-usb"]);
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    // Another sound before the first read's replies.
    shell.send(Event::Select(shell.id_of("JUNO Piano 2")));
    let old = sound_replies_tweaked(1, [98, 99, 100, 101], |layer, tone| {
        if layer == 0 {
            tone[0x2F] = 0x07;
        }
    });
    shell.receive_from("go", old.clone());
    shell.receive_from("go-usb", old);
    shell.receive_from("go", sound_replies(1));
    assert_eq!(layers(&shell).path[0].summary, "Fng.EB1 mf A");
}

#[test]
fn a_read_never_answered_is_asked_again_on_coming_back() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    // No reply: the keyboard dropped the request. Back to the tab.
    shell.send(Event::ShowTab(Tab::Part));
    shell.sent.clear();
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(
        sent_contains(&shell, &go_keys::read_sound(1)),
        "asked again"
    );
    shell.receive(sound_replies(1));
    assert_eq!(layers(&shell).status, None, "read");
}

#[test]
fn a_reply_ahead_of_its_turn_has_the_sound_asked_again() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    // Tone 3's reply first: those before it can't come now.
    let tone3: Vec<u8> = go_keys::writes(&sound_replies(1))
        .into_iter()
        .filter(|(address, _)| address[2] == 0x24)
        .flat_map(|(address, data)| go_keys::dt1(address, &data))
        .collect();
    shell.sent.clear();
    shell.receive(tone3);
    assert!(
        sent_contains(&shell, &go_keys::read_sound(1)),
        "asked again"
    );
    shell.receive(sound_replies(1));
    assert_eq!(layers(&shell).status, None, "read");
}

#[test]
fn a_reply_in_two_messages_still_completes_the_read() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    // Tone 1's reply split in two.
    let split: Vec<u8> = go_keys::writes(&sound_replies(1))
        .into_iter()
        .flat_map(|(address, data)| {
            if address[2] == 0x20 {
                let [a, b, c, _] = address;
                let half = data.len() / 2;
                let mut bytes = go_keys::dt1(address, &data[..half]);
                bytes.extend(go_keys::dt1(
                    [a, b, c, u8::try_from(half).unwrap()],
                    &data[half..],
                ));
                bytes
            } else {
                go_keys::dt1(address, &data)
            }
        })
        .collect();
    shell.receive(split);
    assert_eq!(layers(&shell).status, None, "read");
}

#[test]
fn values_of_several_bytes_are_written_whole() {
    let mut shell = layers_read();
    // Wave 291 to 292: only the last of its 4 bytes differs.
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    let wave = |last| -> BTreeMap<(u8, u8), u8> {
        BTreeMap::from([
            ((1, 0x2C), 0),
            ((1, 0x2D), 1),
            ((1, 0x2E), 2),
            ((1, 0x2F), last),
        ])
    };
    shell.sent.clear();
    shell.send(Event::ResetEditor);
    assert_eq!(
        shell.sent,
        [("go".to_string(), go_keys::sound_bytes(1, &wave(3)))],
        "the whole number put back"
    );

    // Kept whole in a preset too.
    shell.send(Event::SetWave {
        group: 1,
        number: 292,
    });
    shell.send(Event::SavePreset { name: "W".into() });
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    relaunched.connect_keyboard();
    let change = go_keys::sound_bytes(1, &wave(4));
    let bytes = &relaunched.sent[0].1;
    assert!(
        bytes.windows(change.len()).any(|w| w == change),
        "{bytes:02X?}"
    );
}

/// Every kind of edit, then each tab's Reset: nothing left changed, and
/// what was written last for each byte is what the sound had.

#[test]
fn a_late_reply_for_a_replaced_sound_is_dropped() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    // Another sound before the first read's replies come: read again.
    shell.send(Event::Next);
    assert_eq!(layers(&shell).status, Some(LayersStatus::Reading));
    // The first read's replies (the old sound, cutoff 40), then the new
    // read's (cutoff 90): only the new ones count.
    shell.receive(sound_replies(1));
    assert_eq!(
        layers(&shell).status,
        Some(LayersStatus::Reading),
        "the old sound's replies aren't the new one's"
    );
    shell.receive(sound_replies_tweaked(1, [98, 99, 100, 101], |_, tone| {
        tone[0x49] = 90;
    }));
    assert_eq!(layers(&shell).status, None);
    assert_eq!(layer_control(&mut shell, LayerControl::Cutoff).text, "90");
}

#[test]
fn a_new_part_reads_its_own_sound_even_mid_read() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers)); // part 1 asked for, no reply yet
    shell.sent.clear();
    shell.send(Event::AddPart);
    assert!(shell.sent[0].1.ends_with(&go_keys::read_sound(2)));
}

/// Part 1's tone 3 reply alone: those before it are lost.
fn tone3_alone() -> Vec<u8> {
    go_keys::writes(&sound_replies(1))
        .into_iter()
        .filter(|(address, _)| address[2] == 0x24)
        .flat_map(|(address, data)| go_keys::dt1(address, &data))
        .collect()
}

#[test]
fn a_read_losing_replies_again_and_again_gives_up_until_shown_again() {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    shell.send(Event::ToggleEditor);
    shell.send(Event::ShowTab(Tab::Layers));
    // Asked again twice, losing replies each time.
    for _ in 0..2 {
        shell.sent.clear();
        shell.receive(tone3_alone());
        assert!(
            sent_contains(&shell, &go_keys::read_sound(1)),
            "asked again"
        );
    }
    shell.sent.clear();
    shell.receive(tone3_alone());
    assert!(!sent_contains(&shell, &go_keys::read_sound(1)), "given up");
    assert_eq!(layers(&shell).status, Some(LayersStatus::Failed));
    // A change doesn't ask again on its own.
    shell.send(Event::ShowKeyboard(true));
    assert!(!sent_contains(&shell, &go_keys::read_sound(1)));
    // Shown again: tried afresh.
    shell.send(Event::ShowTab(Tab::Part));
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(
        sent_contains(&shell, &go_keys::read_sound(1)),
        "tried again"
    );
    shell.receive(sound_replies(1));
    assert_eq!(layers(&shell).status, None, "read");
}
