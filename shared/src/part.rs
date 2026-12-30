#![deny(clippy::wildcard_enum_match_arm)]
//! The settings the Edit panel changes.
//!
//! Each is described once (where it lives on the keyboard, how it's
//! encoded, its range, its default and its words), so the view, the SysEx
//! and the settings all follow from here.
//!
//! The addresses and encodings are GO:Plus's (`goplus.py`: `PART_MODEL`,
//! `SYS_CTRL_MODEL`).

use crate::words;
use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use core::iter;

use facet::Facet;
use serde::{Deserialize, Serialize};

use crate::{
    codec::{self, Choices, Encoding, U7},
    go_keys::NOTE_NAMES,
    layer::{LayerControl, Place},
    mfx::{self, EffectType},
};

/// One setting the app can change.
#[derive(
    Facet,
    Serialize,
    Deserialize,
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    strum::EnumIter,
)]
#[repr(C)]
pub enum Control {
    /// The part's volume, 0–127.
    Level,
    /// Left to right, 0–127 (64 is the middle).
    Pan,
    /// Mono, poly, or the sound's own.
    Mono,
    /// Legato off, on, or the sound's own.
    Legato,
    /// Glide (portamento) off, on, or the sound's own.
    Glide,
    /// How long a glide takes, 0–127, or 128 for the sound's own.
    GlideTime,
    /// How much the keys' velocity changes the sound, −63 to +63 from the
    /// sound's own.
    VelocitySens,
    /// The filter's cutoff, −64 to +63 from the sound's own.
    Cutoff,
    /// The filter's resonance, −64 to +63 from the sound's own.
    Resonance,
    /// The envelope's attack time, −64 to +63 from the sound's own.
    Attack,
    /// The envelope's decay time, −64 to +63 from the sound's own.
    Decay,
    /// The envelope's release time, −64 to +63 from the sound's own.
    Release,
    /// The vibrato's rate, −64 to +63 from the sound's own.
    VibratoRate,
    /// The vibrato's depth, −64 to +63 from the sound's own.
    VibratoDepth,
    /// How long before the vibrato starts, −64 to +63 from the sound's own.
    VibratoDelay,
    /// How much goes to the reverb, 0–127.
    ReverbSend,
    /// How much goes to the chorus, 0–127.
    ChorusSend,
    /// The shared reverb on or off, for every part.
    ReverbSwitch,
    /// The shared chorus on or off, for every part.
    ChorusSwitch,
    /// The shared reverb's level, 0–127.
    ReverbLevel,
    /// The shared chorus's level, 0–127.
    ChorusLevel,
    /// The part's keys shifted by octaves, −3 to +3.
    Octave,
    /// The part's pitch in semitones, −48 to +48.
    CoarseTune,
    /// The part's pitch in cents, −50 to +50.
    FineTune,
    /// How far the pitch bend wheel bends, in semitones, 0–24.
    BendRange,
    /// How the 12 notes are tuned: equal, or one of [`TEMPERAMENTS`].
    Temperament,
    /// The key a temperament is in: 0 is C, 11 is B.
    TuningKey,
    /// The keyboard's reverb: its own (0), or a character of Roland's
    /// REVERB, from Room 1 to Pan delay (1–8).
    ReverbType,
    /// The reverb's time, or a delay's.
    ReverbTime,
    /// A delay's feedback: how many echoes.
    ReverbFeedback,
    /// The keyboard's tempo, which rates and times set to note values
    /// follow: 20–250.
    Tempo,
    /// The keyboard's chorus: its own (GM2 CHORUS, 0), or the JUNO-DS's
    /// CHORUS (1).
    ChorusType,
    /// The keyboard's own chorus: how deep it swirls.
    ChorusDepth,
    /// How fast.
    ChorusRate,
    /// How much of it is fed back: a metallic, flanging edge.
    ChorusFeedback,
    // The sound's own playing settings, in its common settings: the part's
    // here, its value written after each new sound, or the sound's own
    // (`SOUND_S`) left alone.
    /// The sound's analog feel: a slight drift in pitch, 0–127.
    AnalogFeel,
    /// The sound's stretched tuning: off, or 1–3.
    StretchTune,
    /// In Mono with Legato, whether each joined note starts again.
    LegatoRetrigger,
    /// When the glide happens: always, or between joined notes only.
    GlideMode,
    /// The glide by rate (longer for further) or in a set time.
    GlideType,
    /// Where a glide interrupted starts from: the pitch, or the note.
    GlideStart,
    /// Which effect the part goes through: Effect 1 (0), Effect 2 (1), or
    /// none (2), the keyboard effect only (Roland's Output MFX Select).
    Effect,
    /// An effect's type: 0 From sound (for Effect 1 and 2, the sound's own
    /// effect) or Off (the keyboard effect), else Roland's number for one
    /// of [`mfx::TYPES`].
    EffectType(Unit),
    /// An effect's setting, by its parameter: what it is depends on the
    /// type.
    EffectSetting(Unit, mfx::Slot),
    /// How much of what comes out of an effect goes on to the reverb,
    /// besides each part's own send (which takes the part before it).
    EffectReverb(Unit),
    /// How much of what comes out of an effect goes on to the chorus.
    EffectChorus(Unit),
    /// What drives an effect's control `n` (0–3): off, a controller, bend
    /// (Roland's MFX Control Source, its value as written).
    EffectControlSource(Unit, u8),
    /// What effect control `n` moves: off, or the `n`th of its type's
    /// [`EffectType::controls`] from 1 (MFX Control Assign).
    EffectControlTarget(Unit, u8),
    /// How far, and which way, effect control `n` moves it: ±63.
    EffectControlAmount(Unit, u8),
    /// How the three effects are wired, as written (Roland's MFX
    /// Structure): [`SPLIT`] side by side into the third, the keyboard's
    /// own; or [`CHAIN`], one after another, each part joining at its
    /// effect.
    EffectChain,
    /// The Juno chorus: how deep it swirls, 0–127.
    JunoDepth,
    /// The Juno chorus: how fast it swirls, in 0.05 Hz steps (1–200).
    JunoRate,
    /// The Juno chorus: its delay before the swirl, as an MFX pre-delay
    /// (0–125: 0 to 100 ms).
    JunoPreDelay,
    // The keyboard's own playing preferences (System), as its menu sets
    // them: read from it, written when changed here, kept nowhere.
    /// How the keys' velocity is taken: real (0), or always 1–127.
    KeyVelocity,
    /// How hard to play for loud: Light (1), Medium (2), Heavy (3).
    KeyCurve,
    /// The whole keyboard's tuning, in tenths of a cent: −1000 to +1000.
    MasterTune,
    /// Every part shifted, in semitones: −24 to +24.
    Transpose,
}

/// The Juno chorus's rate, as the MFX write theirs: 0.05 Hz steps.
const JUNO_RATE: mfx::Scale = mfx::Scale::Hz;

/// The Juno chorus's pre-delay, as the MFX write theirs.
const JUNO_PRE_DELAY: mfx::Scale = mfx::Scale::PreDelay;

/// The effects side by side, both into the third (TYPE08): the keyboard's
/// own.
pub const SPLIT: i16 = 7;

/// The effects one after another, 1 → 2 → 3 (TYPE11): a part joins at the
/// effect it picks (heard on a GO:KEYS, 4 December 2026).
pub const CHAIN: i16 = 10;

/// How many controls an effect has.
pub const EFFECT_CONTROLS: u8 = 4;

/// What can drive an effect's control, as written: the GO:KEYS's own pads
/// and sustain pedal.
///
/// Not aftertouch, which its keys don't send, nor (for now) a controller
/// another keyboard sends, which nothing passes on to it.
pub const CONTROL_SOURCES: [(i16, &str); 4] = [
    (0, words::OFF),
    (1, words::RED_PAD),
    (96, words::BEND_BOTH_PADS),
    (64, words::PEDAL),
];

/// One of the keyboard's three multi-effects: two the parts choose
/// between, and one after them for every part (MFX1–3).
#[derive(
    Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[repr(C)]
pub enum Unit {
    /// Effect 1 (MFX1). The default only so every setting can be listed
    /// ([`Control::every`]).
    #[default]
    One,
    /// Effect 2 (MFX2).
    Two,
    /// The keyboard effect, after the others (MFX3).
    Keyboard,
}

impl Unit {
    /// The effect a part's Effect value sends it through (Roland's Output
    /// MFX Select): 0 Effect 1, 1 Effect 2, 2 none, straight on to the
    /// keyboard effect.
    #[must_use]
    pub const fn routed(value: i16) -> Self {
        match value {
            0 => Self::One,
            1 => Self::Two,
            _ => Self::Keyboard,
        }
    }

    /// The Effect value that sends a part through it: [`Self::routed`].
    #[must_use]
    pub const fn route_value(self) -> i16 {
        match self {
            Self::One => 0,
            Self::Two => 1,
            Self::Keyboard => 2,
        }
    }

    /// Every one, in order.
    pub const ALL: [Self; 3] = [Self::One, Self::Two, Self::Keyboard];

    /// What the app calls it side by side: its card's title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::One => words::EFFECT_1,
            Self::Two => words::EFFECT_2,
            Self::Keyboard => "Effect 3",
        }
    }

    /// Roland's number for it, from 0 (MFX1 is 0).
    #[must_use]
    pub const fn index(self) -> u8 {
        match self {
            Self::One => 0,
            Self::Two => 1,
            Self::Keyboard => 2,
        }
    }

    /// The type with Roland's number `value`, if the app offers it.
    #[must_use]
    pub fn kind(value: i16) -> Option<&'static EffectType> {
        u8::try_from(value).ok().and_then(mfx::find)
    }
}

