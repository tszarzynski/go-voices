#![deny(clippy::wildcard_enum_match_arm)]
//! What each event does to the model, and what it sends.

use core::time::Duration;

use super::*;
use crate::schema;

/// Stars a patch, or unstars it.
pub(super) fn toggle_favourite(model: &mut Model, id: usize) -> Command<Effect, Event> {
    if model.patch(id).is_none() {
        return Command::done();
    }
    if !model.favourites.remove(&id) {
        model.favourites.insert(id);
    }
    model.refresh();
    commit(model, Vec::new())
}

/// Adds a part on the zone map. A solo ends on the part it's on first.
pub(super) fn add_part(model: &mut Model) -> Command<Effect, Event> {
    new_part(model, parts::add)
}

/// Copies part `part` as a new one. A solo ends on the part it's on first.
pub(super) fn duplicate_part(model: &mut Model, part: usize) -> Command<Effect, Event> {
    new_part(model, |model| parts::duplicate(model, part))
}

/// A part made by `make`, if it made one, sent whole and edited. A solo
/// ends on the part it's on first.
fn new_part(model: &mut Model, make: impl FnOnce(&mut Model) -> bool) -> Command<Effect, Event> {
    let mut bytes = layers::end_solo(model);
    if make(model) {
        bytes.extend(whole_part(model, model.editing()));
        // The sound's own effect, if the new part is the first through
        // one left to the sound: before its keys, for its first notes.
        bytes.extend(effect_sources(model));
        bytes.extend(parts::zones(model));
    }
    commit(model, bytes)
}

/// Takes part `part` away. A solo ends on the part it's on first.
pub(super) fn remove_part(model: &mut Model, part: usize) -> Command<Effect, Event> {
    let mut bytes = layers::end_solo(model);
    if parts::remove(model, part) {
        bytes.extend(everything(model));
    }
    commit(model, bytes)
}

/// Moves part `index`'s keys, on its own: other parts stay where they are.
pub(super) fn set_keys(
    model: &mut Model,
    index: usize,
    low: u8,
    high: u8,
) -> Command<Effect, Event> {
    if !parts::set_keys(model, index, low, high) {
        return Command::done();
    }
    commit(model, parts::zones(model))
}

/// Changes a setting and sends it, so it's heard straight away.
pub(super) fn set_control(
    model: &mut Model,
    control: Control,
    value: i16,
) -> Command<Effect, Event> {
    let value = model.clamp(control, value);
    // The P-6 leads it (the tempo): set there, not here.
    if value == model.value(control) || model.led_by_p6(control) {
        return Command::done();
    }
    // A setting of the sound's own, on a part whose sound the app didn't
    // pick (the keyboard's at start): there'd be no sound to come back to.
    if control.sound_s().is_some() && model.sound(model.editing()).is_none() {
        return Command::done();
    }
    let was = model.value(control);
    let default = model.default_value(control);
    // Written again on connect once set here; not the keyboard's own
    // preferences, read from it then instead.
    if control.is_preference() {
        model.own_set.insert(control);
    } else if model.scope(control) == Scope::Keyboard {
        model.touched.insert(control);
    }
    let edits = model.edits_for_mut(control);
    if value == default {
        edits.remove(&control);
    } else {
        edits.insert(control, value);
    }
    // A new type: its settings are its own, not the last type's, and its
    // controls move its own settings.
    if let Control::EffectType(unit) = control {
        model
            .system
            .retain(|&edited, _| !edited.of_effect_type(unit));
    }
    let target = model.target(control);
    let mut bytes = if let Target::Effect(unit) = control.target() {
        effect_unit(model, unit)
    } else if !control.written(value) {
        sound_again(model, model.editing())
    } else if control == Control::Level && model.edited().silent() {
        // Kept for when it's unmuted.
        Vec::new()
    } else if control.written_together() {
        // The temperament and its key, or an effect's type and settings,
        // go together.
        let together: Edits = Control::together_with(control.target())
            .map(|control| (control, model.value(control)))
            .collect();
        go_keys::settings(target, &together)
    } else {
        go_keys::setting(target, control, value)
    };
    // The part may now be the one an effect takes its sound's from, or
    // (rewired) reach another effect's controls.
    if matches!(control, Control::Effect | Control::EffectChain) {
        bytes.extend(effect_sources(model));
    }
    // The reverb or chorus may now take the first part's sound's, or its
    // own again.
    if matches!(control, Control::ReverbType | Control::ChorusType) {
        bytes.extend(outgoing::shared_sources(model, false));
    }
    // The chorus turned up from none: the layers opened to it.
    if control == Control::ChorusSend && was == 0 {
        let index = model.editing();
        bytes.extend(outgoing::chorus_layers(model, index));
        model.parts[index].layers.chorus_opened();
    }
    commit(model, bytes)
}

/// Part `index`'s sound written again, so a setting of its own the
/// keyboard can't be told to leave (From sound) comes back as it's made; then
/// every setting of the part, its layer edits and its octave (in its zone),
/// as `whole_part` leaves the keys alone.
fn sound_again(model: &Model, index: usize) -> Vec<u8> {
    let mut bytes = outgoing::whole_part(model, index);
    bytes.extend(go_keys::setting(
        Scope::Part(parts::number(index)),
        Control::Octave,
        model.part_value(index, Control::Octave),
    ));
    bytes
}

