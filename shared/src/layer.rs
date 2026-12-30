#![deny(clippy::wildcard_enum_match_arm)]
//! A sound's layers (Roland's tones): what the Layers editor changes.
//!
//! A part's sound on the keyboard is a JUNO-DS patch: a tone mix table that
//! switches its four tones on and off, and the four tones themselves, each
//! with a wave, a filter, envelopes and LFOs. The app reads them from the
//! keyboard ([`Sound`]) and writes changes back, byte by byte. Each setting
//! the editor offers is described here once: where it is, how it's encoded,
//! its range and its words. The layout is the JUNO-DS MIDI Implementation's
//! "Patch Common" (for its modulation routes), "Patch TMT" and "Patch Tone".

#![allow(
    clippy::wildcard_imports,
    reason = "one module, its parts in files: each sees the others as its own"
)]

use crate::words;
use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};

use facet::Facet;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use crate::{
    codec::{self, Choices, Encoding, U7},
    go_keys,
};

mod envelope;
mod routes;
mod ui;
mod wave;

pub use envelope::*;
pub use routes::*;
pub use ui::{Section, velocity_text};
pub use wave::*;

/// How many layers a sound has.
pub const LAYERS: u8 = 4;

/// The size of the tone mix table, in bytes.
pub const MIX_SIZE: usize = 0x29;

/// The size of one tone, in bytes (`01 1A` in Roland's 7-bit addresses).
pub const TONE_SIZE: usize = 128 + 0x1A;

/// The block of a sound's common settings (its name, its modulation
/// routes …), after the tone mix table (0) and the tones (1–4).
pub const COMMON: u8 = 5;

/// The size of the common settings, in bytes.
pub const COMMON_SIZE: usize = 0x50;

/// The size of block `block`, in bytes.
#[must_use]
pub const fn block_size(block: u8) -> usize {
    match block {
        0 => MIX_SIZE,
        COMMON => COMMON_SIZE,
        _ => TONE_SIZE,
    }
}

/// Where a sound's 4 modulation routes (Roland's matrix controls) start in
/// its common settings: each a source, then 4 targets with their amounts.
const ROUTES: u8 = 0x2B;

/// The source the GO:KEYS's own sounds give their modulation route, which
/// CC 1 (the keyboard's red modulation pad) drives: checked on the keyboard.
const PAD_SOURCE: u8 = 98;

/// CC 1, as a route's source.
pub const CC1_SOURCE: u8 = 1;

/// Where in a tone its switches for the routes start: 4 per route, one per
/// target (0 off, 1 on, 2 reversed).
const ROUTE_SWITCHES: u8 = 0x17;

/// How many modulation routes (matrix controls) a sound has.
pub const ROUTE_COUNT: u8 = 4;

/// How many targets a route has, each with a switch on every layer.
pub const ROUTE_TARGETS: u8 = 4;

/// A route's bytes: its source, then each target with its amount.
const ROUTE_SIZE: u8 = 1 + 2 * ROUTE_TARGETS;

/// Where a byte of a sound is: the tone mix table (block 0), a tone
/// (blocks 1–4) or the common settings ([`COMMON`]), and its index in the
/// block.
pub type Place = (u8, u8);

/// Bytes of a sound, by place.
pub type Bytes = BTreeMap<Place, u8>;

/// A part's sound, as read from the keyboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sound {
    /// The tone mix table.
    pub mix: [u8; MIX_SIZE],
    /// The four tones.
    pub tones: [[u8; TONE_SIZE]; LAYERS as usize],
    /// The common settings.
    pub common: [u8; COMMON_SIZE],
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            mix: [0; MIX_SIZE],
            tones: [[0; TONE_SIZE]; LAYERS as usize],
            common: [0; COMMON_SIZE],
        }
    }
}

impl Sound {
    /// Block `block`'s bytes, if there's such a block.
    fn block(&self, block: u8) -> Option<&[u8]> {
        match block {
            0 => Some(&self.mix),
            COMMON => Some(&self.common),
            tone => self
                .tones
                .get(usize::from(tone) - 1)
                .map(<[u8; TONE_SIZE]>::as_slice),
        }
    }

    /// Block `block`'s bytes to change, if there's such a block.
    fn block_mut(&mut self, block: u8) -> Option<&mut [u8]> {
        match block {
            0 => Some(&mut self.mix),
            COMMON => Some(&mut self.common),
            tone => self
                .tones
                .get_mut(usize::from(tone) - 1)
                .map(<[u8; TONE_SIZE]>::as_mut_slice),
        }
    }

    /// The byte at `place`, if there's one.
    #[must_use]
    pub fn get(&self, (block, index): Place) -> Option<u8> {
        self.block(block)?.get(usize::from(index)).copied()
    }

    /// Puts `data` into `block` from `index` on (what a read brings back).
    pub fn fill(&mut self, block: u8, index: usize, data: &[u8]) {
        let Some(target) = self.block_mut(block) else {
            return;
        };
        for (slot, &byte) in target.iter_mut().skip(index).zip(data) {
            *slot = byte;
        }
    }
}

/// One layer setting.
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
pub enum LayerControl {
    /// The layer plays or not.
    Switch,
    /// Its volume.
    Level,
    /// Left to right.
    Pan,
    /// Its pitch in semitones.
    Coarse,
    /// Its pitch in cents.
    Fine,
    /// The filter: off, low pass, band pass …
    FilterType,
    /// Where the filter cuts.
    Cutoff,
    /// The peak at the cutoff.
    Resonance,
    /// How far the filter envelope moves the cutoff.
    FilterDepth,
    /// The filter envelope's attack time.
    FilterAttack,
    /// Its decay time.
    FilterDecay,
    /// Its sustain level.
    FilterSustain,
    /// Its release time.
    FilterRelease,
    /// The amp envelope's attack time.
    AmpAttack,
    /// Its decay time.
    AmpDecay,
    /// Its sustain level.
    AmpSustain,
    /// Its release time.
    AmpRelease,
    /// How far the pitch envelope bends, in semitones.
    PitchDepth,
    /// The pitch envelope's attack time.
    PitchAttack,
    /// Its decay time.
    PitchDecay,
    /// LFO 1's waveform.
    Lfo1Wave,
    /// LFO 1's rate.
    Lfo1Rate,
    /// How long before LFO 1 starts.
    Lfo1Delay,
    /// LFO 1 on the pitch: vibrato.
    Lfo1Pitch,
    /// LFO 1 on the filter: wah.
    Lfo1Filter,
    /// LFO 1 on the level: tremolo.
    Lfo1Amp,
    /// LFO 1 on the pan: auto-pan.
    Lfo1Pan,
    /// LFO 2's waveform.
    Lfo2Wave,
    /// LFO 2's rate.
    Lfo2Rate,
    /// How long before LFO 2 starts.
    Lfo2Delay,
    /// LFO 2 on the pitch.
    Lfo2Pitch,
    /// LFO 2 on the filter.
    Lfo2Filter,
    /// LFO 2 on the level.
    Lfo2Amp,
    /// LFO 2 on the pan.
    Lfo2Pan,
    /// The lowest key it plays.
    KeyLow,
    /// The highest key it plays.
    KeyHigh,
    /// The softest it plays at.
    VelocityLow,
    /// The hardest it plays at.
    VelocityHigh,
    /// Keys below the lowest over which it fades in.
    KeyFadeLow,
    /// Keys above the highest over which it fades out.
    KeyFadeHigh,
    /// Velocities below the softest over which it fades in.
    VelocityFadeLow,
    /// Velocities above the hardest over which it fades out.
    VelocityFadeHigh,
    /// How much the cutoff rises with the keys, in tens: 10 opens it an
    /// octave's worth per octave.
    CutoffKeyfollow,
    /// How much harder playing opens the filter.
    CutoffVelocity,
    /// How much harder playing raises the resonance.
    ResonanceVelocity,
    /// How much harder playing raises the level.
    AmpVelocity,
    /// The layer follows the sound's modulation route, or not.
    FollowsModulation,
    /// What the sound's modulation route moves first: a target number
    /// (Roland's destination).
    ModTarget1,
    /// How far it moves it.
    ModAmount1,
    /// Its second target.
    ModTarget2,
    /// How far.
    ModAmount2,
    /// Its third target.
    ModTarget3,
    /// How far.
    ModAmount3,
    /// Its fourth target.
    ModTarget4,
    /// How far.
    ModAmount4,
    /// How far each note's pitch strays, at random: an index into
    /// [`RANDOM_CENTS`].
    RandomPitch,
    /// The wave cross-modulates itself (FXM), or not.
    FxmSwitch,
    /// FXM's colour, 0–3 (Roland's 1–4).
    FxmColor,
    /// How much FXM.
    FxmDepth,
    /// When LFO 1 fades: in or out, on a note or on its release.
    Lfo1FadeMode,
    /// How long LFO 1 takes to fade.
    Lfo1FadeTime,
    /// When LFO 2 fades.
    Lfo2FadeMode,
    /// How long LFO 2 takes to fade.
    Lfo2FadeTime,
    /// The step LFO's steps: jumps, or slopes between them.
    StepType,
    /// The step LFO's step 1.
    Step1,
    /// The step LFO's step 2.
    Step2,
    /// The step LFO's step 3.
    Step3,
    /// The step LFO's step 4.
    Step4,
    /// The step LFO's step 5.
    Step5,
    /// The step LFO's step 6.
    Step6,
    /// The step LFO's step 7.
    Step7,
    /// The step LFO's step 8.
    Step8,
    /// The step LFO's step 9.
    Step9,
    /// The step LFO's step 10.
    Step10,
    /// The step LFO's step 11.
    Step11,
    /// The step LFO's step 12.
    Step12,
    /// The step LFO's step 13.
    Step13,
    /// The step LFO's step 14.
    Step14,
    /// The step LFO's step 15.
    Step15,
    /// The step LFO's step 16.
    Step16,
    /// The whole sound's analog feel: slight drift, as an old synth's.
    AnalogFeel,
    /// How layers 1 and 2 combine (Roland's structure type), 0–9.
    Structure12,
    /// The booster between layers 1 and 2: 0, +6, +12 or +18 dB.
    Booster12,
    /// How layers 3 and 4 combine.
    Structure34,
    /// The booster between layers 3 and 4.
    Booster34,
    /// How velocity picks the layers: off, by their velocity ranges, at
    /// random, or in turn (Roland's TMT velocity control).
    VelocityControl,
    /// The sound's stretched tuning, as a piano's: off, or 1–3.
    StretchTune,
    /// The pitch envelope's second decay time (Time 3).
    PitchTime3,
    /// Its level after the first decay (Level 2).
    PitchLevel2,
    /// The filter envelope's second decay time (Time 3).
    FilterTime3,
    /// Its level at the start (Level 0).
    FilterLevel0,
    /// Its level after the attack (Level 1).
    FilterLevel1,
    /// Its level after the first decay (Level 2).
    FilterLevel2,
    /// Its level after the release (Level 4).
    FilterLevel4,
    /// The amp envelope's second decay time (Time 3).
    AmpTime3,
    /// Its level after the attack (Level 1).
    AmpLevel1,
    /// Its level after the first decay (Level 2).
    AmpLevel2,
    /// Whether a held note sustains, or dies away.
    EnvMode,
    /// In legato, each new note restarts the sound, or only changes pitch.
    LegatoRetrigger,
    /// When the sound glides: always, or only between joined notes.
    PortamentoMode,
    /// How a glide's time is counted: by its distance, or fixed.
    PortamentoType,
    /// Where a glide starts when a new note comes mid-glide.
    PortamentoStart,
    /// The wave's gain: −6, 0, +6 or +12 dB.
    WaveGain,
    /// How the pitch follows the keys, in tens: 10 as a keyboard.
    PitchKeyfollow,
    /// The pitch envelope's level at the start.
    PitchLevel0,
    /// Its level after the attack.
    PitchLevel1,
    /// Its level while the note is held.
    PitchLevel3,
    /// Its level after the release.
    PitchLevel4,
    /// Its release time.
    PitchRelease,
    /// How much harder playing deepens the pitch envelope.
    PitchVelocity,
    /// How the pitch envelope's times follow the keys, in tens.
    PitchTimeKeyfollow,
    /// The curve harder playing opens the filter by.
    CutoffVelocityCurve,
    /// How much harder playing deepens the filter envelope.
    FilterEnvVelocity,
    /// Its curve.
    FilterEnvVelocityCurve,
    /// How much harder playing quickens the filter's attack.
    FilterAttackVelocity,
    /// How the filter envelope's times follow the keys, in tens.
    FilterTimeKeyfollow,
    /// The curve harder playing raises the level by.
    AmpVelocityCurve,
    /// How much harder playing quickens the amp's attack.
    AmpAttackVelocity,
    /// How the amp envelope's times follow the keys, in tens.
    AmpTimeKeyfollow,
    /// How the pan follows the keys, in tens.
    PanKeyfollow,
    /// How far each note's pan strays, at random.
    RandomPan,
    /// How far notes alternate left and right.
    AlternatePan,
    /// How the level changes away from the bias key, in tens.
    BiasLevel,
    /// The bias key.
    BiasPosition,
    /// Which way from it the bias works.
    BiasDirection,
    /// When the layer starts: after a delay, or on release.
    DelayMode,
    /// How long before the layer starts: past 127, in note values.
    DelayTime,
    /// How much LFO 1's rate varies from note to note.
    Lfo1RateDetune,
    /// How LFO 1's delay follows the keys, in tens.
    Lfo1DelayKeyfollow,
    /// LFO 1 starts again with each note.
    Lfo1KeyTrigger,
    /// Where LFO 1 swings around: −100 to +100.
    Lfo1Offset,
    /// LFO 2's rate detune.
    Lfo2RateDetune,
    /// LFO 2's delay key follow.
    Lfo2DelayKeyfollow,
    /// LFO 2's key trigger.
    Lfo2KeyTrigger,
    /// LFO 2's offset.
    Lfo2Offset,
    /// How much of the layer goes out as it is, 0–127 (its output to the
    /// MFX, as every part's is).
    DryLevel,
    /// How much goes to the chorus, 0–127: many sounds' layers send none,
    /// so a part's chorus send has nothing to pass on.
    ChorusLevel,
    /// How much goes to the reverb, 0–127.
    ReverbLevel,
}