/// What the Effects sheet shows the settings of: a part (its effect and
/// sends), a multi-effect, or the chorus or reverb.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum EffectBlock {
    /// Part `n` (from 0), which it then edits.
    Part(u8),
    /// A multi-effect.
    Unit(Unit),
    /// The keyboard's chorus.
    Chorus,
    /// The keyboard's reverb.
    Reverb,
}

/// An effect type's choices: the sound's own effect, then every type.
fn type_with_sound_s(n: usize) -> (i16, &'static str) {
    type_choice(n, words::FROM_SOUND)
}

/// The keyboard effect's: off, then every type.
fn type_with_off(n: usize) -> (i16, &'static str) {
    type_choice(n, words::OFF)
}

fn type_choice(n: usize, first: &'static str) -> (i16, &'static str) {
    n.checked_sub(1)
        .and_then(|index| mfx::TYPES.get(index))
        .map_or((0, first), |kind| (i16::from(kind.number), kind.name))
}

/// The reverb's types: the keyboard's own, then Roland's REVERB's
/// characters in its order (the JUNO-DS Parameter Guide, p. 58), then the
/// first part's sound's own.
///
/// Presets keep the values: never change one.
pub const REVERB_TYPES: [(i16, &str); 10] = [
    (0, "Keyboard's"),
    // Roland's REVERB character + 1.
    (1, words::ROOM_1),
    (2, words::ROOM_2),
    (3, words::STAGE_1),
    (4, words::STAGE_2),
    (5, words::HALL_1),
    (6, words::HALL_2),
    (REVERB_DELAY, words::DELAY),
    (REVERB_PAN_DELAY, "Pan delay"),
    (SOUND_S_REVERB, words::FROM_SOUND),
];

/// The reverb's Delay and Pan delay types: their feedback sets how many
/// echoes.
const REVERB_DELAY: i16 = 7;
const REVERB_PAN_DELAY: i16 = 8;

/// The chorus's types. Presets keep the values: never change one.
pub const CHORUS_TYPES: [(i16, &str); 3] = [
    (ChorusKind::Gm2.value(), "GM2"),
    (ChorusKind::Juno.value(), "Juno"),
    (ChorusKind::FromSound.value(), words::FROM_SOUND),
];

/// The chorus's kinds, each by its type's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChorusKind {
    /// The keyboard's own GM2 chorus.
    Gm2,
    /// The JUNO-DS's chorus.
    Juno,
    /// The first part's sound's own.
    FromSound,
}

impl ChorusKind {
    /// The Chorus Type value presets keep for it.
    #[must_use]
    pub const fn value(self) -> i16 {
        match self {
            Self::Gm2 => 0,
            Self::Juno => 1,
            Self::FromSound => 2,
        }
    }

    /// The kind a Chorus Type value is; none for a value no kind has.
    #[must_use]
    pub const fn of(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::Gm2),
            1 => Some(Self::Juno),
            2 => Some(Self::FromSound),
            _ => None,
        }
    }
}

/// The reverb type that's the first part's sound's own reverb.
pub const SOUND_S_REVERB: i16 = 9;

/// The chorus type that's the first part's sound's own chorus.
pub const SOUND_S_CHORUS: i16 = ChorusKind::FromSound.value();

/// The temperaments' lowest and highest values.
const TEMPERAMENT_SPAN: (i16, i16) = crate::span!(TEMPERAMENTS);

/// The temperaments: value, name, and each note's offset in cents, C first.
///
/// Presets keep the values: never change one.
/// Offsets are from equal temperament. Just and Pythagorean come from their
/// ratios (the tests check them); Werckmeister III from its published cents.
pub const TEMPERAMENTS: [(i16, &str, [i16; 12]); 4] = [
    (0, "Equal", [0; 12]),
    (1, "Just", [0, 12, 4, 16, -14, -2, -10, 2, 14, -16, -4, -12]),
    (
        2,
        "Pythagorean",
        [0, -10, 4, -6, 8, -2, 12, 2, -8, 6, -4, 10],
    ),
    (
        3,
        "Werckmeister",
        [0, -10, -8, -6, -10, -2, -12, -4, -8, -12, -4, -8],
    ),
];

/// Each note's offset in cents, C first, for temperament `temperament` (one
/// of [`TEMPERAMENTS`]' values) in key `key` (0 is C).
#[must_use]
pub fn scale(temperament: i16, key: i16) -> [i16; 12] {
    let (_, _, offsets) = TEMPERAMENTS
        .iter()
        .find(|(value, ..)| *value == temperament)
        .copied()
        .unwrap_or(TEMPERAMENTS[0]);
    let key = usize::try_from(key.rem_euclid(12)).unwrap_or_default();
    core::array::from_fn(|note| offsets[(note + 12 - key) % 12])
}

/// The chorus's or the reverb's on or off, type and level: what its block
/// in the Effects sheet shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SendControls {
    pub switch: Control,
    pub kind: Control,
    pub level: Control,
}

/// The Edit panel's groups, each by its own name: code asks for one by
/// name, never by its place among the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupName {
    LevelPan,
    Play,
    Mono,
    Glide,
    Tune,
    FilterOffset,
    EnvelopeOffset,
    Vibrato,
    EffectSends,
    Reverb,
    Chorus,
    Tempo,
    Keys,
    Effects,
}

/// A heading in the Edit panel and the settings under it.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    /// Which.
    pub name: GroupName,
    /// `Mix`, `Effect sends`.
    pub title: &'static str,
    /// What the settings do, where the title alone doesn't say. May be
    /// empty.
    pub note: &'static str,
    /// The settings, in order.
    pub controls: &'static [Control],
    /// Those that start a new line: a switch and its own setting first,
    /// then the finer ones under them.
    pub lines: &'static [Control],
}

/// Whose settings: one part's (1–16), or the whole keyboard's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// This part's.
    Part(u8),
    /// Every part's.
    Keyboard,
}

/// Where a setting lives on the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// In each part's block, at this offset.
    Part(u8),
    /// In each part's zone, at this offset.
    Zone(u8),
    /// The part's 12 per-note offsets, at `+25`, from the temperament and
    /// its key together.
    Scale,
    /// At this address: the whole keyboard.
    Keyboard([u8; 4]),
    /// In the part's sound's common settings, where this sound setting is:
    /// a new sound brings its own.
    Sound(LayerControl),
    /// The keyboard's reverb, its type and settings written together:
    /// what each setting means depends on the type.
    Reverb,
    /// The keyboard's chorus, its type and settings written together.
    Chorus,
    /// One of the keyboard's multi-effects, its type and settings written
    /// together, with where it takes them from.
    Effect(Unit),
}

/// What a setting is: one row of `Control::spec`.
#[derive(Clone, Copy)]
struct Spec {
    target: Target,
    encoding: Encoding,
    range: (i16, i16),
    /// Its keyboard's own value (every part's, but for `first_parts`).
    default: i16,
    /// Part 1's and part 2's own values, where they differ from the rest.
    first_parts: Option<(i16, i16)>,
    sound: FromSound,
    choices: Choices,
}

/// Whether a setting has a value for "as the sound has it", and whose.
#[derive(Clone, Copy)]
enum FromSound {
    /// None.
    No,
    /// Roland's (PAT): written, and the keyboard plays the sound's own.
    Roland(i16),
    /// The app's, one past the sound's own values: nothing written.
    App(i16),
}

impl Spec {
    /// A knob from `range.0` to `range.1`, `default` until set.
    const fn knob(target: Target, encoding: Encoding, range: (i16, i16), default: i16) -> Self {
        Self {
            target,
            encoding,
            range,
            default,
            first_parts: None,
            sound: FromSound::No,
            choices: Choices::None,
        }
    }

    /// A choice among `choices`, its range theirs. Only for choices whose
    /// table says their span ([`Choices::span`]): another's range would be
    /// 0 alone, which the tests stop at (use [`Self::with`]).
    const fn chosen(target: Target, encoding: Encoding, choices: Choices, default: i16) -> Self {
        let range = match choices.span() {
            Some(range) => range,
            None => (0, 0),
        };
        Self::knob(target, encoding, range, default).with(choices)
    }

    /// With these choices, its range kept.
    const fn with(self, choices: Choices) -> Self {
        Self { choices, ..self }
    }

    /// Roland's `value` (PAT) is the sound's own.
    const fn pat(self, value: i16) -> Self {
        Self {
            sound: FromSound::Roland(value),
            ..self
        }
    }

    /// The app's `value` leaves it to the sound.
    const fn sound_s(self, value: i16) -> Self {
        Self {
            sound: FromSound::App(value),
            ..self
        }
    }

    /// Part 1 and part 2 have their own values.
    const fn first_parts(self, first: i16, second: i16) -> Self {
        Self {
            first_parts: Some((first, second)),
            ..self
        }
    }
}

/// "From sound" for a choice of off, on or the sound's own: Roland's PAT
/// for the part's, the app's for the sound's own settings (one past on).
const SOUND_SWITCH: i16 = 2;
/// Glide time's PAT.
const PAT_GLIDE_TIME: i16 = 128;
/// Bend range's PAT.
const PAT_BEND: i16 = 25;
/// Analog feel's "From sound", one past its own.
const SOUND_S_ANALOG_FEEL: i16 = 128;
/// Stretch tuning's "From sound", one past its own.
const SOUND_S_STRETCH: i16 = 4;