/// Starts or ends a compare of the part being edited: while it's on, the
/// part plays its sound as it was made. Nothing kept changes, so nothing's
/// saved and the preset isn't edited.
pub(super) fn compare(model: &mut Model, on: bool) -> Command<Effect, Event> {
    let index = model.editing();
    if !on || model.comparing.is_some_and(|comparing| comparing != index) {
        let end = end_compare(model);
        if !on {
            return end.and(render());
        }
        return end.and(compare(model, on));
    }
    if model.comparing.is_some() || !model.comparable(index) {
        return Command::done();
    }
    model.comparing = Some(index);
    let bytes = as_made(model, index);
    send(model, &bytes).and(render())
}

/// Ends a compare, if one is on: the part as it is again, its sound,
/// settings and layers.
pub(super) fn end_compare(model: &mut Model) -> Command<Effect, Event> {
    match model.comparing.take() {
        Some(index) if index < model.parts.len() => {
            let bytes = sound_again(model, index);
            send(model, &bytes)
        }
        _ => Command::done(),
    }
}

/// Part `index`'s sound as it was made: written again, which puts its
/// layers back as the sound's own, with every setting the keyboard's,
/// octave too. Its keys stay, and a muted part stays silent.
fn as_made(model: &Model, index: usize) -> Vec<u8> {
    let Some(sound) = model.sound(index) else {
        return Vec::new();
    };
    let scope = Scope::Part(parts::number(index));
    // Its effect stays: another may be playing another part's sound's own.
    let defaults: Edits = Control::part_controls()
        .filter(|&control| !matches!(control, Control::Octave | Control::Effect))
        .map(|control| (control, control.default(parts::scope(index))))
        .collect();
    let mut bytes = go_keys::part_patch(parts::number(index), sound);
    bytes.extend(go_keys::settings(scope, &defaults));
    if model.parts[index].silent() {
        bytes.extend(level(model, index));
    }
    bytes.extend(go_keys::setting(
        scope,
        Control::Octave,
        Control::Octave.default(parts::scope(index)),
    ));
    bytes
}

/// Puts an effect, the chorus or the reverb back as the keyboard has it.
pub(super) fn reset_effect(model: &mut Model, block: EffectBlock) -> Command<Effect, Event> {
    if !model.resettable(block) {
        return Command::done();
    }
    let bytes = reset_block(model, block, true);
    commit(model, bytes)
}

/// Puts every effect, the chorus, the reverb and the wiring back as the
/// keyboard has them.
pub(super) fn reset_effects(model: &mut Model) -> Command<Effect, Event> {
    let chain = Control::EffectChain;
    model.system.remove(&chain);
    model.touched.insert(chain);
    let mut bytes = go_keys::settings(
        Scope::Keyboard,
        &Edits::from([(chain, model.default_value(chain))]),
    );
    for block in [EffectBlock::Chorus, EffectBlock::Reverb]
        .into_iter()
        .chain(Unit::ALL.map(EffectBlock::Unit))
    {
        bytes.extend(reset_block(model, block, false));
    }
    // Rewired: where each effect takes its sound and controls from.
    bytes.extend(effect_sources(model));
    commit(model, bytes)
}

/// Puts `block` back, and what writes it: its settings, keeping its type
/// (`keep_type`), or whole as the keyboard has it.
fn reset_block(model: &mut Model, block: EffectBlock, keep_type: bool) -> Vec<u8> {
    if let EffectBlock::Unit(unit) = block {
        let kind = Control::EffectType(unit);
        model.system.retain(|&control, _| {
            control.target() != Target::Effect(unit) || keep_type && control == kind
        });
        model.touched.insert(kind);
        return effect_unit(model, unit);
    }
    let controls = if keep_type {
        model.reset_controls(block)
    } else {
        Control::send_group(block).map_or_else(Vec::new, |group| group.controls.to_vec())
    };
    let defaults: Edits = controls
        .into_iter()
        .map(|control| (control, model.default_value(control)))
        .collect();
    model
        .system
        .retain(|control, _| !defaults.contains_key(control));
    model.touched.extend(defaults.keys());
    let mut bytes = go_keys::settings(Scope::Keyboard, &defaults);
    // The type back may be the first part's sound's again.
    bytes.extend(outgoing::shared_sources(model, false));
    bytes
}

/// Gives effect `to` effect `from`'s type and every setting, as they are.
pub(super) fn copy_effect(model: &mut Model, from: Unit, to: Unit) -> Command<Effect, Event> {
    let Some(kind) = model.effect(from).filter(|_| from != to) else {
        return Command::done();
    };
    let values: Vec<(Control, i16)> = Control::of_effect(from, Some(kind))
        .zip(Control::of_effect(to, Some(kind)))
        .map(|(of, control)| (control, model.value(of)))
        .collect();
    model
        .system
        .retain(|&control, _| control.target() != Target::Effect(to));
    // The type first: its settings' defaults are its own.
    for (control, value) in values {
        if value != model.default_value(control) {
            model.system.insert(control, value);
        }
    }
    model.touched.insert(Control::EffectType(to));
    let bytes = effect_unit(model, to);
    commit(model, bytes)
}

/// Puts back one change the Changed tab lists.
pub(super) fn reset_change(model: &mut Model, change: Change) -> Command<Effect, Event> {
    let bytes = match change {
        Change::Part(control) => {
            let value = model.default_value(control);
            return set_control(model, control, value);
        }
        Change::Layer { layer, control } => layers::reset_of(model, layer, control),
        Change::Wave(layer) => layers::reset_wave(model, layer),
        Change::Sound(control) => layers::reset(model, control),
        Change::Route(route) => layers::reset_route(model, route),
        Change::Key { key, wave, control } => kit::reset_of(model, key, wave, control),
        Change::KeyName(key) => kit::reset_where(model, |(block, index)| {
            block == key && usize::from(index) < kit::NAME_SIZE
        }),
    };
    commit(model, bytes)
}

