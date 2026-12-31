//! Undo and Redo in the app: what made each change, what's kept after it,
//! and putting back what was kept, sending the keyboard only what differs.

use alloc::collections::BTreeMap;

use crate::history::{Cause, Kept, Merge, StepName, StepName as S};

use super::*;

/// What `event` is called as a step, and what a run of it merges as.
/// Every event is listed, so a new one is named or put with the plain
/// "Change"s on purpose.
#[expect(
    clippy::too_many_lines,
    reason = "one arm per event, none left to a default"
)]
pub(super) fn cause(event: &Event, model: &Model) -> Cause {
    let part = model.editing();
    let layer = model.layer;
    let presets = model.filters.place.presets();
    match event {
        Event::Next | Event::Previous if presets => Cause::merged(S::RecallPreset, Merge::Presets),
        Event::Select(_) | Event::Next | Event::Previous => {
            Cause::merged(S::PickSound, Merge::Sound(part))
        }
        Event::AddPart => Cause::new(S::AddPart),
        Event::RemovePart(_) => Cause::new(S::RemovePart),
        Event::DuplicatePart(_) => Cause::new(S::DuplicatePart),
        Event::MutePart(_) => Cause::new(S::MutePart),
        Event::MidiOnlyPart(_) => Cause::new(S::MidiOnly),
        Event::SetKeys { part, .. } => Cause::merged(S::SetKeys, Merge::Keys(usize::from(*part))),
        Event::CopyPartSettings { .. } => Cause::new(S::CopySettings),
        Event::SavePreset { .. } | Event::Save => Cause::new(S::SavePreset),
        Event::RecallPreset(_) => Cause::new(S::RecallPreset),
        Event::NewPreset(_) => Cause::new(S::NewPreset),
        Event::Unsaved(_) => Cause::new(match model.pending {
            Some(Pending::New(_)) => S::NewPreset,
            _ => S::RecallPreset,
        }),
        Event::Revert => Cause::new(S::RevertToSaved),
        Event::UpdatePreset(_) => Cause::new(S::UpdatePreset),
        Event::RenamePreset { .. } => Cause::new(S::RenamePreset),
        Event::DeletePreset(_) => Cause::new(S::DeletePreset),
        // A stroke across the bars is one step, till the drag ends.
        Event::SetControl {
            control: Control::EffectSetting(unit, slot),
            ..
        } if is_pattern(model, *unit, *slot) => {
            Cause::merged(S::ChangeSteps, Merge::Pattern(*unit))
        }
        Event::SetLayerControl { control, .. } if control.is_step() => {
            Cause::merged(S::ChangeSteps, Merge::Steps(part, layer))
        }
        Event::SetControl { control, .. } => Cause::merged(
            S::ChangeSetting(*control),
            Merge::Setting(Some(part), *control),
        ),
        Event::ResetControl(control) => Cause::new(S::ResetSetting(*control)),
        Event::SetKeyControl { wave, control, .. } => Cause::merged(
            S::ChangeKeySetting(*control),
            Merge::Key(part, model.key, *wave, *control),
        ),
        Event::ResetKeyControl { control, .. } => Cause::new(S::ResetKeySetting(*control)),
        Event::ResetKey(_) => Cause::new(S::ResetKey),
        Event::ResetKit => Cause::new(S::ResetKit),
        Event::ResetLayers => Cause::new(S::ResetLayers),
        Event::PasteKey(_) => Cause::new(S::PasteKey),
        Event::StepKeyWave { wave, .. } => {
            Cause::merged(S::ChangeWave, Merge::KeyWave(part, model.key, *wave))
        }
        Event::SetLayerControl { control, .. } => Cause::merged(
            S::ChangeLayerSetting(*control),
            Merge::Layer(part, layer, *control),
        ),
        Event::ResetLayerControl(control) => Cause::new(S::ResetLayerSetting(*control)),
        Event::ResetLayer(_) => Cause::new(S::ResetLayer),
        Event::ResetSection(_) => Cause::new(S::ResetSection),
        Event::ToggleLayer(_) => Cause::new(S::SwitchLayer),
        Event::ToggleFollowsModulation(_) => Cause::new(S::ChangeModulation),
        Event::SetLayerKeys { .. } => Cause::merged(S::SetLayerKeys, Merge::LayerKeys(part, layer)),
        Event::SetLayerVelocities { .. } => {
            Cause::merged(S::SetVelocities, Merge::Velocities(part, layer))
        }
        Event::ResetLayerKeys => Cause::new(S::ResetLayerKeys),
        Event::SetRoute { route, .. } => {
            Cause::merged(S::ChangeModulation, Merge::Route(part, *route))
        }
        Event::ResetRoutePart { .. } => Cause::new(S::ResetModulation),
        Event::AddRoute => Cause::new(S::AddModulation),
        Event::RemoveRoute(_) => Cause::new(S::RemoveModulation),
        Event::PasteLayer(_) => Cause::new(S::PasteLayer),
        // The wave picker sets a kit key's wave while it's open for one.
        Event::SetWave { .. } if model.key_wave.is_some() => Cause::merged(
            S::ChangeWave,
            Merge::KeyWave(part, model.key, model.key_wave.unwrap_or_default()),
        ),
        Event::StepWave(_) | Event::SetWave { .. } => {
            Cause::merged(S::ChangeWave, Merge::Wave(part, layer))
        }
        Event::ResetEffect(_) => Cause::new(S::ResetEffect),
        Event::ResetEffects => Cause::new(S::ResetEffects),
        Event::CopyEffect { .. } => Cause::new(S::CopyEffect),
        Event::ResetChange(_) => Cause::new(S::ResetChange),
        Event::ResetEditor => Cause::new(S::ResetChanges),
        Event::Loop(event) => loop_cause(event),
        // Nothing kept, or nothing named yet: a plain "Change".
        Event::Start { .. }
        | Event::Search { .. }
        | Event::Open { .. }
        | Event::ToggleFavourite { .. }
        | Event::SetChannel { .. }
        | Event::EditPart { .. }
        | Event::SoloPart { .. }
        | Event::StopAll
        | Event::NamePreset { .. }
        | Event::ShowTab { .. }
        | Event::SelectLayer { .. }
        | Event::SelectKey { .. }
        | Event::CheckKitRead { .. }
        | Event::PanelTempoLost(_)
        | Event::SaveNow
        | Event::SaveDue(_)
        | Event::SaveLatest(_)
        | Event::Undo
        | Event::DismissNotice
        | Event::NoticeDue { .. }
        | Event::Redo
        | Event::DragEnded
        | Event::Nudged
        | Event::NudgePaused(_)
        | Event::FollowKeys { .. }
        | Event::SetTextSize(_)
        | Event::SetLook(_)
        | Event::ShellLooksRead { .. }
        | Event::CopyKey { .. }
        | Event::ChooseKeyWave { .. }
        | Event::SoloLayer { .. }
        | Event::ShowSection { .. }
        | Event::EditAllLayers { .. }
        | Event::CopyLayer { .. }
        | Event::SearchWaves { .. }
        | Event::ToggleEditor
        | Event::OpenEditor { .. }
        | Event::ShowKeyboard { .. }
        | Event::ShowEffects { .. }
        | Event::ShowEditorWindow { .. }
        | Event::ShowLooper { .. }
        | Event::ShowEffectBlock { .. }
        | Event::Compare { .. }
        | Event::ToggleDevice { .. }
        | Event::StartBluetoothScan
        | Event::StopBluetoothScan
        | Event::DismissStatus
        | Event::SwitchExternalMidi { .. }
        | Event::Midi { .. }
        | Event::Loaded { .. }
        | Event::BackupsRead { .. }
        | Event::Paced { .. }
        | Event::SoundPaced
        | Event::OwnClock { .. } => Cause::new(S::Change),
    }
}

