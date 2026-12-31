//! Whatever the run of changes, undone and redone, the keyboard ends as
//! the settings kept say: sending them whole to a keyboard just connected
//! leaves it the same. Checked on the simulated keyboard ([`Keyboard`]).

use std::sync::OnceLock;

use crate::{shell::*, sim::*};

/// Parts playing.
fn parts(shell: &Shell) -> usize {
    shell.view().layout.zones.len()
}

/// A part, from 0, of those playing.
fn part(shell: &Shell, dice: &mut Dice) -> u8 {
    u8::try_from(dice.below(parts(shell))).unwrap()
}

/// One change, any of those the parts and presets take; with `undo`,
/// sometimes Undo or Redo.
fn change(shell: &mut Shell, dice: &mut Dice, sounds: &[u32], undo: bool) {
    let controls: Vec<Control> = Control::part_controls().collect();
    // 0–19 change something; with `undo`, 20–23 undo or redo.
    match dice.below(if undo { 24 } else { 20 }) {
        15 | 16 => effect_change(shell, dice),
        17..=19 => kit_change(shell, dice),
        20 | 21 => {
            if shell.view().undo.is_some() {
                shell.undone += 1;
            }
            shell.send(Event::Undo);
        }
        22 | 23 => shell.send(Event::Redo),
        0 | 1 => shell.send(Event::Select(dice.pick(sounds))),
        12..=14 => layer_change(shell, dice),
        2 => shell.send(Event::EditPart(part(shell, dice))),
        3 => {
            let control = dice.pick(&controls);
            let (low, high) = control.range();
            let span = usize::try_from(high - low).unwrap() + 1;
            let value = low + i16::try_from(dice.below(span)).unwrap();
            shell.set(control, value);
        }
        4 => shell.send(Event::ResetControl(dice.pick(&controls))),
        5 => shell.send(Event::AddPart),
        6 => shell.send(Event::DuplicatePart(part(shell, dice))),
        7 => shell.send(Event::RemovePart(part(shell, dice))),
        8 => {
            let low = 21 + u8::try_from(dice.below(40)).unwrap();
            let high = low + u8::try_from(dice.below(48)).unwrap();
            let part = part(shell, dice);
            shell.send(Event::SetKeys { part, low, high });
        }
        9 => match dice.below(3) {
            0 => shell.send(Event::MutePart(part(shell, dice))),
            1 => shell.send(Event::MidiOnlyPart(part(shell, dice))),
            _ => {
                let (from, to) = (part(shell, dice), part(shell, dice));
                shell.send(Event::CopyPartSettings { from, to });
            }
        },
        10 => shell.send(Event::SavePreset {
            name: format!("Preset {}", dice.below(1000)),
        }),
        _ => {
            shell.send(Event::Open(Place::Presets));
            let presets = shell.view().presets.unwrap_or_default();
            shell.send(Event::Open(Place::Favourites));
            if presets.is_empty() {
                return;
            }
            let id = presets[dice.below(presets.len())].id.clone();
            shell.send(Event::RecallPreset(id));
            if shell.view().unsaved {
                shell.send(Event::Unsaved(Answer::Discard));
            }
        }
    }
}

/// A change to an effect, the chorus or the reverb, as the Effects sheet
/// makes it.
fn effect_change(shell: &mut Shell, dice: &mut Dice) {
    let units = [Unit::One, Unit::Two, Unit::Keyboard];
    match dice.below(8) {
        0 => shell.send(Event::ResetEffect(EffectBlock::Unit(dice.pick(&units)))),
        1 => shell.send(Event::CopyEffect {
            from: dice.pick(&units),
            to: dice.pick(&units),
        }),
        _ => {
            let blocks = [
                EffectBlock::Unit(Unit::One),
                EffectBlock::Unit(Unit::Two),
                EffectBlock::Unit(Unit::Keyboard),
                EffectBlock::Chorus,
                EffectBlock::Reverb,
            ];
            shell.send(Event::ShowEffects(true));
            shell.send(Event::ShowEffectBlock(dice.pick(&blocks)));
            let controls: Vec<ControlView> = shell
                .view()
                .effects_sheet
                .unwrap()
                .groups
                .into_iter()
                .flat_map(|group| group.controls)
                .filter(|control| matches!(control.setting, Setting::Part(_)))
                .collect();
            if controls.is_empty() {
                return;
            }
            let view = &controls[dice.below(controls.len())];
            let Setting::Part(control) = view.setting else {
                return;
            };
            let value = if view.choices.is_empty() {
                let span = usize::try_from(view.max - view.min).unwrap() + 1;
                view.min + i16::try_from(dice.below(span)).unwrap()
            } else {
                view.choices[dice.below(view.choices.len())].value
            };
            shell.set(control, value);
        }
    }
}

