//! The Effects sheet: the parts, the multi-effects they go through, the
//! keyboard effect after them, the chorus and reverb, and the settings of
//! whichever is picked.

use super::*;
#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use crate::words;

/// The part's settings the sheet shows: which effect it goes through, then
/// its sends.
const ROUTE: Control = Control::Effect;
const SENDS: [Control; 2] = [Control::ReverbSend, Control::ChorusSend];

/// Effect 3's line on its block: the keyboard's own Func + red pads
/// change it.
const KEYS: &str = "Set on the keyboard";

/// Effect 3's note: the keyboard's Func + red pads share it.
const PADS: &str =
    "Func + the red pads on the keyboard switch it on and off and change one of its settings.";

/// The Effects sheet.
pub(super) fn effects_view(model: &Model) -> EffectsView {
    let parts: Vec<EffectPartView> = (0..model.parts.len())
        .map(|index| part_view(model, index))
        .collect();
    let flow = parts
        .iter()
        .map(|part| match (part.route, model.chained()) {
            (Unit::One, true) => format!("{} through Effect 1, 2 and 3", part.title),
            (Unit::Two, true) => format!("{} through Effect 2 and 3", part.title),
            (Unit::Keyboard, true) => format!("{} through Effect 3 only", part.title),
            (Unit::Keyboard, false) => format!("{} straight to Effect 3", part.title),
            (unit, false) => format!("{} through {}", part.title, unit.title()),
        })
        .collect::<Vec<_>>()
        .join("; ");
    let units: Vec<EffectBlockView> = [Unit::One, Unit::Two]
        .map(|unit| unit_view(model, unit))
        .into();
    let keyboard = unit_view(model, Unit::Keyboard);
    let sends: Vec<EffectBlockView> = [EffectBlock::Chorus, EffectBlock::Reverb]
        .into_iter()
        .filter_map(|block| send_view(model, block))
        .collect();
    let chain = Control::EffectChain;
    let edited = units
        .iter()
        .chain(&sends)
        .chain([&keyboard])
        .any(|block| block.edited)
        || model.value(chain) != model.default_value(chain);
    EffectsView {
        units,
        keyboard,
        chain: control_view(model, chain),
        chained: model.chained(),
        routes: routes(model.chained()),
        sends,
        groups: picked_groups(model),
        edited,
        flow,
        parts,
    }
}

/// Where the part being edited's sound goes, for the Part tab's line:
/// `Effect 1 · Reverb 75 · Chorus 0`.
pub(super) fn effects_line(model: &Model) -> String {
    format!(
        "{} · {}",
        route_name(route(model, model.editing()), model.chained()),
        sends(model, model.editing())
    )
}

/// The effect part `index` goes through.
fn route(model: &Model, index: usize) -> Unit {
    Unit::routed(model.part_value(index, Control::Effect))
}

/// What a part going through `route` passes on its way to the keyboard
/// effect: in a chain, Effect 1 then 2, or beside those it skips.
fn through(route: Unit, chained: bool) -> Vec<FlowStop> {
    Vec::from(match (route, chained) {
        (Unit::One, true) => &[FlowStop::Unit(Unit::One), FlowStop::Unit(Unit::Two)][..],
        (Unit::Two, true) => &[FlowStop::PastEffect1, FlowStop::Unit(Unit::Two)],
        (Unit::Keyboard, true) => &[FlowStop::PastEffect1, FlowStop::PastEffect2],
        (Unit::Keyboard, false) => &[FlowStop::Straight],
        (Unit::One, false) => &[FlowStop::Unit(Unit::One)],
        (Unit::Two, false) => &[FlowStop::Unit(Unit::Two)],
    })
}

/// The effects a part can go through, for its menu.
fn routes(chained: bool) -> Vec<ChoiceView> {
    Unit::ALL
        .into_iter()
        .map(|unit| ChoiceView {
            value: unit.route_value(),
            label: route_name(unit, chained).into(),
            group: String::new(),
        })
        .collect()
}

/// A route as the part's Effect choice names it, with the effects wired
/// as `chained`.
pub(super) const fn route_name(unit: Unit, chained: bool) -> &'static str {
    match unit {
        Unit::Keyboard if chained => "Effect 3 only",
        Unit::Keyboard => "No effect",
        unit => unit.title(),
    }
}

/// Part `index`'s sends: `Reverb 75 · Chorus 0`.
fn sends(model: &Model, index: usize) -> String {
    [Control::ReverbSend, Control::ChorusSend]
        .map(|control| {
            let value = model.part_value(index, control);
            format!("{} {}", send_name(control), control.text(value))
        })
        .join(" · ")
}