/// Whether `unit`'s setting at `slot` is one of its pattern's steps,
/// drawn as bars.
fn is_pattern(model: &Model, unit: Unit, slot: Slot) -> bool {
    model.effect(unit).is_some_and(|kind| {
        kind.setting(slot)
            .is_some_and(|param| kind.card(param) == crate::mfx::Card::Pattern)
    })
}

/// What a looper control is called as a step; every one listed.
fn loop_cause(event: &LoopEvent) -> Cause {
    Cause::new(match event {
        LoopEvent::Record(_)
        | LoopEvent::RecordClip { .. }
        | LoopEvent::Overdub(_)
        | LoopEvent::Capture { .. } => take_name(event).unwrap_or(S::Record),
        LoopEvent::NameClip { .. } => S::RenameClip,
        LoopEvent::Mute(_) => S::MuteTrack,
        LoopEvent::PlayOnce { .. } => S::PlayOnce,
        LoopEvent::ThenStop { .. } => S::ThenStop,
        LoopEvent::Quantise { .. } => S::Quantise,
        LoopEvent::Double { .. } => S::Double,
        LoopEvent::Clear { .. } => S::DeleteClip,
        LoopEvent::FromKeys(_) => S::ChangeSource,
        LoopEvent::SetLength { .. } => S::SetLength,
        LoopEvent::NameScene { .. } => S::RenameScene,
        LoopEvent::SetQuantise(_) => S::LaunchQuantise,
        // Nothing kept with the song, or nothing named yet.
        LoopEvent::Arm { .. }
        | LoopEvent::SetGranular(_)
        | LoopEvent::Launch { .. }
        | LoopEvent::LaunchScene(_)
        | LoopEvent::Stop(_)
        | LoopEvent::StopAll
        | LoopEvent::SetDelay(_)
        | LoopEvent::SetInputDelay(_)
        | LoopEvent::Play(_)
        | LoopEvent::Click(_) => S::Change,
    })
}