/// Where a setting is in a sound, whichever layer or route it's for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    /// In the tone mix table's head (structures, boosters, velocity
    /// layers).
    Mix(u8),
    /// In each layer's row of the tone mix table (switch, keys,
    /// velocities): its place in layer 1's, each later layer's 9 on.
    Row(u8),
    /// In each layer's tone.
    Tone(u8),
    /// In the common settings.
    Common(u8),
    /// The red pad's route's target `n` (from 0).
    Target(u8),
    /// That target's amount.
    Amount(u8),
    /// Each layer's four switches for the red pad's route: on (1) if any
    /// is, written all alike.
    Switches,
}

/// A random pitch depth in words: `Off`, `±1¢` … `±1200¢`; a drum
/// key's too.
#[must_use]
pub fn random_pitch(value: i16) -> String {
    entry(&RANDOM_CENTS, value).map_or_else(
        || value.to_string(),
        |&cents| match cents {
            0 => words::OFF.into(),
            cents => format!("±{cents}¢"),
        },
    )
}

/// Random pitch's depths, in cents, by index.
pub const RANDOM_CENTS: [u16; 31] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 200, 300, 400, 500, 600,
    700, 800, 900, 1000, 1100, 1200,
];

/// Where a layer's step LFO steps start: `01 0A`.
const STEP_FIRST: u8 = 128 + 0x0A;

/// A layer's rate's or delay time's last value of its own: past it, the
/// note values of [`crate::mfx::NOTES`], in order.
const LAST_OWN_TIME: i16 = 127;

/// What a modulation route can move, by Roland's destination number.
const MOD_TARGETS: [&str; 34] = [
    words::OFF,
    words::PITCH,
    words::CUTOFF,
    words::RESONANCE,
    words::LEVEL,
    words::PAN,
    "Dry level",
    words::CHORUS,
    words::REVERB,
    "Vibrato (LFO 1)",
    "LFO 2 pitch",
    "Wah (LFO 1)",
    "LFO 2 filter",
    "Tremolo (LFO 1)",
    "LFO 2 amp",
    "Auto-pan (LFO 1)",
    "LFO 2 pan",
    "LFO 1 rate",
    "LFO 2 rate",
    "Pitch attack",
    "Pitch decay",
    "Pitch release",
    "Filter attack",
    "Filter decay",
    "Filter release",
    "Amp attack",
    "Amp decay",
    "Amp release",
    "Layer switch",
    words::FXM,
    // The JUNO-DS's multi-effect, which the GO:KEYS doesn't have.
    "Not on GO:KEYS",
    "Not on GO:KEYS",
    "Not on GO:KEYS",
    "Not on GO:KEYS",
];

/// How a pair of layers combines, Roland's 10 structures: as the menu
/// lists them (numbered, as the keyboard does), and short. As the JUNO-DS
/// Parameter Guide describes them; "dry": the second layer's own sound
/// mixed in.
const STRUCTURES: [(&str, &str); 10] = [
    ("1 Separate", "Separate"),
    ("2 Stacked filters", "Stacked filters"),
    ("3 Mixed, boosted", "Mixed, boosted"),
    ("4 Boosted, 2 filters", "Boosted, 2 filters"),
    ("5 Ring, 2 filters", "Ring, 2 filters"),
    ("6 Ring + dry, stacked", "Ring + dry, stacked"),
    ("7 Filter, then ring", "Filter, then ring"),
    ("8 Ring + dry, filtered", "Ring + dry, filtered"),
    ("9 Filters, then ring", "Filters, then ring"),
    ("10 Filters, ring + dry", "Filters, ring + dry"),
];

/// The targets offered, in the menu's order; one set otherwise still shows
/// by its name.
const OFFERED_TARGETS: [i16; 12] = [0, 1, 2, 3, 4, 5, 9, 11, 13, 17, 7, 8];

/// The LFO wave that plays the step LFO's pattern, in `LFO_WAVES`.
pub const STEP_WAVE: i16 = 12;
/// The LFO wave that ignores the rate, in `LFO_WAVES`.
const CHAOS_WAVE: i16 = 10;

/// The LFO waves, by value.
const LFO_WAVES: [&str; 13] = [
    words::SINE,
    words::TRIANGLE,
    words::SAW_UP,
    words::SAW_DOWN,
    words::SQUARE,
    words::RANDOM,
    "Bend up",
    "Bend down",
    "Trapezoid",
    "Sample & hold",
    "Chaos",
    "Varied sine",
    "Step",
];

impl LayerControl {
    /// A setting of which keys or velocities a layer plays: each layer
    /// keeps its own, even when every layer is edited at once.
    #[must_use]
    pub const fn is_range(self) -> bool {
        matches!(
            self,
            Self::KeyLow
                | Self::KeyHigh
                | Self::KeyFadeLow
                | Self::KeyFadeHigh
                | Self::VelocityLow
                | Self::VelocityHigh
                | Self::VelocityFadeLow
                | Self::VelocityFadeHigh
        )
    }

    /// One for the whole sound, not one a layer: written once, even with
    /// every layer edited at once. (Analog feel, stretch tuning, legato
    /// retrigger and the glide's are the Part tab's, through
    /// [`crate::part::Target::Sound`].)
    #[must_use]
    pub const fn is_whole_sound(self) -> bool {
        matches!(
            self,
            Self::AnalogFeel
                | Self::Structure12
                | Self::Booster12
                | Self::Structure34
                | Self::Booster34
                | Self::VelocityControl
                | Self::StretchTune
                | Self::LegatoRetrigger
                | Self::PortamentoMode
                | Self::PortamentoType
                | Self::PortamentoStart
        ) || self.is_modulation()
    }