/// Puts back everything the Edit panel's tab showing changes: the part's
/// settings, its sound's layers, or both.
pub(super) fn reset_editor(model: &mut Model) -> Command<Effect, Event> {
    match model.tab {
        Tab::Part => reset_part(model, Vec::new()),
        // A kit's tab or a sound's: one or the other.
        Tab::Layers if layers::drums(model) => {
            let bytes = kit::reset_where(model, |_| true);
            commit(model, bytes)
        }
        Tab::Layers => {
            let bytes = layers::reset_where(model, |_| true);
            commit(model, bytes)
        }
        Tab::Changed => {
            let mut bytes = layers::reset_where(model, |_| true);
            bytes.extend(kit::reset_where(model, |_| true));
            reset_part(model, bytes)
        }
    }
}

/// Puts every setting of the part being edited back to the keyboard's own,
/// after `bytes`.
fn reset_part(model: &mut Model, mut bytes: Vec<u8>) -> Command<Effect, Event> {
    let index = model.editing();
    let defaults: Edits = core::mem::take(&mut model.edited_mut().edits)
        .into_keys()
        .map(|control| (control, control.default(parts::scope(index))))
        .collect();
    // A setting of the sound's own set: the sound again, as it's made.
    if defaults.keys().any(|control| control.sound_s().is_some()) {
        bytes.extend(sound_again(model, index));
        if defaults.contains_key(&Control::Effect) {
            bytes.extend(effect_sources(model));
        }
        return commit(model, bytes);
    }
    bytes.extend(go_keys::settings(
        Scope::Part(parts::number(index)),
        &defaults,
    ));
    if model.parts[index].silent() {
        bytes.extend(level(model, index));
    }
    if defaults.contains_key(&Control::Effect) {
        bytes.extend(effect_sources(model));
    }
    commit(model, bytes)
}

/// Gives part `to` part `from`'s settings, as they are: not its sound, its
/// layers or its keys. The sound's own settings stay `to`'s while it has no
/// sound of the app's, as a setting can't be set then.
pub(super) fn copy_part_settings(
    model: &mut Model,
    from: usize,
    to: usize,
) -> Command<Effect, Event> {
    if from == to || from.max(to) >= model.parts.len() {
        return Command::done();
    }
    let keep_own = model.sound(to).is_none();
    let values: Edits = Control::part_controls()
        .map(|control| {
            let index = if keep_own && control.sound_s().is_some() {
                to
            } else {
                from
            };
            (control, model.part_value(index, control))
        })
        .collect();
    // A setting of the sound's own going back to From sound: the keyboard has
    // no such value, so the sound again, as it's made.
    let again = values.iter().any(|(&control, &value)| {
        !control.written(value) && control.written(model.part_value(to, control))
    });
    let scope = parts::scope(to);
    let rerouted = model.part_value(to, Control::Effect) != values[&Control::Effect];
    // The chorus copied up from none: the layers opened to it, as the knob
    // turned up opens them.
    let chorus_up =
        model.part_value(to, Control::ChorusSend) == 0 && values[&Control::ChorusSend] > 0;
    model.parts[to].edits = values
        .iter()
        .filter(|&(&control, &value)| value != control.default(scope))
        .map(|(&control, &value)| (control, value))
        .collect();
    let mut bytes = if again {
        sound_again(model, to)
    } else {
        let mut bytes = go_keys::settings(Scope::Part(parts::number(to)), &values);
        if model.parts[to].silent() {
            bytes.extend(level(model, to));
        }
        bytes
    };
    if rerouted {
        bytes.extend(effect_sources(model));
    }
    if chorus_up {
        // Written again whole, the sound has them opened already.
        if !again {
            bytes.extend(outgoing::chorus_layers(model, to));
        }
        model.parts[to].layers.chorus_opened();
    }
    commit(model, bytes)
}

/// Mutes part `index`, or unmutes it: its level on the keyboard goes to 0,
/// or back to its setting.
pub(super) fn mute_part(model: &mut Model, index: usize) -> Command<Effect, Event> {
    let Some(part) = model.parts.get_mut(index) else {
        return Command::done();
    };
    let mut bytes = Vec::new();
    if part.soloed {
        // Muting what's soloed ends the solo: muted, as asked.
        part.soloed = false;
        part.muted = true;
        bytes.extend(outgoing::solo(model));
    } else {
        part.muted = !part.muted;
    }
    bytes.extend(level(model, index));
    // Kept, as the part's other settings are.
    commit(model, bytes)
}

/// Plays part `index` only from MIDI, or from the keys again: its zone
/// written.
pub(super) fn midi_only_part(model: &mut Model, index: usize) -> Command<Effect, Event> {
    if !parts::toggle_midi_only(model, index) {
        return Command::done();
    }
    commit(model, outgoing::keys(model))
}

/// Solos part `index`, the only part heard, or unsolos it; another part
/// soloed before isn't any more. A muted part soloed plays until its solo
/// ends, then is muted again.
pub(super) fn solo_part(model: &mut Model, index: usize) -> Command<Effect, Event> {
    if index >= model.parts.len() {
        return Command::done();
    }
    let on = !model.parts[index].soloed;
    let before = model.parts.iter().position(|part| part.soloed);
    for (n, part) in model.parts.iter_mut().enumerate() {
        part.soloed = on && n == index;
    }
    model.solo_set = true;
    let mut bytes = outgoing::solo(model);
    // Its level, and the one soloed before's: a muted part's changes.
    for at in before.filter(|&at| at != index).into_iter().chain([index]) {
        if model.parts[at].muted {
            bytes.extend(level(model, at));
        }
    }
    // Not kept: nothing to save.
    look(model, bytes)
}