// The choices, in the panel's order; "From sound": as the sound has it.
const MONO: Choices =
    Choices::Valued(&[(SOUND_SWITCH, words::FROM_SOUND), (1, "Poly"), (0, "Mono")]);
const OFF_ON_SOUND: Choices = Choices::Valued(&[
    (SOUND_SWITCH, words::FROM_SOUND),
    (0, words::OFF),
    (1, words::ON),
]);
const GLIDE_WHEN: Choices = Choices::Valued(&[
    (SOUND_SWITCH, words::FROM_SOUND),
    (0, words::ALWAYS),
    (1, words::LEGATO),
]);
const GLIDE_BY: Choices = Choices::Valued(&[
    (SOUND_SWITCH, words::FROM_SOUND),
    (0, words::RATE),
    (1, words::TIME),
]);
const GLIDE_FROM: Choices = Choices::Valued(&[
    (SOUND_SWITCH, words::FROM_SOUND),
    (0, words::PITCH),
    (1, words::NOTE),
]);
const STRETCH: Choices = Choices::Valued(&[
    (SOUND_S_STRETCH, words::FROM_SOUND),
    (0, words::OFF),
    (1, "1"),
    (2, "2"),
    (3, "3"),
]);
const OCTAVES: Choices = Choices::Valued(&[
    (-3, "−3"),
    (-2, "−2"),
    (-1, "−1"),
    (0, "0"),
    (1, "+1"),
    (2, "+2"),
    (3, "+3"),
]);
const CURVES: Choices = Choices::Valued(&[(1, "Light"), (2, "Medium"), (3, "Heavy")]);
const WIRINGS: Choices = Choices::Valued(&[(SPLIT, "Split"), (CHAIN, "Chain")]);
const TEMPERAMENT: Choices = Choices::Listed(TEMPERAMENTS.len(), |n| {
    (TEMPERAMENTS[n].0, TEMPERAMENTS[n].1)
});
// Fixed by Roland: its switch, 0 off and 1 on.
// Fixed by music: C is 0, B 11.
const KEYS: Choices = Choices::Named(&NOTE_NAMES);
// Fixed by Roland: Output MFX Select, MFX1–3.
const ROUTES: Choices = Choices::Named(&[words::EFFECT_1, words::EFFECT_2, words::NONE]);

impl Control {
    /// It does something on a part playing a drum kit. Heard (5 Dec 2026):
    /// the offsets, tuning and octave work on the whole kit, vibrato does
    /// nothing (a drum key has no LFO). Mono, legato and glide, and the
    /// tunings that bend a scale, make no sense on drums.
    #[must_use]
    pub const fn on_kit(self) -> bool {
        !matches!(
            self,
            Self::Mono
                | Self::Legato
                | Self::LegatoRetrigger
                | Self::Glide
                | Self::GlideTime
                | Self::GlideMode
                | Self::GlideType
                | Self::GlideStart
                | Self::Temperament
                | Self::TuningKey
                | Self::StretchTune
                | Self::AnalogFeel
                | Self::VibratoRate
                | Self::VibratoDepth
                | Self::VibratoDelay
        )
    }

    /// The Edit panel's groups for the part being edited, in order.
    pub const GROUPS: [Group; 9] = [
        Self::group(GroupName::LevelPan),
        Self::group(GroupName::Play),
        Self::group(GroupName::Mono),
        Self::group(GroupName::Glide),
        Self::group(GroupName::Tune),
        Self::group(GroupName::FilterOffset),
        Self::group(GroupName::EnvelopeOffset),
        Self::group(GroupName::Vibrato),
        Self::group(GroupName::EffectSends),
    ];

    /// The Edit panel's groups for the whole keyboard: every part.
    pub const KEYBOARD_GROUPS: [Group; 5] = [
        Self::group(GroupName::Reverb),
        Self::group(GroupName::Chorus),
        Self::group(GroupName::Tempo),
        Self::group(GroupName::Keys),
        Self::group(GroupName::Effects),
    ];