/// `Reverb`, for its send.
const fn send_name(control: Control) -> &'static str {
    match control {
        Control::ChorusSend => words::CHORUS,
        _ => words::REVERB,
    }
}

fn part_view(model: &Model, index: usize) -> EffectPartView {
    let part = u8::try_from(index).unwrap_or_default();
    EffectPartView {
        part,
        title: part_label(index),
        sound: model
            .sound(index)
            .map_or_else(|| "—".into(), |patch| patch.name.clone()),
        route: route(model, index),
        effect: model.part_value(index, Control::Effect),
        through: through(route(model, index), model.chained()),
        sends: sends(model, index),
        selected: matches!(model.effect_block, EffectBlock::Part(_)) && index == model.editing(),
        edited: SENDS.iter().chain([&ROUTE]).any(|&control| {
            model.part_value(index, control) != control.default(parts::scope(index))
        }),
        muted: model.parts[index].silent(),
    }
}

/// A multi-effect's block.
fn unit_view(model: &Model, unit: Unit) -> EffectBlockView {
    let block = EffectBlock::Unit(unit);
    let kind = Control::EffectType(unit);
    let users: Vec<usize> = (0..model.parts.len())
        .filter(|&index| route(model, index) == unit)
        .collect();
    // In a chain, also those that join before it.
    let reached = (0..model.parts.len()).any(|index| model.reaches(index, unit));
    let detail = match (model.effect(unit), unit) {
        (Some(kind), _) => kind
            .settings
            .iter()
            .enumerate()
            .take(1)
            .map(|(n, param)| {
                let value = model.value(setting(unit, n));
                format!("{} {}", sentence(param.label), param.text(value))
            })
            .chain((unit == Unit::Keyboard).then(|| KEYS.into()))
            .collect::<Vec<_>>()
            .join(" · "),
        // The keyboard's own: its Func + red pads change it.
        (None, Unit::Keyboard) => KEYS.into(),
        // Left to the sound: the first part through it, whose own it plays.
        (None, _) => users.first().map_or_else(
            || {
                if reached {
                    "No part joins here".into()
                } else {
                    "No part goes through it".into()
                }
            },
            |&index| {
                model.sound(index).map_or_else(
                    || format!("{}'s sound's own", part_label(index)),
                    |patch| format!("{}'s own", patch.name),
                )
            },
        ),
    };
    let settings = model.effect(unit).map_or(0, |kind| kind.settings.len());
    // A sound's own effect brings its own sends; off sends nothing.
    let feeds = if model.effect(unit).is_some() {
        effect_sends(unit)
            .into_iter()
            .filter(|&(_, control)| model.value(control) > 0)
            .map(|(block, _)| block)
            .collect()
    } else {
        Vec::new()
    };
    EffectBlockView {
        block,
        name: unit.title().into(),
        summary: kind.text(model.value(kind)),
        detail,
        on: match unit {
            Unit::Keyboard => model.effect(unit).is_some(),
            _ => reached,
        },
        selected: model.effect_block == block,
        edited: Control::of_effect(unit, settings)
            .any(|control| model.value(control) != model.default_value(control)),
        // An effect with its own type: one left to the sound, or off, has
        // nothing to give another.
        copyable: model.effect(unit).is_some(),
        resettable: model.resettable(block),
        feeds,
    }
}

/// Effect `unit`'s sends, each with the block it reaches: the reverb, then
/// the chorus, as a part's are.
const fn effect_sends(unit: Unit) -> [(EffectBlock, Control); 2] {
    [
        (EffectBlock::Reverb, Control::EffectReverb(unit)),
        (EffectBlock::Chorus, Control::EffectChorus(unit)),
    ]
}

/// Effect `unit`'s `n`th setting.
fn setting(unit: Unit, n: usize) -> Control {
    Control::EffectSetting(unit, u8::try_from(n).unwrap_or_default())
}

/// The chorus's or reverb's block.
fn send_view(model: &Model, block: EffectBlock) -> Option<EffectBlockView> {
    let group = Control::send_group(block)?;
    let SendControls {
        switch,
        kind,
        level,
    } = Control::send_controls(block)?;
    let on = model.value(switch) == 1;
    Some(EffectBlockView {
        block,
        name: group.title.into(),
        summary: if on {
            kind.text(model.value(kind))
        } else {
            words::OFF.into()
        },
        detail: if on {
            format!("Level {}", level.text(model.value(level)))
        } else {
            String::new()
        },
        on,
        selected: model.effect_block == block,
        edited: group
            .controls
            .iter()
            .any(|&control| model.value(control) != model.default_value(control)),
        copyable: false,
        resettable: model.resettable(block),
        feeds: Vec::new(),
    })
}

