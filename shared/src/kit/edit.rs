//! Changing a kit: its bytes as changed, put back, and the editor's actions on the part being edited.

use super::*;

impl Kit {
    /// A setting's value on key `key` (for wave `wave`), once it's back.
    #[must_use]
    pub fn value(&self, key: u8, wave: u8, control: KeyControl) -> Option<i16> {
        control.value(key, wave, |place| self.byte(place))
    }

    /// What it was before any change.
    #[must_use]
    pub fn value_was(&self, key: u8, wave: u8, control: KeyControl) -> Option<i16> {
        control.value(key, wave, |place| self.was(place))
    }

    /// Changes one setting's bytes, remembering what each was: all of them
    /// kept while any differs, so the value is written whole; none once
    /// it's back to what it was.
    pub(super) fn change(&mut self, bytes: &[(Place, u8)]) {
        let Some(was) = bytes
            .iter()
            .map(|&(place, _)| self.was(place))
            .collect::<Option<Vec<u8>>>()
        else {
            return;
        };
        let changed = bytes.iter().zip(&was).any(|(&(_, now), &was)| now != was);
        for (&(place, now), &was) in bytes.iter().zip(&was) {
            if changed {
                self.edits.insert(place, (now, was));
            } else {
                self.edits.remove(&place);
            }
        }
    }

    /// The changed bytes, to write after the kit.
    #[must_use]
    pub fn bytes(&self) -> Bytes {
        self.edits
            .iter()
            .map(|(&place, &(value, _))| (place, value))
            .collect()
    }

    /// Changes kept from before (settings saved).
    pub(crate) fn restore(&mut self, edits: BTreeMap<Place, (u8, u8)>) {
        self.edits = edits;
    }

    /// The changed bytes `which` picks, as they were: to put back.
    pub(super) fn originals(&self, which: impl Fn(Place) -> bool) -> Vec<(Place, u8)> {
        self.edits
            .iter()
            .filter(|&(&place, _)| which(place))
            .map(|(&place, &(_, was))| (place, was))
            .collect()
    }

    /// Puts these bytes back as they were: no longer changes.
    pub(super) fn put_back(&mut self, bytes: &[(Place, u8)]) {
        for (place, _) in bytes {
            self.edits.remove(place);
        }
    }
}

/// The part being edited's kit, to change, with its keyboard part.
pub(super) fn editing(model: &mut Model) -> (u8, &mut Kit) {
    let part = parts::number(model.editing());
    (part, &mut model.edited_mut().kit)
}

/// Shows the last key hit in `bytes` on the part being edited's channel,
/// while its kit is shown. True if it changed.
///
/// The keyboard sends what's played on each sounding part's channel, part
/// n on channel n.
pub fn follow_played(model: &mut Model, bytes: &[u8]) -> bool {
    // Not while the wave picker is open for the key shown: the wave
    // chosen is for it.
    if !crate::layers::kit_shown(model) || !model.kit_follow || model.key_wave.is_some() {
        return false;
    }
    let note_on = 0x90 | (parts::number(model.editing()) - 1);
    let played = crate::go_keys::messages(bytes)
        .into_iter()
        .rev()
        .find_map(|message| {
            let [status, key, velocity] = message.bytes[..] else {
                return None;
            };
            (status == note_on && KEYS.contains(&key) && (1..0x80).contains(&velocity))
                .then_some(key)
        });
    match played {
        Some(key) if key != model.key => {
            show(model, key);
            true
        }
        _ => false,
    }
}

/// Shows key `key` of the part being edited's kit, asked for next if it
/// isn't back.
pub fn show(model: &mut Model, key: u8) {
    model.key = key.clamp(*KEYS.start(), *KEYS.end());
    let key = model.key;
    model.edited_mut().kit.prefer(key);
}

/// Sets a setting of the key shown (for wave `wave`), once the key is back.
pub fn set(model: &mut Model, wave: u8, control: KeyControl, value: i16) -> Vec<u8> {
    let key = model.key;
    let (part, kit) = editing(model);
    if !kit.has(key) || wave >= WAVES {
        return Vec::new();
    }
    let bytes = control.bytes(key, wave, value);
    kit.change(&bytes);
    go_keys::kit_bytes(part, &bytes.into_iter().collect())
}

