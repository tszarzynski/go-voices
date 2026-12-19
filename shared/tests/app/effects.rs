//! The keyboard's multi-effects: Effect 1 and 2, which parts pick between,
//! and the keyboard effect after them.

use crate::shell::*;

/// The Effects sheet, open.
fn sheet(shell: &mut Shell) -> EffectsView {
    shell.send(Event::ShowEffects(true));
    shell.view().effects_sheet.unwrap()
}

/// The Effects sheet's settings for `block`, picked: its cards' settings
/// in order, under its first card's title.
fn settings(shell: &mut Shell, block: EffectBlock) -> GroupView {
    shell.send(Event::ShowEffectBlock(block));
    let mut groups = sheet(shell).groups.into_iter();
    let mut first = groups.next().unwrap();
    first
        .controls
        .extend(groups.flat_map(|group| group.controls));
    first
}

/// The Effects sheet's card for `unit`.
fn card(shell: &mut Shell, unit: Unit) -> GroupView {
    let card = settings(shell, EffectBlock::Unit(unit));
    assert_eq!(card.title, unit.title());
    card
}

/// The value that picks the type called `name` for `unit`.
pub fn type_value(shell: &mut Shell, unit: Unit, name: &str) -> i16 {
    card(shell, unit).controls[0]
        .choices
        .iter()
        .find(|choice| choice.label == name)
        .unwrap()
        .value
}

fn set(shell: &mut Shell, control: Control, value: i16) {
    shell.send(Event::SetControl { control, value });
}

/// `unit` set to Distortion, its card's settings at their defaults.
fn distortion(shell: &mut Shell, unit: Unit) {
    let value = type_value(shell, unit, "Distortion");
    set(shell, Control::EffectType(unit), value);
}

/// Distortion's parameters as the app writes them at its defaults.
fn distortion_defaults() -> [i16; mfx::PARAMETERS] {
    let kind = mfx::find(36).unwrap();
    kind.parameters(|param| param.default, 120)
}

/// What writes `unit` as Distortion with these parameters and sends, no
/// control, its controls listening on `channel`.
fn written(
    unit: Unit,
    parameters: &[i16; mfx::PARAMETERS],
    sends: go_keys::Sends,
    channel: Option<u8>,
) -> Vec<u8> {
    let mut bytes = go_keys::effect(
        unit,
        Some((36, parameters, sends, go_keys::Controls::default())),
    );
    bytes.extend(go_keys::effect_channel(unit, channel));
    bytes
}

#[test]
fn an_effect_is_left_to_the_sound_until_a_type_is_picked() {
    let mut shell = Shell::connected();
    let effect = card(&mut shell, Unit::One);
    assert_eq!(effect.controls.len(), 1, "a type, nothing else");
    assert_eq!(effect.controls[0].text, "From sound");
    assert_eq!(card(&mut shell, Unit::Keyboard).controls[0].text, "Off");

    shell.sent.clear();
    distortion(&mut shell, Unit::One);
    // On, its own settings, Distortion and every parameter; its controls
    // on part 1's channel, the part through it.
    shell.assert_sent(written(
        Unit::One,
        &distortion_defaults(),
        go_keys::Sends::default(),
        Some(1),
    ));
    // The keyboard's effect: its controls on the first part's channel, as
    // every part goes through it.
    shell.sent.clear();
    distortion(&mut shell, Unit::Keyboard);
    assert!(
        sent_contains(&shell, &go_keys::effect_channel(Unit::Keyboard, Some(1))),
        "the keyboard effect's controls on part 1's channel"
    );
    let effect = card(&mut shell, Unit::One);
    let labels: Vec<&str> = effect.controls.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Type",
            "Drive",
            "Amp",
            "Control 1",
            "Moves",
            "Amount",
            "Low gain",
            "High gain",
            "Pan",
            "Level",
            "Reverb",
            "Chorus"
        ]
    );
    assert_eq!(effect.controls[2].text, "Built-in");
    assert_eq!(effect.controls[6].text, "0 dB");
}

#[test]
fn a_setting_writes_its_effect_whole_and_a_new_type_starts_afresh() {
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::Two);
    shell.sent.clear();
    set(
        &mut shell,
        Control::EffectSetting(Unit::Two, mfx::Slot(0)),
        120,
    );
    let mut parameters = distortion_defaults();
    parameters[0] = 120;
    // No part through it: its controls listen on no channel.
    shell.assert_sent(written(
        Unit::Two,
        &parameters,
        go_keys::Sends::default(),
        None,
    ));
    let drive = &card(&mut shell, Unit::Two).controls[1];
    assert!(drive.edited);
    assert_eq!((drive.min, drive.max), (0, 127));

    // Kept within the type's own range.
    set(
        &mut shell,
        Control::EffectSetting(Unit::Two, mfx::Slot(1)),
        9,
    );
    assert_eq!(card(&mut shell, Unit::Two).controls[2].text, "3-stack");

    // Overdrive: the same settings, but its own, at its defaults.
    let overdrive = type_value(&mut shell, Unit::Two, "Overdrive");
    set(&mut shell, Control::EffectType(Unit::Two), overdrive);
    let drive = &card(&mut shell, Unit::Two).controls[1];
    assert!(!drive.edited, "not the distortion's 120");
}