    /// The group `name`: its title, note and settings in order.
    #[must_use]
    pub const fn group(name: GroupName) -> Group {
        let controls: &'static [Self] = match name {
            // Not "Mix": that's how a sound's layers combine.
            GroupName::LevelPan => &[Self::Level, Self::Pan],
            GroupName::Play => &[Self::VelocitySens, Self::Octave],
            GroupName::Mono => &[Self::Mono, Self::Legato, Self::LegatoRetrigger],
            GroupName::Glide => &[
                Self::Glide,
                Self::GlideTime,
                Self::GlideMode,
                Self::GlideType,
                Self::GlideStart,
            ],
            GroupName::Tune => &[
                Self::Temperament,
                Self::TuningKey,
                Self::CoarseTune,
                Self::FineTune,
                Self::BendRange,
                Self::StretchTune,
                Self::AnalogFeel,
            ],
            // Offsets on the sound's own (Roland's "part modify").
            GroupName::FilterOffset => &[Self::Cutoff, Self::Resonance],
            GroupName::EnvelopeOffset => &[Self::Attack, Self::Decay, Self::Release],
            GroupName::Vibrato => &[Self::VibratoRate, Self::VibratoDepth, Self::VibratoDelay],
            GroupName::EffectSends => &[Self::ReverbSend, Self::ChorusSend, Self::Effect],
            // Each effect as an effect unit reads: on, what kind, how much,
            // then its kind's own settings.
            GroupName::Reverb => &[
                Self::ReverbSwitch,
                Self::ReverbType,
                Self::ReverbLevel,
                Self::ReverbTime,
                Self::ReverbFeedback,
            ],
            GroupName::Chorus => &[
                Self::ChorusSwitch,
                Self::ChorusType,
                Self::ChorusLevel,
                Self::ChorusDepth,
                Self::ChorusRate,
                Self::ChorusFeedback,
                Self::JunoDepth,
                Self::JunoRate,
                Self::JunoPreDelay,
            ],
            GroupName::Tempo => &[Self::Tempo],
            GroupName::Keys => &[
                Self::KeyVelocity,
                Self::KeyCurve,
                Self::MasterTune,
                Self::Transpose,
            ],
            // In the Effects window, above the flow it draws.
            GroupName::Effects => &[Self::EffectChain],
        };
        let (title, note, lines): (&'static str, &'static str, &'static [Self]) = match name {
            GroupName::LevelPan => ("Level & pan", "", &[]),
            GroupName::Play => ("Play", "", &[]),
            GroupName::Mono => ("Mono", "", &[]),
            // On or off and how long; then when, by what, from where.
            GroupName::Glide => ("Glide", "", &[Self::GlideMode]),
            GroupName::Tune => ("Tune", "", &[]),
            GroupName::FilterOffset => ("Filter offset", "", &[]),
            GroupName::EnvelopeOffset => ("Envelope offset", "", &[]),
            GroupName::Vibrato => (words::VIBRATO, "", &[]),
            GroupName::EffectSends => ("Effect sends", "", &[]),
            GroupName::Reverb => (
                words::REVERB,
                "Shared by every part. For echoes, set its Type to Delay or Pan delay: then Feedback sets how many.",
                &[],
            ),
            GroupName::Chorus => (
                words::CHORUS,
                "Shared by every part. GM2 and Juno each have their own depth and rate.",
                &[],
            ),
            GroupName::Tempo => (
                words::TEMPO,
                "For LFO rates and layer delays set to note values.",
                &[],
            ),
            GroupName::Keys => (
                "Keys",
                "The keyboard's own, as its menu sets them: read from it, and not kept in presets.",
                &[],
            ),
            GroupName::Effects => ("Effects", "", &[]),
        };
        Group {
            name,
            title,
            note,
            controls,
            lines,
        }
    }

    /// Whether it changes anything with the settings as they are
    /// (`value`), so it's shown dimmed when not: legato only in Mono (or
    /// the sound's), the glide's time with a glide, the scale's key for a
    /// scale other than equal, an effect's settings with it on.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "dimmed only where another setting turns it off: every other counts"
    )]
    pub fn active(self, value: impl Fn(Self) -> i16) -> bool {
        match self {
            Self::Legato => value(Self::Mono) != 1,
            Self::LegatoRetrigger => value(Self::Mono) != 1 && value(Self::Legato) != 0,
            Self::GlideTime | Self::GlideMode | Self::GlideType | Self::GlideStart => {
                value(Self::Glide) != 0
            }
            Self::TuningKey => value(Self::Temperament) != 0,
            // The curve shapes the keys' real velocity.
            Self::KeyCurve => value(Self::KeyVelocity) == 0,
            // The sound's own reverb or chorus comes at its own level
            // (heard, 5 December 2026).
            Self::ReverbLevel => {
                value(Self::ReverbSwitch) == 1 && value(Self::ReverbType) != SOUND_S_REVERB
            }
            Self::ChorusLevel => {
                value(Self::ChorusSwitch) == 1 && value(Self::ChorusType) != SOUND_S_CHORUS
            }
            Self::ReverbType | Self::ReverbTime | Self::ReverbFeedback => {
                value(Self::ReverbSwitch) == 1
            }
            Self::ChorusType
            | Self::ChorusDepth
            | Self::ChorusRate
            | Self::ChorusFeedback
            | Self::JunoDepth
            | Self::JunoRate
            | Self::JunoPreDelay => value(Self::ChorusSwitch) == 1,
            _ => true,
        }
    }

    /// Whether it belongs to the settings as they are (`value`), so it's
    /// shown at all: the reverb's feedback only for its delays; the
    /// chorus's depth, rate and feedback only for the keyboard's own chorus
    /// (Roland's Chorus is written with its own).
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "shown only where the type picked has it: every other always"
    )]
    pub fn applies(self, value: impl Fn(Self) -> i16) -> bool {
        match self {
            Self::ReverbFeedback => {
                matches!(value(Self::ReverbType), REVERB_DELAY | REVERB_PAN_DELAY)
            }
            // The sound's own reverb comes with its own time.
            Self::ReverbTime => value(Self::ReverbType) != SOUND_S_REVERB,
            Self::ChorusDepth | Self::ChorusRate | Self::ChorusFeedback => {
                ChorusKind::of(value(Self::ChorusType)) == Some(ChorusKind::Gm2)
            }
            Self::JunoDepth | Self::JunoRate | Self::JunoPreDelay => {
                ChorusKind::of(value(Self::ChorusType)) == Some(ChorusKind::Juno)
            }
            _ => true,
        }
    }

    /// One of the keyboard's own playing preferences: read from it, written
    /// when changed here, and kept nowhere (not in presets).
    #[must_use]
    pub const fn is_preference(self) -> bool {
        matches!(
            self,
            Self::KeyVelocity | Self::KeyCurve | Self::MasterTune | Self::Transpose
        )
    }

    /// Written with the others of its target, as they go together: the
    /// temperament and its key; an effect's type and settings.
    #[must_use]
    pub const fn written_together(self) -> bool {
        matches!(
            self.target(),
            Target::Scale | Target::Reverb | Target::Chorus | Target::Effect(_)
        )
    }

    /// Every setting, each effect's for each effect and each of its
    /// controls; not an effect's type's own settings, which depend on its
    /// type. From the settings themselves, not the Edit panel's groups:
    /// what's kept and sent never depends on what's shown.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "each setting without fields, as strum lists it: once each"
    )]
    pub fn every() -> impl Iterator<Item = Self> {
        <Self as strum::IntoEnumIterator>::iter().flat_map(|control| -> Vec<Self> {
            let units = Unit::ALL.into_iter();
            let controls = || {
                units
                    .clone()
                    .flat_map(|unit| (0..EFFECT_CONTROLS).map(move |n| (unit, n)))
            };
            match control {
                Self::EffectType(_) => units.map(Self::EffectType).collect(),
                Self::EffectReverb(_) => units.map(Self::EffectReverb).collect(),
                Self::EffectChorus(_) => units.map(Self::EffectChorus).collect(),
                Self::EffectControlSource(..) => controls()
                    .map(|(unit, n)| Self::EffectControlSource(unit, n))
                    .collect(),
                Self::EffectControlTarget(..) => controls()
                    .map(|(unit, n)| Self::EffectControlTarget(unit, n))
                    .collect(),
                Self::EffectControlAmount(..) => controls()
                    .map(|(unit, n)| Self::EffectControlAmount(unit, n))
                    .collect(),
                Self::EffectSetting(..) => Vec::new(),
                single => Vec::from([single]),
            }
        })
    }

    /// Where it's shown in the Edit panel: its group, and its place there.
    fn panel_place(self) -> Option<(GroupName, usize)> {
        Self::GROUPS
            .iter()
            .chain(&Self::KEYBOARD_GROUPS)
            .find_map(|group| {
                let at = group.controls.iter().position(|&control| control == self)?;
                Some((group.name, at))
            })
    }

    /// These settings in the Edit panel's order, any it doesn't show after.
    pub fn in_panel_order(controls: impl Iterator<Item = Self>) -> impl Iterator<Item = Self> {
        let order = |control: &Self| {
            control.panel_place().map_or((usize::MAX, 0), |(name, at)| {
                let group = Self::GROUPS
                    .iter()
                    .chain(&Self::KEYBOARD_GROUPS)
                    .position(|group| group.name == name)
                    .unwrap_or(usize::MAX);
                (group, at)
            })
        };
        let mut controls: Vec<Self> = controls.collect();
        controls.sort_by_key(order);
        controls.into_iter()
    }

    /// The settings written together with those of `target`.
    pub fn together_with(target: Target) -> impl Iterator<Item = Self> {
        Self::every().filter(move |control| control.target() == target)
    }

    /// Every part setting, in the Edit panel's order.
    pub fn part_controls() -> impl Iterator<Item = Self> {
        Self::in_panel_order(
            Self::every().filter(|control| matches!(control.scope(1), Scope::Part(_))),
        )
    }

    /// Every setting of the whole keyboard's the settings keep: not the
    /// keyboard's own playing preferences; each effect's type, sends and
    /// controls (an effect's own settings depend on its type). The Edit
    /// panel's first, in its order.
    pub fn keyboard_controls() -> impl Iterator<Item = Self> {
        Self::in_panel_order(
            Self::every()
                .filter(|control| control.scope(1) == Scope::Keyboard && !control.is_preference()),
        )
    }

    /// Whose setting it is: the whole keyboard's, or part `part`'s.
    #[must_use]
    pub const fn scope(self, part: u8) -> Scope {
        match self.target() {
            Target::Keyboard(_) | Target::Reverb | Target::Chorus | Target::Effect(_) => {
                Scope::Keyboard
            }
            Target::Part(_) | Target::Zone(_) | Target::Scale | Target::Sound(_) => {
                Scope::Part(part)
            }
        }
    }

    /// What it is: where it lives, how it's written, its range, its
    /// default, its "From sound" and its choices. The one table of them: a
    /// new setting is one row.
    #[expect(clippy::too_many_lines, reason = "a table: one row for each setting")]
    const fn spec(self) -> Spec {
        use Encoding::{Byte, Nibbles, Signed, Tune};
        let knob = Spec::knob;
        let chosen = Spec::chosen;
        let to_127 = (0, 127);
        let offset = (-64, 63);
        match self {
            Self::Level => knob(Target::Part(0x07), Byte, to_127, 100),
            Self::Pan => knob(Target::Part(0x08), Byte, to_127, 64),
            Self::Mono => chosen(Target::Part(0x0B), Byte, MONO, SOUND_SWITCH).pat(SOUND_SWITCH),
            Self::Legato => {
                chosen(Target::Part(0x0C), Byte, OFF_ON_SOUND, SOUND_SWITCH).pat(SOUND_SWITCH)
            }
            // Glide off.
            Self::Glide => chosen(Target::Part(0x0E), Byte, OFF_ON_SOUND, 0).pat(SOUND_SWITCH),
            Self::GlideTime => {
                knob(Target::Part(0x0F), Nibbles, (0, PAT_GLIDE_TIME), 0).pat(PAT_GLIDE_TIME)
            }
            // No offset from the sound's own.
            Self::VelocitySens => knob(Target::Part(0x16), Signed, (-63, 63), 0),
            Self::Cutoff => knob(Target::Part(0x11), Signed, offset, 0),
            Self::Resonance => knob(Target::Part(0x12), Signed, offset, 0),
            Self::Attack => knob(Target::Part(0x13), Signed, offset, 0),
            Self::Release => knob(Target::Part(0x14), Signed, offset, 0),
            Self::Decay => knob(Target::Part(0x21), Signed, offset, 0),
            Self::VibratoRate => knob(Target::Part(0x22), Signed, offset, 0),
            Self::VibratoDepth => knob(Target::Part(0x23), Signed, offset, 0),
            Self::VibratoDelay => knob(Target::Part(0x24), Signed, offset, 0),
            Self::ChorusSend => knob(Target::Part(0x1D), Byte, to_127, 0),
            Self::ReverbSend => knob(Target::Part(0x1E), Byte, to_127, 75).first_parts(50, 60),
            Self::Octave => chosen(Target::Zone(0x00), Signed, OCTAVES, 0),
            Self::CoarseTune => knob(Target::Part(0x09), Signed, (-48, 48), 0),
            Self::FineTune => knob(Target::Part(0x0A), Signed, (-50, 50), 0),
            // A bend of 2 semitones; 25, the sound's own: each layer's.
            Self::BendRange => knob(Target::Part(0x0D), Byte, (0, PAT_BEND), 2).pat(PAT_BEND),
            Self::Temperament => knob(Target::Scale, Byte, TEMPERAMENT_SPAN, 0).with(TEMPERAMENT),
            Self::TuningKey => chosen(Target::Scale, Byte, KEYS, 0),
            // The setup.
            Self::ChorusSwitch => chosen(
                Target::Keyboard([0x01, 0x00, 0x00, 0x0D]),
                Byte,
                Choices::OFF_ON,
                1,
            ),
            Self::ReverbSwitch => chosen(
                Target::Keyboard([0x01, 0x00, 0x00, 0x0E]),
                Byte,
                Choices::OFF_ON,
                1,
            ),
            // The performance's chorus and reverb, as on the JUNO-DS: not in
            // GO:Plus, read and written on a GO:KEYS.
            Self::ChorusLevel => knob(
                Target::Keyboard([0x10, 0x00, 0x04, 0x01]),
                Byte,
                to_127,
                127,
            ),
            Self::ReverbLevel => knob(Target::Keyboard([0x10, 0x00, 0x06, 0x01]), Byte, to_127, 24),
            Self::ReverbType => chosen(Target::Reverb, Byte, Choices::Valued(&REVERB_TYPES), 0),
            // The keyboard's own reverb, as read from a GO:KEYS: SRV HALL,
            // time 64.
            Self::ReverbTime => knob(Target::Reverb, Byte, to_127, 64),
            Self::ReverbFeedback => knob(Target::Reverb, Byte, to_127, 40),
            // The performance's tempo (Performance Controller `54`): taken
            // when written (checked).
            Self::Tempo => knob(
                Target::Keyboard([0x10, 0x00, 0x60, 0x54]),
                Nibbles,
                (20, 250),
                120,
            ),
            // Performance Common's MFX Structure.
            Self::EffectChain => chosen(
                Target::Keyboard([0x10, 0x00, 0x00, 0x37]),
                Byte,
                WIRINGS,
                SPLIT,
            ),
            // System Common, System Controller; until read: no tuning or
            // shift, real velocity, the keyboard's own curve (medium).
            Self::MasterTune => knob(
                Target::Keyboard([0x02, 0x00, 0x00, 0x00]),
                Tune,
                (-1000, 1000),
                0,
            ),
            Self::Transpose => knob(
                Target::Keyboard([0x02, 0x00, 0x00, 0x04]),
                Signed,
                (-24, 24),
                0,
            ),
            Self::KeyVelocity => knob(Target::Keyboard([0x02, 0x00, 0x40, 0x02]), Byte, to_127, 0),
            Self::KeyCurve => chosen(Target::Keyboard([0x02, 0x00, 0x40, 0x03]), Byte, CURVES, 2),
            Self::ChorusType => chosen(Target::Chorus, Byte, Choices::Valued(&CHORUS_TYPES), 0),
            // The keyboard's own chorus, as read from a GO:KEYS (GS/GM2's
            // defaults).
            Self::ChorusDepth => knob(Target::Chorus, Byte, to_127, 19),
            Self::ChorusRate => knob(Target::Chorus, Byte, to_127, 3),
            Self::ChorusFeedback => knob(Target::Chorus, Byte, to_127, 8),
            // The Juno chorus as heard (4 December 2026): full depth (with
            // the level), 0.5 Hz, 2 ms.
            Self::JunoDepth => knob(Target::Chorus, Byte, to_127, 127),
            Self::JunoRate => knob(Target::Chorus, Byte, JUNO_RATE.range(), 10),
            Self::JunoPreDelay => knob(Target::Chorus, Byte, JUNO_PRE_DELAY.range(), 20),
            // The sound's own, until set: nothing written.
            Self::AnalogFeel => {
                let own = SOUND_S_ANALOG_FEEL;
                knob(Target::Sound(LayerControl::AnalogFeel), Byte, (0, own), own).sound_s(own)
            }
            Self::StretchTune => {
                let own = SOUND_S_STRETCH;
                chosen(Target::Sound(LayerControl::StretchTune), Byte, STRETCH, own).sound_s(own)
            }
            Self::LegatoRetrigger => {
                let at = Target::Sound(LayerControl::LegatoRetrigger);
                chosen(at, Byte, OFF_ON_SOUND, SOUND_SWITCH).sound_s(SOUND_SWITCH)
            }
            Self::GlideMode => {
                let at = Target::Sound(LayerControl::PortamentoMode);
                chosen(at, Byte, GLIDE_WHEN, SOUND_SWITCH).sound_s(SOUND_SWITCH)
            }
            Self::GlideType => {
                let at = Target::Sound(LayerControl::PortamentoType);
                chosen(at, Byte, GLIDE_BY, SOUND_SWITCH).sound_s(SOUND_SWITCH)
            }
            Self::GlideStart => {
                let at = Target::Sound(LayerControl::PortamentoStart);
                chosen(at, Byte, GLIDE_FROM, SOUND_SWITCH).sound_s(SOUND_SWITCH)
            }
            // Output MFX Select; Output Assign is MFX (0) on every part
            // (read from a GO:KEYS), so this alone routes the part. As a
            // GO:KEYS has it: part 1 through MFX1, part 2 MFX2, the rest
            // MFX3 (switched off: none).
            Self::Effect => chosen(Target::Part(0x20), Byte, ROUTES, 2).first_parts(0, 1),
            // Roland's numbers; only those the app offers are kept.
            Self::EffectType(unit) => {
                let types = match unit {
                    Unit::Keyboard => Choices::Listed(mfx::TYPES.len() + 1, type_with_off),
                    Unit::One | Unit::Two => {
                        Choices::Listed(mfx::TYPES.len() + 1, type_with_sound_s)
                    }
                };
                knob(Target::Effect(unit), Byte, (0, mfx::LAST_NUMBER), 0).with(types)
            }
            // Its type's own range and default, which the model knows.
            Self::EffectSetting(unit, _) | Self::EffectControlTarget(unit, _) => {
                knob(Target::Effect(unit), Byte, (0, i16::MAX), 0)
            }
            // The keyboard's own: nothing of an effect sent on.
            Self::EffectReverb(unit) | Self::EffectChorus(unit) => {
                knob(Target::Effect(unit), Byte, to_127, 0)
            }
            // Off, CC 1–95, bend, aftertouch, SYS CTRL 1–4; the app offers
            // fewer.
            Self::EffectControlSource(unit, _) => knob(Target::Effect(unit), Byte, (0, 101), 0)
                .with(Choices::Valued(&CONTROL_SOURCES)),
            Self::EffectControlAmount(unit, _) => knob(Target::Effect(unit), Signed, (-63, 63), 0),
        }
    }

    /// Where it lives.
    #[must_use]
    pub const fn target(self) -> Target {
        self.spec().target
    }

    /// For a setting of the sound's own, the value that leaves it to the
    /// sound ("From sound", one past its own): nothing is written, and the
    /// sound plays as it's made. The keyboard has no such value for these.
    #[must_use]
    pub const fn sound_s(self) -> Option<i16> {
        match self.spec().sound {
            FromSound::App(value) => Some(value),
            FromSound::Roland(_) | FromSound::No => None,
        }
    }

    /// The value that means "as the sound has it" (Roland's PAT, or the
    /// app's for the sound's own settings), if it has one.
    #[must_use]
    pub const fn sound_value(self) -> Option<i16> {
        match self.spec().sound {
            FromSound::App(value) | FromSound::Roland(value) => Some(value),
            FromSound::No => None,
        }
    }

    /// Where the sound's own settings the Part tab sets are, in a sound.
    pub fn sound_places() -> impl Iterator<Item = Place> {
        Self::part_controls().filter_map(|control| match control.target() {
            Target::Sound(setting) => Some(setting.common_place()),
            Target::Part(_)
            | Target::Zone(_)
            | Target::Scale
            | Target::Keyboard(_)
            | Target::Reverb
            | Target::Chorus
            | Target::Effect(_) => None,
        })
    }

    /// Whether `value` is one the keyboard is written: not "From sound" for a
    /// setting of the sound's own.
    #[must_use]
    pub fn written(self, value: i16) -> bool {
        self.sound_s() != Some(value)
    }

    /// How it's written.
    #[must_use]
    pub const fn encoding(self) -> Encoding {
        self.spec().encoding
    }

    /// Effect `unit`'s every setting, with those of `kind`, its type: the
    /// type, its own settings, its controls, then its sends. In the same
    /// order for each effect, so one copies to another.
    pub fn of_effect(unit: Unit, kind: Option<&'static EffectType>) -> impl Iterator<Item = Self> {
        let settings = kind.map_or(&[][..], |kind| kind.settings);
        iter::once(Self::EffectType(unit))
            .chain(
                settings
                    .iter()
                    .map(move |param| Self::EffectSetting(unit, param.slot)),
            )
            .chain((0..EFFECT_CONTROLS).flat_map(move |n| {
                [
                    Self::EffectControlSource(unit, n),
                    Self::EffectControlTarget(unit, n),
                    Self::EffectControlAmount(unit, n),
                ]
            }))
            .chain([Self::EffectReverb(unit), Self::EffectChorus(unit)])
    }

    /// The chorus's or reverb's on or off, type and level, for its block;
    /// none for another.
    #[must_use]
    pub const fn send_controls(block: EffectBlock) -> Option<SendControls> {
        match block {
            EffectBlock::Chorus => Some(SendControls {
                switch: Self::ChorusSwitch,
                kind: Self::ChorusType,
                level: Self::ChorusLevel,
            }),
            EffectBlock::Reverb => Some(SendControls {
                switch: Self::ReverbSwitch,
                kind: Self::ReverbType,
                level: Self::ReverbLevel,
            }),
            EffectBlock::Part(_) | EffectBlock::Unit(_) => None,
        }
    }

    /// The chorus's or reverb's settings, for its block; none for another.
    #[must_use]
    pub const fn send_group(block: EffectBlock) -> Option<Group> {
        match block {
            EffectBlock::Chorus => Some(Self::group(GroupName::Chorus)),
            EffectBlock::Reverb => Some(Self::group(GroupName::Reverb)),
            EffectBlock::Part(_) | EffectBlock::Unit(_) => None,
        }
    }

    /// Whether it's one of effect `unit`'s settings that mean something
    /// only for its type: its type's own settings, and its controls (what
    /// they move is the type's).
    #[must_use]
    pub fn of_effect_type(self, unit: Unit) -> bool {
        matches!(
            self,
            Self::EffectSetting(of, _)
            | Self::EffectControlSource(of, _)
            | Self::EffectControlTarget(of, _)
            | Self::EffectControlAmount(of, _) if of == unit
        )
    }

    /// The lowest and highest values.
    #[must_use]
    pub const fn range(self) -> (i16, i16) {
        self.spec().range
    }

    /// The keyboard's own value, for `scope`: what a reset goes back to.
    ///
    /// Read from a GO:KEYS just after power-on. Where they differ from
    /// GO:Plus's `init`: glide is off, and each part has its own reverb send.
    #[must_use]
    pub const fn default(self, scope: Scope) -> i16 {
        let spec = self.spec();
        match (spec.first_parts, scope) {
            (Some((first, _)), Scope::Part(1)) => first,
            (Some((_, second)), Scope::Part(2)) => second,
            (Some(_) | None, Scope::Part(_) | Scope::Keyboard) => spec.default,
        }
    }

    /// What it does to the sound, for its tooltip.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "a sentence or two for each setting")]
    pub const fn help(self) -> &'static str {
        match self {
            Self::Level => "How loud this part is against the others.",
            Self::Pan => "Where this part sits between the left and right speakers.",
            Self::Mono => {
                "Poly plays chords; Mono one note at a time, like a classic lead synth. \
                 Sound keeps the sound's own."
            }
            Self::Legato => {
                "In Mono, a note played before you let go of the last carries the sound on \
                 without starting it again: smooth lead lines."
            }
            Self::Glide => {
                "Portamento: the pitch slides from one note to the next instead of jumping."
            }
            Self::GlideTime => {
                "How long a glide takes: higher is a slower slide. From sound (from its menu): the sound's own time."
            }
            Self::VelocitySens => {
                "How much louder this part plays when you play harder, on top of the sound's own."
            }
            Self::Cutoff => {
                "Brighter (up) or darker (down) than the sound's own filter, for every layer."
            }
            Self::Resonance => {
                "More (up) or less (down) of the ringing peak at the filter's cutoff than the \
                 sound's own."
            }
            Self::Attack => "Notes start slower (up) or faster (down) than the sound's own.",
            Self::Decay => {
                "The fall after a note's start is longer (up) or shorter (down) than the sound's own."
            }
            Self::Release => "Notes ring on longer (up) or stop sooner (down) after you let go.",
            Self::VibratoRate => "Faster (up) or slower (down) vibrato than the sound's own.",
            Self::VibratoDepth => "Deeper (up) or shallower (down) vibrato than the sound's own.",
            Self::VibratoDelay => {
                "Vibrato comes in later (up) or sooner (down) after a note starts."
            }
            Self::EffectReverb(_) => {
                "How much of what comes out of this effect goes to the reverb, besides each part's own send."
            }
            Self::EffectChorus(_) => {
                "How much of what comes out of this effect goes to the chorus, besides each part's own send."
            }
            Self::ReverbSend => {
                "How much of this part goes to the reverb: the room around it. It scales what each layer of the sound sends (Layers, Amp, Sends): a layer sending none stays dry."
            }
            Self::ChorusSend => {
                "How much of this part goes to the chorus: a wider, shimmering sound. It scales what each layer of the sound sends (Layers, Amp, Sends); many send none, so turning this up sets theirs to full, unless you've set one there."
            }
            Self::ReverbSwitch => "The keyboard's reverb, on or off, for every part.",
            Self::ChorusSwitch => "The keyboard's chorus, on or off, for every part.",
            Self::ReverbLevel => {
                "How loud the reverb is, for every part. From sound comes at the sound's own level."
            }
            Self::ReverbType => {
                "The reverb's kind, for every part: the keyboard's own hall; rooms, stages and halls; or Delay and Pan delay, echoes (Pan delay's bounce left and right); or From sound, the reverb the first part's sound was made with. Turn up a part's Reverb send to hear it."
            }
            Self::ReverbTime => "How long the reverb rings, or the time between a delay's echoes.",
            Self::ReverbFeedback => "For Delay and Pan delay: how many echoes, from one to many.",
            Self::EffectChain => {
                "How the three effects are wired. Split: each part goes through Effect 1 or Effect 2, side by side, then every part through Effect 3. Chain: Effect 1, then 2, then 3, one after another; a part joins at the effect it picks, so Effect 1 hears all three, Effect 2 the last two."
            }
            Self::Tempo => {
                "The keyboard's tempo, in beats a minute: LFO rates and layer delays set to note values (1/8, 1/4 …) keep time with it."
            }
            Self::ChorusType => {
                "The chorus, for every part: GM2, the keyboard's own, gentle and set by Depth, Rate and Feedback; or Juno, the JUNO-DS's own, deep and slow, much clearer; or From sound, the chorus the first part's sound was made with. A part hears it only with its Chorus send up."
            }
            Self::ChorusDepth => {
                "How wide GM2 swirls: the keyboard's own is 19; try 60 to 100 for a clearer chorus."
            }
            Self::ChorusRate => "How fast GM2 swirls: the keyboard's own is a slow 3.",
            Self::ChorusFeedback => {
                "How much of GM2 is fed back into it: more gives a metallic, flanging edge."
            }
            Self::ChorusLevel => {
                "How loud the chorus is, for every part. From sound comes at the sound's own level."
            }
            Self::KeyVelocity => {
                "How hard each note plays: Real, as you play it; or Fixed, every note at the same velocity (turn it up from Real), as the GO:KEYS menu's Fixed."
            }
            Self::KeyCurve => {
                "How hard to play for loud notes: Light for a gentle touch, Heavy for a firm one."
            }
            Self::MasterTune => {
                "Tunes the whole keyboard up or down by cents, to match a recording or another instrument."
            }
            Self::Transpose => {
                "Shifts every part up or down by semitones: play in one key, sound in another."
            }
            Self::JunoDepth => "How wide the Juno chorus swirls.",
            Self::JunoRate => "How fast the Juno chorus swirls: slow below 1 Hz, a warble above 5.",
            Self::JunoPreDelay => {
                "How long before the Juno chorus starts: longer sounds more like a second player."
            }
            Self::Octave => "Moves this part's notes up or down by octaves.",
            Self::CoarseTune => "Transposes this part in semitones.",
            Self::FineTune => {
                "Tunes this part a little sharp or flat, in cents (hundredths of a semitone)."
            }
            Self::BendRange => {
                "How far the keyboard's silver pad bends the pitch, in semitones: up as you slide right from its middle, down as you slide left. The red pad bends the same way, with modulation on top. From sound (from its menu): as far as the sound itself sets, layer by layer. (What the red pad's modulation moves is set in Layers, Modulation.)"
            }
            Self::AnalogFeel => {
                "Slight, ever-changing drift in pitch and tone, as an old analogue synth's. \
                 From sound: as the sound is made. Set, it's kept with every sound you pick on \
                 this part."
            }
            Self::StretchTune => {
                "Tunes the low notes a little flat and the high ones a little sharp, as pianos \
                 are tuned, so octaves across the keyboard sound in tune: 1 to 3 stretch more; \
                 Off is exact equal tuning. From sound: as the sound is made (pianos often \
                 stretch). Set, it's kept with every sound."
            }
            Self::LegatoRetrigger => {
                "In Mono with Legato, On starts each joined note again (its attack heard); Off \
                 only changes the pitch, for smooth wind and string lines. For big jumps, \
                 Roland suggests On. From sound: as the sound is made."
            }
            Self::GlideMode => {
                "When the glide happens: Always, or only between joined notes (Legato), played \
                 before you let go of the last. From sound: as the sound is made."
            }
            Self::GlideType => {
                "Rate: a longer jump glides for longer. Time: every glide takes the same time, \
                 however far. From sound: as the sound is made."
            }
            Self::GlideStart => {
                "A new note in the middle of a glide: Pitch starts the next glide from wherever \
                 the pitch is; Note from where the last glide was heading. From sound: as the \
                 sound is made."
            }
            Self::Temperament => {
                "How the 12 notes are tuned: Equal, as today; Just, Pythagorean or Werckmeister \
                 for purer chords in one key."
            }
            Self::TuningKey => "The key a tuning other than Equal is pure in.",
            Self::Effect => {
                "The multi-effect this part plays through: Effect 1 or Effect 2, set in the keyboard sheet and shared by the parts that pick it; or None. Every part then goes through Effect 3, if it's on."
            }
            Self::EffectType(Unit::Keyboard) => {
                "An effect after Effect 1 and 2, on every part: Off, or a filter, modulation, drive or delay."
            }
            Self::EffectType(_) => {
                "What this effect is, for the parts that pick it: From sound plays the effect the part's sound comes with (the first part that picks it); or pick a filter, modulation, drive or delay and set it here."
            }
            Self::EffectSetting(..) => "A setting of the effect's type.",
            Self::EffectControlSource(..) => {
                "What moves the setting while you play: the red or silver pad, or the sustain pedal (on or off, so it jumps). Bend follows both pads, as both bend the pitch (the red one adds modulation on top). It works both ways from the pad's middle: right moves the setting as the amount says, left the other way. It bends the pitch too, unless the part's Bend range is 0."
            }
            Self::EffectControlTarget(..) => {
                "The setting it moves: only these can be. One set to a note value (1/8 …) doesn't move. A switch, such as a rotary's Slow/Fast, flips each time the pad passes halfway: hold for one, again for the other."
            }
            Self::EffectControlAmount(..) => {
                "How far it moves the setting from where it's set: up (+) or down (−)."
            }
        }
    }

    /// What the panel calls it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::EffectChain => "Wiring",
            // The effects' levels sit beside their own switches.
            Self::Level | Self::ReverbLevel | Self::ChorusLevel => words::LEVEL,
            Self::Pan => words::PAN,
            Self::Mono => "Voice",
            Self::Legato => words::LEGATO,
            Self::Glide => "Glide",
            Self::GlideTime => "Glide time",
            Self::VelocitySens | Self::KeyVelocity => words::VELOCITY,
            Self::Cutoff => words::CUTOFF,
            Self::Resonance => words::RESONANCE,
            Self::Attack => words::ATTACK,
            Self::Decay => words::DECAY,
            Self::Release => words::RELEASE,
            Self::VibratoRate | Self::ChorusRate | Self::JunoRate => words::RATE,
            Self::VibratoDepth | Self::ChorusDepth | Self::JunoDepth => words::DEPTH,
            Self::JunoPreDelay => words::PRE_DELAY,
            Self::KeyCurve => "Curve",
            Self::MasterTune => "Master tune",
            Self::Transpose => "Transpose",
            Self::VibratoDelay => words::DELAY,
            Self::ReverbSend | Self::EffectReverb(_) => words::REVERB,
            Self::ChorusSend | Self::EffectChorus(_) => words::CHORUS,
            // In its own card, Reverb or Chorus.
            Self::ReverbSwitch | Self::ChorusSwitch => "Switch",
            Self::Octave => "Octave",
            Self::CoarseTune => words::COARSE,
            Self::FineTune => words::FINE,
            Self::BendRange => "Bend range",
            Self::ReverbType | Self::ChorusType | Self::EffectType(_) => words::TYPE,
            Self::ReverbTime => words::TIME,
            Self::ReverbFeedback | Self::ChorusFeedback => words::FEEDBACK,
            Self::Tempo => "BPM",
            Self::Temperament => "Scale", // Roland's "Scale Tune Type"
            Self::TuningKey => "Key",
            Self::AnalogFeel => words::ANALOG_FEEL,
            Self::StretchTune => words::STRETCH_TUNING,
            Self::LegatoRetrigger => words::RETRIGGER,
            Self::GlideMode => words::GLIDE_WHEN,
            Self::GlideType => words::GLIDE_BY,
            Self::GlideStart => words::GLIDE_FROM,
            Self::Effect => "Effect",
            Self::EffectSetting(..) => "Setting",
            Self::EffectControlSource(..) => "From",
            Self::EffectControlTarget(..) => words::MOVES,
            Self::EffectControlAmount(..) => words::AMOUNT,
        }
    }

    /// What it's called on its own, away from its group's card (the
    /// Changed list): its label, with the group where the label alone
    /// doesn't say.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "its own name, where it differs from its label"
    )]
    pub const fn name(self) -> &'static str {
        match self {
            Self::VibratoRate => "Vibrato rate",
            Self::VibratoDepth => "Vibrato depth",
            Self::VibratoDelay => "Vibrato delay",
            Self::ReverbSend => "Reverb send",
            Self::ChorusSend => "Chorus send",
            Self::EffectReverb(_) => "Effect reverb send",
            Self::EffectChorus(_) => "Effect chorus send",
            Self::CoarseTune => "Coarse tune",
            Self::FineTune => "Fine tune",
            Self::TuningKey => "Scale key",
            Self::LegatoRetrigger => "Legato retrigger",
            _ => self.label(),
        }
    }

    /// The choices, for a setting that's a choice rather than a knob, in
    /// the panel's order.
    #[must_use]
    pub const fn choices(self) -> Choices {
        self.spec().choices
    }

    /// Its choices are a run of numbers, stepped through as the keyboard's
    /// own buttons step them rather than picked: the octave.
    #[must_use]
    pub const fn stepped(self) -> bool {
        matches!(self, Self::Octave)
    }

    /// A value in words: `C`, `L20`, `Sound`, `Off`.
    #[must_use]
    pub fn text(self, value: i16) -> String {
        if let Some(name) = self.choices().name(value) {
            return name.into();
        }
        if Some(value) == self.sound_value() {
            return words::FROM_SOUND.into();
        }
        match (self, value) {
            (Self::Pan, v) => codec::pan(v),
            (Self::JunoRate, v) => JUNO_RATE.text(v),
            (Self::KeyVelocity, 0) => "Real".into(),
            // The GO:KEYS menu's Fixed, at this velocity.
            (Self::KeyVelocity, v) => format!("Fixed {v}"),
            (Self::MasterTune, v) => {
                let sign = match v {
                    1.. => "+",
                    ..0 => "−",
                    0 => "",
                };
                format!("{sign}{}.{} ¢", v.abs() / 10, v.abs() % 10)
            }
            (Self::JunoPreDelay, v) => JUNO_PRE_DELAY.text(v),
            (_, v) => codec::number(v, self.encoding() == Encoding::Signed),
        }
    }

    /// `value`, kept within the range.
    #[must_use]
    pub fn clamp(self, value: i16) -> i16 {
        if self == Self::EffectChain {
            // Only the two: the nearer.
            return if i32::from(value) * 2 >= i32::from(SPLIT + CHAIN) {
                CHAIN
            } else {
                SPLIT
            };
        }
        if matches!(self, Self::EffectType(_)) && Unit::kind(value).is_none() {
            // A type the app doesn't offer: the sound's own, or off.
            return 0;
        }
        let (low, high) = self.range();
        value.clamp(low, high)
    }

    /// The bytes that write `value`, held in its range; none if its
    /// encoding can't write it.
    #[must_use]
    pub fn data(self, value: i16) -> Option<Vec<U7>> {
        self.encoding().encode(self.clamp(value))
    }
}

