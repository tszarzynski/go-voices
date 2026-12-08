//! The sound's own playing settings (analog feel, stretch tuning, legato
//! retrigger, the glide's mode, type and start) as the part's, in the Part
//! tab: From sound until set (the sound plays as it's made), then kept and
//! written again with each new sound.

use crate::shell::*;

const SOUND_S: [Control; 6] = [
    Control::AnalogFeel,
    Control::StretchTune,
    Control::LegatoRetrigger,
    Control::GlideMode,
    Control::GlideType,
    Control::GlideStart,
];

/// The write of one byte of part `part`'s sound's common settings.
fn common(part: u8, offset: u8, value: u8) -> Vec<u8> {
    go_keys::sound_bytes(part, &BTreeMap::from([((layer::COMMON, offset), value)]))
}

/// Whether anything was written to part 1's common setting at `offset`.
fn wrote(shell: &Shell, offset: u8) -> bool {
    let probe = common(1, offset, 0);
    // The address, without the value, its checksum and F7.
    let address = &probe[..probe.len() - 3];
    shell
        .sent
        .iter()
        .any(|(_, bytes)| bytes.windows(address.len()).any(|w| w == address))
}

/// A setting of the part being edited, as the Part tab shows it.
fn part_control(shell: &Shell, control: Control) -> ControlView {
    find_control(shell.view().editor.unwrap().groups, Setting::Part(control))
}

#[test]
fn they_are_the_part_s_and_start_as_the_sound_s() {
    let mut shell = editing_piano();
    let tabs: Vec<Tab> = shell
        .view()
        .editor
        .unwrap()
        .tabs
        .iter()
        .map(|t| t.tab)
        .collect();
    assert_eq!(tabs, [Tab::Part, Tab::Layers, Tab::Changed], "no Sound tab");
    for control in SOUND_S {
        let view = part_control(&shell, control);
        assert_eq!(view.text, "From sound", "{control:?}");
        assert!(!view.edited, "{control:?}");
    }
    // Nothing of theirs goes with a new sound: it plays as it's made.
    shell.send(Event::Select(shell.id_of("JUNO Piano 2")));
    assert_ne!(shell.sent.len(), 0, "something written");
    assert!(!wrote(&shell, 0x15), "analog feel");
    assert!(!wrote(&shell, 0x14), "stretch tuning");
}

#[test]
fn a_value_set_is_kept_with_each_new_sound() {
    let mut shell = editing_piano();
    shell.send(Event::SetControl {
        control: Control::AnalogFeel,
        value: 40,
    });
    shell.assert_sent(common(1, 0x15, 40));
    let view = part_control(&shell, Control::AnalogFeel);
    assert_eq!(view.text, "40");
    assert!(view.edited);

    // A new sound brings its own; the part's goes after it.
    shell.sent.clear();
    shell.send(Event::Select(shell.id_of("JUNO Piano 2")));
    let bytes: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let kept = common(1, 0x15, 40);
    let at = bytes
        .windows(kept.len())
        .position(|w| w == kept.as_slice())
        .expect("written again");
    let program = bytes
        .iter()
        .position(|&b| b & 0xF0 == 0xC0)
        .expect("the new sound");
    assert!(program < at, "after the sound");
    assert_eq!(part_control(&shell, Control::AnalogFeel).text, "40");
}

#[test]
fn back_to_the_sound_s_writes_the_sound_again() {
    let mut shell = editing_piano();
    shell.send(Event::SetControl {
        control: Control::StretchTune,
        value: 2,
    });
    shell.sent.clear();
    // The keyboard has no "sound's" for it: the sound is written again, its
    // own value with it, and the part's settings after.
    shell.send(Event::SetControl {
        control: Control::StretchTune,
        value: 4,
    });
    assert_ne!(shell.sent.len(), 0, "something written");
    assert!(!wrote(&shell, 0x14));
    let view = part_control(&shell, Control::StretchTune);
    assert_eq!(view.text, "From sound");
    assert!(!view.edited);

    // So does the Part tab's Reset, when one was set.
    shell.send(Event::SetControl {
        control: Control::GlideType,
        value: 1,
    });
    shell.sent.clear();
    shell.send(Event::ResetEditor);
    assert_ne!(shell.sent.len(), 0, "something written");
    assert!(!wrote(&shell, 0x1B));
    assert_eq!(part_control(&shell, Control::GlideType).text, "From sound");
}