/// A change to the kit of the part edited, a kit picked for it first if
/// it plays none; its kit read (every read answered as [`KIT_NAME`]).
fn kit_change(shell: &mut Shell, dice: &mut Dice) {
    if shell.view().editor.is_none() {
        shell.send(Event::ToggleEditor);
    }
    shell.send(Event::ShowTab(Tab::Layers));
    if shell.view().editor.and_then(|e| e.drum_kit).is_none() {
        shell.send(Event::Select(dice.pick(&kits())));
        // As the pace allows: its read asked.
        shell.pass_time();
    }
    let Some(tab) = shell.view().editor.and_then(|e| e.drum_kit) else {
        return;
    };
    let part = shell
        .view()
        .layout
        .zones
        .iter()
        .position(|z| z.editing)
        .unwrap();
    if tab.kit.is_none() {
        answer_kit(shell, u8::try_from(part + 1).unwrap(), KIT_NAME);
    }
    let key = |dice: &mut Dice| 36 + u8::try_from(dice.below(24)).unwrap();
    match dice.below(8) {
        0 => shell.send(Event::SelectKey(key(dice))),
        1 => shell.send(Event::ResetKey(key(dice))),
        2 => shell.send(Event::ResetKit),
        3 => {
            shell.send(Event::CopyKey(key(dice)));
            shell.send(Event::PasteKey(key(dice)));
        }
        _ => {
            let Some(kit) = shell
                .view()
                .editor
                .and_then(|e| e.drum_kit)
                .and_then(|t| t.kit)
            else {
                return;
            };
            let controls: Vec<ControlView> = kit
                .groups
                .into_iter()
                .flat_map(|group| group.controls)
                .filter(|control| matches!(control.setting, Setting::Key { .. }))
                .collect();
            if controls.is_empty() {
                return;
            }
            let view = &controls[dice.below(controls.len())];
            let Setting::Key { wave, control } = view.setting else {
                return;
            };
            let value = if view.choices.is_empty() {
                let span = usize::try_from(view.max - view.min).unwrap() + 1;
                view.min + i16::try_from(dice.below(span)).unwrap()
            } else {
                view.choices[dice.below(view.choices.len())].value
            };
            if dice.below(4) == 0 {
                shell.send(Event::ResetKeyControl { wave, control });
            } else {
                shell.send(Event::SetKeyControl {
                    wave,
                    control,
                    value,
                });
            }
        }
    }
}

/// A change to a layer of the part edited, its sound read first.
fn layer_change(shell: &mut Shell, dice: &mut Dice) {
    if shell.view().editor.is_none() {
        shell.send(Event::ToggleEditor);
    }
    shell.send(Event::ShowTab(Tab::Layers));
    let editing = shell
        .view()
        .layout
        .zones
        .iter()
        .position(|z| z.editing)
        .unwrap();
    let Some(layers) = shell.view().editor.and_then(|e| e.layers) else {
        return;
    };
    if layers.status == Some(LayersStatus::Reading) {
        shell.receive(sound_replies(u8::try_from(editing + 1).unwrap()));
    }
    if layers_status(shell).is_some() {
        return;
    }
    shell.send(Event::SelectLayer(u8::try_from(dice.below(4)).unwrap()));
    // Those the Layers tab shows: the Part tab, or their own switches,
    // set the rest.
    let controls: Vec<LayerControl> = LayerControl::iter()
        .filter(|&control| section_in(control).is_some())
        .collect();
    let control = dice.pick(&controls);
    let layer = |dice: &mut Dice| u8::try_from(dice.below(4)).unwrap();
    let byte = |dice: &mut Dice, span: usize| u8::try_from(dice.below(span)).unwrap();
    match dice.below(20) {
        0 => shell.send(Event::ResetLayerControl(control)),
        1 => shell.send(Event::ResetLayer(layer(dice))),
        // Each of the Layers tab's own ways of writing, as well as a knob.
        8 => shell.send(Event::ResetLayerKeys),
        9 => shell.send(Event::ToggleFollowsModulation(layer(dice))),
        10 => shell.send(Event::ToggleLayer(layer(dice))),
        11 => {
            let low = byte(dice, 128);
            let high = low + byte(dice, usize::from(128 - low));
            shell.send(Event::SetLayerKeys { low, high });
        }
        12 => {
            let low = 1 + byte(dice, 127);
            let high = low + byte(dice, usize::from(128 - low));
            shell.send(Event::SetLayerVelocities { low, high });
        }
        13 => {
            let sections: Vec<Section> = Section::iter().collect();
            shell.send(Event::ResetSection(dice.pick(&sections)));
        }
        14 => {
            shell.send(Event::CopyLayer(layer(dice)));
            shell.send(Event::PasteLayer(layer(dice)));
        }
        15 => shell.send(Event::EditAllLayers(dice.below(2) == 0)),
        16 => shell.send(Event::StepWave(dice.below(2) == 0)),
        17 => shell.send(Event::ResetLayers),
        18 => route_change(shell, dice),
        _ => {
            let (low, high) = control.range();
            let span = usize::try_from(high - low).unwrap() + 1;
            let value = low + i16::try_from(dice.below(span)).unwrap();
            shell.send(Event::SetLayerControl { control, value });
        }
    }
}