/// Part `index`'s level as the keyboard should have it: 0 while it's
/// muted, else its setting.
pub(super) fn level(model: &Model, index: usize) -> Vec<u8> {
    let part = &model.parts[index];
    let value = if part.silent() {
        0
    } else {
        model.part_value(index, Control::Level)
    };
    go_keys::setting(Scope::Part(parts::number(index)), Control::Level, value)
}

/// Picks a patch for the part being edited: sends it to every connected
/// keyboard and puts it first in the recents.
pub(super) fn select(model: &mut Model, id: usize) -> Command<Effect, Event> {
    if model.patch(id).is_none() {
        return Command::done();
    }
    let index = model.editing();
    let notice = replaced(model, index);
    model.edited_mut().sound = Some(id);
    // A new sound: its layers are the keyboard's again.
    model.solo = None;
    model.edited_mut().layers.forget();
    model.edited_mut().kit.forget();
    played(model, id);
    // A sound went a moment ago: this one waits for its turn, replacing
    // any held back before it, so a fast run sends only every few.
    if model.sound_pace.hold(Held::Part(index)) {
        return commit(model, Vec::new()).and(notice);
    }
    // Notes still sounding keep their sound: the keyboard's Patch Remain.
    commit(model, sound(model, index))
        .and(pace_sounds())
        .and(notice)
}

/// How long the notice that a sound replaced a part's edits shows.
pub const NOTICE_TIME: Duration = Duration::from_secs(6);

/// Part `index`'s layer or kit edits about to be replaced by a sound
/// picked: says so, with Undo to bring them back, for [`NOTICE_TIME`].
fn replaced(model: &mut Model, index: usize) -> Command<Effect, Event> {
    let part = &model.parts[index];
    let what = match (part.layers.edits.is_empty(), part.kit.edits.is_empty()) {
        (true, true) => return Command::done(),
        (false, true) => "Layer edits",
        (true, false) => "Drum kit edits",
        (false, false) => "Layer and drum kit edits",
    };
    let text = alloc::format!("{what} on Part {} replaced", parts::number(index));
    let n = model.asked;
    model.notice = Some((text, n));
    let (timer, _) = crux_time::clock::Time::notify_after(NOTICE_TIME);
    timer.then_send(move |_| Event::NoticeDue(n))
}

/// What waits for [`SOUND_PACE`] to pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// A part's new sound.
    Part(usize),
    /// A preset recalled: every part and setting.
    Everything,
}

/// The time after a sound is sent before the next can go.
///
/// Each sound otherwise queues its own messages: held down, ↓ would make the keyboard
/// play every sound passed, falling behind, and with the Layers tab open,
/// read each back, flooding Bluetooth.
pub const SOUND_PACE: Duration = Duration::from_millis(100);

/// Whether a sound went within [`SOUND_PACE`], and what waits for it.
#[derive(Debug, Default)]
pub struct SoundPace {
    /// A sound went within [`SOUND_PACE`].
    pub(crate) open: bool,
    /// The parts whose newer sound waits.
    pub(crate) parts: BTreeSet<usize>,
    /// A preset recalled since: everything waits.
    pub(crate) everything: bool,
    /// Sounds came faster than the pace since it last ran out: reads of
    /// the sound shown wait for it to, as they'd be for sounds passed.
    pub(crate) stepping: bool,
}

impl SoundPace {
    /// Holds `held` back if a sound went within [`SOUND_PACE`] (true);
    /// else lets it go, the pace starting (false).
    pub(super) fn hold(&mut self, held: Held) -> bool {
        if !self.open {
            self.open = true;
            return false;
        }
        match held {
            Held::Part(index) => {
                self.parts.insert(index);
            }
            Held::Everything => self.everything = true,
        }
        self.stepping = true;
        true
    }
}

/// A wait of [`SOUND_PACE`], then [`Event::SoundPaced`].
pub(super) fn pace_sounds() -> Command<Effect, Event> {
    let (timer, _) = crux_time::clock::Time::notify_after(SOUND_PACE);
    timer.then_send(|_| Event::SoundPaced)
}

/// [`SOUND_PACE`] has passed: the sound held back goes, then another wait;
/// with none, the pace runs out and the reads held back go.
pub(super) fn sound_paced(model: &mut Model) -> Command<Effect, Event> {
    let pace = &mut model.sound_pace;
    let parts = core::mem::take(&mut pace.parts);
    let everything = core::mem::take(&mut pace.everything);
    if !everything && parts.is_empty() {
        *pace = SoundPace::default();
        return look(model, Vec::new());
    }
    // Compared since it was held back: written as made, not with its edits.
    let compared = model
        .comparing
        .filter(|&index| index < model.parts.len() && (everything || parts.contains(&index)));
    let mut bytes = if everything {
        rewritten(model)
    } else {
        // A part since removed: what replaced it was sent whole. One being
        // compared is written below, as made.
        parts
            .into_iter()
            .filter(|&index| index < model.parts.len() && model.comparing != Some(index))
            .flat_map(|index| sound(model, index))
            .collect()
    };
    if let Some(index) = compared {
        bytes.extend(as_made(model, index));
    }
    look(model, bytes).and(pace_sounds())
}