#[test]
fn they_do_nothing_without_mono_legato_or_glide() {
    let shell = &mut editing_piano();
    let active = |shell: &Shell, control| part_control(shell, control).active;
    shell.send(Event::SetControl {
        control: Control::Mono,
        value: 1,
    });
    assert!(!active(shell, Control::LegatoRetrigger), "Poly");
    shell.send(Event::SetControl {
        control: Control::Mono,
        value: 0,
    });
    shell.send(Event::SetControl {
        control: Control::Legato,
        value: 1,
    });
    assert!(active(shell, Control::LegatoRetrigger));
    shell.send(Event::SetControl {
        control: Control::Glide,
        value: 0,
    });
    assert!(!active(shell, Control::GlideMode));
    shell.send(Event::SetControl {
        control: Control::Glide,
        value: 1,
    });
    assert!(active(shell, Control::GlideStart));
}

#[test]
fn writing_the_sound_again_keeps_the_part_s_edits_and_mute() {
    // A layer changed and the part muted, then a sound setting set and put
    // back: the sound written again must not lose either.
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::Cutoff,
        value: 100,
    });
    shell.send(Event::MutePart(0));
    shell.send(Event::ShowTab(Tab::Part));
    shell.send(Event::SetControl {
        control: Control::AnalogFeel,
        value: 40,
    });
    shell.sent.clear();
    shell.send(Event::SetControl {
        control: Control::AnalogFeel,
        value: 128,
    });
    let bytes: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let at = |wanted: &[u8]| bytes.windows(wanted.len()).position(|w| w == wanted);
    let cutoff = go_keys::sound_bytes(1, &LayerControl::Cutoff.bytes(0, 100).into_iter().collect());
    let silent = go_keys::setting(Scope::Part(1), Control::Level, 0);
    let patch = at(&[0xF0]).expect("the sound written again");
    assert!(
        at(&cutoff).is_some_and(|edit| edit > patch),
        "the layer's edit, after the sound"
    );
    assert!(at(&silent).is_some_and(|mute| mute > patch), "still muted");
    assert!(!wrote(&shell, 0x15), "the analog feel left to the sound");
}

#[test]
fn reset_writes_the_sound_again_with_the_part_s_octave() {
    // Octave lives in the part's zone, which writing the sound again leaves
    // alone: a reset must still put it back.
    let mut shell = editing_piano();
    shell.send(Event::SetControl {
        control: Control::Octave,
        value: -1,
    });
    shell.send(Event::SetControl {
        control: Control::AnalogFeel,
        value: 50,
    });
    shell.sent.clear();
    shell.send(Event::ResetEditor);
    let bytes: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let octave = go_keys::setting(Scope::Part(1), Control::Octave, 0);
    assert!(
        bytes.windows(octave.len()).any(|w| w == octave),
        "the octave back"
    );
    assert!(!wrote(&shell, 0x15), "the analog feel left to the sound");
}

#[test]
fn a_knob_s_sound_s_is_its_own_choice() {
    // Glide time and bend range: From sound (the keyboard's PAT) isn't their
    // default, nor a turn of the knob, but still one to choose.
    let mut shell = editing_piano();
    for (control, sound) in [(Control::GlideTime, 128), (Control::BendRange, 25)] {
        let view = part_control(&shell, control);
        assert_eq!(view.sound_value, Some(sound), "{control:?}");
        assert_eq!(view.max, sound - 1, "the knob's last value is a real one");
        shell.send(Event::SetControl {
            control,
            value: sound,
        });
        assert_eq!(part_control(&shell, control).text, "From sound");
    }
}