/// Wave `wave` of the key shown: its group and (left) number, once the
/// key is back.
#[must_use]
pub fn wave(model: &Model, wave: u8) -> Option<(u16, u16)> {
    wave_of(model, model.key, wave)
}

/// Wave `wave` of key `key`: its group and (left) number, once the key is
/// back.
#[must_use]
pub fn wave_of(model: &Model, key: u8, wave: u8) -> Option<(u16, u16)> {
    let kit = &model.edited().kit;
    let value = |control| {
        kit.value(key, wave, control)
            .and_then(|value| u16::try_from(value).ok())
    };
    Some((value(KeyControl::WaveGroup)?, value(KeyControl::Wave)?))
}

/// Gives wave `wave` of the key shown a wave, and its right one for a
/// stereo pair, and switches it on.
pub fn set_wave(model: &mut Model, wave: u8, group: u16, number: u16) -> Vec<u8> {
    let Some(right) = crate::layers::right_of(model, group, number) else {
        return Vec::new();
    };
    let key = model.key;
    let (part, kit) = editing(model);
    if !kit.has(key) || wave >= WAVES {
        return Vec::new();
    }
    let number_bytes: Vec<(Place, u8)> = [
        (KeyControl::WaveGroupType, 0),
        (KeyControl::WaveGroup, group),
        (KeyControl::Wave, number),
        (KeyControl::WaveRight, right),
    ]
    .into_iter()
    .flat_map(|(control, value)| control.bytes(key, wave, i16::try_from(value).unwrap_or_default()))
    .collect();
    let switch = KeyControl::WaveSwitch.bytes(key, wave, 1);
    kit.change(&number_bytes);
    kit.change(&switch);
    go_keys::kit_bytes(part, &number_bytes.into_iter().chain(switch).collect())
}

/// The next (or previous) wave the keyboard has for wave `wave` of the key
/// shown, wrapping around; from one it hasn't, the nearest in number.
pub fn step_wave(model: &mut Model, wave: u8, forward: bool) -> Vec<u8> {
    let Some(now) = self::wave(model, wave) else {
        return Vec::new();
    };
    crate::layers::next(model, now, forward).map_or_else(Vec::new, |(group, number)| {
        set_wave(model, wave, group, number)
    })
}

/// Wave `wave` of the key shown is changed from the kit's.
#[must_use]
pub fn wave_changed(model: &Model, wave: u8) -> bool {
    let kit = &model.edited().kit;
    [KeyControl::WaveGroup, KeyControl::Wave]
        .into_iter()
        .any(|control| {
            kit.value(model.key, wave, control) != kit.value_was(model.key, wave, control)
        })
}

/// Key `key`'s every byte as it is now, to paste on another key (in this
/// kit or another), once it's back.
#[must_use]
pub fn copy_key(model: &Model, key: u8) -> Option<Vec<u8>> {
    let kit = &model.edited().kit;
    (0..KEY_SIZE)
        .map(|index| kit.byte((key, u8::try_from(index).ok()?)))
        .collect()
}

/// Makes key `key` what `copied` was: every byte, each remembering what
/// it was (a wave's number kept whole, as it's written), once the key is
/// back.
pub fn paste_key(model: &mut Model, key: u8, copied: &[u8]) -> Vec<u8> {
    let (part, kit) = editing(model);
    if !KEYS.contains(&key) || !kit.has(key) || copied.len() != KEY_SIZE {
        return Vec::new();
    }
    let at = |index: usize| (key, u8::try_from(index).unwrap_or_default());
    let words: Vec<Vec<Place>> = (0..WAVES)
        .flat_map(|wave| {
            [
                KeyControl::WaveGroup,
                KeyControl::Wave,
                KeyControl::WaveRight,
            ]
            .map(|control| control.places(key, wave).collect())
        })
        .collect();
    let in_word: BTreeSet<Place> = words.iter().flatten().copied().collect();
    let byte = |place: Place| (place, copied[usize::from(place.1)]);
    for index in 0..KEY_SIZE {
        if !in_word.contains(&at(index)) {
            kit.change(&[byte(at(index))]);
        }
    }
    for word in &words {
        kit.change(&word.iter().map(|&place| byte(place)).collect::<Vec<_>>());
    }
    let all: Bytes = (0..KEY_SIZE).map(|index| byte(at(index))).collect();
    go_keys::kit_bytes(part, &all)
}