    /// Which of the route's targets it is (from 0), for a target.
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per setting, none left to a default"
    )]
    pub const fn target(self) -> Option<u8> {
        match self {
            Self::ModTarget1 => Some(0),
            Self::ModTarget2 => Some(1),
            Self::ModTarget3 => Some(2),
            Self::ModTarget4 => Some(3),
            Self::Switch
            | Self::Level
            | Self::Pan
            | Self::Coarse
            | Self::Fine
            | Self::FilterType
            | Self::Cutoff
            | Self::Resonance
            | Self::FilterDepth
            | Self::FilterAttack
            | Self::FilterDecay
            | Self::FilterSustain
            | Self::FilterRelease
            | Self::AmpAttack
            | Self::AmpDecay
            | Self::AmpSustain
            | Self::AmpRelease
            | Self::PitchDepth
            | Self::PitchAttack
            | Self::PitchDecay
            | Self::Lfo1Wave
            | Self::Lfo1Rate
            | Self::Lfo1Delay
            | Self::Lfo1Pitch
            | Self::Lfo1Filter
            | Self::Lfo1Amp
            | Self::Lfo1Pan
            | Self::Lfo2Wave
            | Self::Lfo2Rate
            | Self::Lfo2Delay
            | Self::Lfo2Pitch
            | Self::Lfo2Filter
            | Self::Lfo2Amp
            | Self::Lfo2Pan
            | Self::KeyLow
            | Self::KeyHigh
            | Self::VelocityLow
            | Self::VelocityHigh
            | Self::KeyFadeLow
            | Self::KeyFadeHigh
            | Self::VelocityFadeLow
            | Self::VelocityFadeHigh
            | Self::CutoffKeyfollow
            | Self::CutoffVelocity
            | Self::ResonanceVelocity
            | Self::AmpVelocity
            | Self::FollowsModulation
            | Self::ModAmount1
            | Self::ModAmount2
            | Self::ModAmount3
            | Self::ModAmount4
            | Self::RandomPitch
            | Self::FxmSwitch
            | Self::FxmColor
            | Self::FxmDepth
            | Self::Lfo1FadeMode
            | Self::Lfo1FadeTime
            | Self::Lfo2FadeMode
            | Self::Lfo2FadeTime
            | Self::StepType
            | Self::Step1
            | Self::Step2
            | Self::Step3
            | Self::Step4
            | Self::Step5
            | Self::Step6
            | Self::Step7
            | Self::Step8
            | Self::Step9
            | Self::Step10
            | Self::Step11
            | Self::Step12
            | Self::Step13
            | Self::Step14
            | Self::Step15
            | Self::Step16
            | Self::AnalogFeel
            | Self::Structure12
            | Self::Booster12
            | Self::Structure34
            | Self::Booster34
            | Self::VelocityControl
            | Self::StretchTune
            | Self::PitchTime3
            | Self::PitchLevel2
            | Self::FilterTime3
            | Self::FilterLevel0
            | Self::FilterLevel1
            | Self::FilterLevel2
            | Self::FilterLevel4
            | Self::AmpTime3
            | Self::AmpLevel1
            | Self::AmpLevel2
            | Self::EnvMode
            | Self::LegatoRetrigger
            | Self::PortamentoMode
            | Self::PortamentoType
            | Self::PortamentoStart
            | Self::WaveGain
            | Self::PitchKeyfollow
            | Self::PitchLevel0
            | Self::PitchLevel1
            | Self::PitchLevel3
            | Self::PitchLevel4
            | Self::PitchRelease
            | Self::PitchVelocity
            | Self::PitchTimeKeyfollow
            | Self::CutoffVelocityCurve
            | Self::FilterEnvVelocity
            | Self::FilterEnvVelocityCurve
            | Self::FilterAttackVelocity
            | Self::FilterTimeKeyfollow
            | Self::AmpVelocityCurve
            | Self::AmpAttackVelocity
            | Self::AmpTimeKeyfollow
            | Self::PanKeyfollow
            | Self::RandomPan
            | Self::AlternatePan
            | Self::BiasLevel
            | Self::BiasPosition
            | Self::BiasDirection
            | Self::DelayMode
            | Self::DelayTime
            | Self::Lfo1RateDetune
            | Self::Lfo1DelayKeyfollow
            | Self::Lfo1KeyTrigger
            | Self::Lfo1Offset
            | Self::Lfo2RateDetune
            | Self::Lfo2DelayKeyfollow
            | Self::Lfo2KeyTrigger
            | Self::Lfo2Offset
            | Self::DryLevel
            | Self::ChorusLevel
            | Self::ReverbLevel => None,
        }
    }

    /// A knob whose values move evenly: the same step means the same
    /// change, so every layer can be moved by it at once. Not a rate or
    /// time that turns into note values past 127, nor random pitch, whose
    /// steps grow.
    #[must_use]
    pub const fn is_linear(self) -> bool {
        !matches!(
            self,
            Self::Lfo1Rate | Self::Lfo2Rate | Self::DelayTime | Self::RandomPitch
        )
    }

    /// A setting shown in tens: a key follow (+10 is +100: an octave's
    /// worth per octave) or the bias.
    #[must_use]
    pub const fn in_tens(self) -> bool {
        matches!(
            self,
            Self::CutoffKeyfollow
                | Self::PitchKeyfollow
                | Self::PitchTimeKeyfollow
                | Self::FilterTimeKeyfollow
                | Self::AmpTimeKeyfollow
                | Self::PanKeyfollow
                | Self::BiasLevel
                | Self::Lfo1DelayKeyfollow
                | Self::Lfo2DelayKeyfollow
        )
    }

    /// One of the step LFO's steps.
    #[must_use]
    pub const fn is_step(self) -> bool {
        matches!(
            self,
            Self::Step1
                | Self::Step2
                | Self::Step3
                | Self::Step4
                | Self::Step5
                | Self::Step6
                | Self::Step7
                | Self::Step8
                | Self::Step9
                | Self::Step10
                | Self::Step11
                | Self::Step12
                | Self::Step13
                | Self::Step14
                | Self::Step15
                | Self::Step16
        )
    }

    /// A setting of the sound's modulation route.
    #[must_use]
    pub const fn is_modulation(self) -> bool {
        matches!(
            self,
            Self::FollowsModulation
                | Self::ModTarget1
                | Self::ModAmount1
                | Self::ModTarget2
                | Self::ModAmount2
                | Self::ModTarget3
                | Self::ModAmount3
                | Self::ModTarget4
                | Self::ModAmount4
        )
    }

    /// Where it is and how it's written: the one table of where each
    /// setting lives, whichever layer or route it's for.
    #[expect(clippy::too_many_lines, reason = "a table: one line for each setting")]
    const fn spec(self) -> (At, Encoding) {
        use Encoding::{Byte, Nibbles, Signed};
        match self {
            Self::Switch => (At::Row(5), Byte),
            Self::KeyLow => (At::Row(6), Byte),
            Self::KeyHigh => (At::Row(7), Byte),
            Self::VelocityLow => (At::Row(10), Byte),
            Self::VelocityHigh => (At::Row(11), Byte),
            Self::KeyFadeLow => (At::Row(8), Byte),
            Self::KeyFadeHigh => (At::Row(9), Byte),
            Self::VelocityFadeLow => (At::Row(12), Byte),
            Self::VelocityFadeHigh => (At::Row(13), Byte),
            Self::Level => (At::Tone(0x00), Byte),
            Self::Coarse => (At::Tone(0x01), Signed),
            Self::Fine => (At::Tone(0x02), Signed),
            Self::Pan => (At::Tone(0x04), Byte),
            // The sends with the output to the MFX (Roland's `0F`, `10` are
            // for an output past it, which no part has).
            Self::DryLevel => (At::Tone(0x0C), Byte),
            Self::ChorusLevel => (At::Tone(0x0D), Byte),
            Self::ReverbLevel => (At::Tone(0x0E), Byte),
            Self::PitchDepth => (At::Tone(0x3A), Signed),
            Self::PitchAttack => (At::Tone(0x3F), Byte),
            Self::PitchDecay => (At::Tone(0x40), Byte),
            Self::FilterType => (At::Tone(0x48), Byte),
            Self::Cutoff => (At::Tone(0x49), Byte),
            Self::Resonance => (At::Tone(0x4D), Byte),
            Self::FilterDepth => (At::Tone(0x4F), Signed),
            Self::FilterAttack => (At::Tone(0x55), Byte),
            Self::FilterDecay => (At::Tone(0x56), Byte),
            Self::FilterRelease => (At::Tone(0x58), Byte),
            Self::FilterSustain => (At::Tone(0x5C), Byte),
            Self::AmpAttack => (At::Tone(0x66), Byte),
            Self::AmpDecay => (At::Tone(0x67), Byte),
            Self::AmpRelease => (At::Tone(0x69), Byte),
            Self::AmpSustain => (At::Tone(0x6C), Byte),
            Self::Lfo1Wave => (At::Tone(0x6D), Byte),
            Self::Lfo1Rate => (At::Tone(0x6E), Nibbles),
            Self::Lfo1Delay => (At::Tone(0x72), Byte),
            Self::Lfo1Pitch => (At::Tone(0x77), Signed),
            Self::Lfo1Filter => (At::Tone(0x78), Signed),
            Self::Lfo1Amp => (At::Tone(0x79), Signed),
            Self::Lfo1Pan => (At::Tone(0x7A), Signed),
            Self::Lfo2Wave => (At::Tone(0x7B), Byte),
            Self::Lfo2Rate => (At::Tone(0x7C), Nibbles),
            // From 01 00: 128 on.
            Self::Lfo2Delay => (At::Tone(128), Byte),
            Self::Lfo2Pitch => (At::Tone(128 + 5), Signed),
            Self::Lfo2Filter => (At::Tone(128 + 6), Signed),
            Self::Lfo2Amp => (At::Tone(128 + 7), Signed),
            Self::Lfo2Pan => (At::Tone(128 + 8), Signed),
            Self::CutoffKeyfollow => (At::Tone(0x4A), Signed),
            Self::CutoffVelocity => (At::Tone(0x4C), Signed),
            Self::ResonanceVelocity => (At::Tone(0x4E), Signed),
            Self::AmpVelocity => (At::Tone(0x62), Signed),
            Self::FollowsModulation => (At::Switches, Byte),
            Self::ModTarget1 => (At::Target(0), Byte),
            Self::ModAmount1 => (At::Amount(0), Signed),
            Self::ModTarget2 => (At::Target(1), Byte),
            Self::ModAmount2 => (At::Amount(1), Signed),
            Self::ModTarget3 => (At::Target(2), Byte),
            Self::ModAmount3 => (At::Amount(2), Signed),
            Self::ModTarget4 => (At::Target(3), Byte),
            Self::ModAmount4 => (At::Amount(3), Signed),
            Self::RandomPitch => (At::Tone(0x03), Byte),
            Self::FxmSwitch => (At::Tone(0x35), Byte),
            Self::FxmColor => (At::Tone(0x36), Byte),
            Self::FxmDepth => (At::Tone(0x37), Byte),
            Self::Lfo1FadeMode => (At::Tone(0x74), Byte),
            Self::Lfo1FadeTime => (At::Tone(0x75), Byte),
            Self::Lfo2FadeMode => (At::Tone(128 + 2), Byte),
            Self::Lfo2FadeTime => (At::Tone(128 + 3), Byte),
            Self::StepType => (At::Tone(128 + 9), Byte),
            Self::Step1 => (At::Tone(STEP_FIRST), Signed),
            Self::Step2 => (At::Tone(STEP_FIRST + 1), Signed),
            Self::Step3 => (At::Tone(STEP_FIRST + 2), Signed),
            Self::Step4 => (At::Tone(STEP_FIRST + 3), Signed),
            Self::Step5 => (At::Tone(STEP_FIRST + 4), Signed),
            Self::Step6 => (At::Tone(STEP_FIRST + 5), Signed),
            Self::Step7 => (At::Tone(STEP_FIRST + 6), Signed),
            Self::Step8 => (At::Tone(STEP_FIRST + 7), Signed),
            Self::Step9 => (At::Tone(STEP_FIRST + 8), Signed),
            Self::Step10 => (At::Tone(STEP_FIRST + 9), Signed),
            Self::Step11 => (At::Tone(STEP_FIRST + 10), Signed),
            Self::Step12 => (At::Tone(STEP_FIRST + 11), Signed),
            Self::Step13 => (At::Tone(STEP_FIRST + 12), Signed),
            Self::Step14 => (At::Tone(STEP_FIRST + 13), Signed),
            Self::Step15 => (At::Tone(STEP_FIRST + 14), Signed),
            Self::Step16 => (At::Tone(STEP_FIRST + 15), Signed),
            Self::AnalogFeel => (At::Common(0x15), Byte),
            Self::Structure12 => (At::Mix(0x00), Byte),
            Self::Booster12 => (At::Mix(0x01), Byte),
            Self::Structure34 => (At::Mix(0x02), Byte),
            Self::Booster34 => (At::Mix(0x03), Byte),
            Self::VelocityControl => (At::Mix(0x04), Byte),
            Self::StretchTune => (At::Common(0x14), Byte),
            Self::PitchTime3 => (At::Tone(0x41), Byte),
            Self::PitchLevel2 => (At::Tone(0x45), Signed),
            Self::FilterTime3 => (At::Tone(0x57), Byte),
            Self::FilterLevel0 => (At::Tone(0x59), Byte),
            Self::FilterLevel1 => (At::Tone(0x5A), Byte),
            Self::FilterLevel2 => (At::Tone(0x5B), Byte),
            Self::FilterLevel4 => (At::Tone(0x5D), Byte),
            Self::AmpTime3 => (At::Tone(0x68), Byte),
            Self::AmpLevel1 => (At::Tone(0x6A), Byte),
            Self::AmpLevel2 => (At::Tone(0x6B), Byte),
            Self::EnvMode => (At::Tone(0x08), Byte),
            Self::LegatoRetrigger => (At::Common(0x18), Byte),
            Self::PortamentoMode => (At::Common(0x1A), Byte),
            Self::PortamentoType => (At::Common(0x1B), Byte),
            Self::PortamentoStart => (At::Common(0x1C), Byte),
            Self::WaveGain => (At::Tone(0x34), Byte),
            Self::PitchKeyfollow => (At::Tone(0x39), Signed),
            Self::PitchLevel0 => (At::Tone(0x43), Signed),
            Self::PitchLevel1 => (At::Tone(0x44), Signed),
            Self::PitchLevel3 => (At::Tone(0x46), Signed),
            Self::PitchLevel4 => (At::Tone(0x47), Signed),
            Self::PitchRelease => (At::Tone(0x42), Byte),
            Self::PitchVelocity => (At::Tone(0x3B), Signed),
            Self::PitchTimeKeyfollow => (At::Tone(0x3E), Signed),
            Self::CutoffVelocityCurve => (At::Tone(0x4B), Byte),
            Self::FilterEnvVelocity => (At::Tone(0x51), Signed),
            Self::FilterEnvVelocityCurve => (At::Tone(0x50), Byte),
            Self::FilterAttackVelocity => (At::Tone(0x52), Signed),
            Self::FilterTimeKeyfollow => (At::Tone(0x54), Signed),
            Self::AmpVelocityCurve => (At::Tone(0x61), Byte),
            Self::AmpAttackVelocity => (At::Tone(0x63), Signed),
            Self::AmpTimeKeyfollow => (At::Tone(0x65), Signed),
            Self::PanKeyfollow => (At::Tone(0x05), Signed),
            Self::RandomPan => (At::Tone(0x06), Byte),
            Self::AlternatePan => (At::Tone(0x07), Signed),
            Self::BiasLevel => (At::Tone(0x5E), Signed),
            Self::BiasPosition => (At::Tone(0x5F), Byte),
            Self::BiasDirection => (At::Tone(0x60), Byte),
            Self::DelayMode => (At::Tone(0x09), Byte),
            Self::DelayTime => (At::Tone(0x0A), Nibbles),
            Self::Lfo1RateDetune => (At::Tone(0x71), Byte),
            Self::Lfo1DelayKeyfollow => (At::Tone(0x73), Signed),
            Self::Lfo1KeyTrigger => (At::Tone(0x76), Byte),
            Self::Lfo1Offset => (At::Tone(0x70), Byte),
            Self::Lfo2RateDetune => (At::Tone(0x7F), Byte),
            Self::Lfo2DelayKeyfollow => (At::Tone(128 + 1), Signed),
            Self::Lfo2KeyTrigger => (At::Tone(128 + 4), Byte),
            Self::Lfo2Offset => (At::Tone(0x7E), Byte),
        }
    }

    /// A layer's four switches for the red pad's route, read and written
    /// together rather than as its encoding's bytes.
    const fn is_switches(self) -> bool {
        matches!(self.spec().0, At::Switches)
    }

    /// Where it is for layer `layer` (0–3) and modulation route `route`
    /// (0–3), and how it's written.
    const fn place(self, layer: u8, route: u8) -> (Place, Encoding) {
        let (at, encoding) = self.spec();
        let place = match at {
            At::Mix(index) => (0, index),
            At::Row(index) => (0, index + 9 * layer),
            At::Tone(index) => (layer + 1, index),
            At::Common(index) => (COMMON, index),
            At::Target(n) => route_target(route, n),
            At::Amount(n) => route_amount(route, n),
            At::Switches => (layer + 1, ROUTE_SWITCHES + ROUTE_TARGETS * route),
        };
        (place, encoding)
    }

    /// A velocity curve: Fixed, then Roland's seven curves, drawn.
    #[must_use]
    pub const fn is_velocity_curve(self) -> bool {
        matches!(
            self,
            Self::CutoffVelocityCurve | Self::FilterEnvVelocityCurve | Self::AmpVelocityCurve
        )
    }

    /// The lowest and highest values.
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per setting, none left to a default (invariant 31)"
    )]
    pub const fn range(self) -> (i16, i16) {
        match self {
            Self::Switch
            | Self::FollowsModulation
            | Self::FxmSwitch
            | Self::StepType
            | Self::Lfo1KeyTrigger
            | Self::Lfo2KeyTrigger
            | Self::EnvMode
            | Self::LegatoRetrigger
            | Self::PortamentoMode
            | Self::PortamentoType
            | Self::PortamentoStart => (0, 1),
            Self::RandomPitch => (0, 30),
            Self::WaveGain
            | Self::BiasDirection
            | Self::DelayMode
            | Self::FxmColor
            | Self::Lfo1FadeMode
            | Self::Lfo2FadeMode
            | Self::Booster12
            | Self::Booster34
            | Self::VelocityControl
            | Self::StretchTune => (0, 3),
            Self::PitchKeyfollow | Self::CutoffKeyfollow => (-20, 20),
            Self::PitchLevel0
            | Self::PitchLevel2
            | Self::PitchLevel1
            | Self::PitchLevel3
            | Self::PitchLevel4
            | Self::PitchVelocity
            | Self::FilterEnvVelocity
            | Self::FilterAttackVelocity
            | Self::AmpAttackVelocity
            | Self::AlternatePan
            | Self::FilterDepth
            | Self::Lfo1Pitch
            | Self::Lfo1Filter
            | Self::Lfo1Amp
            | Self::Lfo1Pan
            | Self::Lfo2Pitch
            | Self::Lfo2Filter
            | Self::Lfo2Amp
            | Self::Lfo2Pan
            | Self::CutoffVelocity
            | Self::ResonanceVelocity
            | Self::AmpVelocity
            | Self::ModAmount1
            | Self::ModAmount2
            | Self::ModAmount3
            | Self::ModAmount4 => (-63, 63),
            Self::PitchTimeKeyfollow
            | Self::FilterTimeKeyfollow
            | Self::AmpTimeKeyfollow
            | Self::PanKeyfollow
            | Self::BiasLevel
            | Self::Lfo1DelayKeyfollow
            | Self::Lfo2DelayKeyfollow => (-10, 10),
            Self::CutoffVelocityCurve | Self::FilterEnvVelocityCurve | Self::AmpVelocityCurve => {
                (0, 7)
            }
            Self::RandomPan => (0, 63),
            Self::DelayTime | Self::Lfo1Rate | Self::Lfo2Rate => (0, 149),
            Self::Lfo1Offset | Self::Lfo2Offset => (0, 4),
            Self::FxmDepth => (0, 16),
            Self::Structure12 | Self::Structure34 => (0, 9),
            Self::Step1
            | Self::Step2
            | Self::Step3
            | Self::Step4
            | Self::Step5
            | Self::Step6
            | Self::Step7
            | Self::Step8
            | Self::Step9
            | Self::Step10
            | Self::Step11
            | Self::Step12
            | Self::Step13
            | Self::Step14
            | Self::Step15
            | Self::Step16 => (-36, 36),
            Self::Coarse => (-48, 48),
            Self::Fine => (-50, 50),
            Self::PitchDepth => (-12, 12),
            Self::FilterType => (0, 6),
            Self::ModTarget1 | Self::ModTarget2 | Self::ModTarget3 | Self::ModTarget4 => (0, 33),
            Self::Lfo1Wave | Self::Lfo2Wave => (0, 12),
            Self::VelocityLow | Self::VelocityHigh => (1, 127),
            Self::Level
            | Self::Pan
            | Self::Cutoff
            | Self::Resonance
            | Self::FilterAttack
            | Self::FilterDecay
            | Self::FilterSustain
            | Self::FilterRelease
            | Self::AmpAttack
            | Self::AmpDecay
            | Self::AmpSustain
            | Self::AmpRelease
            | Self::PitchAttack
            | Self::PitchDecay
            | Self::Lfo1Delay
            | Self::Lfo2Delay
            | Self::KeyLow
            | Self::KeyHigh
            | Self::KeyFadeLow
            | Self::KeyFadeHigh
            | Self::VelocityFadeLow
            | Self::VelocityFadeHigh
            | Self::Lfo1FadeTime
            | Self::Lfo2FadeTime
            | Self::AnalogFeel
            | Self::PitchTime3
            | Self::FilterTime3
            | Self::FilterLevel0
            | Self::FilterLevel1
            | Self::FilterLevel2
            | Self::FilterLevel4
            | Self::AmpTime3
            | Self::AmpLevel1
            | Self::AmpLevel2
            | Self::PitchRelease
            | Self::BiasPosition
            | Self::Lfo1RateDetune
            | Self::Lfo2RateDetune
            | Self::DryLevel
            | Self::ChorusLevel
            | Self::ReverbLevel => (0, 127),
        }
    }

    /// The choices, for a setting that's a choice rather than a knob.
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per setting, none left to a default"
    )]
    pub const fn choices(self) -> Choices {
        use Choices::Named;
        match self {
            Self::Switch | Self::FxmSwitch | Self::Lfo1KeyTrigger | Self::Lfo2KeyTrigger => {
                Choices::OFF_ON
            }
            Self::FilterType => Named(&[
                words::OFF,
                words::LOW_PASS,
                words::BAND_PASS,
                words::HIGH_PASS,
                words::PEAKING,
                words::LOW_PASS_2,
                words::LOW_PASS_3,
            ]),
            Self::Lfo1Wave | Self::Lfo2Wave => Named(&LFO_WAVES),
            Self::FollowsModulation => Choices::Switch(&["Ignores", "Follows"]),
            Self::Lfo1FadeMode | Self::Lfo2FadeMode => Named(&[
                "In on note",
                "Out on note",
                "In on release",
                "Out on release",
            ]),
            Self::StepType => Named(&["Jumps", "Slopes"]),
            Self::VelocityControl => Named(&[words::OFF, words::ON, words::RANDOM, "Cycle"]),
            // Roland's depths, 1–3: no names that would add a meaning.
            Self::StretchTune => Named(&[words::OFF, "1", "2", "3"]),
            Self::EnvMode => Named(&[words::DIES_AWAY, words::SUSTAINS]),
            Self::LegatoRetrigger => Choices::OFF_ON,
            Self::PortamentoMode => Named(&[words::ALWAYS, words::LEGATO]),
            Self::PortamentoType => Named(&[words::RATE, words::TIME]),
            Self::PortamentoStart => Named(&[words::PITCH, words::NOTE]),
            Self::WaveGain => Named(&["−6 dB", "0 dB", "+6 dB", "+12 dB"]),
            Self::CutoffVelocityCurve | Self::FilterEnvVelocityCurve | Self::AmpVelocityCurve => {
                Named(&["Fixed", "1", "2", "3", "4", "5", "6", "7"])
            }
            Self::BiasDirection => Named(&["Below", "Above", "Both sides", "All keys"]),
            Self::DelayMode => Named(&[words::NORMAL, "Hold", "On release", "Release decay"]),
            Self::Lfo1Offset | Self::Lfo2Offset => Named(&["−100", "−50", "0", "+50", "+100"]),
            Self::Booster12 | Self::Booster34 => Named(&["0 dB", "+6 dB", "+12 dB", "+18 dB"]),
            Self::Structure12 | Self::Structure34 => Choices::Listed(STRUCTURES.len(), |n| {
                (i16::try_from(n).unwrap_or_default(), STRUCTURES[n].0)
            }),
            target if target.target().is_some() => Choices::Listed(OFFERED_TARGETS.len(), |n| {
                let target = OFFERED_TARGETS[n];
                (target, MOD_TARGETS[target.unsigned_abs() as usize])
            }),
            Self::Level
            | Self::Pan
            | Self::Coarse
            | Self::Fine
            | Self::Cutoff
            | Self::Resonance
            | Self::FilterDepth
            | Self::FilterAttack
            | Self::FilterDecay
            | Self::FilterSustain
            | Self::FilterRelease
            | Self::AmpAttack
            | Self::AmpDecay
            | Self::AmpSustain
            | Self::AmpRelease
            | Self::PitchDepth
            | Self::PitchAttack
            | Self::PitchDecay
            | Self::Lfo1Rate
            | Self::Lfo1Delay
            | Self::Lfo1Pitch
            | Self::Lfo1Filter
            | Self::Lfo1Amp
            | Self::Lfo1Pan
            | Self::Lfo2Rate
            | Self::Lfo2Delay
            | Self::Lfo2Pitch
            | Self::Lfo2Filter
            | Self::Lfo2Amp
            | Self::Lfo2Pan
            | Self::KeyLow
            | Self::KeyHigh
            | Self::VelocityLow
            | Self::VelocityHigh
            | Self::KeyFadeLow
            | Self::KeyFadeHigh
            | Self::VelocityFadeLow
            | Self::VelocityFadeHigh
            | Self::CutoffKeyfollow
            | Self::CutoffVelocity
            | Self::ResonanceVelocity
            | Self::AmpVelocity
            | Self::ModTarget1
            | Self::ModAmount1
            | Self::ModTarget2
            | Self::ModAmount2
            | Self::ModTarget3
            | Self::ModAmount3
            | Self::ModTarget4
            | Self::ModAmount4
            | Self::RandomPitch
            | Self::FxmColor
            | Self::FxmDepth
            | Self::Lfo1FadeTime
            | Self::Lfo2FadeTime
            | Self::Step1
            | Self::Step2
            | Self::Step3
            | Self::Step4
            | Self::Step5
            | Self::Step6
            | Self::Step7
            | Self::Step8
            | Self::Step9
            | Self::Step10
            | Self::Step11
            | Self::Step12
            | Self::Step13
            | Self::Step14
            | Self::Step15
            | Self::Step16
            | Self::AnalogFeel
            | Self::PitchTime3
            | Self::PitchLevel2
            | Self::FilterTime3
            | Self::FilterLevel0
            | Self::FilterLevel1
            | Self::FilterLevel2
            | Self::FilterLevel4
            | Self::AmpTime3
            | Self::AmpLevel1
            | Self::AmpLevel2
            | Self::PitchKeyfollow
            | Self::PitchLevel0
            | Self::PitchLevel1
            | Self::PitchLevel3
            | Self::PitchLevel4
            | Self::PitchRelease
            | Self::PitchVelocity
            | Self::PitchTimeKeyfollow
            | Self::FilterEnvVelocity
            | Self::FilterAttackVelocity
            | Self::FilterTimeKeyfollow
            | Self::AmpAttackVelocity
            | Self::AmpTimeKeyfollow
            | Self::PanKeyfollow
            | Self::RandomPan
            | Self::AlternatePan
            | Self::BiasLevel
            | Self::BiasPosition
            | Self::DelayTime
            | Self::Lfo1RateDetune
            | Self::Lfo1DelayKeyfollow
            | Self::Lfo2RateDetune
            | Self::Lfo2DelayKeyfollow
            | Self::DryLevel
            | Self::ChorusLevel
            | Self::ReverbLevel => Choices::None,
        }
    }

    /// A value in words, short, for a summary: a structure without its
    /// number (`Ring + dry, stacked`), an LFO target without its LFO
    /// (`Vibrato`); anything else as [`Self::text`].
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "a short form, where one is needed: none for the rest"
    )]
    pub fn short_text(self, value: i16) -> String {
        let structure = || entry(&STRUCTURES, value).map(|&(_, short)| short);
        let target = || match value {
            9 => Some(words::VIBRATO),
            11 => Some(words::WAH),
            13 => Some(words::TREMOLO),
            15 => Some("Auto-pan"),
            _ => None,
        };
        let short = match self {
            Self::Structure12 | Self::Structure34 => structure(),
            _ if self.target().is_some() => target(),
            _ => None,
        };
        short.map_or_else(|| self.text(value), Into::into)
    }

    /// A value in words: `C`, `L20`, `+7`, `Low pass`, `1/8 note`.
    #[must_use]
    pub fn text(self, value: i16) -> String {
        if let Some(name) = self.choices().name(value) {
            return name.into();
        }
        match (self, value) {
            (Self::KeyLow | Self::KeyHigh, v) => {
                go_keys::note_name(u8::try_from(v).unwrap_or_default())
            }
            (
                Self::KeyFadeLow
                | Self::KeyFadeHigh
                | Self::VelocityFadeLow
                | Self::VelocityFadeHigh,
                0,
            ) => words::OFF.into(),
            (Self::Pan, v) => codec::pan(v),
            (Self::AlternatePan, v) => codec::pan_offset(v),
            // Past its own, a note value of the tempo.
            (Self::Lfo1Rate | Self::Lfo2Rate | Self::DelayTime, v) if v > LAST_OWN_TIME => {
                entry(&crate::mfx::NOTES, v - LAST_OWN_TIME - 1)
                    .map_or_else(|| v.to_string(), |&note| note.into())
            }
            (control, v) if control.target().is_some() => {
                entry(&MOD_TARGETS, v).map_or_else(|| v.to_string(), |&name| name.into())
            }
            (Self::RandomPitch, v) => random_pitch(v),
            (Self::FxmColor, v) => (v + 1).to_string(),
            // In tens: 10 is an octave's worth per octave.
            (control, v) if control.in_tens() && v > 0 => format!("+{}", v * 10),
            (control, v) if control.in_tens() && v < 0 => format!("−{}", -v * 10),
            (Self::BiasPosition, v) => go_keys::note_name(u8::try_from(v).unwrap_or_default()),
            (_, v) => codec::number(v, self.spec().1 == Encoding::Signed),
        }
    }

    /// Its bytes' places for layer `layer` and modulation route `route`.
    pub fn places(self, layer: u8, route: u8) -> impl Iterator<Item = Place> {
        let ((block, index), encoding) = self.place(layer, route);
        let size = if self.is_switches() {
            ROUTE_TARGETS
        } else {
            encoding.size()
        };
        (index..index + size).map(move |index| (block, index))
    }

    /// Whether layer `layer`'s setting changes the sound, with the sound's
    /// other settings as they are (the Parameter Guide, pp. 6–11): the
    /// booster only for structures 3 and 4; a filter's settings while it's
    /// on, and its resonance but for Low pass 2 and 3; FXM's colour and
    /// depth with FXM on; an LFO's rate but for Chaos, and its detune but
    /// for note values; the step LFO's pattern while an LFO plays it; the
    /// bias's key and direction with a bias; the first layer of a pair's
    /// pan and pan moves only while the pair is apart (else the second's count);
    /// velocity ranges with Velocity layers On.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "shown for the settings as they are: every other always"
    )]
    pub fn applies(self, layer: u8, byte: impl Fn(Place) -> u8) -> bool {
        let value = |control: Self| control.value(layer, &byte);
        let boosts = |structure: Self| matches!(value(structure), 2 | 3);
        let rated = |wave: Self| value(wave) != CHAOS_WAVE;
        let pair = if layer < 2 {
            Self::Structure12
        } else {
            Self::Structure34
        };
        match self {
            Self::Booster12 => boosts(Self::Structure12),
            Self::Booster34 => boosts(Self::Structure34),
            Self::Resonance | Self::ResonanceVelocity => {
                !matches!(value(Self::FilterType), 0 | 5 | 6)
            }
            Self::Cutoff
            | Self::CutoffKeyfollow
            | Self::CutoffVelocity
            | Self::CutoffVelocityCurve
            | Self::FilterDepth
            | Self::FilterAttack
            | Self::FilterDecay
            | Self::FilterSustain
            | Self::FilterRelease
            | Self::FilterTime3
            | Self::FilterLevel0
            | Self::FilterLevel1
            | Self::FilterLevel2
            | Self::FilterLevel4
            | Self::FilterEnvVelocity
            | Self::FilterEnvVelocityCurve
            | Self::FilterAttackVelocity
            | Self::FilterTimeKeyfollow
            | Self::Lfo1Filter
            | Self::Lfo2Filter => value(Self::FilterType) != 0,
            Self::FxmColor | Self::FxmDepth => value(Self::FxmSwitch) == 1,
            Self::Lfo1Rate => rated(Self::Lfo1Wave),
            Self::Lfo2Rate => rated(Self::Lfo2Wave),
            Self::Lfo1RateDetune => rated(Self::Lfo1Wave) && value(Self::Lfo1Rate) <= 127,
            Self::Lfo2RateDetune => rated(Self::Lfo2Wave) && value(Self::Lfo2Rate) <= 127,
            step if step == Self::StepType || step.is_step() => [Self::Lfo1Wave, Self::Lfo2Wave]
                .into_iter()
                .any(|wave| value(wave) == STEP_WAVE),
            Self::BiasPosition | Self::BiasDirection => value(Self::BiasLevel) != 0,
            Self::Pan
            | Self::PanKeyfollow
            | Self::RandomPan
            | Self::AlternatePan
            | Self::Lfo1Pan
            | Self::Lfo2Pan => layer % 2 == 1 || value(pair) == 0,
            Self::VelocityLow
            | Self::VelocityHigh
            | Self::VelocityFadeLow
            | Self::VelocityFadeHigh => value(Self::VelocityControl) == 1,
            _ => true,
        }
    }

    /// Where a setting of the sound's common settings is (the same for
    /// every layer).
    pub(crate) const fn common_place(self) -> Place {
        self.place(0, 0).0
    }

    /// Its value for layer `layer`, from the sound's bytes.
    #[must_use]
    pub fn value(self, layer: u8, byte: impl Fn(Place) -> u8) -> i16 {
        let route = if self.is_modulation() {
            modulation_route(&byte).unwrap_or_default()
        } else {
            0
        };
        if self.is_switches() {
            return i16::from(self.places(layer, route).any(|place| byte(place) != 0));
        }
        let ((block, index), encoding) = self.place(layer, route);
        encoding.decode(|offset| byte((block, index + offset)))
    }

    /// The bytes that write `value` for layer `layer`, by place: for any
    /// setting but the red pad's ([`Self::is_modulation`]), whose place
    /// depends on the sound ([`Self::bytes_in`]).
    #[must_use]
    pub fn bytes(self, layer: u8, value: i16) -> Vec<(Place, u8)> {
        self.bytes_at(layer, 0, value)
    }

    /// The bytes that write `value` for layer `layer`, given the sound's
    /// bytes: for the red pad's settings, at its route, nothing if the
    /// sound has none, and a route that was off given CC 1 as its source.
    #[must_use]
    pub fn bytes_in(self, layer: u8, value: i16, sound: impl Fn(Place) -> u8) -> Vec<(Place, u8)> {
        if !self.is_modulation() {
            return self.bytes(layer, value);
        }
        let Some(route) = modulation_route(&sound) else {
            return Vec::new();
        };
        let mut bytes = self.bytes_at(layer, route, value);
        let source = route_source(route);
        if bytes.iter().any(|&((block, _), _)| block == COMMON) && sound(source) == 0 {
            bytes.push((source, CC1_SOURCE));
        }
        bytes
    }

    /// The bytes that write `value` for layer `layer` at route `route`;
    /// none if its encoding can't write it.
    fn bytes_at(self, layer: u8, route: u8, value: i16) -> Vec<(Place, u8)> {
        let (low, high) = self.range();
        let value = value.clamp(low, high);
        let ((block, index), encoding) = self.place(layer, route);
        let Some(bytes) = encoding.encode(value) else {
            return Vec::new();
        };
        let bytes = bytes.into_iter().map(U7::get);
        if self.is_switches() {
            return self.places(layer, route).zip(bytes.cycle()).collect();
        }
        (index..)
            .zip(bytes)
            .map(|(index, byte)| ((block, index), byte))
            .collect()
    }
}