/// Puts patch `id` first in the recents.
fn played(model: &mut Model, id: usize) {
    model.recents.retain(|&recent| recent != id);
    model.recents.insert(0, id);
    model.recents.truncate(RECENTS);
    // Recent reorders; elsewhere the list stays as it is.
    if model.filters.place == Place::Recent {
        model.refresh();
    }
}

/// Saves what's playing as a new preset, named `name` (or the name Save
/// new suggests); then carries on with what naming it was for, if anything.
pub(super) fn save_preset(model: &mut Model, name: &str) -> Command<Effect, Event> {
    let name = match name.trim() {
        "" => view::preset_name(model),
        name => name.into(),
    };
    // A new one is the person's own, wherever the list is (D-69).
    let preset = Preset::mine(model.uuids.next(), name, settings::setup(model));
    model.loaded = Some(preset.id.clone());
    model.presets_mut().push(preset);
    // Listed where it went, if the list showed another group.
    if matches!(model.filters.place, Place::Group(_)) {
        model.filters.place = Place::Group(PresetGroup::Yours);
    }
    model.naming = false;
    let kept = commit(model, Vec::new());
    // Named to save it before something else: kept, then that.
    match model.pending.take() {
        Some(pending) => kept.and(carry_on(model, pending)),
        None => kept,
    }
}

/// Keeps what's playing as the person's preset `id`.
pub(super) fn update_preset(model: &mut Model, id: &Uuid) -> Command<Effect, Event> {
    let setup = settings::setup(model);
    let Some(preset) = model.preset_mut(id) else {
        return Command::done();
    };
    preset.setup = setup;
    model.loaded = Some(preset.id.clone());
    commit(model, Vec::new())
}

/// Renames the person's preset `id`; an empty name leaves it as it was.
pub(super) fn rename_preset(model: &mut Model, id: &Uuid, name: &str) -> Command<Effect, Event> {
    let name = name.trim();
    if name.is_empty() {
        return Command::done();
    }
    let Some(preset) = model.preset_mut(id) else {
        return Command::done();
    };
    preset.name = name.into();
    commit(model, Vec::new())
}

/// Deletes the person's preset `id`.
pub(super) fn delete_preset(model: &mut Model, id: &Uuid) -> Command<Effect, Event> {
    let Some(at) = model
        .presets
        .iter()
        .position(|preset| preset.id.mine() == Some(id))
    else {
        return Command::done();
    };
    model.presets_mut().remove(at);
    if model.loaded.as_ref().and_then(PresetId::mine) == Some(id) {
        model.loaded = None;
    }
    commit(model, Vec::new())
}

/// Updates the person's preset loaded if what's playing has changed from
/// it; with none loaded, or one of the app's changed, asks for a new one's
/// name: the app's are never changed (D-76).
pub(super) fn save(model: &mut Model) -> Command<Effect, Event> {
    if matches!(model.loaded(), Some((_, false))) {
        return Command::done();
    }
    if let Some(id) = model.loaded_mine() {
        return update_preset(model, &id);
    }
    model.naming = true;
    render()
}

/// Asks for a new preset's name, or stops asking: what waited for the
/// name is let go with it.
pub(super) fn name_preset(model: &mut Model, naming: bool) -> Command<Effect, Event> {
    model.naming = naming;
    if !naming {
        model.pending = None;
    }
    render()
}

/// Plays the next (or previous) preset listed, wrapping around; asks
/// first, as a preset picked does.
pub(super) fn step_presets(model: &mut Model, forward: bool) -> Command<Effect, Event> {
    let listed = model.listed_presets();
    let ids: Vec<&PresetId> = listed.iter().map(|preset| &preset.id).collect();
    let next = browse::step(&ids, model.loaded.as_ref(), forward).cloned();
    next.map_or_else(Command::done, |id| ask(model, Pending::Recall(id)))
}

/// Does `pending` at once, or with unsaved changes, keeps it and asks
/// whether to save them first.
pub(super) fn ask(model: &mut Model, pending: Pending) -> Command<Effect, Event> {
    if !model.unsaved() {
        return carry_on(model, pending);
    }
    model.pending = Some(pending);
    render()
}

/// Acts on the answer about unsaved changes: saves them (naming a new
/// preset first), or not, then does what waited; or lets it go.
pub(super) fn unsaved(model: &mut Model, answer: Answer) -> Command<Effect, Event> {
    let Some(pending) = model.pending.take() else {
        return Command::done();
    };
    match answer {
        Answer::Cancel => render(),
        Answer::Discard => carry_on(model, pending),
        // As Save: one of the app's is never changed (D-76), its changes
        // go in a new one, as with none loaded.
        Answer::Save => {
            if let Some(id) = model.loaded_mine() {
                return update_preset(model, &id).and(carry_on(model, pending));
            }
            // Done once it's named (`SavePreset`), let go with the name.
            model.pending = Some(pending);
            model.naming = true;
            render()
        }
    }
}

/// Starts a new preset, with patch `sound` or none: at once, or after
/// asking about unsaved changes.
pub(super) fn new(model: &mut Model, sound: Option<usize>) -> Command<Effect, Event> {
    if sound.is_some_and(|id| model.patch(id).is_none()) {
        return Command::done();
    }
    ask(model, Pending::New(sound))
}

/// Plays the preset loaded as saved, if it's changed: its changes thrown
/// away, without asking, as that's the point.
pub(super) fn revert(model: &mut Model) -> Command<Effect, Event> {
    match model.loaded() {
        Some((preset, true)) => {
            let id = preset.id.clone();
            recall(model, id)
        }
        _ => Command::done(),
    }
}