/// What the notes a looper control starts taking in are called as a step:
/// a recording's, an overdub's or a capture's. None for any other.
pub(super) const fn take_name(event: &LoopEvent) -> Option<StepName> {
    match event {
        LoopEvent::Record(_) | LoopEvent::RecordClip { .. } => Some(S::Record),
        LoopEvent::Overdub(_) => Some(S::Overdub),
        LoopEvent::Capture { .. } => Some(S::Capture),
        LoopEvent::Arm { .. }
        | LoopEvent::NameClip { .. }
        | LoopEvent::SetGranular(_)
        | LoopEvent::Launch { .. }
        | LoopEvent::LaunchScene(_)
        | LoopEvent::Stop(_)
        | LoopEvent::StopAll
        | LoopEvent::NameScene { .. }
        | LoopEvent::SetQuantise(_)
        | LoopEvent::Mute(_)
        | LoopEvent::PlayOnce { .. }
        | LoopEvent::ThenStop { .. }
        | LoopEvent::Quantise { .. }
        | LoopEvent::Double { .. }
        | LoopEvent::Clear { .. }
        | LoopEvent::SetDelay(_)
        | LoopEvent::FromKeys(_)
        | LoopEvent::SetLength { .. }
        | LoopEvent::SetInputDelay(_)
        | LoopEvent::Play(_)
        | LoopEvent::Click(_) => None,
    }
}

/// What the looper takes in on the clock, between two things asked of it:
/// a recording landing, an overdub's notes. Named as the control that
/// started taking them; one step however many notes come.
pub(super) const fn take_cause(model: &Model) -> Cause {
    Cause::merged(model.take, Merge::Take(model.asked))
}

