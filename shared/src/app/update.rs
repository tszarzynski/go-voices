//! What each event does to the model, and what it sends.

use super::*;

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

/// Changes the parts on the zone map: starts again from a layout, adds or
/// takes away a part, or moves a part's keys.
pub(super) fn edit_parts(model: &mut Model, event: &Event) -> Command<Effect, Event> {
    if let Event::SetKeys { part, low, high } = *event {
        if !parts::set_keys(model, usize::from(part), low, high) {
            return Command::done();
        }
        return commit(model, parts::zones(model));
    }
    // A solo ends on the part it's on, before parts move.
    let mut bytes = layers::end_solo(model);
    match *event {
        Event::StartLayout(layout) => {
            parts::start(model, layout);
            bytes.extend(everything(model));
        }
        Event::AddPart if parts::add(model) => {
            bytes.extend(whole_part(model, model.editing()));
            bytes.extend(parts::zones(model));
        }
        Event::RemovePart(part) if parts::remove(model, usize::from(part)) => {
            bytes.extend(everything(model));
        }
        _ => {}
    }
    commit(model, bytes)
}

/// Changes a setting and sends it, so it's heard straight away.
pub(super) fn set_control(
    model: &mut Model,
    control: Control,
    value: i16,
) -> Command<Effect, Event> {
    let value = control.clamp(value);
    if value == model.value(control) {
        return Command::done();
    }
    // A setting of the sound's own, on a part whose sound the app didn't
    // pick (the keyboard's at start): there'd be no sound to come back to.
    if control.sound_s().is_some() && model.sound(model.editing()).is_none() {
        return Command::done();
    }
    let default = model.default_value(control);
    if model.scope(control) == Scope::Keyboard {
        model.touched.insert(control);
    }
    let edits = model.edits_for_mut(control);
    if value == default {
        edits.remove(&control);
    } else {
        edits.insert(control, value);
    }
    let target = model.target(control);
    let bytes = if !control.written(value) {
        sound_again(model, model.editing())
    } else if control == Control::Level && model.edited().muted {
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
    commit(model, bytes)
}

/// Part `index`'s sound written again, so a setting of its own the
/// keyboard can't be told to leave (Sound's) comes back as it's made; then
/// every setting of the part, its layer edits and its octave (in its zone),
/// as `whole_part` leaves the keys alone.
fn sound_again(model: &Model, index: usize) -> Vec<u8> {
    let mut bytes = outgoing::whole_part(model, index);
    let octave = Control::Octave;
    let value = model.parts[index]
        .edits
        .get(&octave)
        .copied()
        .unwrap_or_else(|| octave.default(parts::scope(index)));
    bytes.extend(go_keys::setting(
        Scope::Part(model.part(index)),
        octave,
        value,
    ));
    bytes
}

/// Puts every setting of the part being edited back to the keyboard's own.
pub(super) fn reset_part(model: &mut Model) -> Command<Effect, Event> {
    let index = model.editing();
    let defaults: Edits = core::mem::take(&mut model.edited_mut().edits)
        .into_keys()
        .map(|control| (control, control.default(parts::scope(index))))
        .collect();
    // A setting of the sound's own set: the sound again, as it's made.
    if defaults.keys().any(|control| control.sound_s().is_some()) {
        let bytes = sound_again(model, index);
        return commit(model, bytes);
    }
    let mut bytes = go_keys::settings(Scope::Part(model.part(index)), &defaults);
    if model.parts[index].muted {
        bytes.extend(level(model, index));
    }
    commit(model, bytes)
}

/// Mutes part `index`, or unmutes it: its level on the keyboard goes to 0,
/// or back to its setting.
pub(super) fn mute_part(model: &mut Model, index: usize) -> Command<Effect, Event> {
    let Some(part) = model.parts.get_mut(index) else {
        return Command::done();
    };
    part.muted = !part.muted;
    let bytes = level(model, index);
    // Kept, as the part's other settings are.
    commit(model, bytes)
}

/// Part `index`'s level as the keyboard should have it: 0 while it's
/// muted, else its setting.
pub(super) fn level(model: &Model, index: usize) -> Vec<u8> {
    let part = &model.parts[index];
    let value = if part.muted {
        0
    } else {
        part.edits
            .get(&Control::Level)
            .copied()
            .unwrap_or_else(|| Control::Level.default(parts::scope(index)))
    };
    go_keys::setting(Scope::Part(part.playing), Control::Level, value)
}

/// Picks a patch for the part being edited: sends it to every connected
/// keyboard and puts it first in the recents.
pub(super) fn select(model: &mut Model, id: usize) -> Command<Effect, Event> {
    if model.patch(id).is_none() {
        return Command::done();
    }
    let index = model.editing();
    model.edited_mut().sound = Some(id);
    // A new sound: its layers are the keyboard's again.
    model.solo = None;
    model.edited_mut().layers.forget();
    model.recents.retain(|&recent| recent != id);
    model.recents.insert(0, id);
    model.recents.truncate(RECENTS);
    // Recent reorders; elsewhere the list stays as it is.
    if model.filters.place == Place::Recent {
        model.refresh();
    }
    if !model.seamless {
        return commit(model, sound(model, index));
    }
    // The spare takes over: notes still sounding on the other part ring on.
    model.parts[index].playing = parts::idle(model, index);
    let mut bytes = whole_part(model, index);
    bytes.extend(parts::zones(model));
    commit(model, bytes)
}

/// Saves, updates, renames or deletes a preset.
pub(super) fn edit_presets(model: &mut Model, event: Event) -> Command<Effect, Event> {
    let setup = settings::setup(model);
    match event {
        Event::SavePreset { name } => {
            let id = model.presets.iter().map(|p| p.id + 1).max().unwrap_or(1);
            // Without a name, the one Save new suggests.
            let name = match name.trim() {
                "" => view::preset_name(model),
                name => name.into(),
            };
            model.presets.push(Preset { id, name, setup });
            model.loaded = Some(id);
        }
        Event::UpdatePreset(id) => {
            if let Some(preset) = model.presets.iter_mut().find(|p| p.id == id) {
                preset.setup = setup;
                model.loaded = Some(id);
            }
        }
        Event::RenamePreset { id, name } => {
            let name = name.trim();
            if let Some(preset) = model.presets.iter_mut().find(|p| p.id == id)
                && !name.is_empty()
            {
                preset.name = name.into();
            }
        }
        Event::DeletePreset(id) => {
            model.presets.retain(|p| p.id != id);
            if model.loaded == Some(id) {
                model.loaded = None;
            }
        }
        _ => return Command::done(),
    }
    commit(model, Vec::new())
}

/// Plays the next (or previous) preset listed, wrapping around.
pub(super) fn step_presets(model: &mut Model, forward: bool) -> Command<Effect, Event> {
    let ids: Vec<u32> = model.listed_presets().map(|p| p.id).collect();
    browse::step(&ids, model.loaded, forward).map_or_else(Command::done, |id| recall(model, id))
}

/// Plays a preset. Every setting is written, so nothing is left from
/// before; with seamless switching it goes to the spare parts.
pub(super) fn recall(model: &mut Model, id: u32) -> Command<Effect, Event> {
    let Some(setup) = model
        .presets
        .iter()
        .find(|preset| preset.id == id)
        .map(|preset| preset.setup.clone())
    else {
        return Command::done();
    };
    // A solo ends on the sound it's on, before that sound goes.
    let mut bytes = layers::end_solo(model);
    let was_playing: Vec<u8> = model.parts.iter().map(|part| part.playing).collect();
    settings::apply(model, &setup);
    model.loaded = Some(id);
    if model.seamless {
        // Each part goes to whichever of its two it isn't sounding on.
        for (part, &playing) in model.parts.iter_mut().zip(&was_playing) {
            part.playing = playing;
        }
        for index in 0..model.parts.len() {
            model.parts[index].playing = parts::idle(model, index);
        }
    }
    bytes.extend(everything(model));
    bytes.extend(go_keys::settings(
        Scope::Keyboard,
        &keyboard_settings(model, true),
    ));
    commit(model, bytes)
}

/// Turns seamless switching on or off. Off, each part goes back to its own
/// part, with its sound and settings, and the spares' keys go off.
pub(super) fn set_seamless(model: &mut Model, on: bool) -> Command<Effect, Event> {
    if on == model.seamless {
        return Command::done();
    }
    model.seamless = on;
    if on {
        return commit(model, Vec::new());
    }
    let mut bytes = Vec::new();
    for index in 0..model.parts.len() {
        if model.part(index) != parts::number(index) {
            model.parts[index].playing = parts::number(index);
            bytes.extend(whole_part(model, index));
        }
    }
    bytes.extend(parts::zones(model));
    bytes.extend(parts::others_off(model));
    commit(model, bytes)
}

/// The app starts on `platform`: the settings asked for, the keyboards
/// watched and paced, the editor's tooltips sent.
pub(super) fn start(model: &mut Model, platform: Platform) -> Command<Effect, Event> {
    model.platform = platform;
    model.midi.auto_connect_only(is_go_keys);
    // Apple's CoreMIDI speaks Universal MIDI Packets; and a
    // GO:KEYS loses SysEx sent faster than one every 10 ms
    // (docs/go-keys-midi.md).
    if platform != Platform::Android {
        model.midi.set_wire(Wire::Ump);
    }
    model.midi.pace(GAP);
    Command::all([
        settings::load().then_send(Event::Loaded),
        model.midi.start(platform == Platform::Android),
        // The editor's tooltips, once.
        Command::notify_shell(view::texts()).build(),
        render(),
    ])
}

/// The settings kept, read at launch: none the first time. Unreadable,
/// they're left as they are, for a later build to read.
pub(super) fn loaded(model: &mut Model, json: Option<&str>) -> Command<Effect, Event> {
    let Some(json) = json else {
        model.stored = Stored::Read;
        return render();
    };
    let Some(settings) = Settings::from_json(json) else {
        model.stored = Stored::Unreadable;
        return render();
    };
    model.stored = Stored::Read;
    settings::restore(model, &settings);
    model.note_preset_edited(&settings::setup(model));
    // A keyboard may have connected while they loaded: it gets them, and
    // sounds holding part of a value are read to make them whole.
    let mut bytes = state(model);
    bytes.extend(layers::reads(model));
    send(model, &bytes).and(render())
}

/// Lists `place`.
pub(super) fn open(model: &mut Model, place: Place) -> Command<Effect, Event> {
    model.filters.place = place;
    model.refresh();
    render()
}

/// Changes what the Edit panel shows (and plays, for a solo). A solo
/// ends when the panel shows something else.
pub(super) fn show(model: &mut Model, event: Event) -> Command<Effect, Event> {
    let bytes = match event {
        Event::EditPart(part) | Event::OpenEditor(part) => {
            let bytes = layers::end_solo(model);
            model.editing = usize::from(part).min(model.parts.len() - 1);
            model.editor |= matches!(event, Event::OpenEditor(_));
            bytes
        }
        Event::ToggleEditor => {
            let bytes = layers::end_solo(model);
            model.editor = !model.editor;
            layers::ask_again(model);
            bytes
        }
        Event::ShowTab(tab) => {
            let bytes = layers::end_solo(model);
            model.tab = tab;
            layers::ask_again(model);
            bytes
        }
        Event::ShowKeyboard(open) => {
            model.keyboard_sheet = open;
            Vec::new()
        }
        // Picking a layer edits it alone.
        Event::SelectLayer(layer) => {
            model.layer = layer.min(layer::LAYERS - 1);
            model.all_layers = false;
            Vec::new()
        }
        Event::SoloLayer(layer) => layers::solo(model, layer),
        Event::EditAllLayers(all) => {
            model.all_layers = all;
            Vec::new()
        }
        Event::ShowSection(section) => {
            model.section = section;
            Vec::new()
        }
        Event::CopyLayer(layer) => {
            layers::copy(model, layer);
            Vec::new()
        }
        Event::SearchWaves(query) => {
            model.wave_query = query;
            Vec::new()
        }
        _ => Vec::new(),
    };
    look(model, bytes)
}

/// Changes the selected layer, and keeps the change.
pub(super) fn edit_layers(model: &mut Model, event: &Event) -> Command<Effect, Event> {
    let bytes = match *event {
        Event::SetLayerControl { control, value } => layers::set(model, control, value),
        Event::ResetLayerControl(control) => layers::reset(model, control),
        Event::ResetLayer(layer) => layers::reset_layer(model, layer),
        Event::PasteLayer(layer) => layers::paste(model, layer),
        Event::ToggleLayer(layer) => layers::toggle(model, layer),
        Event::ToggleFollowsModulation(layer) => layers::toggle_follows(model, layer),
        Event::SetLayerKeys { low, high } => layers::set_keys(model, low, high),
        Event::ResetLayerKeys => layers::reset_keys(model),
        Event::StepWave(forward) => layers::step_wave(model, forward),
        Event::SetWave { group, number } => layers::set_wave(model, group, number),
        _ => return Command::done(),
    };
    commit(model, bytes)
}

/// Whether a MIDI device is a GO:KEYS, which the app connects to by itself:
/// `GO:KEYS MIDI` over Bluetooth, `GO:KEYS` over USB. Other gear is only
/// connected from the keyboards sheet.
pub(super) fn is_go_keys(device: &MidiDevice) -> bool {
    device.name.to_ascii_uppercase().contains("GO:KEYS")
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
    for notice in &notices {
        match notice {
            Notice::Connected(device_id) => {
                // Anything asked for before is asked again.
                layers::forget_reads(model);
                connected.push(device_id.as_str());
            }
            Notice::Bytes { device_id, bytes } => {
                let received = layers::receive(model, device_id, bytes);
                changed |= received.whole;
                healed.extend(received.healed);
                asks.extend(received.asks);
            }
            Notice::Released(_) => layers::forget_reads(model),
        }
    }
    let command = if connected.is_empty() {
        command
    } else {
        let mut bytes = state(model);
        bytes.extend(layers::reads(model));
        let connected: Vec<String> = connected.into_iter().map(String::from).collect();
        command.and(send_to(model, &connected, &bytes))
    };
    // Reads asked again: sent, nothing kept.
    let command = command.and(send(model, &asks));
    // Older saved changes made whole, now their sound is read.
    let command = if healed.is_empty() {
        command
    } else {
        command.and(commit(model, healed))
    };
    if changed {
        command.and(render())
    } else {
        command
    }
}