#[test]
fn a_part_picks_its_effect_and_the_sound_s_own_follows() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    shell.sent.clear();

    // Part 1 through Effect 2: routed there, and Effect 2, left to the
    // sound, plays part 1's sound's own.
    set(&mut shell, Control::Effect, 1);
    let mut expected = go_keys::setting(Scope::Part(1), Control::Effect, 1);
    // Effect 1, left to the sound with no part through it, passes through.
    expected.extend(go_keys::effect_thru(Unit::One));
    expected.extend(go_keys::effect_source(Unit::Two, 1));
    shell.assert_sent(expected);
    assert_eq!(
        go_keys::setting(Scope::Part(1), Control::Effect, 1),
        dt1([0x10, 0x00, 0x20, 0x20], &[1]),
        "Output MFX Select"
    );

    // With a type of its own, Effect 2 no longer takes a part's.
    distortion(&mut shell, Unit::Two);
    shell.sent.clear();
    set(&mut shell, Control::Effect, 2);
    let mut expected = go_keys::setting(Scope::Part(1), Control::Effect, 2);
    // Effect 1 still has no part through it.
    expected.extend(go_keys::effect_thru(Unit::One));
    // Its controls no longer reach a part.
    expected.extend(go_keys::effect_channel(Unit::Two, None));
    shell.assert_sent(expected);
}

#[test]
fn effects_are_kept_and_written_again() {
    let mut shell = Shell::with_settings(None);
    shell.connect_keyboard();
    distortion(&mut shell, Unit::Keyboard);
    // A setting at 0, not its type's default: kept as set.
    set(
        &mut shell,
        Control::EffectSetting(Unit::Keyboard, mfx::Slot(0)),
        0,
    );

    let relaunched = Shell::with_settings(shell.saved.clone());
    let mut relaunched = relaunched;
    let drive = &card(&mut relaunched, Unit::Keyboard).controls[1];
    assert_eq!(drive.value, 0, "kept through a relaunch");

    // A keyboard that connects gets it: switched on, written whole.
    shell.sent.clear();
    shell.reconnect_keyboard();
    let mut parameters = distortion_defaults();
    parameters[0] = 0;
    assert!(sent_contains(
        &shell,
        &go_keys::effect(
            Unit::Keyboard,
            Some((
                36,
                &parameters,
                go_keys::Sends::default(),
                go_keys::Controls::default()
            ))
        )
    ));
}

#[test]
fn a_preset_brings_its_effects_back() {
    let (mut shell, id) = with_a_preset();
    distortion(&mut shell, Unit::One);
    shell.send(Event::SavePreset {
        name: "Dirty".into(),
    });
    let dirty = shell.view().loaded.unwrap().id;

    shell.send(Event::RecallPreset(id));
    // The first preset's: Effect 1 back to the sound's own.
    assert!(sent_contains(&shell, &go_keys::effect(Unit::One, None)));
    assert_eq!(card(&mut shell, Unit::One).controls[0].text, "From sound");

    shell.sent.clear();
    shell.send(Event::RecallPreset(dirty));
    assert!(sent_contains(
        &shell,
        &go_keys::effect(
            Unit::One,
            Some((
                36,
                &distortion_defaults(),
                go_keys::Sends::default(),
                go_keys::Controls::default()
            ))
        )
    ));
}

#[test]
fn the_effects_sheet_shows_where_each_part_goes() {
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    split(&mut shell);
    // The copy back on its own part's effect, as the keyboard has it.
    shell.send(Event::ResetControl(Control::Effect));
    let effects = sheet(&mut shell);

    // As the keyboard has them: part 1 through Effect 1, part 2 Effect 2.
    let routes: Vec<(&str, Unit)> = effects
        .parts
        .iter()
        .map(|part| (part.title.as_str(), part.route))
        .collect();
    assert_eq!(routes, [("Part 1", Unit::One), ("Part 2", Unit::Two)]);
    assert_eq!(effects.parts[0].sound.as_deref(), Some("JUNO Piano 1"));
    assert_eq!(effects.parts[0].sends, "Reverb 50 · Chorus 0");
    assert_eq!(
        effects.flow,
        "Part 1 through Effect 1; Part 2 through Effect 2"
    );

    // Each block: what it is, and whether it does anything.
    let one = &effects.units[0];
    assert_eq!((one.summary.as_str(), one.on), ("From sound", true));
    assert_eq!(one.detail, "JUNO Piano 1's own");
    assert!(one.selected, "Effect 1 picked to start with");
    assert_eq!(
        (effects.keyboard.summary.as_str(), effects.keyboard.on),
        ("Off", false)
    );
    let names: Vec<&str> = effects.sends.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Chorus", "Reverb"]);

    // Part 2 straight to the keyboard effect: Effect 2 does nothing.
    shell.send(Event::ShowEffectBlock(EffectBlock::Part(1)));
    set(&mut shell, Control::Effect, 2);
    let effects = sheet(&mut shell);
    assert_eq!(effects.parts[1].route, Unit::Keyboard);
    assert!(effects.parts[1].edited && effects.parts[1].selected);
    assert!(!effects.units[1].on);
    assert_eq!(effects.units[1].detail, "No part goes through it");

    // A type picked: its first settings on the block.
    distortion(&mut shell, Unit::One);
    let one = &sheet(&mut shell).units[0];
    assert_eq!(one.summary, "Distortion");
    assert!(one.edited);
    assert!(one.detail.starts_with("Drive "), "{}", one.detail);
}

#[test]
fn an_effect_s_settings_are_in_cards_by_what_they_do() {
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::One);
    shell.send(Event::ShowEffectBlock(EffectBlock::Unit(Unit::One)));
    let cards: Vec<(String, usize)> = sheet(&mut shell)
        .groups
        .into_iter()
        .map(|group| (group.title, group.controls.len()))
        .collect();
    let card = |title: &str, count| (title.to_string(), count);
    assert_eq!(
        cards,
        [
            card("Effect 1", 1),
            card("Drive", 2),
            card("Controls", 3),
            card("EQ", 2),
            card("Output", 4)
        ]
    );

    let tape_echo = type_value(&mut shell, Unit::One, "Tape echo");
    set(&mut shell, Control::EffectType(Unit::One), tape_echo);
    shell.send(Event::ShowEffectBlock(EffectBlock::Unit(Unit::One)));
    let titles: Vec<String> = sheet(&mut shell)
        .groups
        .into_iter()
        .map(|g| g.title)
        .collect();
    assert_eq!(
        titles,
        [
            "Effect 1", "Heads", "Echo", "Tape", "Controls", "EQ", "Output"
        ]
    );
}