/// The settings of the block picked.
fn picked_groups(model: &Model) -> Vec<GroupView> {
    match model.effect_block {
        EffectBlock::Part(_) => part_groups(model),
        EffectBlock::Unit(unit) => effect_groups(model, unit),
        block @ (EffectBlock::Chorus | EffectBlock::Reverb) => {
            groups(model, &Vec::from_iter(Control::send_group(block)))
        }
    }
}

/// The part being edited's way to the effects: which one, then its sends.
fn part_groups(model: &Model) -> Vec<GroupView> {
    let index = model.editing();
    let sound = model
        .sound(index)
        .map_or("the keyboard's sound", |patch| patch.name.as_str());
    let card = |title: String, note: &str, controls: &[Control]| GroupView {
        icon: CardIcon::None,
        lines: Vec::new(),
        title,
        note: note.into(),
        controls: controls
            .iter()
            .map(|&control| control_view(model, control))
            .collect(),
        envelope: Vec::new(),
        steps: Vec::new(),
        steps_from: 0,
    };
    Vec::from([
        card(
            format!("{} · {sound}", part_label(index)),
            "Effect 1 or 2: through that effect, then Effect 3. None: through Effect 3 alone.",
            &[ROUTE],
        ),
        card(
            words::SENDS.into(),
            "How much of the part reaches the reverb and chorus.",
            &SENDS,
        ),
    ])
}

/// An effect's cards: its type on its own, then its type's settings in
/// their sections.
fn effect_groups(model: &Model, unit: Unit) -> Vec<GroupView> {
    let kind = model.effect(unit);
    let settings = kind.map_or(&[][..], |kind| kind.settings);
    let card = |title: &str, note: &str, controls: Vec<ControlView>| GroupView {
        icon: CardIcon::None,
        lines: Vec::new(),
        title: title.into(),
        note: note.into(),
        controls,
        envelope: Vec::new(),
        steps: Vec::new(),
        steps_from: 0,
    };
    // What the unit is for, while there's room: no settings beside it. The
    // keyboard effect's is always there: the keyboard's own Func + red pads
    // change it, and the app can't see them do it.
    let note = match (kind, unit) {
        (Some(_), Unit::Keyboard) => PADS.into(),
        (None, Unit::Keyboard) if model.chained() => {
            format!("Last in the chain, after Effect 1 and 2. {PADS}")
        }
        (None, Unit::Keyboard) => format!("After Effect 1 and 2, on every part. {PADS}"),
        (Some(_), _) => String::new(),
        (None, _) => {
            "For the parts set to it. From sound: the effect the first such part's sound comes with."
                .into()
        }
    };
    let type_card = card(
        unit.title(),
        &note,
        Vec::from([control_view(model, Control::EffectType(unit))]),
    );
    let sections = kind.map(EffectType::sections).unwrap_or_default();
    // Each card with its section, for where the controls and sends go.
    let mut cards: Vec<(Option<Card>, GroupView)> = iter::once((None, type_card))
        .chain(sections.into_iter().map(|(section, members)| {
            let title = section.title();
            let controls = members
                .into_iter()
                .map(|n| {
                    // Heard only while its switch is on: a filter's cutoff.
                    let active = kind
                        .and_then(|kind| kind.needs(&settings[n]))
                        .is_none_or(|switch| model.value(setting(unit, switch)) != 0);
                    effect_setting_view(model, setting(unit, n), &settings[n], title, active)
                })
                .collect();
            // A pattern's steps (the slicer's) as bars to draw, as the step
            // LFO's.
            let card = if section == Card::Pattern {
                let (note, from) = match kind.map(|kind| kind.name) {
                    Some(words::STEP_PAN) => (
                        "Where each step sits, in turn: above the line right, below it left.",
                        64,
                    ),
                    Some(words::STEP_FILTER) => {
                        ("How far the filter opens at each step, in turn.", 0)
                    }
                    _ => ("How loud each slice of the sound is, in turn.", 0),
                };
                GroupView {
                    steps: controls,
                    steps_from: from,
                    ..card(title, note, Vec::new())
                }
            } else {
                card(title, "", controls)
            };
            (Some(section), card)
        }))
        .collect();
    // What moves its settings while playing, before its EQ and output.
    if let Some(kind) = kind {
        let at = cards
            .iter()
            .position(|(section, _)| matches!(section, Some(Card::Eq | Card::Output)))
            .unwrap_or(cards.len());
        cards.insert(at, (None, controls_card(model, unit, kind)));
    }
    // Where its sound goes on to, with its level: in its Output card, last.
    if kind.is_some() {
        let sends = effect_sends(unit).map(|(_, control)| control_view(model, control));
        match cards.last_mut() {
            Some((Some(Card::Output), output)) => output.controls.extend(sends),
            _ => cards.push((
                Some(Card::Output),
                card(Card::Output.title(), "", sends.into()),
            )),
        }
    }
    cards.into_iter().map(|(_, card)| card).collect()
}