#[test]
fn without_a_sound_picked_they_stay_the_sound_s() {
    // The keyboard's own sound at start: the app couldn't write it again, so
    // a sound setting set now could never be taken back.
    let mut shell = Shell::connected();
    shell.send(Event::ToggleEditor);
    shell.sent.clear();
    let view = part_control(&shell, Control::AnalogFeel);
    assert!(!view.active);
    shell.send(Event::SetControl {
        control: Control::AnalogFeel,
        value: 50,
    });
    assert_eq!(shell.sent, []);
    assert_eq!(part_control(&shell, Control::AnalogFeel).text, "From sound");
}

#[test]
fn older_layer_edits_of_them_are_dropped() {
    // An older build kept the glide's mode as a layer edit: written after
    // the part's settings, it would win over the Part tab's.
    let mut shell = layers_read();
    shell.send(Event::SetLayerControl {
        control: LayerControl::PortamentoMode,
        value: 1,
    });
    let saved = shell.saved.clone().unwrap();
    let mut relaunched = Shell::with_settings(Some(saved));
    relaunched.connect_keyboard();
    assert!(!wrote(&relaunched, 0x1A));
}

#[test]
fn each_setting_says_how_it_is_set() {
    let mut shell = editing_piano();
    let kind = |shell: &Shell, control| part_control(shell, control).kind;
    assert_eq!(kind(&shell, Control::Level), ControlKind::Knob);
    assert_eq!(kind(&shell, Control::Octave), ControlKind::Steps);
    assert_eq!(kind(&shell, Control::Mono), ControlKind::Choices);

    // Two choices: one pad, on at the second.
    let reverb = |shell: &mut Shell| {
        find_control(
            effect_settings(shell, EffectBlock::Reverb),
            Setting::Part(Control::ReverbSwitch),
        )
        .kind
    };
    assert_eq!(
        reverb(&mut shell),
        ControlKind::Toggle { on: true, next: 0 }
    );
    shell.send(Event::SetControl {
        control: Control::ReverbSwitch,
        value: 0,
    });
    assert_eq!(
        reverb(&mut shell),
        ControlKind::Toggle { on: false, next: 1 }
    );
}

/// The Changed tab's part settings: each one's name and value.
fn changed(shell: &Shell) -> Vec<(String, String)> {
    shell
        .view()
        .editor
        .unwrap()
        .changed
        .unwrap()
        .part
        .into_iter()
        .map(|row| (row.label, row.text))
        .collect()
}

#[test]
fn the_changed_tab_lists_the_part_s_settings_and_resets_one() {
    let mut shell = editing_piano();
    assert_eq!(shell.view().editor.unwrap().changed, None, "the Part tab's");
    shell.send(Event::ShowTab(Tab::Changed));
    assert_eq!(changed(&shell), [], "nothing changed");
    assert!(!shell.view().editor.unwrap().edited);
    for (control, value) in [
        (Control::VibratoRate, 12),
        (Control::Level, 80),
        (Control::AnalogFeel, 40),
    ] {
        shell.send(Event::SetControl { control, value });
    }
    // The keyboard's own settings aren't the part's.
    shell.send(Event::SetControl {
        control: Control::ReverbSwitch,
        value: 0,
    });
    let row = |label: &str, text: &str| (label.to_string(), text.to_string());
    assert_eq!(
        changed(&shell),
        [
            row("Level", "80"),
            row("Analog feel", "40"),
            row("Vibrato rate", "+12"),
        ],
        "in the panel's order, named whole"
    );
    let level = shell.view().editor.unwrap().changed.unwrap().part[0].change;
    assert_eq!(level, Change::Part(Control::Level));

    shell.sent.clear();
    shell.send(Event::ResetChange(level));
    shell.assert_sent(go_keys::setting(Scope::Part(1), Control::Level, 100));
    assert_eq!(
        changed(&shell),
        [row("Analog feel", "40"), row("Vibrato rate", "+12")]
    );

    // Its Reset puts back everything listed.
    assert!(shell.view().editor.unwrap().edited);
    shell.send(Event::ResetEditor);
    assert_eq!(changed(&shell), []);
    assert!(!shell.view().editor.unwrap().edited);
}