#[test]
fn an_effect_s_own_sound_reaches_the_reverb_and_chorus_by_its_sends() {
    // Heard on a GO:KEYS: a part's sends take the part before its effect,
    // the effect's own sends what comes out of it, and the two add up. The
    // effect's start at 0, as the keyboard has them.
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::One);
    shell.send(Event::ShowEffectBlock(EffectBlock::Unit(Unit::One)));
    let output = sheet(&mut shell)
        .groups
        .into_iter()
        .find(|group| group.title == "Output")
        .unwrap();
    let controls: Vec<(&str, &str)> = output
        .controls
        .iter()
        .map(|c| (c.label.as_str(), c.text.as_str()))
        .collect();
    assert_eq!(
        controls[controls.len() - 2..],
        [("Reverb", "0"), ("Chorus", "0")]
    );
    assert_eq!(sheet(&mut shell).units[0].feeds, [], "nothing sent yet");

    shell.sent.clear();
    set(&mut shell, Control::EffectReverb(Unit::One), 90);
    let sends = go_keys::Sends {
        chorus: 0,
        reverb: 90,
    };
    shell.assert_sent(written(Unit::One, &distortion_defaults(), sends, Some(1)));
    let one = &sheet(&mut shell).units[0];
    assert_eq!(one.feeds, [EffectBlock::Reverb]);
    assert!(one.edited);

    // Kept through a new type: where its sound goes, not how it's made.
    let overdrive = type_value(&mut shell, Unit::One, "Overdrive");
    set(&mut shell, Control::EffectType(Unit::One), overdrive);
    assert_eq!(sheet(&mut shell).units[0].feeds, [EffectBlock::Reverb]);

    // Left to the sound: the sound's own effect brings its own sends.
    set(&mut shell, Control::EffectType(Unit::One), 0);
    assert_eq!(card(&mut shell, Unit::One).controls.len(), 1);
    assert_eq!(sheet(&mut shell).units[0].feeds, []);
}

#[test]
fn the_type_menu_lists_the_types_in_groups() {
    // From sound first, on its own; then each group's types together, in the
    // groups' order. Each one's value is Roland's number: presets hold it.
    let mut shell = Shell::connected();
    let choices = card(&mut shell, Unit::One).controls[0].choices.clone();
    assert_eq!(
        (choices[0].label.as_str(), choices[0].group.as_str()),
        ("From sound", "")
    );
    let mut groups: Vec<&str> = Vec::new();
    for choice in &choices[1..] {
        if groups.last() != Some(&choice.group.as_str()) {
            groups.push(&choice.group);
        }
    }
    assert_eq!(
        groups,
        mfx::TypeGroup::ALL.map(mfx::TypeGroup::title),
        "each group in one run, in order"
    );
    assert_eq!(choices.len(), mfx::TYPES.len() + 1);
    let distortion = choices.iter().find(|c| c.label == "Distortion").unwrap();
    assert_eq!(distortion.value, 36, "Roland's DISTORTION");
    assert_eq!(distortion.group, "Drive & amp");
}

#[test]
fn the_keyboard_effect_says_the_func_pads_share_it() {
    // On the keyboard, Func + the red pads switch MFX3 on and off and
    // change its third setting, unannounced: the sheet says so, picked
    // type or not.
    let mut shell = Shell::connected();
    let pads = |card: GroupView| card.note.contains("Func + the red pads");
    assert!(pads(card(&mut shell, Unit::Keyboard)), "no type picked");
    distortion(&mut shell, Unit::Keyboard);
    assert!(pads(card(&mut shell, Unit::Keyboard)), "a type picked");
    assert!(
        !pads(card(&mut shell, Unit::One)),
        "Effect 1 is the app's alone"
    );
}

#[test]
fn picking_a_part_in_the_sheet_edits_it() {
    let mut shell = Shell::connected();
    split(&mut shell);
    shell.send(Event::EditPart(0));
    let part = settings(&mut shell, EffectBlock::Part(1));
    assert!(part.title.starts_with("Part 2"), "{}", part.title);
    let labels: Vec<&str> = part.controls.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Effect", "Reverb", "Chorus"], "its sends");
    assert!(shell.view().layout.zones[1].editing);

    // Its settings are the part's: set here, written to part 2 (the
    // chorus with part 2's layers opened to it).
    shell.sent.clear();
    set(&mut shell, Control::ChorusSend, 40);
    let mut expected = go_keys::setting(Scope::Part(2), Control::ChorusSend, 40);
    expected.extend(go_keys::layers_to_chorus(2, 1..=4));
    shell.assert_sent(expected);

    // The chorus and reverb show their own cards.
    let reverb = settings(&mut shell, EffectBlock::Reverb);
    assert_eq!(reverb.title, "Reverb");
}

#[test]
fn the_part_tab_says_where_its_sound_goes_and_leaves_the_rest_to_the_sheet() {
    let mut shell = Shell::connected();
    shell.send(Event::ToggleEditor);
    let editor = shell.view().editor.unwrap();
    assert_eq!(editor.effects, "Effect 1 · Reverb 50 · Chorus 0");
    assert!(
        editor
            .groups
            .iter()
            .flat_map(|g| &g.controls)
            .all(|c| c.setting != Setting::Part(Control::Effect)),
        "the effect choice is in the sheet"
    );
    set(&mut shell, Control::Effect, 2);
    assert!(
        shell
            .view()
            .editor
            .unwrap()
            .effects
            .starts_with("No effect")
    );
    shell.send(Event::ShowTab(Tab::Layers));
    assert_eq!(shell.view().editor.unwrap().effects, "");
}

