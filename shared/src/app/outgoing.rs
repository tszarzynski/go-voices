#![deny(clippy::wildcard_enum_match_arm)]
//! What goes to the keyboards: a part's sound and settings, the whole state, and sending it, paced.

use core::time::Duration;

use super::*;

/// Every setting of part `index`, changed or the keyboard's own; not its
/// octave, which is in its zone and goes with the keys.
pub(super) fn every_setting(model: &Model, index: usize) -> Edits {
    Control::part_controls()
        .filter(|&control| control != Control::Octave)
        .map(|control| (control, model.part_value(index, control)))
        .collect()
}

/// The whole keyboard's settings to write: every one (`all`, a preset
/// recalled: the last one's may be on the keyboard), or on connect, the
/// tempo and the reverb's and chorus's types and settings only if changed
/// or written since launch (the keyboard keeps its own otherwise).
pub(super) fn keyboard_settings(model: &Model, all: bool) -> Edits {
    // Not the keyboard's own preferences (its menu sets them too), nor the
    // effects', written with each effect.
    Control::keyboard_controls()
        .filter(|control| !matches!(control.target(), Target::Effect(_)))
        .filter(|&control| {
            all || matches!(control.target(), Target::Keyboard(_)) && control != Control::Tempo
                || model.value(control) != model.default_value(control)
                || model.touched.contains(&control)
        })
        .map(|control| (control, model.value(control)))
        .collect()
}

/// A part's sound (as `patch`), these settings, then its changed layers
/// (or kit),
/// written to the part it plays on now. The settings go after the sound:
/// the keyboard may reset a part's settings when its patch changes.
pub(super) fn part_bytes(model: &Model, index: usize, patch: Vec<u8>, settings: &Edits) -> Vec<u8> {
    let mut bytes = patch;
    bytes.extend(go_keys::settings(
        Scope::Part(parts::number(index)),
        settings,
    ));
    // After the settings: a muted part stays silent whatever its level.
    if model.parts[index].silent() {
        bytes.extend(level(model, index));
    }
    let layers = model.parts[index].layers.bytes();
    if !layers.is_empty() {
        bytes.extend(go_keys::sound_bytes(parts::number(index), &layers));
    }
    let kit = model.parts[index].kit.bytes();
    if !kit.is_empty() {
        bytes.extend(go_keys::kit_bytes(parts::number(index), &kit));
    }
    bytes.extend(layers::solo_again(model, index));
    bytes.extend(chorus_layers(model, index));
    bytes
}

/// A part with its chorus send up: its sound's layers opened to the chorus,
/// as a new sound's may send it none; not a layer whose chorus is set in
/// the Layers tab.
pub(super) fn chorus_layers(model: &Model, index: usize) -> Vec<u8> {
    if model.part_value(index, Control::ChorusSend) > 0 {
        go_keys::layers_to_chorus(
            parts::number(index),
            model.parts[index].layers.chorus_unset(),
        )
    } else {
        Vec::new()
    }
}

/// A part's sound and every one of its settings, written to the part it
/// plays on now, which may have been left with another sound's.
pub(super) fn whole_part(model: &Model, index: usize) -> Vec<u8> {
    let patch = model
        .sound(index)
        .map(|patch| go_keys::part_patch(parts::number(index), patch))
        .unwrap_or_default();
    part_bytes(model, index, patch, &every_setting(model, index))
}

/// A part's new sound and its changed settings. The first part's sound goes
/// as bank select and program change on the channel, which reaches part 1;
/// with more parts, it's written to its part directly, like the others.
pub(super) fn sound(model: &Model, index: usize) -> Vec<u8> {
    let mut patch = Vec::new();
    if let Some(sound) = model.sound(index) {
        if index == 0 {
            patch.extend(sound.select_bytes(model.channel));
        }
        if model.parts.len() > 1 {
            patch.extend(go_keys::part_patch(parts::number(index), sound));
        }
    }
    part_bytes(model, index, patch, &model.parts[index].edits)
}