/// Puts a setting of the key shown (for wave `wave`) back as the kit had it.
/// A wave's number goes back with its group and right wave, as it's written.
pub fn reset(model: &mut Model, wave: u8, control: KeyControl) -> Vec<u8> {
    reset_of(model, model.key, wave, control)
}

/// Puts a setting of key `key` (for wave `wave`) back as the kit had it,
/// a wave whole.
pub fn reset_of(model: &mut Model, key: u8, wave: u8, control: KeyControl) -> Vec<u8> {
    let controls: &[KeyControl] = match control {
        KeyControl::Wave | KeyControl::WaveGroup | KeyControl::WaveRight => &[
            KeyControl::WaveGroupType,
            KeyControl::WaveGroup,
            KeyControl::Wave,
            KeyControl::WaveRight,
        ],
        KeyControl::Level
        | KeyControl::Pitch
        | KeyControl::Fine
        | KeyControl::RandomPitch
        | KeyControl::Pan
        | KeyControl::RandomPan
        | KeyControl::AlternatePan
        | KeyControl::MuteGroup
        | KeyControl::AssignType
        | KeyControl::OneShot
        | KeyControl::EnvMode
        | KeyControl::VelocityControl
        | KeyControl::DryLevel
        | KeyControl::ChorusLevel
        | KeyControl::ReverbLevel
        | KeyControl::PitchDepth
        | KeyControl::PitchAttack
        | KeyControl::PitchDecay
        | KeyControl::PitchTime3
        | KeyControl::PitchRelease
        | KeyControl::PitchLevel0
        | KeyControl::PitchLevel1
        | KeyControl::PitchLevel2
        | KeyControl::PitchLevel3
        | KeyControl::PitchLevel4
        | KeyControl::FilterType
        | KeyControl::Cutoff
        | KeyControl::Resonance
        | KeyControl::CutoffVelocity
        | KeyControl::FilterDepth
        | KeyControl::FilterAttack
        | KeyControl::FilterDecay
        | KeyControl::FilterTime3
        | KeyControl::FilterLevel0
        | KeyControl::FilterLevel1
        | KeyControl::FilterLevel2
        | KeyControl::FilterLevel4
        | KeyControl::FilterSustain
        | KeyControl::FilterRelease
        | KeyControl::AmpVelocity
        | KeyControl::AmpAttack
        | KeyControl::AmpDecay
        | KeyControl::AmpTime3
        | KeyControl::AmpRelease
        | KeyControl::AmpLevel1
        | KeyControl::AmpLevel2
        | KeyControl::AmpSustain
        | KeyControl::WaveSwitch
        | KeyControl::WaveGroupType
        | KeyControl::WaveGain
        | KeyControl::WaveCoarse
        | KeyControl::WaveFine
        | KeyControl::WavePan
        | KeyControl::WaveLevel
        | KeyControl::WaveVelocityLow
        | KeyControl::WaveVelocityHigh => &[control],
    };
    let places: BTreeSet<Place> = controls
        .iter()
        .flat_map(|control| control.places(key, wave))
        .collect();
    reset_where(model, |place| places.contains(&place))
}

/// Puts key `key` back as the kit had it.
pub fn reset_key(model: &mut Model, key: u8) -> Vec<u8> {
    reset_where(model, |(block, _)| block == key)
}

/// Puts the changes `which` picks back as the kit had them.
pub fn reset_where(model: &mut Model, which: impl Fn(Place) -> bool) -> Vec<u8> {
    let (part, kit) = editing(model);
    let originals = kit.originals(which);
    kit.put_back(&originals);
    if originals.is_empty() {
        return Vec::new();
    }
    go_keys::kit_bytes(part, &originals.into_iter().collect())
}