#[test]
fn the_slicer_s_steps_are_bars_to_draw() {
    // Its 16 steps a pattern, as the step LFO's: bars, not 16 sliders.
    let mut shell = Shell::connected();
    let value = type_value(&mut shell, Unit::One, "Slicer");
    set(&mut shell, Control::EffectType(Unit::One), value);
    let groups = sheet(&mut shell).groups;
    let pattern = groups
        .iter()
        .find(|group| group.title == "Pattern")
        .unwrap();
    assert_eq!(pattern.controls, []);
    assert_eq!((pattern.steps.len(), pattern.steps_from), (16, 0));
    assert_eq!(
        (
            pattern.steps[0].label.as_str(),
            pattern.steps[0].min,
            pattern.steps[0].max
        ),
        ("Step 1", 0, 127)
    );
}

#[test]
fn a_step_pan_s_bars_go_either_way_from_the_middle() {
    let mut shell = Shell::connected();
    let value = type_value(&mut shell, Unit::One, "Step pan");
    set(&mut shell, Control::EffectType(Unit::One), value);
    let groups = sheet(&mut shell).groups;
    let pattern = groups
        .iter()
        .find(|group| group.title == "Pattern")
        .unwrap();
    assert_eq!((pattern.steps.len(), pattern.steps_from), (16, 64));
    assert_eq!(pattern.steps[0].text, "L64");
}

/// Part `index`'s (from 0) effect: 0 Effect 1, 1 Effect 2, 2 none.
fn route(shell: &mut Shell, index: u8) -> i16 {
    let card = settings(shell, EffectBlock::Part(index));
    let control = card
        .controls
        .iter()
        .find(|c| c.setting == Setting::Part(Control::Effect));
    control.unwrap().value
}

#[test]
fn a_part_keeps_its_effect_when_another_is_removed() {
    // Part 2 on Effect 2, its place's default: once part 1 goes, it's
    // part 1, whose default is Effect 1, and still goes through Effect 2.
    let mut shell = Shell::connected();
    shell.send(Event::AddPart);
    set(&mut shell, Control::Effect, 1);
    shell.send(Event::RemovePart(0));
    assert_eq!(route(&mut shell, 0), 1, "through Effect 2 still");
    // Moved back to its new place's default: nothing kept as changed.
    set(&mut shell, Control::Effect, 0);
    shell.send(Event::AddPart);
    shell.send(Event::RemovePart(1));
    assert_eq!(route(&mut shell, 0), 0);
}

#[test]
fn an_added_part_takes_the_edited_part_s_effect() {
    // Part 1 through Effect 1: the new part 2 too, not part 2's default.
    let mut shell = Shell::connected();
    shell.send(Event::AddPart);
    assert_eq!(route(&mut shell, 1), 0);
}

#[test]
fn an_added_part_on_an_effect_left_to_the_sound_brings_its_sound_s_own() {
    // Part 1 through Effect 2, left to the sound: a part added from it is
    // through Effect 2 too, and the effect's source is written with it,
    // before its keys.
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    set(&mut shell, Control::Effect, 1);
    shell.sent.clear();
    shell.send(Event::AddPart);
    let source = go_keys::effect_source(Unit::Two, 1);
    assert!(sent_contains(&shell, &source));
}

#[test]
fn comparing_keeps_the_part_s_effect() {
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    set(&mut shell, Control::Effect, 1);
    set(&mut shell, Control::Cutoff, 10);
    shell.sent.clear();
    shell.send(Event::Compare(true));
    assert!(
        !sent_contains(&shell, &[0x10, 0x00, 0x20, 0x20]),
        "no route written"
    );
}

#[test]
fn resetting_a_part_with_the_sound_s_own_settings_brings_its_effect_s_source() {
    // Part 1 back from Effect 2 to Effect 1 with a sound's own setting
    // changed too: the sound is written again, and Effect 1 told to take
    // its sound's own.
    let mut shell = Shell::connected();
    let piano = shell.id_of("JUNO Piano 1");
    shell.send(Event::Select(piano));
    set(&mut shell, Control::Effect, 1);
    set(&mut shell, Control::GlideMode, 0);
    shell.sent.clear();
    shell.send(Event::ResetEditor);
    assert!(sent_contains(&shell, &go_keys::effect_source(Unit::One, 1)));
}

#[test]
fn an_effect_s_type_and_sends_explain_themselves() {
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::One);
    let texts = shell.texts.clone().unwrap();
    let settings: Vec<Setting> = sheet(&mut shell)
        .groups
        .iter()
        .flat_map(|group| &group.controls)
        .map(|control| control.setting)
        .filter(|setting| {
            matches!(
                setting,
                Setting::Part(
                    Control::EffectType(_) | Control::EffectReverb(_) | Control::EffectChorus(_)
                )
            )
        })
        .collect();
    assert_eq!(settings.len(), 3);
    for setting in settings {
        let help = texts.settings.iter().find(|text| text.setting == setting);
        assert!(
            help.is_some_and(|text| !text.help.is_empty()),
            "{setting:?}"
        );
    }
}

/// The labels of the card titled `title` with `unit` set to type `name`.
fn labels(shell: &mut Shell, unit: Unit, name: &str, title: &str) -> Vec<String> {
    let value = type_value(shell, unit, name);
    set(shell, Control::EffectType(unit), value);
    let groups = sheet(shell).groups;
    let group = groups.iter().find(|group| group.title == title).unwrap();
    group
        .controls
        .iter()
        .map(|control| control.label.clone())
        .collect()
}

