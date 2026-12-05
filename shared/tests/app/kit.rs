//! A drum kit read from the keyboard for the Kit editor.

use crate::shell::*;

/// Connected, the Edit panel open on part 1 playing `kit`, nothing sent yet.
fn editing_kit(kit: &str) -> Shell {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of(kit)));
    shell.send(Event::ToggleEditor);
    shell.sent.clear();
    shell
}

/// Part `part`'s kit as the keyboard sends it back: its name, then 88 keys,
/// each named for its note.
fn kit_replies(part: u8, name: &[u8; 12]) -> Vec<u8> {
    let start =
        u32::from(0x11 + (part - 1) / 4) << 21 | u32::from((part - 1) % 4 * 0x20 + 0x10) << 14;
    let address = |n: u32| [21, 14, 7, 0].map(|shift| (n >> shift & 0x7F) as u8);
    let mut common = [0u8; 0x12];
    common[..12].copy_from_slice(name);
    let mut bytes = go_keys::dt1(address(start), &common);
    for key in 21..=108u32 {
        let mut tone = [0u8; 195];
        tone[..12].copy_from_slice(format!("Key {key:<8}").as_bytes());
        let at = start + ((0x10 + 2 * (key - 21)) << 7);
        // In two replies, as a long block may come.
        bytes.extend(go_keys::dt1(address(at), &tone[..128]));
        bytes.extend(go_keys::dt1(address(at + 128), &tone[128..]));
    }
    bytes
}

#[test]
fn the_layers_tab_on_a_kit_reads_the_kit_once() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(sent_contains(&shell, &go_keys::read_kit(1)));
    assert!(!sent_contains(&shell, &go_keys::read_sound(1)), "no layers");
    shell.receive(kit_replies(1, b"Pop Kit 1   "));
    shell.sent.clear();
    // Read: not asked again on coming back to it.
    shell.send(Event::ShowTab(Tab::Part));
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(!sent_contains(&shell, &go_keys::read_kit(1)));
}

#[test]
fn a_kit_not_all_back_is_asked_again_on_coming_back_to_it() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.sent.clear();
    shell.send(Event::ShowTab(Tab::Part));
    shell.send(Event::ShowTab(Tab::Layers));
    assert!(sent_contains(&shell, &go_keys::read_kit(1)));
}

#[test]
fn another_kit_is_read_afresh() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.receive(kit_replies(1, b"Pop Kit 1   "));
    shell.sent.clear();
    shell.send(Event::Select(shell.id_of("Analog Kit")));
    assert!(sent_contains(&shell, &go_keys::read_kit(1)));
}

#[test]
fn a_sound_after_a_kit_reads_its_layers() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.receive(kit_replies(1, b"Pop Kit 1   "));
    shell.sent.clear();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    assert!(sent_contains(&shell, &go_keys::read_sound(1)));
    assert!(!sent_contains(&shell, &go_keys::read_kit(1)));
}