/// Whether what's kept now, by `cause`, is a step of its own: not while
/// Undo puts one back, nor a change the keyboard's replies make (a
/// sound's read making its changes whole) rather than the looper's take.
pub(super) fn is_step(model: &Model, kept: &Kept) -> bool {
    let take = matches!(model.cause.merge, Some(Merge::Take(_)));
    !model.undoing && (!take || model.history.song_changed(&kept.setup.song))
}

/// What's kept now, to undo to.
pub(super) fn kept(model: &Model, setup: Setup) -> Kept {
    Kept {
        setup,
        presets: Arc::clone(&model.presets),
        loaded: model.loaded.clone(),
    }
}

/// Whether Undo and Redo can go: not while the looper takes in notes,
/// which would change what's kept under them.
pub fn can_undo(model: &Model) -> bool {
    model.stored == Stored::Read && !model.looper.taking()
}

/// Undo (`forward` false) or Redo: what was kept the other side of the
/// last step, put back.
pub(super) fn undo(model: &mut Model, forward: bool) -> Command<Effect, Event> {
    if !can_undo(model) {
        return Command::done();
    }
    let kept = if forward {
        model.history.redo()
    } else {
        model.history.undo()
    };
    let Some(kept) = kept.cloned() else {
        return Command::done();
    };
    restore(model, &kept)
}

/// Makes the model keep `kept`, sending the keyboard only what differs
/// from what it was sent, and the looper only the clips that differ.
fn restore(model: &mut Model, kept: &Kept) -> Command<Effect, Event> {
    // Parts move only as one's added or taken away: then a layer's solo
    // ends on the sound it's on, before the parts move, and what's sent is
    // compared from there.
    let moving = settings::parts_in(&kept.setup) != model.parts.len();
    let mut bytes = if moving {
        layers::end_solo(model)
    } else {
        Vec::new()
    };
    let before = Sent::of(model);
    let mut old = core::mem::take(&mut model.parts);
    settings::apply(model, &kept.setup);
    for (part, old) in model.parts.iter_mut().zip(&mut old) {
        if part.sound == old.sound {
            // The same sound on the same part: what was read of it stays,
            // with the edits kept.
            let edits = core::mem::take(&mut part.layers.edits);
            part.layers = core::mem::take(&mut old.layers);
            part.layers.restore(edits);
            let edits = core::mem::take(&mut part.kit.edits);
            part.kit = core::mem::take(&mut old.kit);
            part.kit.restore(edits);
        }
    }
    // Neither solo is kept: each stays while its part is clearly the same
    // part (where it was, its sound as it was), and ends otherwise rather
    // than land on another. A part's sound written again ends a layer's
    // solo on the keyboard too.
    let same: Vec<bool> = model
        .parts
        .iter()
        .zip(&old)
        .map(|(new, old)| !moving && new.sound == old.sound)
        .collect();
    for ((part, old), same) in model.parts.iter_mut().zip(&old).zip(&same) {
        part.soloed = old.soloed && *same;
    }
    if !same.get(model.editing()).copied().unwrap_or_default() {
        model.solo = None;
    }
    model.presets = Arc::clone(&kept.presets);
    // Kept with its presets, so the one loaded is among them.
    model.loaded.clone_from(&kept.loaded);
    loops::restore(model, &kept.setup.song);
    let after = Sent::of(model);
    let (difference, sound) = after.since(&before, model);
    // What's kept now is the step put back: not a change of its own.
    model.undoing = true;
    let command = if sound && model.sound_pace.hold(Held::Everything) {
        // A sound went within the pace: everything goes once it allows.
        commit(model, bytes)
    } else {
        bytes.extend(difference);
        let paced = if sound {
            pace_sounds()
        } else {
            Command::done()
        };
        commit(model, bytes).and(paced)
    };
    model.undoing = false;
    command
}

/// What the keyboard was sent of everything Undo puts back, as messages.
struct Sent {
    parts: Vec<PartSent>,
    /// The keys, the effects, their sources and the keyboard's settings.
    shared: Vec<u8>,
}