#[test]
fn a_card_s_labels_leave_out_what_its_title_says() {
    let mut shell = Shell::connected();
    assert_eq!(
        labels(&mut shell, Unit::One, "Reverse delay", "Reverse"),
        ["Threshold", "Time", "Feedback", "Damping", "Pan", "Level"]
    );
    assert_eq!(
        labels(&mut shell, Unit::One, "2-voice pitch shifter", "Voice 1"),
        ["Pitch", "Fine", "Delay", "Feedback", "Pan", "Level"]
    );
    assert_eq!(
        labels(&mut shell, Unit::One, "Equalizer", "Mid 1"),
        ["Freq", "Gain", "Q"]
    );
}

#[test]
fn two_choices_other_than_off_and_on_are_both_shown() {
    let mut shell = Shell::connected();
    let value = type_value(&mut shell, Unit::One, "Lo-fi noise");
    set(&mut shell, Control::EffectType(Unit::One), value);
    let groups = sheet(&mut shell).groups;
    let noise = groups.iter().find(|group| group.title == "Noise").unwrap();
    assert_eq!(noise.controls[0].label, "Type");
    assert_eq!(noise.controls[0].kind, ControlKind::Choices);
    let value = type_value(&mut shell, Unit::One, "Guitar amp");
    set(&mut shell, Control::EffectType(Unit::One), value);
    let groups = sheet(&mut shell).groups;
    let amp = groups
        .iter()
        .find(|group| group.title == "Pre-amp")
        .unwrap();
    assert!(
        matches!(amp.controls[0].kind, ControlKind::Toggle { .. }),
        "Off, On"
    );
}

/// `unit` set to Rotary.
fn rotary(shell: &mut Shell, unit: Unit) {
    let value = type_value(shell, unit, "Rotary");
    set(shell, Control::EffectType(unit), value);
}

#[test]
fn an_effect_s_control_moves_one_of_its_type_s_settings() {
    let mut shell = Shell::connected();
    rotary(&mut shell, Unit::One);
    // The red pad moving Rotary's Speed, its first control, all the way.
    set(&mut shell, Control::EffectControlSource(Unit::One, 0), 1);
    set(&mut shell, Control::EffectControlTarget(Unit::One, 0), 1);
    shell.sent.clear();
    set(&mut shell, Control::EffectControlAmount(Unit::One, 0), 63);
    let kind = mfx::find(21).unwrap();
    let controls = go_keys::Controls {
        sources: [1, 0, 0, 0],
        targets: [1, 0, 0, 0],
        amounts: [63, 0, 0, 0],
    };
    let mut want = go_keys::effect(
        Unit::One,
        Some((
            21,
            &kind.parameters(|param| param.default, 120),
            go_keys::Sends::default(),
            controls,
        )),
    );
    want.extend(go_keys::effect_channel(Unit::One, Some(1)));
    shell.assert_sent(want);

    // Only Speed and Level can be moved: past them, Level.
    set(&mut shell, Control::EffectControlTarget(Unit::One, 1), 9);
    assert!(sent_contains(&shell, &[1, 2, 0, 0]), "assigns 1 and 2");

    // A new type's controls are its own: none.
    distortion(&mut shell, Unit::One);
    assert!(sent_contains(
        &shell,
        &dt1(
            [0x10, 0x00, 0x02, 0x05],
            &[0, 64, 0, 64, 0, 64, 0, 64, 0, 0, 0, 0]
        )
    ));
}

#[test]
fn an_effect_back_to_the_sound_s_own_stops_listening_to_the_pads() {
    // The GO:KEYS's own: every effect's control channel off (read after
    // switching it on, 4 December 2026), so a sound's own controls don't
    // follow the pads.
    let mut shell = Shell::connected();
    rotary(&mut shell, Unit::Two);
    shell.sent.clear();
    let own = type_value(&mut shell, Unit::Two, "From sound");
    set(&mut shell, Control::EffectType(Unit::Two), own);
    assert!(sent_contains(
        &shell,
        &go_keys::effect_channel(Unit::Two, None)
    ));
}

#[test]
fn a_preset_brings_an_effect_s_controls_back() {
    let (mut shell, id) = with_a_preset();
    rotary(&mut shell, Unit::Keyboard);
    set(
        &mut shell,
        Control::EffectControlSource(Unit::Keyboard, 2),
        96,
    );
    set(
        &mut shell,
        Control::EffectControlTarget(Unit::Keyboard, 2),
        1,
    );
    set(
        &mut shell,
        Control::EffectControlAmount(Unit::Keyboard, 2),
        -20,
    );
    shell.send(Event::SavePreset {
        name: "Leslie".into(),
    });
    let leslie = shell.view().loaded.unwrap().id;
    shell.send(Event::RecallPreset(id));
    shell.sent.clear();
    shell.send(Event::RecallPreset(leslie));
    // Bend, at sens 44, moving Speed.
    assert!(sent_contains(
        &shell,
        &[0, 64, 0, 64, 96, 44, 0, 64, 0, 0, 1, 0]
    ));

    // And through a relaunch.
    let mut relaunched = Shell::with_settings(shell.saved.clone());
    relaunched.connect_keyboard();
    assert!(sent_contains(
        &relaunched,
        &[0, 64, 0, 64, 96, 44, 0, 64, 0, 0, 1, 0]
    ));
}

/// `unit`'s Controls card.
fn controls_card(shell: &mut Shell, unit: Unit) -> GroupView {
    shell.send(Event::ShowEffectBlock(EffectBlock::Unit(unit)));
    sheet(shell)
        .groups
        .into_iter()
        .find(|group| group.title == "Controls")
        .unwrap()
}