/// The card of an effect's controls, a line each: what drives it, what
/// it moves and how far. Those in use, and one more while there's one.
fn controls_card(model: &Model, unit: Unit, kind: &EffectType) -> GroupView {
    let used = |n: u8| model.value(Control::EffectControlSource(unit, n)) != 0;
    let spare = (0..EFFECT_CONTROLS).find(|&n| !used(n));
    let shown = (0..EFFECT_CONTROLS)
        .filter(|&n| used(n) || Some(n) == spare)
        .collect::<Vec<u8>>();
    let rows: Vec<[ControlView; 3]> = shown
        .into_iter()
        .map(|n| {
            let on = used(n);
            let source = ControlView {
                label: format!("Control {}", n + 1),
                ..control_view(model, Control::EffectControlSource(unit, n))
            };
            let target = control_target_view(model, unit, n, kind);
            let amount = control_view(model, Control::EffectControlAmount(unit, n));
            [
                source,
                ControlView {
                    active: on,
                    ..target
                },
                ControlView {
                    active: on,
                    ..amount
                },
            ]
        })
        .collect();
    GroupView {
        icon: CardIcon::None,
        lines: rows.iter().map(|[source, ..]| source.setting).collect(),
        title: CONTROLS.into(),
        note: "The pads, a pedal or a controller moving its settings while you play.".into(),
        controls: rows.into_iter().flatten().collect(),
        envelope: Vec::new(),
        steps: Vec::new(),
        steps_from: 0,
    }
}

/// What effect control `n` moves: off, or one of what its type lets a
/// control move.
fn control_target_view(model: &Model, unit: Unit, n: u8, kind: &EffectType) -> ControlView {
    let control = Control::EffectControlTarget(unit, n);
    let value = model.value(control);
    let choices: Vec<ChoiceView> = iter::once(words::OFF)
        .chain(kind.controls().iter().copied())
        .zip(0..)
        .map(|(label, value)| ChoiceView {
            value,
            label: label.into(),
            group: String::new(),
        })
        .collect();
    ControlView {
        text: choices
            .iter()
            .find(|choice| choice.value == value)
            .map_or_else(String::new, |choice| choice.label.clone()),
        max: i16::try_from(choices.len()).unwrap_or(1) - 1,
        choices,
        kind: ControlKind::Choices,
        ..control_view(model, control)
    }
}

/// The card of an effect's controls.
const CONTROLS: &str = "Controls";

/// An effect's setting, as its type has it, in the card called `section`.
fn effect_setting_view(
    model: &Model,
    control: Control,
    param: &Param,
    section: &str,
    active: bool,
) -> ControlView {
    let value = model.value(control);
    let (min, max) = param.range();
    let named = match param.scale {
        Scale::Switch => Choices::Switch(&[words::OFF, words::ON]),
        _ => Choices::Named(param.names()),
    };
    // Two choices that aren't a switch (White, Pink): both shown, as one
    // pad naming only the value picked doesn't say what else there is.
    let kind = match param.scale {
        Scale::Named([_, _]) => ControlKind::Choices,
        _ => kind(named, value, false),
    };
    ControlView {
        setting: Setting::Part(control),
        label: short_label(section, param.label),
        text: param.text(value),
        value,
        min,
        max,
        edited: value != model.default_value(control),
        active,
        sound_value: None,
        choices: choices(named),
        kind,
    }
}

/// A setting's label in its card, without what the card's title says
/// already: Reverse feedback in Reverse is Feedback, Pitch 1 in Voice 1
/// Pitch.
fn short_label(section: &str, label: &str) -> String {
    let rest = label
        .strip_prefix(section)
        .or_else(|| label.strip_prefix(&*section.to_uppercase()))
        .and_then(|rest| rest.strip_prefix(' '));
    if let Some(rest) = rest {
        let mut chars = rest.chars();
        return chars.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(chars).collect()
        });
    }
    // Voice 1's settings, each ending in 1.
    match section.rsplit_once(' ') {
        Some((_, number)) if number.parse::<u8>().is_ok() => label
            .strip_suffix(number)
            .and_then(|rest| rest.strip_suffix(' '))
            .unwrap_or(label)
            .into(),
        _ => label.into(),
    }
}

/// A label in sentence case, as the settings lines say it: "Pre-delay".
fn sentence(label: &str) -> String {
    let lower = label.to_lowercase();
    let mut chars = lower.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