/// What a part was sent.
struct PartSent {
    sound: Option<usize>,
    /// Its settings, every one; its level 0 if it's silent.
    settings: Vec<u8>,
    /// Its settings that are the sound's own, by value: one back to the
    /// sound's needs the sound written again.
    sound_settings: Vec<(Control, i16)>,
    layers: BTreeMap<layer::Place, (u8, u8)>,
    kit: BTreeMap<layer::Place, (u8, u8)>,
    /// What goes after its layers: its layers' solo and chorus.
    after: Vec<u8>,
}

impl Sent {
    fn of(model: &Model) -> Self {
        let parts = (0..model.parts.len())
            .map(|index| {
                let part = &model.parts[index];
                let mut settings = go_keys::settings_apart(
                    Scope::Part(parts::number(index)),
                    &every_setting(model, index),
                );
                if part.silent() {
                    settings.extend(level(model, index));
                }
                let mut after = layers::solo_again(model, index);
                after.extend(chorus_layers(model, index));
                PartSent {
                    sound: part.sound,
                    settings,
                    sound_settings: Control::part_controls()
                        .filter(|control| matches!(control.target(), Target::Sound(_)))
                        .map(|control| (control, model.part_value(index, control)))
                        .collect(),
                    layers: part.layers.edits.clone(),
                    kit: part.kit.edits.clone(),
                    after,
                }
            })
            .collect();
        let mut shared = effect_sources(model);
        shared.extend(solo(model));
        shared.extend(parts::zones(model));
        shared.extend(parts::others_off(model));
        shared.extend(shared_sources(model, true));
        shared.extend(go_keys::settings_apart(
            Scope::Keyboard,
            &keyboard_settings(model, true),
        ));
        shared.extend(effect_units(model, true));
        Self { parts, shared }
    }

    /// What to send a keyboard sent `before` for it to have this, and
    /// whether a part's sound is written.
    fn since(&self, before: &Self, model: &Model) -> (Vec<u8>, bool) {
        let mut bytes = Vec::new();
        let mut sound = false;
        for (index, now) in self.parts.iter().enumerate() {
            if let Some(difference) = before
                .parts
                .get(index)
                .and_then(|was| now.since(was, index))
            {
                bytes.extend(difference);
            } else {
                bytes.extend(whole_part(model, index));
                sound = true;
            }
        }
        bytes.extend(go_keys::joined(&differing(&before.shared, &self.shared).0));
        (bytes, sound)
    }
}

impl PartSent {
    /// What to send part `index` (from 0), sent `was`, for it to have
    /// this; none if it's to be written whole: its sound new, or what was
    /// written over the sound's own no longer written.
    fn since(&self, was: &Self, index: usize) -> Option<Vec<u8>> {
        let back_to_sound = self
            .sound_settings
            .iter()
            .zip(&was.sound_settings)
            .any(|(&(control, value), &(_, old))| value != old && !control.written(value));
        let (after, dropped) = differing(&was.after, &self.after);
        if was.sound != self.sound || back_to_sound || dropped {
            return None;
        }
        let (settings, _) = differing(&was.settings, &self.settings);
        let mut bytes = go_keys::joined(&settings);
        let part = parts::number(index);
        let layers = changed_bytes(&was.layers, &self.layers);
        let kit = changed_bytes(&was.kit, &self.kit);
        if layers.is_empty() && kit.is_empty() {
            bytes.extend(after);
            return Some(bytes);
        }
        if !layers.is_empty() {
            bytes.extend(go_keys::sound_bytes(part, &layers));
        }
        if !kit.is_empty() {
            bytes.extend(go_keys::kit_bytes(part, &kit));
        }
        // Layers written again: what goes over them goes again too.
        bytes.extend(&self.after);
        Some(bytes)
    }
}