#[test]
fn an_effect_s_controls_card_offers_what_its_type_can_move() {
    let mut shell = Shell::connected();
    rotary(&mut shell, Unit::One);
    let titles: Vec<String> = sheet(&mut shell)
        .groups
        .into_iter()
        .map(|group| group.title)
        .collect();
    assert_eq!(titles[titles.len() - 2..], ["Controls", "Output"]);

    // One line to start: Off, and nothing to set until it has a source.
    let card = controls_card(&mut shell, Unit::One);
    let labels: Vec<&str> = card.controls.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Control 1", "Moves", "Amount"]);
    assert_eq!(card.lines, [card.controls[0].setting]);
    assert_eq!(card.controls[0].text, "Off");
    assert!(!card.controls[1].active && !card.controls[2].active);
    let moves: Vec<&str> = card.controls[1]
        .choices
        .iter()
        .map(|choice| choice.label.as_str())
        .collect();
    assert_eq!(moves, ["Off", "Speed", "Level"]);
    let sources: Vec<&str> = card.controls[0]
        .choices
        .iter()
        .map(|choice| choice.label.as_str())
        .collect();
    assert_eq!(sources, ["Off", "Red pad", "Bend (both pads)", "Pedal"]);

    // The red pad on Speed: set, and a second line for the next.
    set(&mut shell, Control::EffectControlSource(Unit::One, 0), 1);
    set(&mut shell, Control::EffectControlTarget(Unit::One, 0), 1);
    set(&mut shell, Control::EffectControlAmount(Unit::One, 0), 40);
    let card = controls_card(&mut shell, Unit::One);
    assert_eq!(card.controls.len(), 6);
    assert_eq!(card.controls[0].text, "Red pad");
    assert_eq!(card.controls[1].text, "Speed");
    assert_eq!(card.controls[2].text, "+40");
    assert!(card.controls[1].active && card.controls[1].edited);
    assert_eq!(card.controls[3].label, "Control 2");
    assert!(sheet(&mut shell).units[0].edited);

    // Control 1 off again with Control 2 in use: still in slot order.
    set(&mut shell, Control::EffectControlSource(Unit::One, 1), 1);
    set(&mut shell, Control::EffectControlSource(Unit::One, 0), 0);
    let labels: Vec<String> = controls_card(&mut shell, Unit::One)
        .controls
        .iter()
        .step_by(3)
        .map(|control| control.label.clone())
        .collect();
    assert_eq!(labels, ["Control 1", "Control 2"]);
}

#[test]
fn an_effect_left_to_the_sound_that_no_part_picks_passes_the_sound_through() {
    // In a chain, a part into Effect 1 goes through Effect 2 too: with no
    // sound to copy, it kept the last type written (read, 5 December
    // 2026). Now it's Thru.
    let mut shell = Shell::connected();
    shell.send(Event::Select(shell.id_of("JUNO Piano 1")));
    set(&mut shell, Control::EffectChain, 10); // Chain
    distortion(&mut shell, Unit::Two);
    shell.sent.clear();
    // Back to the sound's: no part picks Effect 2.
    set(&mut shell, Control::EffectType(Unit::Two), 0);
    assert!(sent_contains(&shell, &go_keys::effect_thru(Unit::Two)));
}

#[test]
fn an_effect_copies_to_another_whole() {
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::One);
    set(
        &mut shell,
        Control::EffectSetting(Unit::One, mfx::Slot(0)),
        120,
    );
    set(&mut shell, Control::EffectReverb(Unit::One), 40);
    set(&mut shell, Control::EffectControlSource(Unit::One, 0), 1);
    assert!(sheet(&mut shell).units[0].copyable);
    shell.sent.clear();

    shell.send(Event::CopyEffect {
        from: Unit::One,
        to: Unit::Keyboard,
    });
    let mut parameters = distortion_defaults();
    parameters[0] = 120;
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let controls = go_keys::Controls {
        sources: [1, 0, 0, 0],
        ..go_keys::Controls::default()
    };
    let sends = go_keys::Sends {
        chorus: 0,
        reverb: 40,
    };
    assert!(contains(
        &sent,
        &go_keys::effect(Unit::Keyboard, Some((36, &parameters, sends, controls)))
    ));
    let texts = |shell: &mut Shell, unit| {
        card(shell, unit)
            .controls
            .into_iter()
            .map(|control| control.text)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        texts(&mut shell, Unit::Keyboard),
        texts(&mut shell, Unit::One)
    );
    assert!(shell.saved.is_some(), "kept");

    // Left to the sound: nothing to copy.
    assert!(!sheet(&mut shell).units[1].copyable);
    shell.sent.clear();
    shell.send(Event::CopyEffect {
        from: Unit::Two,
        to: Unit::One,
    });
    shell.send(Event::CopyEffect {
        from: Unit::One,
        to: Unit::One,
    });
    assert_eq!(shell.sent, []);
}

#[test]
fn an_effect_resets_its_settings_and_keeps_its_type() {
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::Two);
    assert!(!sheet(&mut shell).units[1].resettable, "a type alone");
    set(
        &mut shell,
        Control::EffectSetting(Unit::Two, mfx::Slot(0)),
        120,
    );
    set(&mut shell, Control::EffectChorus(Unit::Two), 30);
    set(&mut shell, Control::EffectControlSource(Unit::Two, 0), 1);
    distortion(&mut shell, Unit::One);
    set(
        &mut shell,
        Control::EffectSetting(Unit::One, mfx::Slot(0)),
        90,
    );
    assert!(sheet(&mut shell).units[1].resettable);
    shell.sent.clear();

    shell.send(Event::ResetEffect(EffectBlock::Unit(Unit::Two)));
    // Still Distortion, at its defaults: no part through it, no channel.
    shell.assert_sent(written(
        Unit::Two,
        &distortion_defaults(),
        go_keys::Sends::default(),
        None,
    ));
    let effects = sheet(&mut shell);
    assert_eq!(effects.units[1].summary, "Distortion");
    assert!(!effects.units[1].resettable);
    assert!(effects.units[1].edited, "its type is still changed");
    assert!(effects.units[0].resettable, "Effect 1 as it was");
    assert!(shell.saved.is_some(), "kept");

    // Left to the sound: nothing to reset.
    shell.send(Event::ResetEffects);
    shell.sent.clear();
    shell.send(Event::ResetEffect(EffectBlock::Unit(Unit::Two)));
    assert_eq!(shell.sent, []);
}