/// The entry of `table` at `value`, if it's in range.
fn entry<T>(table: &[T], value: i16) -> Option<&T> {
    usize::try_from(value)
        .ok()
        .and_then(|index| table.get(index))
}

/// Whether `place` is one of layer `layer`'s own settings: its, and not
/// which routes of the red pad it follows (the Modulation block's). What a layer's
/// Reset puts back, and its changed mark.
#[must_use]
pub fn is_own_setting(layer: u8, place: Place) -> bool {
    owns(layer, place) && !in_modulation(place)
}

/// Whether `place` belongs to layer `layer`: its tone, or its row of the
/// mix table (switch and ranges). The common settings belong to none.
#[must_use]
pub fn owns(layer: u8, (block, index): Place) -> bool {
    let row = 5 + 9 * layer;
    block == layer + 1 || (block == 0 && (row..row + 9).contains(&index))
}

#[cfg(test)]
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "a test picks out the cases it checks"
)]
mod tests {
    use super::*;

    /// Every layer setting's place (layers 1 and 4, routes 1 and 6), how
    /// it's written, its range and its choices: one snapshot, so a table
    /// rewritten keeps every row.
    #[test]
    fn every_layer_setting_as_snapshotted() {
        use core::fmt::Write as _;
        use strum::IntoEnumIterator as _;
        let mut out = String::new();
        for control in LayerControl::iter() {
            let places: Vec<Place> = [(0, 0), (3, 5)]
                .into_iter()
                .flat_map(|(layer, route)| control.places(layer, route))
                .collect();
            let choices: Vec<(i16, &str)> = control.choices().iter().collect();
            writeln!(
                out,
                "{control:?} {places:?} {:?} {:?} {choices:?}",
                control.spec().1,
                control.range()
            )
            .unwrap();
        }
        insta::assert_snapshot!(out);
    }
    use crate::roland::{self, implementation};