/// After parts move: every part's sound and settings where it plays now,
/// the keys, and every other part off.
pub(super) fn everything(model: &Model) -> Vec<u8> {
    let mut bytes: Vec<u8> = (0..model.parts.len())
        .flat_map(|index| whole_part(model, index))
        .collect();
    bytes.extend(effect_sources(model));
    bytes.extend(parts::zones(model));
    bytes.extend(parts::others_off(model));
    bytes
}

/// Effect `unit` as the app has it: its type and settings; or the sound's
/// own (Effect 1 and 2, taken from the part that picks it), or off. The
/// sound's own or off doesn't follow the pads, as on the GO:KEYS (every
/// control channel off, read 4 December 2026).
pub(super) fn effect_unit(model: &Model, unit: Unit) -> Vec<u8> {
    let Some(kind) = model.effect(unit) else {
        let mut bytes = go_keys::effect(unit, None);
        bytes.extend(effect_source(model, unit));
        bytes.extend(go_keys::effect_channel(unit, None));
        return bytes;
    };
    let parameters = kind.parameters(
        |param| model.value(Control::EffectSetting(unit, param.slot)),
        model.keyboard_tempo(),
    );
    let sends = go_keys::Sends {
        chorus: model.value(Control::EffectChorus(unit)),
        reverb: model.value(Control::EffectReverb(unit)),
    };
    let slots = |control: fn(Unit, u8) -> Control| {
        core::array::from_fn(|n| model.value(control(unit, u8::try_from(n).unwrap_or_default())))
    };
    let controls = go_keys::Controls {
        sources: slots(Control::EffectControlSource),
        targets: slots(Control::EffectControlTarget),
        amounts: slots(Control::EffectControlAmount),
    };
    let mut bytes = go_keys::effect(unit, Some((kind.number, &parameters, sends, controls)));
    bytes.extend(effect_channel(model, unit));
    bytes
}

/// Every effect: each one (`all`, a preset recalled), or on connect only
/// those set or written since launch (the keyboard keeps its own).
pub(super) fn effect_units(model: &Model, all: bool) -> Vec<u8> {
    Unit::ALL
        .into_iter()
        .filter(|&unit| {
            let kind = Control::EffectType(unit);
            all || model.value(kind) != 0 || model.touched.contains(&kind)
        })
        .flat_map(|unit| effect_unit(model, unit))
        .collect()
}

/// Where Effect 1 and 2, left to the sound, take it from: the first part
/// to pick each. Then each effect's control channel, which follows the
/// same part; then
/// the chorus's and reverb's, the first part's sound's when set to From sound.
pub(super) fn effect_sources(model: &Model) -> Vec<u8> {
    let mut bytes: Vec<u8> = [Unit::One, Unit::Two]
        .into_iter()
        .flat_map(|unit| effect_source(model, unit))
        .chain(
            Unit::ALL
                .into_iter()
                .flat_map(|unit| effect_channel(model, unit)),
        )
        .collect();
    bytes.extend(shared_sources(model, false));
    bytes.extend(solo(model));
    bytes
}

/// The part soloed, where it plays now, or none; once one was soloed since
/// launch (the keyboard has none otherwise).
pub(super) fn solo(model: &Model) -> Vec<u8> {
    if !model.solo_set {
        return Vec::new();
    }
    let soloed = model.parts.iter().position(|part| part.soloed);
    go_keys::solo(soloed.map(parts::number))
}

/// Where the chorus and reverb take their type and settings from: the part
/// playing the first part, for one set to From sound; else their own. Written
/// with `all` (a whole setup replacing another, whose may be on the
/// keyboard), or with one at From sound or either type set since launch: the
/// keyboard keeps its own otherwise.
pub(super) fn shared_sources(model: &Model, all: bool) -> Vec<u8> {
    let sound_s = |control: Control, value: i16| {
        (model.value(control) == value && !model.parts.is_empty()).then(|| parts::number(0))
    };
    let chorus = sound_s(Control::ChorusType, crate::part::SOUND_S_CHORUS);
    let reverb = sound_s(Control::ReverbType, crate::part::SOUND_S_REVERB);
    let touched = [Control::ChorusType, Control::ReverbType]
        .iter()
        .any(|control| model.touched.contains(control));
    if chorus.is_none() && reverb.is_none() && !touched && !all {
        return Vec::new();
    }
    go_keys::shared_sources(chorus, reverb)
}