#[test]
fn the_chorus_and_reverb_reset_their_settings_and_keep_their_type() {
    let mut shell = Shell::connected();
    let hall = sheet_type(&mut shell, EffectBlock::Reverb, Control::ReverbType);
    set(&mut shell, Control::ReverbType, hall);
    set(&mut shell, Control::ReverbLevel, 20);
    set(&mut shell, Control::ReverbTime, 99);
    set(&mut shell, Control::ChorusLevel, 20);
    shell.sent.clear();

    shell.send(Event::ResetEffect(EffectBlock::Reverb));
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    let level = Control::ReverbLevel.default(Scope::Keyboard);
    assert!(sets(
        &sent,
        &go_keys::setting(Scope::Keyboard, Control::ReverbLevel, level)
    ));
    let effects = sheet(&mut shell);
    assert!(!effects.sends[1].resettable);
    assert_eq!(
        effect_text(&mut shell, EffectBlock::Reverb, Control::ReverbType),
        "Hall 1",
        "its type kept"
    );
    assert!(effects.sends[0].resettable, "the chorus as it was");
}

#[test]
fn every_effect_resets_at_once() {
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::One);
    distortion(&mut shell, Unit::Keyboard);
    set(&mut shell, Control::ChorusLevel, 20);
    set(&mut shell, Control::EffectChain, 10);
    set(&mut shell, Control::ReverbSend, 90);
    assert!(sheet(&mut shell).edited);
    shell.sent.clear();

    shell.send(Event::ResetEffects);
    let effects = sheet(&mut shell);
    assert!(!effects.edited);
    assert!(!effects.chained);
    assert!(
        effects
            .units
            .iter()
            .chain(&effects.sends)
            .all(|block| !block.edited)
    );
    assert!(!effects.keyboard.edited);
    // A part's sends are its own: Reset Part puts them back.
    assert_eq!(
        effect_text(&mut shell, EffectBlock::Part(0), Control::ReverbSend),
        "90"
    );
    let sent: Vec<u8> = shell.sent.iter().flat_map(|(_, b)| b.clone()).collect();
    assert!(
        contains(&sent, &go_keys::effect(Unit::Keyboard, None)),
        "written off"
    );
}

/// The value of the type called `Hall 1` in `block`'s type menu.
fn sheet_type(shell: &mut Shell, block: EffectBlock, control: Control) -> i16 {
    let settings = settings(shell, block);
    settings
        .controls
        .iter()
        .find(|view| view.setting == Setting::Part(control))
        .unwrap()
        .choices
        .iter()
        .find(|choice| choice.label == "Hall 1")
        .unwrap()
        .value
}

#[test]
fn a_setting_its_switch_has_off_is_shown_inactive() {
    let mut shell = Shell::connected();
    let chorus = type_value(&mut shell, Unit::One, "3D chorus");
    set(&mut shell, Control::EffectType(Unit::One), chorus);
    let cutoff = |shell: &mut Shell| {
        settings(shell, EffectBlock::Unit(Unit::One))
            .controls
            .into_iter()
            .find(|control| {
                control.setting == Setting::Part(Control::EffectSetting(Unit::One, mfx::Slot(1)))
            })
            .unwrap()
    };
    // 3D chorus starts with its filter off: its cutoff does nothing.
    assert!(!cutoff(&mut shell).active);
    set(
        &mut shell,
        Control::EffectSetting(Unit::One, mfx::Slot(0)),
        1,
    );
    assert!(cutoff(&mut shell).active);
}

#[test]
fn a_stroke_across_a_pattern_s_bars_is_one_step() {
    let mut shell = Shell::connected();
    let slicer = type_value(&mut shell, Unit::One, "Slicer");
    set(&mut shell, Control::EffectType(Unit::One), slicer);
    shell.send(Event::ShowEffectBlock(EffectBlock::Unit(Unit::One)));
    let pattern = |shell: &mut Shell| {
        sheet(shell)
            .groups
            .into_iter()
            .find(|group| group.title == "Pattern")
            .unwrap()
            .steps
    };
    let bars: Vec<Control> = pattern(&mut shell)
        .iter()
        .take(3)
        .map(|step| match step.setting {
            Setting::Part(control) => control,
            _ => unreachable!(),
        })
        .collect();
    for value in [10, 20] {
        for &control in &bars {
            set(&mut shell, control, value);
        }
        shell.send(Event::DragEnded);
    }
    assert_eq!(shell.view().undo, Some("Change Steps".into()));
    shell.send(Event::Undo);
    let values: Vec<i16> = pattern(&mut shell)
        .iter()
        .take(3)
        .map(|step| step.value)
        .collect();
    assert_eq!(values, [10, 10, 10], "the second stroke alone");
    shell.send(Event::Undo);
    assert_eq!(
        shell.view().undo,
        Some("Change Type".into()),
        "the first, whole"
    );
}

/// Effect 1's type as the settings keep it.
fn kept_type(settings: &Setup) -> Option<i16> {
    settings
        .system_edits
        .iter()
        .find(|edit| edit.control == Control::EffectType(Unit::One))
        .map(|edit| edit.value)
}