/// Does what waited for the answer about unsaved changes.
fn carry_on(model: &mut Model, pending: Pending) -> Command<Effect, Event> {
    match pending {
        Pending::New(sound) => new_preset(model, sound),
        Pending::Recall(id) => {
            open_looper(model, &id);
            recall(model, id)
        }
    }
}

/// Asks for the Looper's window, for a preset picked with loops in it: it
/// plays nothing until it's launched there. Not for Revert or Undo, which
/// go back to what was there.
fn open_looper(model: &mut Model, id: &PresetId) {
    let loops = model
        .preset(id)
        .is_some_and(|preset| preset.setup.song.has_loops());
    model.looper_window |= loops;
}

/// Plays a preset. Every setting is written, so nothing is left from
/// before.
pub(super) fn recall(model: &mut Model, id: PresetId) -> Command<Effect, Event> {
    let Some(setup) = model.preset(&id).map(|preset| preset.setup.clone()) else {
        return Command::done();
    };
    let mut bytes = replace(model, &setup);
    model.loaded = Some(id);
    tempo::recalled(model);
    model.fresh = None;
    // As sounds: stepping through presets sends only every few.
    if model.sound_pace.hold(Held::Everything) {
        return commit(model, bytes);
    }
    bytes.extend(rewritten(model));
    commit(model, bytes).and(pace_sounds())
}

/// Starts again from a clean slate: one part on every key, playing `sound`
/// (picked, so put in the recents) or [`DEFAULT_SOUND`], every setting the
/// keyboard's own, nothing loaded. The presets stay.
fn new_preset(model: &mut Model, sound: Option<usize>) -> Command<Effect, Event> {
    let mut bytes = replace(model, &Setup::clean());
    model.editing = 0;
    model.loaded = None;
    model.fresh = sound;
    if let Some(id) = sound {
        model.parts[0].sound = Some(id);
        played(model, id);
    }
    bytes.extend(rewritten(model));
    commit(model, bytes)
}

/// Makes the model play `setup` in place of what it played, ending a
/// layer's solo first (its bytes returned).
fn replace(model: &mut Model, setup: &Setup) -> Vec<u8> {
    // A solo ends on the sound it's on, before that sound goes.
    let bytes = layers::end_solo(model);
    settings::apply(model, setup);
    loops::load(model, &setup.song);
    bytes
}

/// Every part and every keyboard-wide setting, after the parts are
/// replaced: the last ones' may be on the keyboard.
fn rewritten(model: &Model) -> Vec<u8> {
    let mut bytes = everything(model);
    // Where the chorus and reverb take theirs from, though neither is at
    // From sound: the last setup's source may still be on the keyboard.
    if outgoing::shared_sources(model, false).is_empty() {
        bytes.extend(outgoing::shared_sources(model, true));
    }
    bytes.extend(go_keys::settings(
        Scope::Keyboard,
        &keyboard_settings(model, true),
    ));
    bytes.extend(effect_units(model, true));
    bytes
}

/// The app starts on `platform`: the settings asked for, the keyboards
/// watched and paced, the editor's tooltips sent.
pub(super) fn start(model: &mut Model, platform: Platform, seed: &[u8]) -> Command<Effect, Event> {
    model.platform = platform;
    model.uuids = crate::preset_id::Uuids::seeded(seed);
    classics::load(model);
    // A P-6 too, for the looper.
    model
        .midi
        .auto_connect_only(|device| is_go_keys(device) || loops::is_p6(device));
    // Apple's CoreMIDI speaks Universal MIDI Packets; and a
    // GO:KEYS loses SysEx sent faster than one every 10 ms
    // (docs/go-keys-midi.md).
    if platform != Platform::Android {
        model.midi.set_wire(Wire::Ump);
    }
    model.midi.pace(Some(GAP));
    Command::all([
        settings::load(schema::KEY).then_send(Event::Loaded),
        model.midi.start(platform == Platform::Android),
        // The editor's tooltips, once.
        Command::notify_shell(view::texts()).build(),
        render(),
    ])
}

/// The settings kept, read at launch; none the first time.
///
/// A newer build's are never saved over: a later build reads them.
/// Otherwise what was read is kept as it was, in one of
/// `schema::BACKUPS`, before anything is saved (invariant 6). Unreadable
/// ones go to [`backups_read`]. Saved at once if loading changed them: the
/// first launch, presets saved while they loaded, ids given to presets
/// that had none of their own.
pub(super) fn loaded(model: &mut Model, json: Option<&str>) -> Command<Effect, Event> {
    forget_old().and(loaded_now(model, json))
}

/// Text Size and Theme as the Mac app kept them itself
/// ([`schema::SHELL_LOOKS`]), read once the settings are: only then, so
/// never beside the backups' reads.
fn read_shell_looks() -> Command<Effect, Event> {
    Command::new(|ctx| async move {
        let [size, look] = schema::SHELL_LOOKS;
        let StoredSettings(text_size) = settings::load(size).into_future(ctx.clone()).await;
        let StoredSettings(look) = settings::load(look).into_future(ctx.clone()).await;
        ctx.send_event(Event::ShellLooksRead { text_size, look });
    })
}

/// Text Size and Theme the Mac app kept itself: carried over into the
/// settings, saved at once, then forgotten. Only once the settings read
/// can be saved; else left for a launch that can.
pub(super) fn shell_looks_read(
    model: &mut Model,
    text_size: Option<&str>,
    look: Option<&str>,
) -> Command<Effect, Event> {
    if model.stored != Stored::Read || (text_size.is_none() && look.is_none()) {
        return Command::done();
    }
    if let Some(size) = text_size.and_then(schema::shell_text_size) {
        model.text_size = size;
    }
    if let Some(chosen) = look.and_then(schema::shell_look) {
        model.look = chosen;
    }
    let forget = Command::all(
        schema::SHELL_LOOKS
            .map(|key| Command::notify_shell(ForgetSettings { key: key.into() }).build()),
    );
    saved(model, true).and(forget).and(render())
}

