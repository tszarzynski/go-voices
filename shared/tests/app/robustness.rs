//! Nothing from outside crashes the core: whatever a MIDI device sends,
//! and whatever the settings file holds (docs/notes/invariants.md).

use crate::{shell::*, sim::Dice};

/// A message a device might send: random bytes, a Roland data set with a
/// random address and data (checksum right or wrong), a channel message,
/// or a `SysEx` cut short.
fn noise(dice: &mut Dice) -> Vec<u8> {
    let byte = |dice: &mut Dice| u8::try_from(dice.below(256)).unwrap();
    let seven = |dice: &mut Dice| u8::try_from(dice.below(128)).unwrap();
    match dice.below(5) {
        0 => (0..=dice.below(40)).map(|_| byte(dice)).collect(),
        1 | 2 => {
            let address = [
                0x10 + seven(dice) % 4,
                seven(dice),
                seven(dice),
                seven(dice),
            ];
            let data: Vec<u8> = (0..=dice.below(200)).map(|_| seven(dice)).collect();
            let mut bytes = go_keys::dt1(address, &data);
            if dice.below(3) == 0 {
                let at = bytes.len() - 2;
                bytes[at] = seven(dice); // a checksum likely wrong
            }
            bytes
        }
        3 => vec![0x80 | (byte(dice) % 0x70), seven(dice), seven(dice)],
        _ => {
            let mut bytes = vec![0xF0, 0x41, 0x10, 0x00, 0x00, 0x00, 0x3C, 0x12];
            bytes.extend((0..dice.below(30)).map(|_| byte(dice)));
            bytes
        }
    }
}

#[test]
fn any_midi_from_a_keyboard_leaves_the_core_running() {
    for seed in 1..=30 {
        let mut shell = layers_read();
        let mut dice = Dice::new(seed);
        // Reading a sound, so replies are being matched.
        shell.send(Event::Select(shell.id_of("88StageGrand")));
        for _ in 0..200 {
            shell.receive(noise(&mut dice));
        }
        // Still answering, and still sending.
        let _ = shell.view();
        shell.sent.clear();
        shell.send(Event::SetControl {
            control: Control::Cutoff,
            value: 10,
        });
        assert!(!shell.sent.is_empty(), "seed {seed}: still sends");
    }
}

/// Settings as a long session leaves them: parts, edits, layer changes and
/// a preset.
fn saved_json() -> String {
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Level,
        value: 60,
    });
    split(&mut shell);
    shell.send(Event::SetControl {
        control: Control::Cutoff,
        value: -20,
    });
    shell.send(Event::SavePreset { name: "Gig".into() });
    shell.saved.clone().unwrap().to_json()
}

/// `json` damaged one of the ways a file can be: cut short, a run of it
/// dropped, a byte changed, a number made huge or negative, a value turned
/// into another kind.
fn damaged(json: &str, dice: &mut Dice) -> String {
    let mut bytes = json.as_bytes().to_vec();
    let at = dice.below(bytes.len());
    match dice.below(5) {
        0 => bytes.truncate(at),
        1 => {
            let end = (at + 1 + dice.below(40)).min(bytes.len());
            bytes.drain(at..end);
        }
        2 => bytes[at] = u8::try_from(32 + dice.below(95)).unwrap(),
        3 => {
            let text = String::from_utf8_lossy(&bytes).replacen(":1", ":-99999999", 1);
            return text.replacen(":6", ":4294967296", 1);
        }
        _ => {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            return text
                .replacen(":[", ":\"x\",\"y\":[", 1)
                .replacen(":true", ":7", 1);
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn any_settings_file_leaves_the_core_running() {
    let json = saved_json();
    for seed in 1..=200 {
        let mut dice = Dice::new(seed);
        let mut shell = Shell::with_json(Some(damaged(&json, &mut dice)));
        shell.connect_keyboard();
        let _ = shell.view();
        shell.send(Event::AddPart);
        shell.send(Event::Undo);
    }
}