/// A change to one of the sound's own modulation routes (not the red
/// pad's): one added or removed, a part of it set or put back.
fn route_change(shell: &mut Shell, dice: &mut Dice) {
    let route = u8::try_from(dice.below(4)).unwrap();
    let n = u8::try_from(dice.below(4)).unwrap();
    let part = match dice.below(4) {
        0 => RoutePart::Source,
        1 => RoutePart::Target(n),
        2 => RoutePart::Amount(n),
        _ => RoutePart::Switch {
            target: n,
            layer: u8::try_from(dice.below(4)).unwrap(),
        },
    };
    match dice.below(5) {
        0 => shell.send(Event::AddRoute),
        1 => shell.send(Event::RemoveRoute(route)),
        2 => shell.send(Event::ResetRoutePart { route, part }),
        _ => {
            let value = match part {
                RoutePart::Source => dice.pick(&layer::ROUTE_SOURCES.map(i16::from)),
                RoutePart::Target(_) => i16::try_from(dice.below(30)).unwrap(),
                RoutePart::Amount(_) => i16::try_from(dice.below(127)).unwrap() - 63,
                RoutePart::Switch { .. } => i16::try_from(dice.below(3)).unwrap(),
            };
            shell.send(Event::SetRoute { route, part, value });
        }
    }
}

/// The Layers tab's status: none once the sound's read.
fn layers_status(shell: &Shell) -> Option<LayersStatus> {
    shell
        .view()
        .editor
        .and_then(|e| e.layers)
        .and_then(|l| l.status)
}

/// A shell after a sound's picked and `changes` changes from `seed`
/// (`undo`: Undo and Redo among them), every sound let through.
fn run(seed: u64, changes: usize, undo: bool) -> Shell {
    let mut shell = with_a_sound();
    // What's shown checked against the keyboard every 10th change, not
    // every step: each check draws the whole view.
    shell.checks = Checks::Asked;
    let sounds = sounds();
    let mut dice = Dice::new(seed);
    for n in 0..changes {
        change(&mut shell, &mut dice, &sounds, undo);
        if n % 10 == 9 {
            shell.assert_shown_is_held();
        }
        // A drag ending now and then, among them: off the dice, so a seed
        // makes the same changes as before.
        if undo && n % 3 == 2 {
            shell.send(Event::DragEnded);
        }
        // And a change taken as a press of ↑ or ↓, its pause passing now
        // and then: a run of presses one step till a pause.
        if undo && n % 3 == 1 {
            shell.send(Event::Nudged);
        }
        if undo && n % 7 == 6 {
            shell.pass_waits_of(core::time::Duration::from_secs(1));
        }
    }
    shell.pass_time();
    shell.assert_shown_is_held();
    assert_one_form(&shell);
    shell
}

/// Launched with a sound playing, a keyboard connected: nothing to undo.
/// A sound's picked first as a part copied before any is has none, which
/// leaves the keyboard's own on it.
fn with_a_sound() -> Shell {
    // The same for every run: made once.
    static START: OnceLock<Option<Settings>> = OnceLock::new();
    let start = START.get_or_init(|| {
        let mut first = Shell::connected();
        first.send(Event::Select(sounds()[0]));
        first.saved
    });
    let mut shell = Shell::with_settings(start.clone());
    shell.connect_keyboard();
    // As kept, till a change is.
    shell.saved.clone_from(start);
    // A short list: every change redraws it (sounds are picked by id).
    shell.send(Event::Open(Place::Favourites));
    // Saved once a run's done (`pass_time`), as the app would after a
    // pause: not after every change.
    shell.saves_late = true;
    shell
}