/// Older builds' settings forgotten ([`schema::GONE`]), whatever this
/// build's are.
fn forget_old() -> Command<Effect, Event> {
    Command::all(
        schema::GONE.map(|key| Command::notify_shell(ForgetSettings { key: key.into() }).build()),
    )
}

/// [`loaded`], once older builds' are forgotten.
fn loaded_now(model: &mut Model, json: Option<&str>) -> Command<Effect, Event> {
    let Some(json) = json else {
        model.stored = Stored::Read;
        model.launches = 1;
        start_history(model);
        return saved(model, true).and(read_shell_looks()).and(render());
    };
    let settings = match schema::read(json) {
        schema::Read::Settings(settings) => settings,
        schema::Read::Newer => {
            model.stored = Stored::Newer;
            return render();
        }
        schema::Read::Unreadable => return read_backups(json.into()),
    };
    let launch = schema::launches(json);
    let backup = settings::keep(&schema::backup_key(launch), json.into()).build();
    model.stored = Stored::Read;
    model.launches = launch.saturating_add(1);
    let changed = settings::restore(model, &settings);
    start_history(model);
    let save = saved(model, changed);
    // A P-6 may have connected while they loaded: it leads, if it may.
    let p6 = loops::next_p6(model);
    // A keyboard may have too: it gets them, and sounds holding part of a
    // value are read to make them whole.
    let mut bytes = state(model);
    bytes.extend(layers::reads(model));
    backup
        .and(save)
        .and(read_shell_looks())
        .and(p6)
        .and(send(model, &bytes))
        .and(render())
}

/// Settings kept that couldn't be read, `text`: the backups read first.
fn read_backups(text: String) -> Command<Effect, Event> {
    Command::new(|ctx| async move {
        let mut backups = Vec::new();
        for slot in 0..schema::BACKUPS {
            let key = schema::backup_key(slot);
            let StoredSettings(kept) = settings::load(&key).into_future(ctx.clone()).await;
            backups.push(kept);
        }
        ctx.send_event(Event::BackupsRead(settings::Unreadable { text, backups }));
    })
}

/// The settings kept couldn't be read: kept for good under a key of their
/// own, and the app starts from the newest backup it reads, or else
/// fresh, saying which. Its launches count on from
/// the newest backup's, so the backups go on being replaced oldest first.
pub(super) fn backups_read(
    model: &mut Model,
    unreadable: settings::Unreadable,
) -> Command<Effect, Event> {
    // The newest copy this build reads: started from, saying so (31 Dec
    // 2026, "From a backup").
    let readable = unreadable
        .backups
        .iter()
        .flatten()
        .filter(|kept| matches!(schema::read(kept), schema::Read::Settings(_)))
        .max_by_key(|kept| schema::launches(kept));
    // Launches count on from the newest backup's, read or not, so the
    // backups go on being replaced oldest first (invariant 6).
    let newest = unreadable
        .backups
        .iter()
        .flatten()
        .map(|kept| schema::launches(kept))
        .max()
        .unwrap_or(0);
    if let Some(backup) = readable {
        let key = schema::unreadable_key(&model.uuids.next());
        let kept = settings::keep(&key, unreadable.text.clone()).build();
        model.from_backup = true;
        let backup = backup.clone();
        let loaded = loaded_now(model, Some(&backup));
        model.launches = newest.saturating_add(1);
        // Written at once over the damaged file.
        return kept.and(loaded).and(saved(model, true));
    }
    let key = schema::unreadable_key(&model.uuids.next());
    let kept = settings::keep(&key, unreadable.text).build();
    model.stored = Stored::Read;
    model.put_aside = true;
    model.launches = newest.saturating_add(1);
    start_history(model);
    kept.and(saved(model, true)).and(render())
}

/// The settings saved, if `changed`.
fn saved(model: &Model, changed: bool) -> Command<Effect, Event> {
    if changed {
        settings::save(&settings::snapshot(model))
    } else {
        Command::done()
    }
}

/// Undo starts from what's kept once the settings are read: no change to
/// undo. The app's presets are never one (D-76).
fn start_history(model: &mut Model) {
    let setup = settings::setup(model);
    model.note_preset_edited(&setup);
    model.history.start(undo::kept(model, setup));
}

/// Asks the keyboard for its own playing preferences: its answer shows
/// them, unless one is set here before it comes.
pub(super) fn ask_preferences(model: &mut Model) -> Vec<u8> {
    model.own_set.clear();
    go_keys::read_preferences()
}

/// Lists `place`.
pub(super) fn open(model: &mut Model, place: Place) -> Command<Effect, Event> {
    model.filters.place = place;
    model.refresh();
    render()
}

/// Changes what the Edit panel shows (`change`), with what it plays
/// first (`play`): a solo ends when the panel shows something else.
pub(super) fn show(
    model: &mut Model,
    play: impl FnOnce(&mut Model) -> Vec<u8>,
    change: impl FnOnce(&mut Model),
) -> Command<Effect, Event> {
    let bytes = play(model);
    change(model);
    look(model, bytes)
}

/// Plays nothing.
pub(super) const fn nothing(_: &mut Model) -> Vec<u8> {
    Vec::new()
}