/// The channel effect `unit`'s controls listen on, if it's a type the app
/// sets: that of a part the keys play, as the pads send only on those
/// (a muted one's too). The first part through it the keys play (the
/// keyboard effect: every part is; in a chain, those that join at it or
/// before); with none, as when its parts are Looper tracks played only
/// from MIDI, the first part the keys play, so the red pad still reaches
/// it; none with no part through it. Left alone for a sound's own effect,
/// its channel off since [`effect_unit`] wrote it.
fn effect_channel(model: &Model, unit: Unit) -> Vec<u8> {
    if model.effect(unit).is_none() {
        return Vec::new();
    }
    let through = |index: usize| match unit {
        Unit::Keyboard => true,
        Unit::One | Unit::Two => model.reaches(index, unit),
    };
    let keys = parts::on_keys(model);
    let all = 0..model.parts.len();
    let first = all.clone().find(|&index| through(index)).map(|first| {
        all.clone()
            .find(|&index| through(index) && keys[index])
            .or_else(|| all.clone().find(|&index| keys[index]))
            .unwrap_or(first)
    });
    go_keys::effect_channel(unit, first.map(parts::number))
}

/// The parts' zones, then each effect's control channel, which follows
/// the parts the keys play.
pub(super) fn keys(model: &Model) -> Vec<u8> {
    let mut bytes = parts::zones(model);
    bytes.extend(
        Unit::ALL
            .into_iter()
            .flat_map(|unit| effect_channel(model, unit)),
    );
    bytes
}

/// Where effect `unit` takes the sound's own from, if it's left to the
/// sound: the first part to pick it; with none, nowhere, passing the sound
/// through unchanged (in a chain, parts joining before it go through it).
/// Nothing for the keyboard effect.
fn effect_source(model: &Model, unit: Unit) -> Vec<u8> {
    if unit == Unit::Keyboard || model.effect(unit).is_some() {
        return Vec::new();
    }
    (0..model.parts.len())
        .find(|&index| model.part_value(index, Control::Effect) == i16::from(unit.index()))
        .map_or_else(
            || go_keys::effect_thru(unit),
            |index| go_keys::effect_source(unit, parts::number(index)),
        )
}

/// Everything a keyboard needs to play as the app has it: Patch Remain on,
/// which picks rely on for held notes; every part and every setting, as
/// they may have changed while it was away; and every other part off, as
/// it may still be split from before.
pub(super) fn state(model: &Model) -> Vec<u8> {
    let mut bytes = go_keys::patch_remain();
    bytes.extend(everything(model));
    bytes.extend(go_keys::settings(
        Scope::Keyboard,
        &keyboard_settings(model, false),
    ));
    bytes.extend(effect_units(model, false));
    bytes
}

/// The time between messages to a keyboard: a GO:KEYS loses `SysEx` sent
/// faster (checked: a few KB at once lost messages; one every 10 ms lost
/// none of 16 KB).
pub(super) const GAP: Duration = Duration::from_millis(10);

/// Sends these bytes, if any, to every connected keyboard: not to a P-6,
/// which the looper alone talks to.
pub(super) fn send(model: &mut Model, bytes: &[u8]) -> Command<Effect, Event> {
    let devices = model.keyboard_links();
    send_to(model, &devices, bytes)
}

/// Sends these bytes to every connected keyboard now, ahead of anything
/// waiting its turn: for Stop Sound, which mustn't wait behind a backlog of
/// settings. Channel messages, which the GO:KEYS takes back to back.
pub(super) fn send_now(model: &Model, bytes: &[u8]) -> Command<Effect, Event> {
    let bytes: Vec<u8> = go_keys::outgoing(bytes)
        .into_iter()
        .flat_map(|message| message.bytes)
        .collect();
    // Not to a P-6, which the looper alone talks to.
    Command::all(
        model
            .keyboards()
            .map(|device| model.midi.send_now(device, &bytes)),
    )
}