/// Settings changed from the keyboard's own: only these are sent.
pub type Edits = BTreeMap<Control, i16>;

/// One changed setting, as the settings keep it.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    /// Which.
    pub control: Control,
    /// Its value.
    pub value: i16,
}

/// Edits as a list, for the settings.
#[must_use]
pub fn to_list(edits: &Edits) -> Vec<Edit> {
    edits
        .iter()
        .map(|(&control, &value)| Edit { control, value })
        .collect()
}

/// A list from the settings as `scope`'s edits: unknown or default values
/// dropped.
#[must_use]
pub fn from_list(list: &[Edit], scope: Scope) -> Edits {
    let keyboard = |scope| scope == Scope::Keyboard;
    list.iter()
        // A part's setting among the keyboard's, or the other way round,
        // isn't one: it couldn't be written there.
        .filter(|edit| keyboard(edit.control.scope(1)) == keyboard(scope))
        .map(|edit| (edit.control, edit.control.clamp(edit.value)))
        // An effect's setting is kept as set: its default is its type's.
        .filter(|&(control, value)| {
            matches!(control, Control::EffectSetting(..)) || value != control.default(scope)
        })
        .collect()
}

#[cfg(test)]
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "a test picks out the cases it checks"
)]
mod tests {
    use super::*;
    use crate::u7;

