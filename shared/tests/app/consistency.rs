//! Whatever the run of changes, the keyboard ends as the settings kept
//! say: sending them whole to a keyboard just connected leaves it the
//! same. Checked on the simulated keyboard ([`Keyboard`]).

use crate::{shell::*, sim::*};

/// Parts playing.
fn parts(shell: &Shell) -> usize {
    shell.view().layout.zones.len()
}

/// A part, from 0, of those playing.
fn part(shell: &Shell, dice: &mut Dice) -> u8 {
    u8::try_from(dice.below(parts(shell))).unwrap()
}

/// One change, any of those the parts and presets take.
fn change(shell: &mut Shell, dice: &mut Dice, sounds: &[u32]) {
    let controls: Vec<Control> = Control::part_controls().collect();
    match dice.below(15) {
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
            shell.send(Event::Open(Place::All));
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

/// What the keyboard has after `changes` changes from `seed`, what a
/// keyboard sent the same settings whole has, the parts playing and how
/// many layer changes are kept.
fn after_changes(seed: u64, changes: usize) -> (Keyboard, Keyboard, u8, usize) {
    let mut shell = Shell::connected();
    let sounds: Vec<u32> = shell.listed().into_iter().step_by(97).collect();
    let mut dice = Dice::new(seed);
    // A sound picked first: a part copied before any is has none, which
    // leaves the keyboard's own on it.
    shell.send(Event::Select(sounds[0]));
    for _ in 0..changes {
        change(&mut shell, &mut dice, &sounds);
    }
    // Every sound let through, as the pace allows.
    shell.pass_time();
    let run = Keyboard::from_sent(&shell);

    let mut whole = Shell::with_settings(shell.saved.clone());
    whole.connect_keyboard();
    let parts = u8::try_from(parts(&shell)).unwrap();
    let layer_edits = shell.saved.as_ref().map_or(0, |saved| {
        saved.setup.parts.iter().map(|p| p.layers.len()).sum()
    });
    (run, Keyboard::from_sent(&whole), parts, layer_edits)
}

#[test]
fn runs_of_changes_leave_the_keyboard_as_the_settings_kept_say() {
    let mut layer_edits = 0;
    for seed in 1..=40 {
        let (changed, whole, parts, layers) = after_changes(seed, 60);
        layer_edits += layers;
        let differences = changed.differences(&whole, parts);
        assert!(
            differences.is_empty(),
            "seed {seed}, {parts} parts:\n{}",
            differences.join("\n")
        );
    }
    assert!(
        layer_edits > 40,
        "layers changed in the runs: {layer_edits}"
    );
}