    #[test]
    fn a_layer_owns_its_tone_and_its_row_of_the_mix_table_only() {
        // Row n of the mix table is 9 bytes from 05 + 9n (Roland's Patch
        // TMT); tone n is block n + 1.
        assert!(owns(0, (1, 0x30)));
        assert!(!owns(0, (2, 0x30)));
        assert!(owns(1, (2, 0x30)));
        assert!(owns(0, (0, 0x05)) && owns(0, (0, 0x0D)));
        assert!(!owns(0, (0, 0x0E)) && owns(1, (0, 0x0E)));
        assert!(!owns(0, (0, 0x04)));
        // Another layer's tone at the same index as a row isn't this one's.
        assert!(!owns(0, (3, 0x06)));
    }

    #[test]
    fn a_layer_setting_is_shown_only_where_the_others_give_it_a_use() {
        // Each rule as its doc gives it, both ways: (setting, layer, the
        // others as set on that layer, whether it's shown); every other
        // byte 0.
        use LayerControl::*;
        type Rule<'a> = (LayerControl, u8, &'a [(LayerControl, i16)], bool);
        let shown = |control: LayerControl, layer: u8, set: &[(LayerControl, i16)]| {
            let bytes: alloc::collections::BTreeMap<Place, u8> = set
                .iter()
                .flat_map(|&(other, value)| other.bytes(layer, value))
                .collect();
            control.applies(layer, |place| {
                bytes.get(&place).copied().unwrap_or_default()
            })
        };
        let rules: &[Rule] = &[
            (Booster12, 0, &[(Structure12, 2)], true),
            (Booster12, 0, &[(Structure12, 1)], false),
            (Booster34, 2, &[(Structure34, 3)], true),
            (Booster34, 2, &[(Structure34, 1)], false),
            (Booster34, 2, &[(Structure12, 2)], false),
            (Resonance, 0, &[(FilterType, 1)], true),
            (Resonance, 0, &[(FilterType, 5)], false),
            (Resonance, 0, &[(FilterType, 6)], false),
            (Cutoff, 0, &[(FilterType, 0)], false),
            (Cutoff, 0, &[(FilterType, 5)], true),
            (FxmDepth, 0, &[(FxmSwitch, 1)], true),
            (FxmDepth, 0, &[(FxmSwitch, 0)], false),
            (Lfo1Rate, 0, &[(Lfo1Wave, CHAOS_WAVE)], false),
            (Lfo1Rate, 0, &[(Lfo2Wave, CHAOS_WAVE)], true),
            (Lfo2Rate, 0, &[(Lfo2Wave, CHAOS_WAVE)], false),
            (Lfo2Rate, 0, &[(Lfo1Wave, CHAOS_WAVE)], true),
            (Lfo1RateDetune, 0, &[(Lfo1Rate, 127)], true),
            (Lfo1RateDetune, 0, &[(Lfo1Rate, 128)], false),
            (Lfo1RateDetune, 0, &[(Lfo1Wave, CHAOS_WAVE)], false),
            (Lfo2RateDetune, 0, &[(Lfo2Rate, 127)], true),
            (Lfo2RateDetune, 0, &[(Lfo2Rate, 128)], false),
            (Lfo2RateDetune, 0, &[(Lfo2Wave, CHAOS_WAVE)], false),
            (StepType, 0, &[(Lfo1Wave, STEP_WAVE)], true),
            (StepType, 0, &[(Lfo2Wave, STEP_WAVE)], true),
            (StepType, 0, &[], false),
            (Step1, 0, &[(Lfo2Wave, STEP_WAVE)], true),
            (Step1, 0, &[], false),
            (BiasPosition, 0, &[(BiasLevel, 10)], true),
            (BiasDirection, 0, &[(BiasLevel, 0)], false),
            (BiasDirection, 0, &[(BiasLevel, 10)], true),
            // The first of a pair's pan only while the pair is apart.
            (Pan, 0, &[(Structure12, 0)], true),
            (Pan, 0, &[(Structure12, 2)], false),
            (Pan, 1, &[(Structure12, 2)], true),
            (Pan, 2, &[(Structure34, 2)], false),
            (Pan, 2, &[(Structure12, 2)], true),
            (VelocityLow, 0, &[(VelocityControl, 1)], true),
            (VelocityLow, 0, &[(VelocityControl, 0)], false),
            (Level, 0, &[(FilterType, 0), (Structure12, 2)], true),
        ];
        for &(control, layer, set, expected) in rules {
            assert_eq!(
                shown(control, layer, set),
                expected,
                "{control:?} on layer {layer} with {set:?}"
            );
        }
    }

    #[test]
    fn a_rate_or_time_in_note_values_reads_as_an_effect_s() {
        for control in [
            LayerControl::Lfo1Rate,
            LayerControl::Lfo2Rate,
            LayerControl::DelayTime,
        ] {
            for (index, note) in (LAST_OWN_TIME + 1..).zip(crate::mfx::NOTES) {
                assert_eq!(control.text(index), note, "{control:?} at {index}");
            }
        }
    }

    #[test]
    fn each_setting_is_written_where_roland_s_midi_implementation_names_it() {
        // Checked against Roland's own table, not the app's: a setting's
        // byte moved writes another setting, and the tests that go through
        // the app's table would agree with it. On every layer and route.
        for control in LayerControl::iter() {
            for layer in 0..4 {
                for route in 0..ROUTE_COUNT {
                    let ((block, index), _) = control.place(layer, route);
                    let name = roland::layer(control);
                    let (layer_n, route_n) = (layer + 1, route + 1);
                    let (section, expected) = match control.spec().0 {
                        At::Mix(_) => ("Patch TMT (Tone Mix Table)", name.into()),
                        At::Row(_) => (
                            "Patch TMT (Tone Mix Table)",
                            name.replacen("TMT ", &alloc::format!("TMT{layer_n} "), 1),
                        ),
                        At::Tone(_) => ("Patch Tone", name.into()),
                        At::Common(_) => ("Patch Common", name.into()),
                        At::Target(n) => (
                            "Patch Common",
                            alloc::format!("Matrix Control {route_n} Destination {}", n + 1),
                        ),
                        At::Amount(n) => (
                            "Patch Common",
                            alloc::format!("Matrix Control {route_n} Sens {}", n + 1),
                        ),
                        At::Switches => (
                            "Patch Tone",
                            alloc::format!("Tone Control {route_n} Switch 1"),
                        ),
                    };
                    let block_expected = match section {
                        "Patch Tone" => layer + 1,
                        "Patch Common" => COMMON,
                        _ => 0,
                    };
                    assert_eq!(block, block_expected, "{control:?}: {section}'s block");
                    assert_eq!(
                        implementation::name(section, index),
                        Some(expected.as_str()),
                        "{control:?}, layer {layer_n}, route {route_n}: at {index:#04X}"
                    );
                }
            }
        }
        // The wave, written apart from the settings: four 4-bit bytes each
        // but the group type.
        let names = [
            "Wave Group Type",
            "Wave Group ID",
            "Wave Number L (Mono)",
            "Wave Number R",
        ];
        for layer in 0..4 {
            let places: Vec<Place> = wave_places(layer).collect();
            let firsts = [places[0], places[1], places[5], places[9]];
            assert_eq!(
                places.len(),
                13,
                "layer {layer}: the group type and three of four"
            );
            for ((block, index), name) in firsts.into_iter().zip(names) {
                assert_eq!(block, layer + 1);
                assert_eq!(implementation::name("Patch Tone", index), Some(name));
            }
        }
    }

    #[test]
    fn each_setting_s_range_is_one_its_encoding_can_write() {
        // Else a value in range would be refused, or (before) written as a
        // byte with its top bit set: a status byte, the message cut short.
        for control in LayerControl::iter() {
            let (low, high) = control.range();
            let (span_low, span_high) = control.spec().1.span();
            assert!(
                span_low <= low && high <= span_high,
                "{control:?}: {low}–{high}, written {span_low}–{span_high}"
            );
        }
    }

    #[test]
    fn reads_and_writes_settings() {
        let mut tone = [0u8; TONE_SIZE];
        tone[0x49] = 40; // cutoff
        tone[0x04] = 44; // pan
        tone[0x01] = 71; // coarse +7
        tone[0x6E] = 0x08; // LFO 1 rate 0x8C = 140
        tone[0x6F] = 0x0C;
        let byte = |(block, index): Place| {
            assert_eq!(block, 2, "layer 1 is tone 2");
            tone[usize::from(index)]
        };
        assert_eq!(LayerControl::Cutoff.value(1, byte), 40);
        assert_eq!(
            LayerControl::Pan.text(LayerControl::Pan.value(1, byte)),
            "L20"
        );
        assert_eq!(LayerControl::Coarse.value(1, byte), 7);
        assert_eq!(LayerControl::Lfo1Rate.value(1, byte), 140);
        assert_eq!(LayerControl::Lfo1Rate.text(140), "1/4");
        assert_eq!(LayerControl::DelayTime.text(149), "2/1");
        assert_eq!(LayerControl::AlternatePan.text(-20), "L20");

        assert_eq!(LayerControl::Cutoff.bytes(0, 110), [((1, 0x49), 110)]);
        assert_eq!(LayerControl::FilterDepth.bytes(3, -10), [((4, 0x4F), 54)]);
        assert_eq!(LayerControl::Switch.bytes(2, 0), [((0, 23), 0)]);
        assert_eq!(
            LayerControl::Lfo2Rate.bytes(0, 100),
            [((1, 0x7C), 6), ((1, 0x7D), 4)]
        );
        assert_eq!(LayerControl::Lfo2Pan.bytes(0, 0), [((1, 133 + 3), 64)]);
    }

    #[test]
    fn reads_and_writes_the_wave() {
        // "Cmp'd Fng Bs", tone 1: group 1, wave 291 (0x123).
        let mut tone = [0u8; TONE_SIZE];
        tone[0x28..0x34].copy_from_slice(&[0, 0, 0, 1, 0, 1, 2, 3, 0, 0, 0, 0]);
        assert_eq!(wave(0, |(_, i)| tone[usize::from(i)]), (1, 291));
        let bytes = wave_bytes(0, 1, 1, 2);
        assert_eq!(bytes[0], ((1, 0x27), 0));
        assert_eq!(
            bytes[1..].iter().map(|&(_, b)| b).collect::<Vec<_>>(),
            [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 2]
        );
    }

    #[test]
    fn draws_an_envelope() {
        let mut tone = [0u8; TONE_SIZE];
        // Amp: attack 0, decay 127, then down to sustain 0, release 127.
        tone[0x67] = 127;
        tone[0x69] = 127;
        tone[0x6A] = 127;
        let points = envelope(0, true, |(_, i)| tone[usize::from(i)]);
        assert_eq!(
            points,
            [(0, 0), (0, 1000), (200, 0), (200, 0), (800, 0), (1000, 0)]
        );
    }

    #[test]
    fn every_setting_is_in_one_group() {
        // The Part tab's sound settings, with the Layers tab's.
        let part =
            crate::part::Control::part_controls().filter_map(|control| match control.target() {
                crate::part::Target::Sound(setting) => Some(setting),
                _ => None,
            });
        let mut all: Vec<LayerControl> = Section::iter()
            .flat_map(Section::groups)
            .flat_map(|(_, controls)| controls.iter().copied())
            .chain(part)
            .collect();
        let count = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), count);
        assert_eq!(
            count,
            LayerControl::iter().count() - 2,
            "every setting but the switches: the layer's, and whether it follows the red pad"
        );
    }

    #[test]
    fn key_follow_and_velocity_are_written_to_the_tone() {
        // In tens: +100 is byte 74, −200 byte 44.
        assert_eq!(
            LayerControl::CutoffKeyfollow.bytes(0, 10),
            [((1, 0x4A), 74)]
        );
        assert_eq!(
            LayerControl::CutoffKeyfollow.bytes(1, -20),
            [((2, 0x4A), 44)]
        );
        assert_eq!(LayerControl::CutoffKeyfollow.text(10), "+100");
        assert_eq!(LayerControl::CutoffKeyfollow.text(-20), "−200");
        assert_eq!(LayerControl::CutoffVelocity.bytes(0, 30), [((1, 0x4C), 94)]);
        assert_eq!(
            LayerControl::ResonanceVelocity.bytes(0, -5),
            [((1, 0x4E), 59)]
        );
        assert_eq!(LayerControl::AmpVelocity.bytes(3, 20), [((4, 0x62), 84)]);
    }

    #[test]
    fn the_sound_modelling_settings_are_where_roland_puts_them() {
        let bytes = |control: LayerControl, value| control.bytes(1, value);
        assert_eq!(bytes(LayerControl::RandomPitch, 13), [((2, 0x03), 13)]);
        assert_eq!(LayerControl::RandomPitch.text(13), "±40¢");
        assert_eq!(LayerControl::RandomPitch.text(0), "Off");
        assert_eq!(bytes(LayerControl::FxmSwitch, 1), [((2, 0x35), 1)]);
        assert_eq!(bytes(LayerControl::FxmColor, 2), [((2, 0x36), 2)]);
        assert_eq!(LayerControl::FxmColor.text(2), "3");
        assert_eq!(bytes(LayerControl::FxmDepth, 12), [((2, 0x37), 12)]);
        assert_eq!(bytes(LayerControl::Lfo1FadeTime, 110), [((2, 0x75), 110)]);
        assert_eq!(bytes(LayerControl::Lfo2FadeMode, 2), [((2, 128 + 2), 2)]);
        assert_eq!(bytes(LayerControl::StepType, 1), [((2, 128 + 9), 1)]);
        assert_eq!(bytes(LayerControl::Step1, -36), [((2, 128 + 0x0A), 28)]);
        assert_eq!(bytes(LayerControl::Step16, 36), [((2, 128 + 0x19), 100)]);
        assert_eq!(
            bytes(LayerControl::AnalogFeel, 127),
            [((COMMON, 0x15), 127)]
        );
        assert_eq!(bytes(LayerControl::Booster34, 3), [((0, 0x03), 3)]);
        assert!(
            !in_modulation((COMMON, 0x15)),
            "analog feel is the Layers tab's"
        );
        assert!(in_modulation((COMMON, 0x2B)));
    }

    #[test]
    fn the_rest_of_a_tone_is_where_roland_puts_it() {
        let bytes = |control: LayerControl, value| control.bytes(0, value);
        assert_eq!(bytes(LayerControl::WaveGain, 3), [((1, 0x34), 3)]);
        assert_eq!(LayerControl::WaveGain.text(3), "+12 dB");
        // Key follows in tens: 0 is byte 64, +100 is 74.
        assert_eq!(bytes(LayerControl::PitchKeyfollow, 0), [((1, 0x39), 64)]);
        assert_eq!(bytes(LayerControl::PanKeyfollow, 10), [((1, 0x05), 74)]);
        assert_eq!(LayerControl::AmpTimeKeyfollow.text(-5), "−50");
        assert_eq!(bytes(LayerControl::PitchLevel4, -10), [((1, 0x47), 54)]);
        assert_eq!(bytes(LayerControl::PitchRelease, 40), [((1, 0x42), 40)]);
        assert_eq!(
            bytes(LayerControl::FilterEnvVelocity, 20),
            [((1, 0x51), 84)]
        );
        assert_eq!(LayerControl::CutoffVelocityCurve.text(0), "Fixed");
        assert_eq!(bytes(LayerControl::AlternatePan, 63), [((1, 0x07), 127)]);
        assert_eq!(bytes(LayerControl::BiasPosition, 60), [((1, 0x5F), 60)]);
        assert_eq!(LayerControl::BiasPosition.text(60), "C4");
        assert_eq!(bytes(LayerControl::DelayMode, 1), [((1, 0x09), 1)]);
        // The delay time is two 4-bit bytes.
        assert_eq!(
            bytes(LayerControl::DelayTime, 0x50),
            [((1, 0x0A), 5), ((1, 0x0B), 0)]
        );
        assert_eq!(bytes(LayerControl::Lfo1KeyTrigger, 1), [((1, 0x76), 1)]);
        assert_eq!(bytes(LayerControl::Lfo2Offset, 4), [((1, 0x7E), 4)]);
        assert_eq!(bytes(LayerControl::Lfo2KeyTrigger, 1), [((1, 128 + 4), 1)]);
        assert_eq!(LayerControl::ModTarget1.text(30), "Not on GO:KEYS");
    }

    #[test]
    fn whole_envelopes_and_glide_are_where_roland_puts_them() {
        let bytes = |control: LayerControl, value| control.bytes(0, value);
        // Time 3 and Level 2 of each envelope, the filter's other levels.
        assert_eq!(bytes(LayerControl::PitchTime3, 30), [((1, 0x41), 30)]);
        assert_eq!(bytes(LayerControl::PitchLevel2, -10), [((1, 0x45), 54)]);
        assert_eq!(bytes(LayerControl::FilterTime3, 30), [((1, 0x57), 30)]);
        assert_eq!(bytes(LayerControl::FilterLevel0, 5), [((1, 0x59), 5)]);
        assert_eq!(bytes(LayerControl::FilterLevel4, 0), [((1, 0x5D), 0)]);
        assert_eq!(bytes(LayerControl::AmpTime3, 30), [((1, 0x68), 30)]);
        assert_eq!(bytes(LayerControl::AmpLevel1, 127), [((1, 0x6A), 127)]);
        assert_eq!(bytes(LayerControl::AmpLevel2, 90), [((1, 0x6B), 90)]);
        assert_eq!(LayerControl::AmpTime3.label(), "Decay 2");
        assert_eq!(LayerControl::FilterLevel2.label(), "Break");
        assert_eq!(bytes(LayerControl::EnvMode, 0), [((1, 0x08), 0)]);
        assert_eq!(LayerControl::EnvMode.text(0), "Dies away");
        // The sound's: legato retrigger and how it glides.
        assert_eq!(
            bytes(LayerControl::LegatoRetrigger, 0),
            [((COMMON, 0x18), 0)]
        );
        assert_eq!(
            bytes(LayerControl::PortamentoMode, 1),
            [((COMMON, 0x1A), 1)]
        );
        assert_eq!(
            bytes(LayerControl::PortamentoType, 1),
            [((COMMON, 0x1B), 1)]
        );
        assert_eq!(
            bytes(LayerControl::PortamentoStart, 1),
            [((COMMON, 0x1C), 1)]
        );
        assert!(LayerControl::PortamentoMode.is_whole_sound());
        assert!(!in_modulation((COMMON, 0x18)), "not the red pad's");
        assert_eq!(bytes(LayerControl::StretchTune, 2), [((COMMON, 0x14), 2)]);
        assert_eq!(LayerControl::StretchTune.text(0), "Off");
        assert!(LayerControl::StretchTune.is_whole_sound());
    }

    /// A sound's common settings with these 4 route sources.
    fn routes(sources: [u8; 4]) -> [u8; COMMON_SIZE] {
        let mut common = [0u8; COMMON_SIZE];
        for (route, source) in sources.into_iter().enumerate() {
            common[0x2B + 9 * route] = source;
        }
        common
    }

    #[test]
    fn the_modulation_route_is_the_pad_s_or_cc_1_s_or_a_free_one() {
        let route = |sources| {
            let common = routes(sources);
            modulation_route(|(_, i): Place| common[usize::from(i)])
        };
        assert_eq!(route([99, 1, 98, 0]), Some(2), "the pad's first");
        assert_eq!(route([99, 0, 1, 101]), Some(2), "then CC 1");
        assert_eq!(route([99, 100, 0, 0]), Some(2), "then the first off");
        assert_eq!(route([99, 100, 101, 103]), None);
    }

    #[test]
    fn the_step_wave_is_step() {
        assert_eq!(LayerControl::Lfo1Wave.text(STEP_WAVE), "Step");
    }

    #[test]
    fn modulation_settings_are_written_to_its_route() {
        // Route 2 is the pad's.
        let common = routes([99, 98, 100, 101]);
        let sound = |(block, i): Place| match block {
            COMMON => common[usize::from(i)],
            _ => 0,
        };
        // Its second target, then its amount: 2B + 9 + 1 + 2, and after.
        assert_eq!(
            LayerControl::ModTarget2.bytes_in(0, 2, sound),
            [((COMMON, 0x37), 2)]
        );
        assert_eq!(
            LayerControl::ModAmount2.bytes_in(0, 40, sound),
            [((COMMON, 0x38), 104)]
        );
        // Layer 3 follows it: its 4 switches for route 2.
        assert_eq!(
            LayerControl::FollowsModulation.bytes_in(2, 1, sound),
            (0x1B..0x1F).map(|i| ((3, i), 1)).collect::<Vec<_>>()
        );
        assert_eq!(LayerControl::ModTarget1.text(9), "Vibrato (LFO 1)");
        assert_eq!(LayerControl::ModTarget1.text(25), "Amp attack");

        // A free route is given CC 1 as its source.
        let common = routes([99, 100, 0, 0]);
        let sound = |(block, i): Place| match block {
            COMMON => common[usize::from(i)],
            _ => 0,
        };
        assert_eq!(
            LayerControl::ModTarget1.bytes_in(0, 2, sound),
            [((COMMON, 0x2B + 18 + 1), 2), ((COMMON, 0x2B + 18), 1)]
        );

        // None free: nothing.
        let common = routes([99, 100, 101, 103]);
        let sound = |(block, i): Place| match block {
            COMMON => common[usize::from(i)],
            _ => 0,
        };
        assert_eq!(LayerControl::ModTarget1.bytes_in(0, 2, sound), []);
    }

    #[test]
    fn route_sources_are_named_and_unknown_ones_said_so() {
        assert_eq!(source_name(102), "Velocity");
        assert_eq!(source_name(109), "Amp envelope");
        assert_eq!(source_name(120), "Source 120");
        assert!(source_sent(64), "a pedal's controller");
        assert!(!source_sent(97), "aftertouch: the keys don't send it");
    }
}