    #[test]
    fn a_setting_is_dimmed_only_while_another_turns_it_off() {
        // Each rule as Help gives it, both ways: (setting, the others as
        // set, whether it's live); any other setting reads 0.
        use Control::*;
        type Rule = (Control, Vec<(Control, i16)>, bool);
        let glide = [GlideTime, GlideMode, GlideType, GlideStart];
        let reverb = [ReverbType, ReverbTime, ReverbFeedback];
        let chorus = [
            ChorusType,
            ChorusDepth,
            ChorusRate,
            ChorusFeedback,
            JunoDepth,
            JunoRate,
            JunoPreDelay,
        ];
        let mut rules: Vec<Rule> = vec![
            (Legato, vec![(Mono, 0)], true),
            (Legato, vec![(Mono, 1)], false),
            (LegatoRetrigger, vec![(Mono, 0), (Legato, 1)], true),
            (LegatoRetrigger, vec![(Mono, 1), (Legato, 1)], false),
            (LegatoRetrigger, vec![(Mono, 0), (Legato, 0)], false),
            (TuningKey, vec![(Temperament, 1)], true),
            (TuningKey, vec![(Temperament, 0)], false),
            (KeyCurve, vec![(KeyVelocity, 0)], true),
            (KeyCurve, vec![(KeyVelocity, 100)], false),
            (ReverbLevel, vec![(ReverbSwitch, 1), (ReverbType, 0)], true),
            (ReverbLevel, vec![(ReverbSwitch, 0), (ReverbType, 0)], false),
            (
                ReverbLevel,
                vec![(ReverbSwitch, 1), (ReverbType, SOUND_S_REVERB)],
                false,
            ),
            (ChorusLevel, vec![(ChorusSwitch, 1), (ChorusType, 0)], true),
            (ChorusLevel, vec![(ChorusSwitch, 0), (ChorusType, 0)], false),
            (
                ChorusLevel,
                vec![(ChorusSwitch, 1), (ChorusType, SOUND_S_CHORUS)],
                false,
            ),
            (Level, vec![(Mono, 1), (Glide, 0), (ReverbSwitch, 0)], true),
        ];
        for control in glide {
            rules.push((control, vec![(Glide, 1)], true));
            rules.push((control, vec![(Glide, 0)], false));
        }
        for control in reverb {
            rules.push((control, vec![(ReverbSwitch, 1)], true));
            rules.push((control, vec![(ReverbSwitch, 0)], false));
        }
        for control in chorus {
            rules.push((control, vec![(ChorusSwitch, 1)], true));
            rules.push((control, vec![(ChorusSwitch, 0)], false));
        }
        for (control, set, live) in rules {
            let value = |other: Control| {
                set.iter()
                    .find(|&&(c, _)| c == other)
                    .map_or(0, |&(_, v)| v)
            };
            assert_eq!(control.active(value), live, "{control:?} with {set:?}");
        }
    }

