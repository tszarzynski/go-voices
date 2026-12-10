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
    match dice.below(if undo { 21 } else { 17 }) {
        15 | 16 => effect_change(shell, dice),
        17 | 18 => {
            if shell.view().undo.is_some() {
                shell.undone += 1;
            }
            shell.send(Event::Undo);
        }
        19 | 20 => shell.send(Event::Redo),
        0 | 1 => shell.send(Event::Select(dice.pick(sounds))),
        12..=14 => layer_change(shell, dice),
        2 => shell.send(Event::EditPart(part(shell, dice))),
        3 => {
            let control = dice.pick(&controls);
            let (low, high) = control.range();
            let span = usize::try_from(high - low).unwrap() + 1;
            let value = low + i16::try_from(dice.below(span)).unwrap();
            shell.send(Event::SetControl { control, value });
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
            let id = presets[dice.below(presets.len())].id;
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
            shell.send(Event::SetControl { control, value });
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
    match dice.below(4) {
        0 => shell.send(Event::ResetLayerControl(control)),
        1 => shell.send(Event::ResetLayer(u8::try_from(dice.below(4)).unwrap())),
        _ => {
            let (low, high) = control.range();
            let span = usize::try_from(high - low).unwrap() + 1;
            let value = low + i16::try_from(dice.below(span)).unwrap();
            shell.send(Event::SetLayerControl { control, value });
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
    let sounds = sounds();
    let mut dice = Dice::new(seed);
    for _ in 0..changes {
        change(&mut shell, &mut dice, &sounds, undo);
    }
    shell.pass_time();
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

/// Some sounds to pick from, from every bank: listed once.
fn sounds() -> Vec<u32> {
    static SOUNDS: OnceLock<Vec<u32>> = OnceLock::new();
    SOUNDS
        .get_or_init(|| Shell::start().listed().into_iter().step_by(97).collect())
        .clone()
}

/// `setup` without settings at their part's own: the same, as the app
/// plays it, as it is with them.
fn tidy(setup: &Setup) -> Setup {
    let mut setup = setup.clone();
    for (index, part) in setup.parts.iter_mut().enumerate() {
        let scope = Scope::Part(u8::try_from(index + 1).unwrap());
        part.edits
            .retain(|edit| edit.value != edit.control.default(scope));
    }
    setup
}

/// Layer changes kept.
fn layer_edits(shell: &Shell) -> usize {
    shell.saved.as_ref().map_or(0, |saved| {
        saved.setup.parts.iter().map(|p| p.layers.len()).sum()
    })
}

#[test]
fn runs_of_changes_leave_the_keyboard_as_the_settings_kept_say() {
    let mut layers = 0;
    for seed in 1..=40 {
        let shell = run(seed, 60, false);
        layers += layer_edits(&shell);
        let found = differences(&shell);
        assert!(found.is_empty(), "seed {seed}:\n{}", found.join("\n"));
    }
    assert!(layers > 40, "layers changed in the runs: {layers}");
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
        assert_eq!(
            tidy(&undone.setup),
            tidy(&start.setup),
            "seed {seed}: what plays"
        );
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
        assert_eq!(tidy(&redone.setup), tidy(&end.setup), "seed {seed}: redone");
        assert_eq!(redone.presets, end.presets, "seed {seed}: presets redone");
        let found = differences(&shell);
        assert!(
            found.is_empty(),
            "seed {seed} redone:\n{}",
            found.join("\n")
        );
    }
}