/// Of a sound's changed bytes, then and now, each byte either has, as it
/// should be now: its value, or as it was without the change. Empty if
/// none differ; else every one, so each value goes whole.
fn changed_bytes(
    was: &BTreeMap<layer::Place, (u8, u8)>,
    now: &BTreeMap<layer::Place, (u8, u8)>,
) -> layer::Bytes {
    if was == now {
        return layer::Bytes::new();
    }
    was.iter()
        .map(|(&place, &(_, own))| (place, own))
        .chain(now.iter().map(|(&place, &(value, _))| (place, value)))
        .collect()
}

/// The messages of `now` to send a keyboard sent `was` for it to have
/// what `now` writes, in `now`'s order, whole: each that writes a byte
/// `now` leaves other than `was` did, and after one goes, each later one
/// writing its bytes, so the last lands. Then whether `was` wrote a byte
/// `now` doesn't: one only writing over the sound's own can't be put back
/// so.
fn differing(was: &[u8], now: &[u8]) -> (Vec<u8>, bool) {
    let (was_bytes, was_rest) = memory(was);
    let (now_bytes, now_rest) = memory(now);
    let mut rewritten = BTreeSet::new();
    let mut bytes = Vec::new();
    for message in go_keys::messages(now) {
        let writes = go_keys::writes(&message.bytes);
        let send = if writes.is_empty() {
            !was_rest.contains(&message.bytes)
        } else {
            addresses(&writes)
                .any(|(at, _)| rewritten.contains(&at) || was_bytes.get(&at) != now_bytes.get(&at))
        };
        if send {
            rewritten.extend(addresses(&writes).map(|(at, _)| at));
            bytes.extend(message.bytes);
        }
    }
    let dropped = was_bytes.keys().any(|at| !now_bytes.contains_key(at))
        || was_rest.iter().any(|message| !now_rest.contains(message));
    (bytes, dropped)
}

/// What `bytes` leave a keyboard's memory as, by address, the last write
/// counting; and its messages that aren't data sets.
fn memory(bytes: &[u8]) -> (BTreeMap<u32, u8>, BTreeSet<Vec<u8>>) {
    let mut memory = BTreeMap::new();
    let mut rest = BTreeSet::new();
    for message in go_keys::messages(bytes) {
        let writes = go_keys::writes(&message.bytes);
        if writes.is_empty() {
            rest.insert(message.bytes);
        }
        memory.extend(addresses(&writes));
    }
    (memory, rest)
}

/// Each byte data sets write, by address as one number.
fn addresses(writes: &[([u8; 4], Vec<u8>)]) -> impl Iterator<Item = (u32, u8)> + '_ {
    writes
        .iter()
        .flat_map(|(address, data)| (crate::go_keys::linear(*address)..).zip(data.iter().copied()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cutoff(value: i16) -> Vec<u8> {
        go_keys::setting(Scope::Part(1), Control::Cutoff, value)
    }

    fn resonance(value: i16) -> Vec<u8> {
        go_keys::setting(Scope::Part(1), Control::Resonance, value)
    }

    #[test]
    fn only_what_changed_is_sent_again() {
        let was = [cutoff(10), resonance(20)].concat();
        assert_eq!(differing(&was, &was), (Vec::new(), false));
        let now = [cutoff(30), resonance(20)].concat();
        assert_eq!(differing(&was, &now), (cutoff(30), false));
    }

    #[test]
    fn a_setting_no_longer_written_is_dropped() {
        let was = [cutoff(10), resonance(20)].concat();
        assert_eq!(differing(&was, &cutoff(10)), (Vec::new(), true));
    }

    #[test]
    fn a_message_that_isnt_a_data_set_is_sent_when_new_and_dropped_when_gone() {
        let other = go_keys::read_sound(1);
        let with = [cutoff(10), other.clone()].concat();
        assert_eq!(differing(&cutoff(10), &with), (other, false));
        assert_eq!(differing(&with, &cutoff(10)), (Vec::new(), true));
    }
}