/// Edits part `part`, opening the editor if `open`.
pub(super) fn edit_part(model: &mut Model, part: usize, open: bool) {
    model.editing = model.part_index(part);
    model.editor |= open;
}

/// Shows `tab`: on the Mac, layers and kits have their own windows.
pub(super) fn show_tab(model: &mut Model, tab: Tab) {
    model.tab = if tab == Tab::Layers && model.platform == Platform::Mac {
        Tab::Part
    } else {
        tab
    };
    layers::ask_again(model);
}

/// Shows an effect block; a part's is edited.
pub(super) fn show_effect_block(model: &mut Model, block: EffectBlock) {
    if let EffectBlock::Part(part) = block {
        model.editing = model.part_index(usize::from(part));
    }
    model.effect_block = block;
}

/// The wave search: closed, it forgets the key's wave, so opened again
/// from a layer's wave it's the layer's; a search typed and cleared keeps
/// it. (Only `ChooseKeyWave` picks a key's wave, and it opens the search.)
pub(super) fn search_waves(model: &mut Model, query: Option<String>) {
    if query.is_none() {
        model.key_wave = None;
    }
    model.wave_query = query;
}

/// Plays `edit`'s bytes and keeps the change.
pub(super) fn edited(
    model: &mut Model,
    edit: impl FnOnce(&mut Model) -> Vec<u8>,
) -> Command<Effect, Event> {
    let bytes = edit(model);
    commit(model, bytes)
}

/// Whether a MIDI device is a GO:KEYS, which the app connects to by itself:
/// `GO:KEYS MIDI` over Bluetooth, `GO:KEYS` over USB. Other gear is only
/// connected from the keyboards sheet.
pub(super) fn is_go_keys(device: &MidiDevice) -> bool {
    device.name.to_ascii_uppercase().contains("GO:KEYS")
}

/// A keyboard connected or let go: anything asked of it before is asked
/// again, the sound's reads and the panel's tempo.
fn forget_asked(model: &mut Model) {
    layers::forget_reads(model);
    tempo::reset(model);
}

/// Acts on what happened to the devices: a keyboard that connects gets the
/// sounds (and the split or layer). Redraws if anything shown changed.
/// What a keyboard sends back (the sounds the Layers tab asked for) is
/// read in.
pub(super) fn apply(model: &mut Model, update: Update<Effect, Event>) -> Command<Effect, Event> {
    let Update {
        command,
        mut changed,
        notices,
    } = update;
    let mut connected = Vec::new();
    let mut healed = Vec::new();
    let mut asks = Vec::new();
    let mut looped = Vec::new();
    for notice in &notices {
        match notice {
            // A P-6 is the looper's: it gets none of the keyboard's state.
            // Left alone while none may lead.
            Notice::Connected(device_id) if loops::from_p6(model, device_id) => {
                if model.external_midi {
                    looped.push(loops::set_p6(model, Some(device_id.clone())));
                    changed = true;
                }
            }
            Notice::Connected(device_id) => {
                forget_asked(model);
                connected.push(device_id.clone());
            }
            Notice::Bytes {
                device_id,
                bytes,
                at_us,
                ..
            } if loops::from_p6(model, device_id) => {
                // The looper's, with when it came; untimed, it's idle. Of
                // two P-6s, the one leading alone.
                if model.p6.as_ref() == Some(device_id)
                    && let Some(at_us) = *at_us
                {
                    let (command, shown) = loops::receive(model, bytes, at_us);
                    looped.push(command);
                    changed |= shown;
                }
            }
            Notice::Bytes {
                device_id,
                bytes,
                at_us,
                ..
            } => {
                // Played on a part a looper track records.
                if let Some(at_us) = *at_us {
                    loops::from_keys(model, bytes, at_us);
                }
                if let Some(now) = go_keys::panel_tempo(bytes) {
                    looped.push(tempo::answered(model, now));
                }
                // Not one set here since it was asked: the answer is older.
                for (control, value) in go_keys::preferences(bytes) {
                    if !model.own_set.contains(&control) {
                        model.own.insert(control, control.clamp(value));
                        changed = true;
                    }
                }
                changed |= kit::follow_played(model, bytes);
                let received = layers::receive(model, device_id, bytes);
                changed |= received.whole;
                healed.extend(received.healed);
                asks.extend(received.asks);
            }
            Notice::Released(device_id) if loops::from_p6(model, device_id) => {
                if model.p6.as_ref() == Some(device_id) {
                    looped.push(loops::set_p6(model, None));
                    looped.push(loops::next_p6(model));
                    changed = true;
                }
            }
            Notice::Released(_) => forget_asked(model),
        }
    }
    let command = if connected.is_empty() {
        command
    } else {
        let mut bytes = state(model);
        bytes.extend(ask_preferences(model));
        bytes.extend(layers::reads(model));
        command.and(send_to(model, &connected, &bytes))
    };
    // Reads asked again: sent, nothing kept.
    let command = command.and(send(model, &asks)).and(Command::all(looped));
    // Older saved changes made whole, now their sound is read.
    let command = if healed.is_empty() {
        command
    } else {
        keep_whole(model);
        command.and(commit(model, healed))
    };
    if changed {
        command.and(render())
    } else {
        command
    }
}

/// The preset loaded, unchanged, made whole with what plays: no change of
/// the person's. One of the app's only as the app holds it now, never kept
/// (D-76).
fn keep_whole(model: &mut Model) {
    if model.preset_edited {
        return;
    }
    let Some(id) = model.loaded.clone() else {
        return;
    };
    let setup = settings::setup(model);
    if let Some(preset) = model.preset_any_mut(&id) {
        preset.setup = setup;
    }
}