/// Some sounds to pick from, from every bank (two drum kits among them):
/// listed once.
fn sounds() -> Vec<u32> {
    static SOUNDS: OnceLock<Vec<u32>> = OnceLock::new();
    SOUNDS
        .get_or_init(|| {
            let mut sounds: Vec<u32> = Shell::start().listed().into_iter().step_by(97).collect();
            sounds.extend(kits());
            sounds
        })
        .clone()
}

/// Two drum kits.
fn kits() -> Vec<u32> {
    static KITS: OnceLock<Vec<u32>> = OnceLock::new();
    KITS.get_or_init(|| {
        let shell = Shell::start();
        ["Pop Kit 1", "Standard Kit"]
            .map(|kit| shell.id_of(kit))
            .to_vec()
    })
    .clone()
}

/// Drum kit changes kept.
fn kit_edits(shell: &Shell) -> usize {
    shell.saved.as_ref().map_or(0, |saved| {
        saved.setup.parts.iter().map(|p| p.kit.len()).sum()
    })
}

/// The one form of a setup: no part's change equals that part's own
/// default (an effect's settings aside, kept as set), so two setups that
/// play the same are equal. Panics naming the first that isn't.
fn assert_one_form(shell: &Shell) {
    let Some(saved) = &shell.saved else { return };
    for (index, part) in saved.setup.parts.iter().enumerate() {
        let scope = Scope::Part(u8::try_from(index + 1).unwrap());
        for edit in &part.edits {
            assert!(
                matches!(edit.control, Control::EffectSetting(..))
                    || edit.value != edit.control.default(scope),
                "part {}: {:?} kept at its default",
                index + 1,
                edit.control
            );
        }
    }
}

/// Layer changes kept.
fn layer_edits(shell: &Shell) -> usize {
    shell.saved.as_ref().map_or(0, |saved| {
        saved.setup.parts.iter().map(|p| p.layers.len()).sum()
    })
}

#[test]
fn runs_of_changes_leave_the_keyboard_as_the_settings_kept_say() {
    let (mut layers, mut kits) = (0, 0);
    for seed in 1..=40 {
        let shell = run(seed, 60, false);
        layers += layer_edits(&shell);
        kits += kit_edits(&shell);
        let found = differences(&shell);
        assert!(found.is_empty(), "seed {seed}:\n{}", found.join("\n"));
    }
    assert!(layers > 20, "layers changed in the runs: {layers}");
    assert!(kits > 20, "drum kits changed in the runs: {kits}");
}

#[test]
fn undo_and_redo_among_them_leave_it_so_too() {
    let mut undone = 0;
    for seed in 1..=40 {
        let shell = run(seed, 80, true);
        undone += shell.undone;
        let found = differences(&shell);
        assert!(found.is_empty(), "seed {seed}:\n{}", found.join("\n"));
    }
    assert!(undone > 100, "steps undone: {undone}");
}

#[test]
fn undoing_every_step_goes_back_to_the_start_and_redoing_them_to_the_end() {
    for seed in 1..=20 {
        let mut shell = run(seed, 0, false);
        assert_eq!(shell.view().undo, None);
        let start = shell.saved.clone().unwrap();
        let mut dice = Dice::new(seed);
        let sounds = sounds();
        for _ in 0..40 {
            change(&mut shell, &mut dice, &sounds, false);
        }
        shell.pass_time();
        let end = shell.saved.clone().unwrap();

        let mut steps = 0;
        while shell.view().undo.is_some() {
            shell.send(Event::Undo);
            shell.pass_time();
            steps += 1;
            assert!(steps <= 100, "seed {seed}: undo runs on");
        }
        let undone = shell.saved.clone().unwrap();
        assert_eq!(undone.setup, start.setup, "seed {seed}: what plays");
        assert_eq!(undone.presets, start.presets, "seed {seed}: the presets");
        let found = differences(&shell);
        assert!(
            found.is_empty(),
            "seed {seed} undone:\n{}",
            found.join("\n")
        );

        while shell.view().redo.is_some() {
            shell.send(Event::Redo);
            shell.pass_time();
        }
        let redone = shell.saved.clone().unwrap();
        assert_eq!(redone.setup, end.setup, "seed {seed}: redone");
        assert_eq!(redone.presets, end.presets, "seed {seed}: presets redone");
        let found = differences(&shell);
        assert!(
            found.is_empty(),
            "seed {seed} redone:\n{}",
            found.join("\n")
        );
    }
}