#[test]
fn the_settings_keep_an_effect_type_as_roland_s_number() {
    let mut shell = Shell::with_settings(None);
    let value = type_value(&mut shell, Unit::One, "Lo-fi compress");
    set(&mut shell, Control::EffectType(Unit::One), value);
    let saved = shell.saved.clone().unwrap();
    // LOFI-COMPRESS, whatever its place in the app's menu or list.
    assert_eq!(kept_type(&saved.setup), Some(57));
    assert!(
        shell.kept[schema::KEY]
            .contains(r#"{"setting":{"effect-type":{"unit":"effect-1"}},"value":57}"#),
        "kept by Roland's number"
    );
    let mut relaunched = Shell::with_settings(Some(saved));
    assert_eq!(
        card(&mut relaunched, Unit::One).controls[0].text,
        "Lo-fi compress"
    );
}

#[test]
fn settings_kept_with_an_effect_type_s_place_load_the_same_effect() {
    // As kept before Roland's numbers: Lo-fi compress was the 24th type,
    // Overdrive the 9th; 99 was never one.
    let json = r#"{
        "parts": [{"sound": "87.64.1"}],
        "system_edits": [{"control": {"EffectType": "One"}, "value": 24}],
        "presets": [
            {"id": 1, "name": "Old",
             "system_edits": [{"control": {"EffectType": "One"}, "value": 9}]},
            {"id": 2, "name": "Odd",
             "system_edits": [{"control": {"EffectType": "One"}, "value": 99}]}
        ]
    }"#;
    let settings = Settings::from_json(json).unwrap();
    assert_eq!(kept_type(&settings.setup), Some(57), "Lo-fi compress");
    assert_eq!(kept_type(&settings.presets[0].setup), Some(35), "Overdrive");
    assert_eq!(
        kept_type(&settings.presets[1].setup),
        None,
        "no type: dropped"
    );
    let mut shell = Shell::with_json(Some(json.into()));
    assert_eq!(
        card(&mut shell, Unit::One).controls[0].text,
        "Lo-fi compress"
    );
}

#[test]
fn a_type_the_app_doesn_t_offer_is_the_sound_s_own() {
    let mut shell = Shell::with_settings(None);
    // OD>CHORUS (66): Roland's, not the app's.
    set(&mut shell, Control::EffectType(Unit::One), 66);
    assert_eq!(card(&mut shell, Unit::One).controls[0].value, 0);
}

#[test]
fn the_effects_a_part_can_take_are_offered_with_the_values_that_set_them() {
    let mut shell = Shell::connected();
    shell.send(Event::ShowEffects(true));
    let routes = shell.view().effects_sheet.unwrap().routes;
    let labels: Vec<&str> = routes.iter().map(|route| route.label.as_str()).collect();
    assert_eq!(labels, ["Effect 1", "Effect 2", "No effect"]);
    for (route, unit) in routes.iter().zip(Unit::ALL) {
        set(&mut shell, Control::Effect, route.value);
        let part = shell.view().effects_sheet.unwrap().parts[0].clone();
        assert_eq!((part.effect, part.route), (route.value, unit));
    }
}

#[test]
fn each_part_s_way_through_the_effects_is_the_core_s() {
    let mut shell = Shell::connected();
    shell.send(Event::ShowEffects(true));
    let through = |shell: &mut Shell, value| {
        set(shell, Control::Effect, value);
        shell.view().effects_sheet.unwrap().parts[0].through.clone()
    };
    assert_eq!(through(&mut shell, 0), [FlowStop::Unit(Unit::One)]);
    assert_eq!(through(&mut shell, 2), [FlowStop::Straight]);
    // Chained: Effect 1 into 2; a part on 2 passes beside 1.
    set(&mut shell, Control::EffectChain, 10);
    assert_eq!(
        through(&mut shell, 0),
        [FlowStop::Unit(Unit::One), FlowStop::Unit(Unit::Two)]
    );
    assert_eq!(
        through(&mut shell, 1),
        [FlowStop::PastEffect1, FlowStop::Unit(Unit::Two)]
    );
    assert_eq!(
        through(&mut shell, 2),
        [FlowStop::PastEffect1, FlowStop::PastEffect2]
    );
}

#[test]
fn an_effect_s_controls_listen_on_a_part_the_keys_play() {
    // The pads send only on the channels of parts the keys play. Part 1 on
    // Distortion, part 2 on no effect: with part 1 played only from MIDI
    // (a Looper track's), the effect's controls listen on part 2's channel,
    // so the red pad still reaches them; back on the keys, on part 1's.
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::One);
    shell.send(Event::AddPart);
    set(&mut shell, Control::Effect, 2);
    shell.sent.clear();
    shell.send(Event::MidiOnlyPart(0));
    assert!(
        sent_contains(&shell, &go_keys::effect_channel(Unit::One, Some(2))),
        "Effect 1's controls on part 2's channel"
    );
    shell.sent.clear();
    shell.send(Event::MidiOnlyPart(0));
    assert!(sent_contains(
        &shell,
        &go_keys::effect_channel(Unit::One, Some(1))
    ));
}

#[test]
fn two_settings_of_an_effect_are_two_steps_unlike_its_pattern_s_bars() {
    let mut shell = Shell::connected();
    distortion(&mut shell, Unit::Two);
    set(
        &mut shell,
        Control::EffectSetting(Unit::Two, mfx::Slot(0)),
        120,
    );
    set(
        &mut shell,
        Control::EffectSetting(Unit::Two, mfx::Slot(1)),
        9,
    );
    shell.send(Event::Undo);
    let drive = &card(&mut shell, Unit::Two).controls[1];
    assert!(drive.edited, "the first setting is a step of its own");
}