/// How long a kit's read waits for a reply before taking those still out
/// as lost: a block comes back in well under a tenth of this.
pub(super) const KIT_WAIT: Duration = Duration::from_millis(1500);

/// A check, after [`KIT_WAIT`], that a kit's read asked more of got some.
fn kit_check(model: &mut Model) -> Command<Effect, Event> {
    let Some((read, heard)) = layers::take_kit_check(model) else {
        return Command::done();
    };
    let (timer, _) = crux_time::clock::Time::notify_after(KIT_WAIT);
    timer.then_send(move |_| Event::CheckKitRead { read, heard })
}

/// Sends these bytes, if any, to these keyboards: whole messages, each data
/// set keyed by where it writes, so a newer one for the same place replaces
/// it while it waits its turn.
pub(super) fn send_to(
    model: &mut Model,
    devices: &[String],
    bytes: &[u8],
) -> Command<Effect, Event> {
    let check = kit_check(model);
    if bytes.is_empty() {
        return check;
    }
    // Writes outside the keyboard's temporary memory refused (invariant 16).
    let messages: Vec<MidiMessage> = go_keys::outgoing(bytes)
        .into_iter()
        .map(|message| MidiMessage {
            bytes: message.bytes,
            key: message.place.map(Vec::from),
        })
        .collect();
    check.and(Command::all(
        devices
            .iter()
            .map(|device| model.midi.send(device, messages.iter().cloned()))
            .collect::<Vec<_>>(),
    ))
}

/// After a change: keeps the settings, sends these bytes (if any) to every
/// connected keyboard and redraws.
/// Also asks for the sound the Layers tab shows, if it needs reading.
pub(super) fn commit(model: &mut Model, mut bytes: Vec<u8>) -> Command<Effect, Event> {
    bytes.extend(layers::reads(model));
    let loops = loops::flush(model);
    keep(model)
        .and(send(model, &bytes))
        .and(loops)
        .and(render())
}

/// How long after a change the settings are written: a knob turned or a
/// run of changes is written once, not on every step.
pub const SAVE_DELAY: Duration = Duration::from_millis(500);

/// Keeps the settings (once they've been read), noting whether the preset
/// loaded has changed. They're written [`SAVE_DELAY`] after the first
/// change since they last were, or at [`Event::SaveNow`].
pub(super) fn keep(model: &mut Model) -> Command<Effect, Event> {
    // Whose each is (D-76): the person's are sounds, never drafts; only
    // the app's carry a kind and a draft. Checked at every change kept,
    // so every test, the random runs too, holds to it.
    debug_assert!(
        model.presets.iter().all(|preset| preset.id.mine().is_some()
            && preset.kind == settings::Kind::Sound
            && !preset.draft),
        "one of the person's presets marked as the app's"
    );
    debug_assert!(
        model
            .app_presets
            .iter()
            .all(|preset| preset.id.app().is_some()),
        "one of the app's presets listed as the person's"
    );
    let setup = settings::setup(model);
    model.note_preset_edited(&setup);
    let kept = undo::kept(model, setup);
    if undo::is_step(model, &kept) {
        let cause = model.cause;
        model.history.note(kept, cause);
    } else {
        model.history.settle(kept);
    }
    if model.stored != Stored::Read || model.save_waiting {
        return Command::done();
    }
    model.save_waiting = true;
    let (timer, _) = crux_time::clock::Time::notify_after(SAVE_DELAY);
    timer.then_send(|_| Event::SaveNow)
}

/// Writes the settings kept, if a change waits to be.
pub(super) fn save_now(model: &mut Model) -> Command<Effect, Event> {
    if !core::mem::take(&mut model.save_waiting) || model.stored != Stored::Read {
        return Command::done();
    }
    settings::save(&settings::snapshot(model)).build()
}

/// After a change only of what's shown: sends these bytes (if any), asks
/// for the sound the Layers tab shows if it needs reading, and redraws.
pub(super) fn look(model: &mut Model, mut bytes: Vec<u8>) -> Command<Effect, Event> {
    bytes.extend(layers::reads(model));
    send(model, &bytes).and(render())
}