    #[test]
    fn each_chorus_kind_is_its_own_value() {
        for kind in [ChorusKind::Gm2, ChorusKind::Juno, ChorusKind::FromSound] {
            assert_eq!(ChorusKind::of(kind.value()), Some(kind));
        }
        assert_eq!(ChorusKind::of(3), None);
    }

    #[test]
    fn every_setting_is_shown_once() {
        // Kept and sent whether shown or not (`Control::every`); shown in
        // one Edit panel group, or (an effect's) on its card.
        for control in Control::every() {
            let shown = Control::GROUPS
                .iter()
                .chain(&Control::KEYBOARD_GROUPS)
                .filter(|group| group.controls.contains(&control))
                .count();
            let on_a_card = usize::from(matches!(control.target(), Target::Effect(_)));
            assert_eq!(shown + on_a_card, 1, "{control:?}");
        }
    }

    #[test]
    fn each_setting_written_alone_has_a_range_its_encoding_can_write() {
        // Else a value in range would be refused, or (before) written as a
        // byte with its top bit set: a status byte, the message cut short.
        // A sound's, the effects', the chorus's and the reverb's are written
        // their own way, and checked there.
        let every = Control::part_controls()
            .chain(Control::keyboard_controls())
            .chain([
                Control::KeyVelocity,
                Control::KeyCurve,
                Control::MasterTune,
                Control::Transpose,
            ]);
        for control in every {
            if !matches!(
                control.target(),
                Target::Part(_) | Target::Zone(_) | Target::Keyboard(_)
            ) {
                continue;
            }
            let (low, high) = control.range();
            let (span_low, span_high) = control.encoding().span();
            assert!(
                span_low <= low && high <= span_high,
                "{control:?}: {low}–{high}, written {span_low}–{span_high}"
            );
        }
    }

