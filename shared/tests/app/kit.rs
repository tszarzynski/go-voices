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
    kit_replies_tweaked(part, name, |_, _| {})
}

/// The same, each key's tone changed by `tweak` (its MIDI note).
fn kit_replies_tweaked(part: u8, name: &[u8; 12], tweak: impl Fn(u32, &mut [u8; 195])) -> Vec<u8> {
    let start =
        u32::from(0x11 + (part - 1) / 4) << 21 | u32::from((part - 1) % 4 * 0x20 + 0x10) << 14;
    let address = |n: u32| [21, 14, 7, 0].map(|shift| (n >> shift & 0x7F) as u8);
    let mut common = [0u8; 0x12];
    common[..12].copy_from_slice(name);
    let mut bytes = go_keys::dt1(address(start), &common);
    for key in 21..=108u32 {
        let mut tone = [0u8; 195];
        tone[..12].copy_from_slice(format!("Key {key:<8}").as_bytes());
        tweak(key, &mut tone);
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

/// Connected, Pop Kit 1 on part 1, its kit read: key 36 at level 100.
fn kit_read() -> Shell {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.receive(kit_replies_tweaked(1, b"Pop Kit 1   ", |key, tone| {
        if key == 36 {
            tone[0x0E] = 100;
        }
    }));
    shell.sent.clear();
    shell
}

/// Sets a key setting of the key shown.
fn set(shell: &mut Shell, control: KeyControl, value: i16) {
    shell.send(Event::SetKeyControl {
        wave: 0,
        control,
        value,
    });
}

#[test]
fn a_key_s_setting_is_written_to_the_kit() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Pitch, 67);
    shell.assert_sent(go_keys::dt1([0x11, 0x10, 0x2E, 0x0F], &[67]));
    shell.send(Event::SelectKey(38));
    shell.sent.clear();
    // 01 3B, the amp's decay, on the snare.
    set(&mut shell, KeyControl::AmpDecay, 20);
    shell.assert_sent(go_keys::dt1([0x11, 0x10, 0x33, 0x3B], &[20]));
}

#[test]
fn a_wave_is_written_whole() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Wave, 761);
    shell.assert_sent(go_keys::dt1([0x11, 0x10, 0x2E, 0x27], &[0, 2, 15, 9]));
}

#[test]
fn nothing_is_written_before_the_key_is_back() {
    let mut shell = editing_kit("Pop Kit 1");
    shell.send(Event::ShowTab(Tab::Layers));
    shell.sent.clear();
    set(&mut shell, KeyControl::Level, 90);
    assert_eq!(shell.sent, []);
}

#[test]
fn a_key_s_setting_and_the_key_are_put_back() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Level, 90);
    set(&mut shell, KeyControl::Pan, 20);
    shell.sent.clear();
    shell.send(Event::ResetKeyControl {
        wave: 0,
        control: KeyControl::Level,
    });
    shell.assert_sent(go_keys::dt1([0x11, 0x10, 0x2E, 0x0E], &[100]));
    shell.sent.clear();
    shell.send(Event::ResetKey(36));
    shell.assert_sent(go_keys::dt1([0x11, 0x10, 0x2E, 0x12], &[0]));
    assert_eq!(shell.saved.clone().unwrap().setup.parts[0].kit, []);
}

#[test]
fn a_kit_s_changes_are_kept_and_sent_with_it_again() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Level, 90);
    let saved = shell.saved.clone().unwrap();
    assert_eq!(
        saved.setup.parts[0].kit,
        [KitEdit {
            block: 36,
            index: 0x0E,
            value: 90,
            was: 100
        }]
    );
    // Relaunched: the kit, then its change.
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();
    let kit = go_keys::part_patch(1, &patch("Pop Kit 1"));
    let sent = &relaunched.sent[0].1;
    let at = |part: &[u8]| sent.windows(part.len()).position(|w| w == part);
    let change = at(&go_keys::dt1([0x11, 0x10, 0x2E, 0x0E], &[90])).unwrap();
    assert!(at(&kit).unwrap() < change);
}

#[test]
fn a_new_sound_forgets_the_kit_s_changes() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Level, 90);
    shell.send(Event::Select(shell.id_of("Rock Kit")));
    assert_eq!(shell.saved.clone().unwrap().setup.parts[0].kit, []);
}

#[test]
fn reset_all_puts_the_kit_back() {
    let mut shell = kit_read();
    set(&mut shell, KeyControl::Level, 90);
    shell.sent.clear();
    shell.send(Event::ResetEditor);
    shell.assert_sent(go_keys::dt1([0x11, 0x10, 0x2E, 0x0E], &[100]));
}