    #[test]
    fn the_values_presets_keep_for_a_choice_never_change() {
        // Invariant 30: presets keep these values, so they're pinned; the
        // menus' order is free.
        let value = |control: Control, name: &str| {
            control
                .choices()
                .iter()
                .find(|&(_, label)| label == name)
                .map(|(value, _)| value)
        };
        for (control, pinned) in [
            (
                Control::ReverbType,
                &[
                    ("Keyboard's", 0),
                    ("Room 1", 1),
                    ("Room 2", 2),
                    ("Stage 1", 3),
                    ("Stage 2", 4),
                    ("Hall 1", 5),
                    ("Hall 2", 6),
                    ("Delay", 7),
                    ("Pan delay", 8),
                    ("From sound", 9),
                ][..],
            ),
            (
                Control::ChorusType,
                &[("GM2", 0), ("Juno", 1), ("From sound", 2)],
            ),
            (
                Control::Temperament,
                &[
                    ("Equal", 0),
                    ("Just", 1),
                    ("Pythagorean", 2),
                    ("Werckmeister", 3),
                ],
            ),
        ] {
            assert_eq!(
                control.choices().len(),
                pinned.len(),
                "{control:?}: one pinned each"
            );
            for &(name, pinned) in pinned {
                assert_eq!(value(control, name), Some(pinned), "{control:?} {name}");
            }
        }
    }

    #[test]
    fn from_sound_is_one_value_its_choices_and_words_share() {
        for control in Control::every() {
            let choices = control.choices();
            let listed = choices
                .iter()
                .find(|&(_, name)| name == words::FROM_SOUND)
                .map(|(value, _)| value);
            match control.sound_value() {
                Some(value) => {
                    assert_eq!(control.text(value), words::FROM_SOUND, "{control:?}");
                    if !choices.is_empty() {
                        assert_eq!(listed, Some(value), "{control:?}");
                    }
                }
                // The effects' and the chorus's and reverb's own "From
                // sound" is a type, the sound's effect: no setting left
                // to the sound.
                None => assert!(
                    listed.is_none()
                        || matches!(
                            control,
                            Control::ReverbType
                                | Control::ChorusType
                                | Control::EffectType(Unit::One | Unit::Two)
                        ),
                    "{control:?}"
                ),
            }
        }
    }

    #[test]
    fn a_choice_s_range_is_its_choices_span() {
        for control in Control::every() {
            let (low, high) = control.range();
            for (value, name) in control.choices().iter() {
                assert!((low..=high).contains(&value), "{control:?}: {name}");
            }
            // An effect control's source keeps every one Roland has; the
            // app offers fewer.
            if let Some(span) = control.choices().span()
                && !matches!(control, Control::EffectControlSource(..))
            {
                assert_eq!(control.range(), span, "{control:?}");
            }
        }
    }

    #[test]
    fn words_for_values() {
        assert_eq!(Control::Pan.text(64), "C");
        assert_eq!(Control::Pan.text(44), "L20");
        assert_eq!(Control::Pan.text(84), "R20");
        assert_eq!(Control::Mono.text(0), "Mono");
        assert_eq!(Control::GlideTime.text(128), "From sound");
        // Past 24, the sound's own bend, its layers' (Parameter Guide p. 21).
        assert_eq!(Control::BendRange.range(), (0, 25));
        assert_eq!(Control::BendRange.text(25), "From sound");
        assert_eq!(
            Control::BendRange.data(25),
            Some(u7![25].into()),
            "Roland's PAT, written"
        );
        assert_eq!(Control::BendRange.text(12), "12");
    }

    #[test]
    fn an_effect_shows_only_what_its_type_uses() {
        let set = |reverb: i16, chorus: i16| {
            move |control: Control| match control {
                Control::ReverbType => reverb,
                Control::ChorusType => chorus,
                _ => 0,
            }
        };
        assert!(!Control::ReverbFeedback.applies(set(3, 0)), "a stage");
        assert!(Control::ReverbFeedback.applies(set(7, 0)), "the delay");
        assert!(Control::ReverbTime.applies(set(0, 0)));
        assert!(Control::ChorusDepth.applies(set(0, 0)), "the keyboard's");
        assert!(!Control::ChorusRate.applies(set(0, 1)), "Roland's own");
        assert_eq!(Control::GlideTime.text(40), "40");
        assert_eq!(Control::Cutoff.text(12), "+12");
        assert_eq!(Control::Cutoff.text(-12), "−12");
        assert_eq!(Control::Cutoff.text(0), "0");
        assert_eq!(Control::ReverbSend.text(40), "40");
    }

    #[test]
    fn encodes_and_clamps() {
        assert_eq!(Control::GlideTime.data(100), Some(u7![0x06, 0x04].into()));
        assert_eq!(Control::GlideTime.data(128), Some(u7![0x08, 0x00].into()));
        assert_eq!(Control::Level.data(200), Some(u7![127].into()));
        assert_eq!(Control::ReverbSwitch.clamp(5), 1);
        assert_eq!(Control::Cutoff.data(-64), Some(u7![0].into()));
        assert_eq!(Control::Cutoff.data(20), Some(u7![84].into()));
        assert_eq!(Control::VelocitySens.clamp(-64), -63);
    }

    #[test]
    fn each_setting_is_in_one_group_for_its_scope() {
        let keyboard = |control: Control| control.scope(1) == Scope::Keyboard;
        let mut seen: Vec<Control> = Control::part_controls().collect();
        assert!(seen.iter().all(|&c| !keyboard(c)));
        let shared: Vec<Control> = Control::KEYBOARD_GROUPS
            .iter()
            .flat_map(|group| group.controls.iter().copied())
            .collect();
        assert!(shared.iter().all(|&c| keyboard(c)));
        seen.extend(shared);
        let count = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), count, "once each");
    }

    #[test]
    fn temperaments_are_their_ratios_in_cents() {
        extern crate std;
        let cents = |ratio: f64| 1200.0 * ratio.log2();
        let offsets = |ratios: [f64; 12]| -> [i16; 12] {
            core::array::from_fn(|note| {
                let equal = 100.0 * f64::from(u8::try_from(note).unwrap());
                #[expect(clippy::cast_possible_truncation, reason = "a few cents")]
                let offset = (cents(ratios[note]) - equal).round() as i16;
                offset
            })
        };
        let just = [
            1.0,
            16.0 / 15.0,
            9.0 / 8.0,
            6.0 / 5.0,
            5.0 / 4.0,
            4.0 / 3.0,
            45.0 / 32.0,
            3.0 / 2.0,
            8.0 / 5.0,
            5.0 / 3.0,
            16.0 / 9.0,
            15.0 / 8.0,
        ];
        let pythagorean = [
            1.0,
            256.0 / 243.0,
            9.0 / 8.0,
            32.0 / 27.0,
            81.0 / 64.0,
            4.0 / 3.0,
            729.0 / 512.0,
            3.0 / 2.0,
            128.0 / 81.0,
            27.0 / 16.0,
            16.0 / 9.0,
            243.0 / 128.0,
        ];
        assert_eq!(scale(0, 0), [0; 12]);
        assert_eq!(scale(1, 0), offsets(just));
        assert_eq!(scale(2, 0), offsets(pythagorean));
        // Werckmeister III, from its published cents.
        assert_eq!(
            scale(3, 0),
            [0, -10, -8, -6, -10, -2, -12, -4, -8, -12, -4, -8]
        );
        // In D: D gets C's offset, E gets D's, and so on.
        assert_eq!(scale(1, 2)[2], 0);
        assert_eq!(scale(1, 2)[4], offsets(just)[2]);
        assert_eq!(scale(1, 2)[0], offsets(just)[10]);
    }

    #[test]
    fn the_settings_keep_only_changes() {
        let list = [
            Edit {
                control: Control::Level,
                value: 80,
            },
            Edit {
                control: Control::Pan,
                value: 64,
            },
        ];
        assert_eq!(
            from_list(&list, Scope::Part(1)),
            Edits::from([(Control::Level, 80)])
        );
    }
}
