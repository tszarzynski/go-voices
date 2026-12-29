#![deny(clippy::wildcard_enum_match_arm)]
//! The multi-effects (MFX) the app offers.
//!
//! Each type's settings, where each sits among the effect's 32
//! parameters, and how its value is written.
//!
//! The order of each type's settings is the JUNO-DS Parameter Guide's
//! (pp. 40–57). Two things it doesn't show, from reading a GO:KEYS and
//! from Roland's INTEGRA-7 Editor maps (through sigma/integral's
//! `mfx_params.rs`, MIT), whose shared types are laid out the same:
//! - a rate or time that can be a note value takes three parameters: a
//!   switch (0 its own value, 1 the note), its own value, the note;
//! - ±15 dB gains are written 0–30, rates in 0.05 Hz steps from 1, and a
//!   few settings index a table (cutoff frequencies, pre-delays).
//!
//! Checked on a GO:KEYS: every type's layout against the factory sounds'
//! own (`tools/probes/mfx.py scan`), the first twelve also by ear. The
//! seven added after them (Equalizer to 3-tap delay) take their layouts
//! from the same INTEGRA-7 maps, matched by name: its numbers differ; 3D
//! delay, which they lack, and the six after it, from the Parameter
//! Guide's lists.

use crate::words;
use alloc::{format, string::String, vec::Vec};
use facet::Facet;
use serde::{Deserialize, Serialize};

use crate::codec;

/// How many parameters an effect has.
pub const PARAMETERS: usize = 32;

/// One of an effect's 32 parameters, by Roland's number from 0.
///
/// MFX Parameter 1 is 0. It's how a setting of a type is known
/// everywhere, on the keyboard and in what's kept, never by its place in
/// the type's list.
#[derive(
    Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub struct Slot(pub u8);

impl Slot {
    /// Its place among an effect's [`PARAMETERS`].
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// One kind of effect.
#[derive(Debug)]
pub struct EffectType {
    /// Roland's number for it (MFX Type).
    pub number: u8,
    /// What the app calls it.
    pub name: &'static str,
    /// What it does, in a line, shown under the type menu: from the
    /// JUNO-DS Parameter Guide (pp. 41–62), shortened.
    pub about: &'static str,
    /// Which group the type menu lists it under.
    pub group: TypeGroup,
    /// Its settings heard only while a switch is on (a filter's cutoff
    /// needs the filter): each one's slot, then its switch's.
    pub switches: &'static [(u8, u8)],
    /// What an effect control can move, in Roland's order (its Control
    /// Assign from 1): the settings the Parameter Guide marks `#`, a pitch
    /// shifter's Pitch with its Fine (`#1`), and [`RESTART_STEPS`] for a
    /// step sequence. Checked against the INTEGRA-7 Editor's lists for the
    /// types the two share; Overdrive and Distortion have no Tone here, as
    /// the JUNO-DS's lack it.
    pub controls: &'static [&'static str],
    /// Its pattern, if its steps are drawn as bars: what the card says
    /// and where the bars start from.
    pub pattern: Option<Pattern>,
    /// Its settings, in the order they're shown: the Parameter Guide's.
    pub settings: &'static [Param],
}

/// A type's steps, drawn as bars.
#[derive(Debug)]
pub struct Pattern {
    /// What its card says.
    pub note: &'static str,
    /// The value the bars start from: the middle of a pan, else 0.
    pub from: i16,
}

/// A card an effect's settings are in. Those the app does more with than
/// show have their own: the pattern's steps drawn as bars, the EQ and
/// output last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    /// Steps, drawn as bars.
    Pattern,
    /// After the rest.
    Eq,
    /// Last, the effect's sends added.
    Output,
    /// Any other, by its title.
    Named(&'static str),
}

impl Card {
    /// Its card's title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Pattern => words::PATTERN,
            Self::Eq => words::EQ,
            Self::Output => words::OUTPUT,
            Self::Named(title) => title,
        }
    }
}

/// The type menu's groups, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TypeGroup {
    Filter,
    ToneDynamics,
    Modulation,
    DriveAmp,
    LoFi,
    DelayReverb,
    Pitch,
}

impl TypeGroup {
    /// Every group, in the menu's order.
    pub const ALL: [Self; 7] = [
        Self::Filter,
        Self::ToneDynamics,
        Self::Modulation,
        Self::DriveAmp,
        Self::LoFi,
        Self::DelayReverb,
        Self::Pitch,
    ];

    /// Its heading in the menu.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Filter => words::FILTER,
            Self::ToneDynamics => "Tone & dynamics",
            Self::Modulation => words::MODULATION,
            Self::DriveAmp => "Drive & amp",
            Self::LoFi => words::LO_FI,
            Self::DelayReverb => "Delay & reverb",
            Self::Pitch => words::PITCH,
        }
    }
}

/// One setting of an effect type.
#[derive(Debug)]
pub struct Param {
    /// What the app calls it.
    pub label: &'static str,
    /// Which of the 32 parameters it is (from 0). A rate or time that can be
    /// a note value also takes the one before (its switch) and after (the
    /// note).
    pub slot: Slot,
    /// What its values are.
    pub scale: Scale,
    /// Its value until set.
    pub default: i16,
    /// The card it's shown in; none, the type's own, under its name.
    pub card: Option<Card>,
}

/// What a setting's values are, and how each is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    /// From the first to the second, written as they are.
    Plain(i16, i16),
    /// One of these, written as its index.
    Named(&'static [&'static str]),
    /// Off or on, written 0 or 1: a toggle.
    Switch,
    /// −15 to +15 dB, written 0–30.
    Gain,
    /// Left to right, 64 the centre.
    Pan,
    /// 0.05 to 10.00 Hz, written 1–200.
    Hz,
    /// 0.05 to 10.00 Hz (1–200), then the note values (201 on): written
    /// as its switch, the Hz and the note.
    Rate,
    /// 0 to 1300 ms, then the note values (1301 on): written as its switch,
    /// the time and the note.
    Time,
    /// 0 to 2600 ms, then the note values (2601 on), as [`Self::Time`].
    LongTime,
    /// 0 to the given dB, written as it is.
    Decibels(i16),
    /// −60 dB (nothing heard) to +4 dB, written 0–64.
    Cut,
    /// Either side of the first, written from 0 to the second: `−24` to
    /// `+12` (24, 36).
    Offset(i16, i16),
    /// −100 to +100 cents in 2-cent steps, written 0–100.
    Cents,
    /// One of [`FREQUENCIES`].
    Frequency,
    /// One of [`FREQUENCIES`], or past them Bypass.
    Damping,
    /// 0.0 to 100 ms in Roland's steps: 0.1 ms to 5, 0.5 to 10, 1 to 50,
    /// then 2.
    PreDelay,
    /// 5 to 500 ms in 5 ms steps, written 0–99: the gated reverb's gate
    /// time (the guide gives 5–500 ms, not its steps).
    GateTime,
    /// 0 to 180 degrees, written in 2° steps.
    Phase,
    /// −98 to +98 %, written 0–98 in 2 % steps.
    Feedback,
    /// The dry and the effected sound's balance, D100:0W to D0:100W.
    Balance,
}

/// The note values a rate or a time can be set to (T a triplet, `.`
/// dotted); a layer's rate or delay time past 127 too, in the same order
/// (the JUNO-DS Parameter Guide, p. 4).
pub const NOTES: [&str; 22] = [
    "1/64T", "1/64", "1/32T", "1/32", "1/16T", "1/32.", "1/16", "1/8T", "1/16.", "1/8", "1/4T",
    "1/8.", "1/4", "1/2T", "1/4.", "1/2", "1/1T", "1/2.", "1/1", "2/1T", "1/1.", "2/1",
];

/// What an effect control does to a step sequence rather than a setting:
/// starts it again from its first step (Roland's Step Reset).
pub const RESTART_STEPS: &str = "Restart steps";

/// Filter and damping frequencies, in Hz.
pub const FREQUENCIES: [u16; 17] = [
    200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 2500, 3150, 4000, 5000, 6300, 8000,
];

/// The last rate in Hz, and the last time in ms: past them, note values.
const LAST_HZ: i16 = 200;
const LAST_MS: i16 = 1300;
const LAST_LONG_MS: i16 = 2600;

/// Each of [`NOTES`] in 48ths of a beat (a quarter note), triplets and
/// dotted ones included.
const NOTE_48THS: [i32; 22] = [
    2, 3, 4, 6, 8, 9, 12, 16, 18, 24, 32, 36, 48, 64, 72, 96, 128, 144, 192, 256, 288, 384,
];

/// The note value `NOTES[index]` at `tempo` (bpm) as a rate's or time's
/// own value, the nearest the keyboard takes: a time in ms, to `last`; a
/// rate in 0.05 Hz steps, 1 to 200 (10 Hz).
///
/// The GO:KEYS plays an effect's note values at a fixed 120, whatever its
/// tempo (heard, 16 December 2026), so the app writes each as its own
/// value at the app's Tempo instead (D-72).
fn at_tempo(scale: Scale, index: i16, tempo: i16) -> i16 {
    let length = usize::try_from(index)
        .ok()
        .and_then(|index| NOTE_48THS.get(index))
        .copied()
        .unwrap_or(48);
    let tempo = i32::from(tempo.max(1));
    let nearest = |over: i32, under: i32| (over + under / 2) / under;
    let value = if matches!(scale, Scale::Rate) {
        // Beats a second × 20 steps: bpm × 16 ÷ 48ths.
        nearest(16 * tempo, length).clamp(1, i32::from(LAST_HZ))
    } else {
        // 60 000 ms a minute, over 48ths: 1250 × 48ths ÷ bpm.
        let last = scale.free().unwrap_or(LAST_MS);
        nearest(1250 * length, tempo).clamp(0, i32::from(last))
    };
    i16::try_from(value).unwrap_or_default()
}

const WAVES: &[&str] = &[
    words::TRIANGLE,
    words::SQUARE,
    words::SINE,
    words::SAW_UP,
    words::SAW_DOWN,
];
const OFF_ON: &[&str] = &[words::OFF, words::ON];
const VOWELS: &[&str] = &["a", "e", "i", "o", "u"];
/// Nearest the speaker first.
const MIC_DISTANCES: &[&str] = &["1", "2", "3"];
/// The guitar amp's and the speaker simulator's cabinets.
const SPEAKERS: &[&str] = &[
    "Small 1",
    "Small 2",
    words::MIDDLE,
    "JC-120",
    "Built-in 1",
    "Built-in 2",
    "Built-in 3",
    "Built-in 4",
    "Built-in 5",
    "BG Stack 1",
    "BG Stack 2",
    "MS Stack 1",
    "MS Stack 2",
    "Metal Stack",
    "2-Stack",
    "3-Stack",
];
const NORMAL_INVERT: &[&str] = &[words::NORMAL, "Invert"];
const AMPS: &[&str] = &["Small", "Built-in", "2-stack", "3-stack"];
const FILTER_OFF_LOW_HIGH: &[&str] = &[words::OFF, words::LOW_PASS, words::HIGH_PASS];
const OUTPUT_MODES: &[&str] = &["Speakers", "Headphones"];
const LOFI: &[&str] = &["1", "2", "3", "4", "5", "6", "7", "8", "9"];
/// 16 Hz to 15 kHz in third-octaves, then none: a low pass's cutoffs.
const THIRDS_BYPASS: &[&str] = &[
    "16 Hz",
    "20 Hz",
    "25 Hz",
    "31.5 Hz",
    "40 Hz",
    "50 Hz",
    "63 Hz",
    "80 Hz",
    "100 Hz",
    "125 Hz",
    "160 Hz",
    "200 Hz",
    "250 Hz",
    "315 Hz",
    "400 Hz",
    "500 Hz",
    "630 Hz",
    "800 Hz",
    "1000 Hz",
    "1250 Hz",
    "1600 Hz",
    "2000 Hz",
    "2500 Hz",
    "3150 Hz",
    "4000 Hz",
    "5000 Hz",
    "6300 Hz",
    "8000 Hz",
    "10000 Hz",
    "12500 Hz",
    "15000 Hz",
    words::BYPASS,
];
/// None, then 16 Hz to 15 kHz in third-octaves: a high pass's cutoffs.
const BYPASS_THIRDS: &[&str] = &[
    words::BYPASS,
    "16 Hz",
    "20 Hz",
    "25 Hz",
    "31.5 Hz",
    "40 Hz",
    "50 Hz",
    "63 Hz",
    "80 Hz",
    "100 Hz",
    "125 Hz",
    "160 Hz",
    "200 Hz",
    "250 Hz",
    "315 Hz",
    "400 Hz",
    "500 Hz",
    "630 Hz",
    "800 Hz",
    "1000 Hz",
    "1250 Hz",
    "1600 Hz",
    "2000 Hz",
    "2500 Hz",
    "3150 Hz",
    "4000 Hz",
    "5000 Hz",
    "6300 Hz",
    "8000 Hz",
    "10000 Hz",
    "12500 Hz",
    "15000 Hz",
];

const fn param(label: &'static str, slot: u8, scale: Scale, default: i16) -> Param {
    Param {
        label,
        slot: Slot(slot),
        scale,
        default,
        card: None,
    }
}

const fn level(slot: u8) -> Param {
    param(words::LEVEL, slot, Scale::Plain(0, 127), 127)
}

/// The EQ card's low gain, flat until set.
const fn low_gain(slot: u8) -> Param {
    param(words::LOW_GAIN, slot, Scale::Gain, 15).on(Card::Eq)
}

/// The EQ card's high gain, flat until set.
const fn high_gain(slot: u8) -> Param {
    param(words::HIGH_GAIN, slot, Scale::Gain, 15).on(Card::Eq)
}

/// The output's dry and wet balance, `default` until set.
const fn balance(slot: u8, default: i16) -> Param {
    param(words::BALANCE, slot, Scale::Balance, default).on(Card::Output)
}

/// The output's pan, centred until set.
const fn out_pan(slot: u8) -> Param {
    param(words::PAN, slot, Scale::Pan, 64).on(Card::Output)
}

/// The note value `NOTES[index]` as a rate's value.
#[expect(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "an index into NOTES"
)]
const fn rate_note(index: usize) -> i16 {
    LAST_HZ + 1 + index as i16
}

/// The note value `NOTES[index]` as a time's value; `long`, a time to
/// 2600 ms.
#[expect(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "an index into NOTES"
)]
const fn time_note(index: usize, long: bool) -> i16 {
    (if long { LAST_LONG_MS } else { LAST_MS }) + 1 + index as i16
}

const EQ_Q: &[&str] = &["0.5", "1.0", "2.0", "4.0", "8.0"];
const NORMAL_CROSS: &[&str] = &[words::NORMAL, "Cross"];

/// The effects the app offers. Their order is free: settings keep a type
/// by Roland's number, and the menu sorts them by group and name.
pub const TYPES: [EffectType; 56] = [
    EffectType {
        number: 5,
        name: "Super filter",
        about: "A filter with an extremely sharp slope. Its cutoff frequency can be varied cyclically.",
        group: TypeGroup::Filter,
        switches: &[],
        controls: &[words::CUTOFF, words::RESONANCE, words::RATE, words::ATTACK],
        pattern: None,
        settings: &[
            param(
                words::FILTER,
                0,
                Scale::Named(&[words::LOW_PASS, words::BAND_PASS, words::HIGH_PASS, "Notch"]),
                0,
            )
            .on(Card::Named(words::FILTER)),
            param(
                words::SLOPE,
                1,
                Scale::Named(&["−12 dB", "−24 dB", "−36 dB"]),
                1,
            )
            .on(Card::Named(words::FILTER)),
            param(words::CUTOFF, 2, Scale::Plain(0, 127), 60).on(Card::Named(words::FILTER)),
            param(words::RESONANCE, 3, Scale::Plain(0, 127), 40).on(Card::Named(words::FILTER)),
            param(words::GAIN, 4, Scale::Plain(0, 12), 0).on(Card::Named(words::FILTER)),
            param("Sweep", 5, Scale::Switch, 1).on(Card::Named(words::MODULATION)),
            param(words::WAVE, 6, Scale::Named(WAVES), 0).on(Card::Named(words::MODULATION)),
            param(words::RATE, 8, Scale::Rate, rate_note(15)).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 10, Scale::Plain(0, 127), 80).on(Card::Named(words::MODULATION)),
            param(words::ATTACK, 11, Scale::Plain(0, 127), 50).on(Card::Named(words::MODULATION)),
            level(12).on(Card::Output),
        ],
    },
    EffectType {
        number: 11,
        name: words::PHASER,
        about: "A stereo phaser: a phase-shifted sound is added to the original sound and modulated.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::MANUAL, words::RATE, words::RESONANCE, words::MIX],
        pattern: None,
        settings: &[
            param("Stages", 0, Scale::Named(&["4", "8", "12"]), 2),
            param(words::MANUAL, 1, Scale::Plain(0, 127), 64),
            param(words::RATE, 3, Scale::Rate, 10).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 5, Scale::Plain(0, 127), 40).on(Card::Named(words::MODULATION)),
            param(words::POLARITY, 6, Scale::Named(&["Inverse", "Synchro"]), 1)
                .on(Card::Named(words::MODULATION)),
            param(words::RESONANCE, 7, Scale::Plain(0, 127), 40),
            param("Cross feedback", 8, Scale::Feedback, 49),
            param(words::MIX, 9, Scale::Plain(0, 127), 127).on(Card::Output),
            low_gain(10),
            high_gain(11),
            level(12).on(Card::Output),
        ],
    },
    EffectType {
        number: 24,
        name: "Flanger",
        about: "A stereo flanger: a metallic resonance that rises and falls like a jet airplane taking off or landing.",
        group: TypeGroup::Modulation,
        switches: &[(1, 0)],
        controls: &[words::RATE, words::FEEDBACK, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::FILTER, 0, Scale::Named(FILTER_OFF_LOW_HIGH), 2)
                .on(Card::Named(words::FILTER)),
            param(words::CUTOFF, 1, Scale::Frequency, 6).on(Card::Named(words::FILTER)),
            param(words::PRE_DELAY, 2, Scale::PreDelay, 20).on(Card::Named(words::DELAY)),
            param(words::RATE, 4, Scale::Rate, 10).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 6, Scale::Plain(0, 127), 40).on(Card::Named(words::MODULATION)),
            param(words::PHASE, 7, Scale::Phase, 90).on(Card::Named(words::MODULATION)),
            param(words::FEEDBACK, 8, Scale::Feedback, 79).on(Card::Named(words::DELAY)),
            low_gain(9),
            high_gain(10),
            balance(11, 50),
            level(12).on(Card::Output),
        ],
    },
    EffectType {
        number: 23,
        name: words::CHORUS,
        about: "A stereo chorus, with a filter to adjust the timbre of the chorus sound.",
        group: TypeGroup::Modulation,
        switches: &[(1, 0)],
        controls: &[words::RATE, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::FILTER, 0, Scale::Named(FILTER_OFF_LOW_HIGH), 2)
                .on(Card::Named(words::FILTER)),
            param(words::CUTOFF, 1, Scale::Frequency, 6).on(Card::Named(words::FILTER)),
            param(words::PRE_DELAY, 2, Scale::PreDelay, 20).on(Card::Named(words::DELAY)),
            param(words::RATE, 4, Scale::Rate, 10).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 6, Scale::Plain(0, 127), 30).on(Card::Named(words::MODULATION)),
            param(words::PHASE, 7, Scale::Phase, 90).on(Card::Named(words::MODULATION)),
            low_gain(8),
            high_gain(9),
            balance(10, 50),
            level(11).on(Card::Output),
        ],
    },
    EffectType {
        number: 17,
        name: words::TREMOLO,
        about: "Cyclically modulates the volume to add tremolo to the sound.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::RATE, words::DEPTH],
        pattern: None,
        settings: &[
            param(words::WAVE, 0, Scale::Named(WAVES), 0).on(Card::Named(words::MODULATION)),
            param(words::RATE, 2, Scale::Rate, 80).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 4, Scale::Plain(0, 127), 96).on(Card::Named(words::MODULATION)),
            low_gain(5),
            high_gain(6),
            level(7).on(Card::Output),
        ],
    },
    EffectType {
        number: 18,
        name: "Auto pan",
        about: "Cyclically modulates the stereo location of the sound.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::RATE, words::DEPTH],
        pattern: None,
        settings: &[
            param(words::WAVE, 0, Scale::Named(WAVES), 0).on(Card::Named(words::MODULATION)),
            param(words::RATE, 2, Scale::Rate, 80).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 4, Scale::Plain(0, 127), 96).on(Card::Named(words::MODULATION)),
            low_gain(5),
            high_gain(6),
            level(7).on(Card::Output),
        ],
    },
    EffectType {
        number: 20,
        name: words::SLICER,
        about: "Applies successive cuts to the sound, so a sustained sound plays like a backing phrase.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::RATE, words::ATTACK, words::SHUFFLE, RESTART_STEPS],
        pattern: Some(Pattern {
            note: "How loud each slice of the sound is, in turn.",
            from: 0,
        }),
        settings: &[
            param("Step 1", 0, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 2", 1, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 3", 2, Scale::Plain(0, 127), 30).on(Card::Pattern),
            param("Step 4", 3, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 5", 4, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 6", 5, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 7", 6, Scale::Plain(0, 127), 30).on(Card::Pattern),
            param("Step 8", 7, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 9", 8, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 10", 9, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 11", 10, Scale::Plain(0, 127), 30).on(Card::Pattern),
            param("Step 12", 11, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 13", 12, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 14", 13, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 15", 14, Scale::Plain(0, 127), 30).on(Card::Pattern),
            param("Step 16", 15, Scale::Plain(0, 127), 0).on(Card::Pattern),
            // A whole bar for the 16 steps: sixteenths.
            param(words::RATE, 17, Scale::Rate, rate_note(18)),
            param(words::ATTACK, 19, Scale::Plain(0, 127), 50),
            param(words::SYNC_TO_NOTES, 20, Scale::Switch, 0).on(Card::Named("Trigger")),
            param(words::THRESHOLD, 21, Scale::Plain(0, 127), 60).on(Card::Named("Trigger")),
            param(words::MODE, 22, Scale::Named(&[words::LEGATO, "Slash"]), 0),
            param(words::SHUFFLE, 23, Scale::Plain(0, 127), 0),
            level(24).on(Card::Output),
        ],
    },
    EffectType {
        number: 21,
        name: "Rotary",
        about: "Simulates the rotary speakers often used with the electric organs of the past.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::SPEED, words::LEVEL],
        pattern: None,
        settings: &[
            param(words::SPEED, 0, Scale::Named(&["Slow", "Fast"]), 0)
                .on(Card::Named(words::SPEED)),
            param("Woofer slow", 1, Scale::Hz, 8).on(Card::Named("Woofer")),
            param("Woofer fast", 2, Scale::Hz, 120).on(Card::Named("Woofer")),
            param("Woofer accel", 3, Scale::Plain(0, 15), 3).on(Card::Named("Woofer")),
            param("Woofer level", 4, Scale::Plain(0, 127), 127).on(Card::Named("Woofer")),
            param("Tweeter slow", 5, Scale::Hz, 10).on(Card::Named("Tweeter")),
            param("Tweeter fast", 6, Scale::Hz, 140).on(Card::Named("Tweeter")),
            param("Tweeter accel", 7, Scale::Plain(0, 15), 11).on(Card::Named("Tweeter")),
            param("Tweeter level", 8, Scale::Plain(0, 127), 127).on(Card::Named("Tweeter")),
            param("Separation", 9, Scale::Plain(0, 127), 96).on(Card::Output),
            level(10).on(Card::Output),
        ],
    },
    EffectType {
        number: 35,
        name: "Overdrive",
        about: "A soft distortion, similar to that produced by vacuum tube amplifiers.",
        group: TypeGroup::DriveAmp,
        switches: &[],
        controls: &[words::DRIVE, words::PAN],
        pattern: None,
        settings: &[
            param(words::DRIVE, 0, Scale::Plain(0, 127), 80).on(Card::Named(words::DRIVE)),
            param(words::AMP, 1, Scale::Named(AMPS), 1).on(Card::Named(words::DRIVE)),
            low_gain(2),
            high_gain(3),
            out_pan(4),
            param(words::LEVEL, 5, Scale::Plain(0, 127), 64).on(Card::Output),
        ],
    },
    EffectType {
        number: 36,
        name: words::DISTORTION,
        about: "A more intense distortion than Overdrive.",
        group: TypeGroup::DriveAmp,
        switches: &[],
        controls: &[words::DRIVE, words::PAN],
        pattern: None,
        settings: &[
            param(words::DRIVE, 0, Scale::Plain(0, 127), 80).on(Card::Named(words::DRIVE)),
            param(words::AMP, 1, Scale::Named(AMPS), 1).on(Card::Named(words::DRIVE)),
            low_gain(2),
            high_gain(3),
            out_pan(4),
            param(words::LEVEL, 5, Scale::Plain(0, 127), 48).on(Card::Output),
        ],
    },
    EffectType {
        number: 43,
        name: words::DELAY,
        about: "A stereo delay.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::FEEDBACK, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::LEFT, 1, Scale::Time, 600),
            param(words::RIGHT, 4, Scale::Time, 600),
            param("Left phase", 6, Scale::Named(NORMAL_INVERT), 0),
            param("Right phase", 7, Scale::Named(NORMAL_INVERT), 0),
            param(words::FEEDBACK_MODE, 8, Scale::Named(NORMAL_CROSS), 0)
                .on(Card::Named(words::FEEDBACK)),
            param(words::FEEDBACK, 9, Scale::Feedback, 59).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 10, Scale::Damping, 17).on(Card::Named(words::FEEDBACK)),
            low_gain(11),
            high_gain(12),
            balance(13, 50),
            level(14).on(Card::Output),
        ],
    },
    EffectType {
        number: 55,
        name: words::TAPE_ECHO,
        about: "A virtual tape echo: the tape echo section of a Roland RE-201 Space Echo.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[
            words::REPEAT_RATE,
            words::INTENSITY,
            words::ECHO_LEVEL,
            words::DIRECT_LEVEL,
        ],
        pattern: None,
        settings: &[
            param(
                words::HEADS,
                0,
                Scale::Named(&["S", "M", "L", "S+M", "S+L", "M+L", "S+M+L"]),
                3,
            )
            .on(Card::Named(words::HEADS)),
            param(words::REPEAT_RATE, 1, Scale::Plain(0, 127), 64).on(Card::Named("Echo")),
            param(words::INTENSITY, 2, Scale::Plain(0, 127), 60).on(Card::Named("Echo")),
            param(words::BASS, 3, Scale::Gain, 15).on(Card::Eq),
            param(words::TREBLE, 4, Scale::Gain, 15).on(Card::Eq),
            param("Head S pan", 5, Scale::Pan, 64).on(Card::Named(words::HEADS)),
            param("Head M pan", 6, Scale::Pan, 64).on(Card::Named(words::HEADS)),
            param("Head L pan", 7, Scale::Pan, 64).on(Card::Named(words::HEADS)),
            param(words::DISTORTION, 8, Scale::Plain(0, 5), 1).on(Card::Named("Tape")),
            param("Wow rate", 9, Scale::Plain(0, 127), 64).on(Card::Named("Tape")),
            param("Wow depth", 10, Scale::Plain(0, 127), 20).on(Card::Named("Tape")),
            param(words::ECHO_LEVEL, 11, Scale::Plain(0, 127), 100).on(Card::Output),
            param(words::DIRECT_LEVEL, 12, Scale::Plain(0, 127), 127).on(Card::Output),
            level(13).on(Card::Output),
        ],
    },
    // Added after the first twelve, the factory sounds' most used.
    EffectType {
        number: 1,
        name: words::EQUALIZER,
        about: "A four-band stereo equalizer: low, two mids and high.",
        group: TypeGroup::ToneDynamics,
        switches: &[],
        controls: &[words::LOW_GAIN, words::HIGH_GAIN, words::LEVEL],
        pattern: None,
        settings: &[
            param("Low freq", 0, Scale::Named(&["200 Hz", "400 Hz"]), 1)
                .on(Card::Named(words::LOW)),
            param(words::LOW_GAIN, 1, Scale::Gain, 15).on(Card::Named(words::LOW)),
            param("Mid 1 freq", 2, Scale::Frequency, 7).on(Card::Named("Mid 1")),
            param("Mid 1 gain", 3, Scale::Gain, 15).on(Card::Named("Mid 1")),
            param("Mid 1 Q", 4, Scale::Named(EQ_Q), 0).on(Card::Named("Mid 1")),
            param("Mid 2 freq", 5, Scale::Frequency, 10).on(Card::Named("Mid 2")),
            param("Mid 2 gain", 6, Scale::Gain, 15).on(Card::Named("Mid 2")),
            param("Mid 2 Q", 7, Scale::Named(EQ_Q), 0).on(Card::Named("Mid 2")),
            param(
                "High freq",
                8,
                Scale::Named(&["2 kHz", "4 kHz", "8 kHz"]),
                1,
            )
            .on(Card::Named(words::HIGH)),
            param(words::HIGH_GAIN, 9, Scale::Gain, 15).on(Card::Named(words::HIGH)),
            level(10).on(Card::Output),
        ],
    },
    EffectType {
        number: 4,
        name: words::LOW_BOOST,
        about: "Boosts the volume of the lower range, creating powerful lows.",
        group: TypeGroup::ToneDynamics,
        switches: &[],
        controls: &[words::FREQUENCY, words::BOOST],
        pattern: None,
        settings: &[
            param(
                words::FREQUENCY,
                0,
                Scale::Named(&[
                    "50 Hz", "56 Hz", "63 Hz", "71 Hz", "80 Hz", "90 Hz", "100 Hz", "112 Hz",
                    "125 Hz",
                ]),
                4,
            )
            .on(Card::Named(words::BOOST)),
            param(words::BOOST, 1, Scale::Decibels(12), 6).on(Card::Named(words::BOOST)),
            param("Width", 2, Scale::Named(&["Wide", words::MID, "Narrow"]), 0)
                .on(Card::Named(words::BOOST)),
            low_gain(3),
            high_gain(4),
            level(5).on(Card::Output),
        ],
    },
    EffectType {
        number: 7,
        name: words::ENHANCER,
        about: "Controls the overtones of the high frequencies, adding sparkle and tightness to the sound.",
        group: TypeGroup::ToneDynamics,
        switches: &[],
        controls: &[words::SENSITIVITY, words::AMOUNT],
        pattern: None,
        settings: &[
            param(words::SENSITIVITY, 0, Scale::Plain(0, 127), 64),
            param(words::AMOUNT, 1, Scale::Plain(0, 127), 64),
            low_gain(2),
            high_gain(3),
            level(4).on(Card::Output),
        ],
    },
    EffectType {
        number: 40,
        name: words::COMPRESSOR,
        about: "Flattens out high levels and boosts low levels, smoothing out fluctuations in volume.",
        group: TypeGroup::ToneDynamics,
        switches: &[],
        controls: &[words::ATTACK, words::THRESHOLD, words::LEVEL],
        pattern: None,
        settings: &[
            param(words::ATTACK, 0, Scale::Plain(0, 127), 20),
            param(words::THRESHOLD, 1, Scale::Plain(0, 127), 64),
            param(words::POST_GAIN, 2, Scale::Decibels(18), 6),
            low_gain(3),
            high_gain(4),
            level(5).on(Card::Output),
        ],
    },
    EffectType {
        number: 26,
        name: "Hexa-chorus",
        about: "A six-phase chorus, giving richness and spatial spread to the sound.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::RATE, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::PRE_DELAY, 0, Scale::PreDelay, 20).on(Card::Named(words::DELAY)),
            param(words::RATE, 2, Scale::Rate, 10).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 4, Scale::Plain(0, 127), 30).on(Card::Named(words::MODULATION)),
            param("Pre-delay spread", 5, Scale::Plain(0, 20), 0).on(Card::Named(words::SPREAD)),
            param("Depth spread", 6, Scale::Offset(20, 40), 20).on(Card::Named(words::SPREAD)),
            param("Pan spread", 7, Scale::Plain(0, 20), 20).on(Card::Named(words::SPREAD)),
            balance(8, 50),
            level(9).on(Card::Output),
        ],
    },
    EffectType {
        number: 46,
        name: words::MOD_DELAY,
        about: "A delay that adds modulation to the delayed sound.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::FEEDBACK, words::RATE, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::LEFT, 1, Scale::Time, time_note(12, false)).on(Card::Named(words::DELAY)),
            param(words::RIGHT, 4, Scale::Time, time_note(12, false)).on(Card::Named(words::DELAY)),
            param(words::FEEDBACK_MODE, 6, Scale::Named(NORMAL_CROSS), 0)
                .on(Card::Named(words::FEEDBACK)),
            param(words::FEEDBACK, 7, Scale::Feedback, 59).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 8, Scale::Damping, 17).on(Card::Named(words::FEEDBACK)),
            param(words::RATE, 10, Scale::Rate, 10).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 12, Scale::Plain(0, 127), 20).on(Card::Named(words::MODULATION)),
            param(words::PHASE, 13, Scale::Phase, 90).on(Card::Named(words::MODULATION)),
            low_gain(14),
            high_gain(15),
            balance(16, 50),
            level(17).on(Card::Output),
        ],
    },
    EffectType {
        number: 47,
        name: words::N3_TAP_DELAY,
        about: "Produces three delay sounds: center, left and right.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::FEEDBACK, words::BALANCE],
        pattern: None,
        settings: &[
            // An eighth, a quarter and a half, as most factory sounds have.
            param(words::LEFT, 1, Scale::LongTime, time_note(9, true))
                .on(Card::Named(words::DELAY)),
            param(words::RIGHT, 4, Scale::LongTime, time_note(12, true))
                .on(Card::Named(words::DELAY)),
            param(words::CENTRE, 7, Scale::LongTime, time_note(15, true))
                .on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 9, Scale::Feedback, 59).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 10, Scale::Damping, 17).on(Card::Named(words::FEEDBACK)),
            param("Left level", 11, Scale::Plain(0, 127), 127).on(Card::Named("Tap levels")),
            param("Right level", 12, Scale::Plain(0, 127), 127).on(Card::Named("Tap levels")),
            param("Centre level", 13, Scale::Plain(0, 127), 127).on(Card::Named("Tap levels")),
            low_gain(14),
            high_gain(15),
            balance(16, 50),
            level(17).on(Card::Output),
        ],
    },
    // The Parameter Guide (p. 52): the 3-tap delay's, placed 90° left and
    // right, with an output mode for speakers or headphones before its EQ.
    // The taps and their levels as most factory sounds have them.
    EffectType {
        number: 52,
        name: words::N3D_DELAY,
        about: "A delay with a 3D effect: the delay sound is positioned 90 degrees left and right.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::FEEDBACK, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::LEFT, 1, Scale::LongTime, time_note(9, true))
                .on(Card::Named(words::DELAY)),
            param(words::RIGHT, 4, Scale::LongTime, time_note(12, true))
                .on(Card::Named(words::DELAY)),
            param(words::CENTRE, 7, Scale::LongTime, time_note(15, true))
                .on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 9, Scale::Feedback, 59).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 10, Scale::Damping, 17).on(Card::Named(words::FEEDBACK)),
            param("Left level", 11, Scale::Plain(0, 127), 64).on(Card::Named("Tap levels")),
            param("Right level", 12, Scale::Plain(0, 127), 64).on(Card::Named("Tap levels")),
            param("Centre level", 13, Scale::Plain(0, 127), 40).on(Card::Named("Tap levels")),
            param(words::OUTPUT_MODE, 14, Scale::Named(OUTPUT_MODES), 0).on(Card::Output),
            low_gain(15),
            high_gain(16),
            balance(17, 50),
            level(18).on(Card::Output),
        ],
    },
    // Six more from the Parameter Guide (pp. 41–55), each matched to the
    // factory sounds that use it; their defaults as those sounds have
    // them, or enough to hear.
    EffectType {
        number: 8,
        name: words::AUTO_WAH,
        about: "Cyclically controls a filter to create a cyclic change in timbre.",
        group: TypeGroup::Filter,
        switches: &[],
        controls: &[
            words::MANUAL,
            words::SENSITIVITY,
            words::RATE,
            words::DEPTH,
            words::PHASE,
        ],
        pattern: None,
        settings: &[
            param(
                words::FILTER,
                0,
                Scale::Named(&[words::LOW_PASS, words::BAND_PASS]),
                1,
            )
            .on(Card::Named(words::WAH)),
            param(words::MANUAL, 1, Scale::Plain(0, 127), 60).on(Card::Named(words::WAH)),
            param(words::PEAK, 2, Scale::Plain(0, 127), 50).on(Card::Named(words::WAH)),
            param(words::SENSITIVITY, 3, Scale::Plain(0, 127), 0).on(Card::Named(words::WAH)),
            param(words::POLARITY, 4, Scale::Named(&["Up", "Down"]), 0).on(Card::Named(words::WAH)),
            param(words::RATE, 6, Scale::Rate, 40).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 8, Scale::Plain(0, 127), 60).on(Card::Named(words::MODULATION)),
            param(words::PHASE, 9, Scale::Phase, 0).on(Card::Named(words::MODULATION)),
            low_gain(10),
            high_gain(11),
            level(12).on(Card::Output),
        ],
    },
    EffectType {
        number: 28,
        name: "Space-D",
        about: "A multiple chorus with two-phase modulation in stereo: a transparent chorus with no impression of modulation.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::RATE, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::PRE_DELAY, 0, Scale::PreDelay, 10).on(Card::Named(words::DELAY)),
            param(words::RATE, 2, Scale::Rate, 10).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 4, Scale::Plain(0, 127), 40).on(Card::Named(words::MODULATION)),
            param(words::PHASE, 5, Scale::Phase, 90).on(Card::Named(words::MODULATION)),
            low_gain(6),
            high_gain(7),
            balance(8, 50),
            level(9).on(Card::Output),
        ],
    },
    EffectType {
        number: 39,
        name: words::GUITAR_AMP,
        about: "Simulates the sound of a guitar amplifier.",
        group: TypeGroup::DriveAmp,
        switches: &[
            (1, 0),
            (2, 0),
            (3, 0),
            (4, 0),
            (5, 0),
            (6, 0),
            (7, 0),
            (8, 0),
            (9, 0),
            (11, 10),
            (12, 10),
            (13, 10),
        ],
        controls: &["Volume", "Master", words::PAN, words::LEVEL],
        pattern: None,
        settings: &[
            param("Pre-amp", 0, Scale::Switch, 1).on(Card::Named("Pre-amp")),
            param(
                "Amp type",
                1,
                Scale::Named(&[
                    "JC-120",
                    "Clean Twin",
                    "Match Drive",
                    "BG Lead",
                    "MS1959 I",
                    "MS1959 II",
                    "MS1959 I+II",
                    "SLDN Lead",
                    "Metal 5150",
                    "Metal Lead",
                    "OD-1",
                    "OD-2 Turbo",
                    words::DISTORTION,
                    "Fuzz",
                ]),
                11,
            )
            .on(Card::Named("Pre-amp")),
            param("Volume", 2, Scale::Plain(0, 127), 90).on(Card::Named("Pre-amp")),
            param("Master", 3, Scale::Plain(0, 127), 100).on(Card::Named("Pre-amp")),
            param(
                words::GAIN,
                4,
                Scale::Named(&[words::LOW, words::MIDDLE, words::HIGH]),
                1,
            )
            .on(Card::Named("Pre-amp")),
            param(words::BASS, 5, Scale::Plain(0, 127), 64).on(Card::Named(words::TONE)),
            param(words::MIDDLE, 6, Scale::Plain(0, 127), 64).on(Card::Named(words::TONE)),
            param(words::TREBLE, 7, Scale::Plain(0, 127), 75).on(Card::Named(words::TONE)),
            param("Presence", 8, Scale::Plain(0, 127), 0).on(Card::Named(words::TONE)),
            param("Bright", 9, Scale::Switch, 0).on(Card::Named("Pre-amp")),
            param(words::SPEAKER, 10, Scale::Switch, 1).on(Card::Named(words::SPEAKER)),
            param(words::SPEAKER_TYPE, 11, Scale::Named(SPEAKERS), 14)
                .on(Card::Named(words::SPEAKER)),
            param(words::MIC_DISTANCE, 12, Scale::Named(MIC_DISTANCES), 1)
                .on(Card::Named(words::SPEAKER)),
            param(words::MIC_LEVEL, 13, Scale::Plain(0, 127), 127).on(Card::Named(words::SPEAKER)),
            param(words::DIRECT_LEVEL, 14, Scale::Plain(0, 127), 0).on(Card::Output),
            out_pan(15),
            param(words::LEVEL, 16, Scale::Plain(0, 127), 80).on(Card::Output),
        ],
    },
    EffectType {
        number: 57,
        name: words::LO_FI_COMPRESS,
        about: "Intentionally degrades the sound quality for creative purposes.",
        group: TypeGroup::LoFi,
        switches: &[(3, 2)],
        controls: &[words::BALANCE, words::LEVEL],
        pattern: None,
        settings: &[
            param(
                "Pre-filter",
                0,
                Scale::Named(&["1 (no compressor)", "2", "3", "4", "5", "6"]),
                5,
            )
            .on(Card::Named(words::LO_FI)),
            param(words::LO_FI, 1, Scale::Named(LOFI), 5).on(Card::Named(words::LO_FI)),
            param(words::POST_FILTER, 2, Scale::Named(FILTER_OFF_LOW_HIGH), 1)
                .on(Card::Named(words::LO_FI)),
            param(words::CUTOFF, 3, Scale::Frequency, 13).on(Card::Named(words::LO_FI)),
            low_gain(4),
            high_gain(5),
            balance(6, 100),
            param(words::LEVEL, 7, Scale::Plain(0, 127), 80).on(Card::Output),
        ],
    },
    EffectType {
        number: 62,
        name: words::N2_VOICE_PITCH_SHIFTER,
        about: "Adds two pitch-shifted sounds to the original sound.",
        group: TypeGroup::Pitch,
        switches: &[],
        controls: &[
            "Pitch 1",
            "Feedback 1",
            "Pan 1",
            "Pitch 2",
            "Feedback 2",
            "Pan 2",
            words::BALANCE,
        ],
        pattern: None,
        settings: &[
            // An octave up on one side, an octave down on the other.
            param("Pitch 1", 0, Scale::Offset(24, 36), 36).on(Card::Named("Voice 1")),
            param("Fine 1", 1, Scale::Cents, 50).on(Card::Named("Voice 1")),
            param("Delay 1", 3, Scale::Time, 0).on(Card::Named("Voice 1")),
            param("Feedback 1", 5, Scale::Feedback, 49).on(Card::Named("Voice 1")),
            param("Pan 1", 6, Scale::Pan, 0).on(Card::Named("Voice 1")),
            param("Level 1", 7, Scale::Plain(0, 127), 127).on(Card::Named("Voice 1")),
            param("Pitch 2", 8, Scale::Offset(24, 36), 12).on(Card::Named("Voice 2")),
            param("Fine 2", 9, Scale::Cents, 50).on(Card::Named("Voice 2")),
            param("Delay 2", 11, Scale::Time, 0).on(Card::Named("Voice 2")),
            param("Feedback 2", 13, Scale::Feedback, 49).on(Card::Named("Voice 2")),
            param("Pan 2", 14, Scale::Pan, 127).on(Card::Named("Voice 2")),
            param("Level 2", 15, Scale::Plain(0, 127), 127).on(Card::Named("Voice 2")),
            low_gain(16),
            high_gain(17),
            balance(18, 50),
            level(19).on(Card::Output),
        ],
    },
    // A reverb of its own, apart from the keyboard's shared one.
    EffectType {
        number: 64,
        name: words::ROOM_HALL,
        about: "Adds reverberation to the sound, simulating an acoustic space.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::TIME, words::BALANCE],
        pattern: None,
        settings: &[
            param(
                "Room",
                0,
                Scale::Named(&[
                    words::ROOM_1,
                    words::ROOM_2,
                    words::STAGE_1,
                    words::STAGE_2,
                    words::HALL_1,
                    words::HALL_2,
                ]),
                4,
            )
            .on(Card::Named(words::REVERB)),
            param(words::PRE_DELAY, 1, Scale::PreDelay, 0).on(Card::Named(words::REVERB)),
            param(words::TIME, 2, Scale::Plain(0, 127), 110).on(Card::Named(words::REVERB)),
            param(words::DAMPING, 3, Scale::Damping, 17).on(Card::Named(words::REVERB)),
            low_gain(4),
            high_gain(5),
            balance(6, 30),
            level(7).on(Card::Output),
        ],
    },
    // The rest of the guide's filters (pp. 41–43), each matched to a
    // factory sound that uses it.
    EffectType {
        number: 2,
        name: words::SPECTRUM,
        about: "Modifies the timbre by boosting or cutting the level at specific frequencies.",
        group: TypeGroup::ToneDynamics,
        switches: &[],
        controls: &[words::LEVEL],
        pattern: None,
        settings: &[
            // A nasal shape: the mids up, the ends down.
            param("250 Hz", 0, Scale::Gain, 9).on(Card::Named("Bands")),
            param("500 Hz", 1, Scale::Gain, 15).on(Card::Named("Bands")),
            param("1 kHz", 2, Scale::Gain, 24).on(Card::Named("Bands")),
            param("1.25 kHz", 3, Scale::Gain, 24).on(Card::Named("Bands")),
            param("2 kHz", 4, Scale::Gain, 15).on(Card::Named("Bands")),
            param("3.15 kHz", 5, Scale::Gain, 15).on(Card::Named("Bands")),
            param("4 kHz", 6, Scale::Gain, 12).on(Card::Named("Bands")),
            param("8 kHz", 7, Scale::Gain, 9).on(Card::Named("Bands")),
            param("Q", 8, Scale::Named(EQ_Q), 1).on(Card::Named("Bands")),
            level(9).on(Card::Output),
        ],
    },
    EffectType {
        number: 3,
        name: words::ISOLATOR,
        about: "An equalizer that cuts the volume greatly in chosen ranges, for a special effect.",
        group: TypeGroup::ToneDynamics,
        switches: &[],
        controls: &[words::LOW, words::MID, words::HIGH],
        pattern: None,
        settings: &[
            param(words::LOW, 0, Scale::Cut, 60).on(Card::Named("Bands")),
            param(words::MID, 1, Scale::Cut, 60).on(Card::Named("Bands")),
            param(words::HIGH, 2, Scale::Cut, 60).on(Card::Named("Bands")),
            param("Anti-phase low", 3, Scale::Switch, 0).on(Card::Named("Anti-phase")),
            param("Anti-phase low level", 4, Scale::Plain(0, 127), 127)
                .on(Card::Named("Anti-phase")),
            param("Anti-phase mid", 5, Scale::Switch, 0).on(Card::Named("Anti-phase")),
            param("Anti-phase mid level", 6, Scale::Plain(0, 127), 127)
                .on(Card::Named("Anti-phase")),
            param(words::LOW_BOOST, 7, Scale::Switch, 0).on(Card::Named(words::BOOST)),
            param("Low boost level", 8, Scale::Plain(0, 127), 64).on(Card::Named(words::BOOST)),
            level(9).on(Card::Output),
        ],
    },
    EffectType {
        number: 6,
        name: words::STEP_FILTER,
        about: "A filter whose cutoff frequency is modulated in steps, in a pattern you set.",
        group: TypeGroup::Filter,
        switches: &[],
        controls: &[words::RATE, words::ATTACK, words::RESONANCE, RESTART_STEPS],
        pattern: Some(Pattern {
            note: "How far the filter opens at each step, in turn.",
            from: 0,
        }),
        settings: &[
            param("Step 1", 0, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 2", 1, Scale::Plain(0, 127), 32).on(Card::Pattern),
            param("Step 3", 2, Scale::Plain(0, 127), 96).on(Card::Pattern),
            param("Step 4", 3, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 5", 4, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 6", 5, Scale::Plain(0, 127), 32).on(Card::Pattern),
            param("Step 7", 6, Scale::Plain(0, 127), 96).on(Card::Pattern),
            param("Step 8", 7, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 9", 8, Scale::Plain(0, 127), 64).on(Card::Pattern),
            param("Step 10", 9, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 11", 10, Scale::Plain(0, 127), 32).on(Card::Pattern),
            param("Step 12", 11, Scale::Plain(0, 127), 96).on(Card::Pattern),
            param("Step 13", 12, Scale::Plain(0, 127), 0).on(Card::Pattern),
            param("Step 14", 13, Scale::Plain(0, 127), 127).on(Card::Pattern),
            param("Step 15", 14, Scale::Plain(0, 127), 64).on(Card::Pattern),
            param("Step 16", 15, Scale::Plain(0, 127), 32).on(Card::Pattern),
            // A whole bar for the 16 steps, as the slicer's.
            param(words::RATE, 17, Scale::Rate, rate_note(18)).on(Card::Named(words::MODULATION)),
            param(words::ATTACK, 19, Scale::Plain(0, 127), 50).on(Card::Named(words::MODULATION)),
            param(
                words::FILTER,
                20,
                Scale::Named(&[words::LOW_PASS, words::BAND_PASS, words::HIGH_PASS, "Notch"]),
                0,
            )
            .on(Card::Named(words::FILTER)),
            param(
                words::SLOPE,
                21,
                Scale::Named(&["−12 dB", "−24 dB", "−36 dB"]),
                1,
            )
            .on(Card::Named(words::FILTER)),
            param(words::RESONANCE, 22, Scale::Plain(0, 127), 40).on(Card::Named(words::FILTER)),
            param(words::GAIN, 23, Scale::Plain(0, 12), 0).on(Card::Named(words::FILTER)),
            level(24).on(Card::Output),
        ],
    },
    EffectType {
        number: 9,
        name: words::HUMANIZER,
        about: "Adds a vowel character to the sound, making it similar to a human voice.",
        group: TypeGroup::Filter,
        switches: &[(1, 0)],
        controls: &[
            words::DRIVE,
            words::RATE,
            words::DEPTH,
            words::MANUAL,
            words::PAN,
        ],
        pattern: None,
        settings: &[
            param("Drive on", 0, Scale::Switch, 0).on(Card::Named(words::DRIVE)),
            param(words::DRIVE, 1, Scale::Plain(0, 127), 64).on(Card::Named(words::DRIVE)),
            param("Vowel 1", 2, Scale::Named(VOWELS), 0).on(Card::Named("Vowels")),
            param("Vowel 2", 3, Scale::Named(VOWELS), 3).on(Card::Named("Vowels")),
            param(words::RATE, 5, Scale::Rate, 20).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 7, Scale::Plain(0, 127), 127).on(Card::Named(words::MODULATION)),
            param(words::SYNC_TO_NOTES, 8, Scale::Switch, 0).on(Card::Named("Trigger")),
            param(words::THRESHOLD, 9, Scale::Plain(0, 127), 60).on(Card::Named("Trigger")),
            param(words::MANUAL, 10, Scale::Plain(0, 100), 50).on(Card::Named("Vowels")),
            low_gain(11),
            high_gain(12),
            out_pan(13),
            level(14).on(Card::Output),
        ],
    },
    EffectType {
        number: 10,
        name: words::SPEAKER_SIMULATOR,
        about: "Simulates a speaker type and the microphone settings used to record it.",
        group: TypeGroup::DriveAmp,
        switches: &[],
        controls: &[words::MIC_LEVEL, words::DIRECT_LEVEL, words::LEVEL],
        pattern: None,
        settings: &[
            param(words::SPEAKER_TYPE, 0, Scale::Named(SPEAKERS), 8)
                .on(Card::Named(words::SPEAKER)),
            param(words::MIC_DISTANCE, 1, Scale::Named(MIC_DISTANCES), 1)
                .on(Card::Named(words::SPEAKER)),
            param(words::MIC_LEVEL, 2, Scale::Plain(0, 127), 127).on(Card::Named(words::SPEAKER)),
            param(words::DIRECT_LEVEL, 3, Scale::Plain(0, 127), 0).on(Card::Output),
            level(4).on(Card::Output),
        ],
    },
    // The factory sounds' next most used (Parameter Guide pp. 43–57), and
    // a few for ambient and house: long, analog, shuffled and reversed
    // delays, a step pan, chorus into delay, and noise.
    EffectType {
        number: 29,
        name: "3D chorus",
        about: "A chorus with a 3D effect: the chorus sound is positioned 90 degrees left and right.",
        group: TypeGroup::Modulation,
        switches: &[(1, 0)],
        controls: &[words::RATE, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::FILTER, 0, Scale::Named(FILTER_OFF_LOW_HIGH), 0)
                .on(Card::Named(words::FILTER)),
            param(words::CUTOFF, 1, Scale::Frequency, 7).on(Card::Named(words::FILTER)),
            param(words::PRE_DELAY, 2, Scale::PreDelay, 20).on(Card::Named(words::DELAY)),
            param(words::RATE, 4, Scale::Rate, 10).on(Card::Named(words::MODULATION)),
            param(words::DEPTH, 6, Scale::Plain(0, 127), 40).on(Card::Named(words::MODULATION)),
            param(words::PHASE, 7, Scale::Phase, 90).on(Card::Named(words::MODULATION)),
            param(words::OUTPUT_MODE, 8, Scale::Named(OUTPUT_MODES), 0),
            low_gain(9),
            high_gain(10),
            balance(11, 50),
            level(12).on(Card::Output),
        ],
    },
    EffectType {
        number: 78,
        name: words::SYMPATHETIC_RESO,
        about: "Simulates the strings of an acoustic piano resonating in sympathy while the damper pedal is held.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::DEPTH, words::DAMPER],
        pattern: None,
        settings: &[
            param(words::DEPTH, 0, Scale::Plain(0, 127), 110).on(Card::Named(words::RESONANCE)),
            param(words::DAMPER, 1, Scale::Plain(0, 127), 0).on(Card::Named(words::RESONANCE)),
            param("Pre low pass", 2, Scale::Named(THIRDS_BYPASS), 26).on(Card::Named("Input")),
            param("Pre high pass", 3, Scale::Named(BYPASS_THIRDS), 0).on(Card::Named("Input")),
            param("Peak freq", 4, Scale::Frequency, 10).on(Card::Named("Input")),
            param("Peak gain", 5, Scale::Gain, 21).on(Card::Named("Input")),
            param("Peak Q", 6, Scale::Named(EQ_Q), 0).on(Card::Named("Input")),
            param(words::DAMPING, 7, Scale::Named(THIRDS_BYPASS), 24)
                .on(Card::Named(words::RESONANCE)),
            param("Low damping", 8, Scale::Named(BYPASS_THIRDS), 12)
                .on(Card::Named(words::RESONANCE)),
            param("Lid", 9, Scale::Named(&["1", "2", "3", "4", "5", "6"]), 1)
                .on(Card::Named(words::RESONANCE)),
            param("EQ low freq", 10, Scale::Named(&["200 Hz", "400 Hz"]), 0).on(Card::Eq),
            param("EQ low gain", 11, Scale::Gain, 14).on(Card::Eq),
            param("EQ mid freq", 12, Scale::Frequency, 6).on(Card::Eq),
            param("EQ mid gain", 13, Scale::Gain, 14).on(Card::Eq),
            param("EQ mid Q", 14, Scale::Named(EQ_Q), 0).on(Card::Eq),
            param(
                "EQ high freq",
                15,
                Scale::Named(&["2 kHz", "4 kHz", "8 kHz"]),
                2,
            )
            .on(Card::Eq),
            param("EQ high gain", 16, Scale::Gain, 17).on(Card::Eq),
            level(17).on(Card::Output),
        ],
    },
    EffectType {
        number: 41,
        name: words::LIMITER,
        about: "Compresses signals that exceed a set volume level, preventing distortion.",
        group: TypeGroup::ToneDynamics,
        switches: &[],
        controls: &[words::RELEASE, words::THRESHOLD, words::LEVEL],
        pattern: None,
        settings: &[
            param(words::RELEASE, 0, Scale::Plain(0, 127), 32),
            param(words::THRESHOLD, 1, Scale::Plain(0, 127), 64),
            param(
                "Ratio",
                2,
                Scale::Named(&["1.5:1", "2:1", "4:1", "100:1"]),
                2,
            ),
            param(words::POST_GAIN, 3, Scale::Decibels(18), 6),
            low_gain(4),
            high_gain(5),
            level(6).on(Card::Output),
        ],
    },
    EffectType {
        number: 22,
        name: words::VK_ROTARY,
        about: "A rotary speaker with the low end boosted further, as the VK-7's built-in one.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::SPEED, words::BRAKE, words::LEVEL],
        pattern: None,
        settings: &[
            param(words::SPEED, 0, Scale::Named(&["Slow", "Fast"]), 0)
                .on(Card::Named(words::SPEED)),
            param(words::BRAKE, 1, Scale::Switch, 0).on(Card::Named(words::SPEED)),
            param("Woofer slow", 2, Scale::Hz, 8).on(Card::Named("Woofer")),
            param("Woofer fast", 3, Scale::Hz, 140).on(Card::Named("Woofer")),
            param("Woofer up", 4, Scale::Plain(0, 127), 97).on(Card::Named("Woofer")),
            param("Woofer down", 5, Scale::Plain(0, 127), 77).on(Card::Named("Woofer")),
            param("Woofer level", 6, Scale::Plain(0, 127), 107).on(Card::Named("Woofer")),
            param("Tweeter slow", 7, Scale::Hz, 18).on(Card::Named("Tweeter")),
            param("Tweeter fast", 8, Scale::Hz, 170).on(Card::Named("Tweeter")),
            param("Tweeter up", 9, Scale::Plain(0, 127), 107).on(Card::Named("Tweeter")),
            param("Tweeter down", 10, Scale::Plain(0, 127), 87).on(Card::Named("Tweeter")),
            param("Tweeter level", 11, Scale::Plain(0, 127), 127).on(Card::Named("Tweeter")),
            param(words::SPREAD, 12, Scale::Plain(0, 10), 10).on(Card::Named(words::CABINET)),
            low_gain(13),
            high_gain(14),
            param(words::LEVEL, 15, Scale::Plain(0, 127), 107).on(Card::Output),
            param(
                words::CABINET,
                16,
                Scale::Named(&["Standard", "Stack", "Clean"]),
                0,
            )
            .on(Card::Named(words::CABINET)),
        ],
    },
    EffectType {
        number: 38,
        name: words::VS_DISTORTION,
        about: "A distortion that provides heavy distortion.",
        group: TypeGroup::DriveAmp,
        switches: &[(3, 2)],
        controls: &[words::DRIVE, words::TONE, words::PAN],
        pattern: None,
        settings: &[
            param(words::DRIVE, 0, Scale::Plain(0, 127), 127).on(Card::Named(words::DRIVE)),
            param(words::TONE, 1, Scale::Plain(0, 127), 61).on(Card::Named(words::DRIVE)),
            param(words::AMP_ON, 2, Scale::Switch, 1).on(Card::Named(words::DRIVE)),
            param(words::AMP, 3, Scale::Named(AMPS), 3).on(Card::Named(words::DRIVE)),
            low_gain(4),
            high_gain(5),
            out_pan(6),
            param(words::LEVEL, 7, Scale::Plain(0, 127), 80).on(Card::Output),
        ],
    },
    EffectType {
        number: 61,
        name: words::PITCH_SHIFTER,
        about: "A stereo pitch shifter.",
        group: TypeGroup::Pitch,
        switches: &[],
        controls: &[words::PITCH, words::FEEDBACK, words::BALANCE],
        pattern: None,
        settings: &[
            // A fifth up.
            param(words::PITCH, 0, Scale::Offset(24, 36), 31).on(Card::Named(words::PITCH)),
            param(words::FINE, 1, Scale::Cents, 50).on(Card::Named(words::PITCH)),
            param(words::DELAY, 3, Scale::Time, 0).on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 5, Scale::Feedback, 49).on(Card::Named(words::DELAY)),
            low_gain(6),
            high_gain(7),
            balance(8, 50),
            level(9).on(Card::Output),
        ],
    },
    EffectType {
        number: 37,
        name: words::VS_OVERDRIVE,
        about: "An overdrive that provides heavy distortion.",
        group: TypeGroup::DriveAmp,
        switches: &[(3, 2)],
        controls: &[words::DRIVE, words::TONE, words::PAN],
        pattern: None,
        settings: &[
            param(words::DRIVE, 0, Scale::Plain(0, 127), 64).on(Card::Named(words::DRIVE)),
            param(words::TONE, 1, Scale::Plain(0, 127), 64).on(Card::Named(words::DRIVE)),
            param(words::AMP_ON, 2, Scale::Switch, 1).on(Card::Named(words::DRIVE)),
            param(words::AMP, 3, Scale::Named(AMPS), 1).on(Card::Named(words::DRIVE)),
            low_gain(4),
            high_gain(5),
            out_pan(6),
            param(words::LEVEL, 7, Scale::Plain(0, 127), 100).on(Card::Output),
        ],
    },
    EffectType {
        number: 50,
        name: words::REVERSE_DELAY,
        about: "Adds a reversed and delayed sound to the input sound.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &["Reverse feedback", words::FEEDBACK, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::THRESHOLD, 0, Scale::Plain(0, 127), 30).on(Card::Named(words::REVERSE)),
            param("Reverse time", 2, Scale::Time, time_note(15, false))
                .on(Card::Named(words::REVERSE)),
            param("Reverse feedback", 4, Scale::Feedback, 49).on(Card::Named(words::REVERSE)),
            param("Reverse damping", 5, Scale::Damping, 17).on(Card::Named(words::REVERSE)),
            param("Reverse pan", 6, Scale::Pan, 64).on(Card::Named(words::REVERSE)),
            param("Reverse level", 7, Scale::Plain(0, 127), 127).on(Card::Named(words::REVERSE)),
            param("Delay 1", 9, Scale::Time, time_note(12, false)).on(Card::Named("Taps")),
            param("Delay 2", 12, Scale::Time, time_note(15, false)).on(Card::Named("Taps")),
            param("Delay 3", 15, Scale::Time, time_note(15, false)).on(Card::Named("Taps")),
            param(words::FEEDBACK, 17, Scale::Feedback, 54).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 18, Scale::Damping, 17).on(Card::Named(words::FEEDBACK)),
            param("Delay 1 pan", 19, Scale::Pan, 0).on(Card::Named("Taps")),
            param("Delay 2 pan", 20, Scale::Pan, 127).on(Card::Named("Taps")),
            param("Delay 1 level", 21, Scale::Plain(0, 127), 127).on(Card::Named("Taps")),
            param("Delay 2 level", 22, Scale::Plain(0, 127), 64).on(Card::Named("Taps")),
            low_gain(23),
            high_gain(24),
            balance(25, 40),
            level(26).on(Card::Output),
        ],
    },
    EffectType {
        number: 53,
        name: words::ANALOG_DELAY,
        about: "A stereo delay whose delay time can be varied smoothly.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::TIME, words::FEEDBACK, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::TIME, 1, Scale::Time, 400).on(Card::Named(words::DELAY)),
            param(words::ACCELERATION, 3, Scale::Plain(0, 15), 10).on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 4, Scale::Feedback, 69).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 5, Scale::Damping, 10).on(Card::Named(words::FEEDBACK)),
            low_gain(6),
            high_gain(7),
            balance(8, 40),
            level(9).on(Card::Output),
        ],
    },
    EffectType {
        number: 14,
        name: "Infinite phaser",
        about: "A phaser that keeps raising or lowering the frequency at which the sound is modulated.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::SPEED, words::RESONANCE, words::MIX, words::PAN],
        pattern: None,
        settings: &[
            param(words::MODE, 0, Scale::Named(&["1", "2", "3", "4"]), 3)
                .on(Card::Named(words::PHASER)),
            // Up, slowly: −100 to +100, the sign its way.
            param(words::SPEED, 1, Scale::Offset(100, 200), 120).on(Card::Named(words::PHASER)),
            param(words::RESONANCE, 2, Scale::Plain(0, 127), 80).on(Card::Named(words::PHASER)),
            param(words::MIX, 3, Scale::Plain(0, 127), 127).on(Card::Output),
            out_pan(4),
            low_gain(5),
            high_gain(6),
            level(7).on(Card::Output),
        ],
    },
    EffectType {
        number: 44,
        name: words::LONG_DELAY,
        about: "A delay that provides a long delay time.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::FEEDBACK, words::PAN, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::TIME, 1, Scale::LongTime, 1200).on(Card::Named(words::DELAY)),
            param(words::PHASE, 3, Scale::Named(NORMAL_INVERT), 0).on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 4, Scale::Feedback, 69).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 5, Scale::Damping, 12).on(Card::Named(words::FEEDBACK)),
            out_pan(6),
            low_gain(7),
            high_gain(8),
            balance(9, 40),
            level(10).on(Card::Output),
        ],
    },
    EffectType {
        number: 54,
        name: words::ANALOG_LONG_DELAY,
        about: "A delay whose time can be varied smoothly, for an extended delay.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::TIME, words::FEEDBACK, words::PAN, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::TIME, 1, Scale::LongTime, 1200).on(Card::Named(words::DELAY)),
            param(words::ACCELERATION, 3, Scale::Plain(0, 15), 10).on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 4, Scale::Feedback, 69).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 5, Scale::Damping, 10).on(Card::Named(words::FEEDBACK)),
            out_pan(6),
            low_gain(7),
            high_gain(8),
            balance(9, 40),
            level(10).on(Card::Output),
        ],
    },
    EffectType {
        number: 51,
        name: words::SHUFFLE_DELAY,
        about: "Adds a shuffle to the delay sound: a bouncy delay with a swing feel.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::TIME, words::SHUFFLE, words::FEEDBACK, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::TIME, 1, Scale::LongTime, 375).on(Card::Named(words::DELAY)),
            param(words::SHUFFLE, 3, Scale::Plain(0, 100), 60).on(Card::Named(words::DELAY)),
            param(words::ACCELERATION, 4, Scale::Plain(0, 15), 10).on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 5, Scale::Feedback, 59).on(Card::Named(words::FEEDBACK)),
            param(words::DAMPING, 6, Scale::Damping, 17).on(Card::Named(words::FEEDBACK)),
            param("Pan A", 7, Scale::Pan, 0).on(Card::Named("Taps")),
            param("Pan B", 8, Scale::Pan, 127).on(Card::Named("Taps")),
            param("Level A", 9, Scale::Plain(0, 127), 127).on(Card::Named("Taps")),
            param("Level B", 10, Scale::Plain(0, 127), 127).on(Card::Named("Taps")),
            low_gain(11),
            high_gain(12),
            balance(13, 40),
            level(14).on(Card::Output),
        ],
    },
    EffectType {
        number: 19,
        name: words::STEP_PAN,
        about: "Uses a 16-step sequence to vary the panning of the sound.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::RATE, words::ATTACK, RESTART_STEPS],
        pattern: Some(Pattern {
            note: "Where each step sits, in turn: above the line right, below it left.",
            from: 64,
        }),
        settings: &[
            param("Step 1", 0, Scale::Pan, 0).on(Card::Pattern),
            param("Step 2", 1, Scale::Pan, 127).on(Card::Pattern),
            param("Step 3", 2, Scale::Pan, 32).on(Card::Pattern),
            param("Step 4", 3, Scale::Pan, 96).on(Card::Pattern),
            param("Step 5", 4, Scale::Pan, 0).on(Card::Pattern),
            param("Step 6", 5, Scale::Pan, 127).on(Card::Pattern),
            param("Step 7", 6, Scale::Pan, 32).on(Card::Pattern),
            param("Step 8", 7, Scale::Pan, 96).on(Card::Pattern),
            param("Step 9", 8, Scale::Pan, 0).on(Card::Pattern),
            param("Step 10", 9, Scale::Pan, 127).on(Card::Pattern),
            param("Step 11", 10, Scale::Pan, 32).on(Card::Pattern),
            param("Step 12", 11, Scale::Pan, 96).on(Card::Pattern),
            param("Step 13", 12, Scale::Pan, 0).on(Card::Pattern),
            param("Step 14", 13, Scale::Pan, 127).on(Card::Pattern),
            param("Step 15", 14, Scale::Pan, 64).on(Card::Pattern),
            param("Step 16", 15, Scale::Pan, 64).on(Card::Pattern),
            // A whole bar for the 16 steps, as the slicer's.
            param(words::RATE, 17, Scale::Rate, rate_note(18)).on(Card::Named(words::MODULATION)),
            param(words::ATTACK, 19, Scale::Plain(0, 127), 50).on(Card::Named(words::MODULATION)),
            param(words::SYNC_TO_NOTES, 20, Scale::Switch, 0).on(Card::Named("Trigger")),
            param(words::THRESHOLD, 21, Scale::Plain(0, 127), 60).on(Card::Named("Trigger")),
            level(22).on(Card::Output),
        ],
    },
    EffectType {
        number: 75,
        name: "Chorus → delay",
        about: "A chorus, then a delay.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[
            words::RATE,
            words::CHORUS_BALANCE,
            words::FEEDBACK,
            words::DELAY_BALANCE,
        ],
        pattern: None,
        settings: &[
            param(words::PRE_DELAY, 0, Scale::PreDelay, 20).on(Card::Named(words::CHORUS)),
            param(words::RATE, 2, Scale::Rate, 10).on(Card::Named(words::CHORUS)),
            param(words::DEPTH, 4, Scale::Plain(0, 127), 40).on(Card::Named(words::CHORUS)),
            param(words::CHORUS_BALANCE, 5, Scale::Balance, 50).on(Card::Named(words::CHORUS)),
            param(words::TIME, 7, Scale::LongTime, 500).on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 9, Scale::Feedback, 69).on(Card::Named(words::DELAY)),
            param(words::DAMPING, 10, Scale::Damping, 12).on(Card::Named(words::DELAY)),
            param(words::DELAY_BALANCE, 11, Scale::Balance, 30).on(Card::Named(words::DELAY)),
            level(12).on(Card::Output),
        ],
    },
    EffectType {
        number: 56,
        name: words::LO_FI_NOISE,
        about: "A lo-fi effect that adds noise, such as white noise and disc noise.",
        group: TypeGroup::LoFi,
        switches: &[(2, 1)],
        controls: &["Noise level", "Disc level", "Hum level", words::BALANCE],
        pattern: None,
        settings: &[
            param(words::LO_FI, 0, Scale::Named(LOFI), 1).on(Card::Named(words::LO_FI)),
            param(words::POST_FILTER, 1, Scale::Named(FILTER_OFF_LOW_HIGH), 0)
                .on(Card::Named(words::LO_FI)),
            param(words::CUTOFF, 2, Scale::Frequency, 13).on(Card::Named(words::LO_FI)),
            param("Noise type", 3, Scale::Named(&["White", "Pink"]), 1).on(Card::Named("Noise")),
            param("Noise filter", 4, Scale::Damping, 10).on(Card::Named("Noise")),
            param("Noise level", 5, Scale::Plain(0, 127), 20).on(Card::Named("Noise")),
            param(
                "Disc type",
                6,
                Scale::Named(&["LP", "EP", "SP", words::RANDOM]),
                0,
            )
            .on(Card::Named("Disc")),
            param("Disc filter", 7, Scale::Damping, 17).on(Card::Named("Disc")),
            param("Disc level", 8, Scale::Plain(0, 127), 64).on(Card::Named("Disc")),
            param("Hum frequency", 9, Scale::Named(&["50 Hz", "60 Hz"]), 0).on(Card::Named("Hum")),
            param("Hum filter", 10, Scale::Damping, 17).on(Card::Named("Hum")),
            param("Hum level", 11, Scale::Plain(0, 127), 0).on(Card::Named("Hum")),
            low_gain(12),
            high_gain(13),
            balance(14, 100),
            level(15).on(Card::Output),
        ],
    },
    EffectType {
        number: 15,
        name: "Ring mod",
        about: "Applies amplitude modulation to the sound, producing bell-like sounds.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::FREQUENCY, words::SENSITIVITY, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::FREQUENCY, 0, Scale::Plain(0, 127), 60),
            param(words::SENSITIVITY, 1, Scale::Plain(0, 127), 0),
            param(words::POLARITY, 2, Scale::Named(&["Up", "Down"]), 0),
            low_gain(3),
            high_gain(4),
            balance(5, 50),
            level(6).on(Card::Output),
        ],
    },
    EffectType {
        number: 16,
        name: "Step ring mod",
        about: "A ring modulator whose frequency is varied by a 16-step sequence.",
        group: TypeGroup::Modulation,
        switches: &[],
        controls: &[words::RATE, words::ATTACK, words::BALANCE, RESTART_STEPS],
        pattern: Some(Pattern {
            note: "The ring modulator's frequency at each step, in turn.",
            from: 0,
        }),
        settings: &[
            param("Step 1", 0, Scale::Plain(0, 127), 16).on(Card::Pattern),
            param("Step 2", 1, Scale::Plain(0, 127), 64).on(Card::Pattern),
            param("Step 3", 2, Scale::Plain(0, 127), 32).on(Card::Pattern),
            param("Step 4", 3, Scale::Plain(0, 127), 96).on(Card::Pattern),
            param("Step 5", 4, Scale::Plain(0, 127), 16).on(Card::Pattern),
            param("Step 6", 5, Scale::Plain(0, 127), 64).on(Card::Pattern),
            param("Step 7", 6, Scale::Plain(0, 127), 32).on(Card::Pattern),
            param("Step 8", 7, Scale::Plain(0, 127), 96).on(Card::Pattern),
            param("Step 9", 8, Scale::Plain(0, 127), 24).on(Card::Pattern),
            param("Step 10", 9, Scale::Plain(0, 127), 80).on(Card::Pattern),
            param("Step 11", 10, Scale::Plain(0, 127), 48).on(Card::Pattern),
            param("Step 12", 11, Scale::Plain(0, 127), 112).on(Card::Pattern),
            param("Step 13", 12, Scale::Plain(0, 127), 24).on(Card::Pattern),
            param("Step 14", 13, Scale::Plain(0, 127), 80).on(Card::Pattern),
            param("Step 15", 14, Scale::Plain(0, 127), 48).on(Card::Pattern),
            param("Step 16", 15, Scale::Plain(0, 127), 112).on(Card::Pattern),
            // A whole bar for the 16 steps, as the slicer's.
            param(words::RATE, 17, Scale::Rate, rate_note(18)).on(Card::Named(words::MODULATION)),
            param(words::ATTACK, 19, Scale::Plain(0, 127), 50).on(Card::Named(words::MODULATION)),
            low_gain(20),
            high_gain(21),
            balance(22, 50),
            level(23).on(Card::Output),
        ],
    },
    EffectType {
        number: 42,
        name: "Gate",
        about: "Cuts the reverb's decay according to the volume of the sound sent into the effect.",
        group: TypeGroup::ToneDynamics,
        switches: &[],
        controls: &[words::THRESHOLD, words::BALANCE],
        pattern: None,
        settings: &[
            param(words::THRESHOLD, 0, Scale::Plain(0, 127), 70),
            param(words::MODE, 1, Scale::Named(&["Gate", "Duck"]), 0),
            param(words::ATTACK, 2, Scale::Plain(0, 127), 8),
            param("Hold", 3, Scale::Plain(0, 127), 0),
            param(words::RELEASE, 4, Scale::Plain(0, 127), 16),
            balance(5, 100),
            level(6).on(Card::Output),
        ],
    },
    EffectType {
        number: 58,
        name: "Lo-fi radio",
        about: "A lo-fi effect that also generates radio noise.",
        group: TypeGroup::LoFi,
        switches: &[(2, 1)],
        controls: &["Detune", "Noise level", words::BALANCE],
        pattern: None,
        settings: &[
            param(words::LO_FI, 0, Scale::Named(LOFI), 1).on(Card::Named(words::LO_FI)),
            param(words::POST_FILTER, 1, Scale::Named(FILTER_OFF_LOW_HIGH), 0)
                .on(Card::Named(words::LO_FI)),
            param(words::CUTOFF, 2, Scale::Frequency, 13).on(Card::Named(words::LO_FI)),
            param("Detune", 3, Scale::Plain(0, 127), 0).on(Card::Named("Radio")),
            param("Noise level", 4, Scale::Plain(0, 127), 64).on(Card::Named("Radio")),
            low_gain(5),
            high_gain(6),
            balance(7, 100),
            level(8).on(Card::Output),
        ],
    },
    EffectType {
        number: 59,
        name: "Telephone",
        about: "A muffled sound, like that heard through a telephone.",
        group: TypeGroup::LoFi,
        switches: &[],
        controls: &["Voice quality", words::BALANCE],
        pattern: None,
        settings: &[
            param("Voice quality", 0, Scale::Plain(0, 15), 8),
            param(words::TREBLE, 1, Scale::Gain, 15),
            balance(2, 100),
            level(3).on(Card::Output),
        ],
    },
    EffectType {
        number: 60,
        name: "Phonograph",
        about: "Simulates a sound recorded on an analog record and played back on a record player.",
        group: TypeGroup::LoFi,
        switches: &[],
        controls: &["All noise", "All wow & flutter", words::BALANCE],
        pattern: None,
        settings: &[
            param(words::DISTORTION, 0, Scale::Plain(0, 127), 20),
            param("Frequency range", 1, Scale::Plain(0, 127), 64),
            param("Disc type", 2, Scale::Named(&["LP", "EP", "SP"]), 0),
            param("Scratch", 3, Scale::Plain(0, 127), 40).on(Card::Named("Noise")),
            param("Dust", 4, Scale::Plain(0, 127), 40).on(Card::Named("Noise")),
            param("Hiss", 5, Scale::Plain(0, 127), 40).on(Card::Named("Noise")),
            param("All noise", 6, Scale::Plain(0, 127), 64).on(Card::Named("Noise")),
            param("Wow", 7, Scale::Plain(0, 127), 40).on(Card::Named("Wow & flutter")),
            param("Flutter", 8, Scale::Plain(0, 127), 40).on(Card::Named("Wow & flutter")),
            param(words::RANDOM, 9, Scale::Plain(0, 127), 20).on(Card::Named("Wow & flutter")),
            param("All wow & flutter", 10, Scale::Plain(0, 127), 64)
                .on(Card::Named("Wow & flutter")),
            balance(11, 100),
            level(12).on(Card::Output),
        ],
    },
    EffectType {
        number: 63,
        name: "Step pitch shifter",
        about: "A pitch shifter whose amount of shift is varied by a 16-step sequence.",
        group: TypeGroup::Pitch,
        switches: &[],
        controls: &[
            words::RATE,
            words::ATTACK,
            "Gate time",
            words::FEEDBACK,
            words::BALANCE,
            RESTART_STEPS,
        ],
        pattern: Some(Pattern {
            note: "How far each step shifts the pitch, in semitones, in turn: above the line up, below it down.",
            from: 24,
        }),
        settings: &[
            // Octaves and fifths up, then back down past the note.
            param("Step 1", 0, Scale::Offset(24, 36), 24).on(Card::Pattern),
            param("Step 2", 1, Scale::Offset(24, 36), 31).on(Card::Pattern),
            param("Step 3", 2, Scale::Offset(24, 36), 36).on(Card::Pattern),
            param("Step 4", 3, Scale::Offset(24, 36), 31).on(Card::Pattern),
            param("Step 5", 4, Scale::Offset(24, 36), 24).on(Card::Pattern),
            param("Step 6", 5, Scale::Offset(24, 36), 31).on(Card::Pattern),
            param("Step 7", 6, Scale::Offset(24, 36), 36).on(Card::Pattern),
            param("Step 8", 7, Scale::Offset(24, 36), 31).on(Card::Pattern),
            param("Step 9", 8, Scale::Offset(24, 36), 24).on(Card::Pattern),
            param("Step 10", 9, Scale::Offset(24, 36), 28).on(Card::Pattern),
            param("Step 11", 10, Scale::Offset(24, 36), 31).on(Card::Pattern),
            param("Step 12", 11, Scale::Offset(24, 36), 28).on(Card::Pattern),
            param("Step 13", 12, Scale::Offset(24, 36), 24).on(Card::Pattern),
            param("Step 14", 13, Scale::Offset(24, 36), 19).on(Card::Pattern),
            param("Step 15", 14, Scale::Offset(24, 36), 24).on(Card::Pattern),
            param("Step 16", 15, Scale::Offset(24, 36), 12).on(Card::Pattern),
            param(words::RATE, 17, Scale::Rate, rate_note(18)).on(Card::Named(words::MODULATION)),
            param(words::ATTACK, 19, Scale::Plain(0, 127), 50).on(Card::Named(words::MODULATION)),
            param("Gate time", 20, Scale::Plain(0, 127), 100).on(Card::Named(words::MODULATION)),
            param(words::FINE, 21, Scale::Cents, 50).on(Card::Named(words::PITCH)),
            param(words::DELAY, 23, Scale::Time, 0).on(Card::Named(words::DELAY)),
            param(words::FEEDBACK, 25, Scale::Feedback, 49).on(Card::Named(words::DELAY)),
            low_gain(26),
            high_gain(27),
            balance(28, 100),
            level(29).on(Card::Output),
        ],
    },
    EffectType {
        number: 65,
        name: "Gated reverb",
        about: "A reverb whose reverberant sound is cut off before its natural length.",
        group: TypeGroup::DelayReverb,
        switches: &[],
        controls: &[words::BALANCE, words::LEVEL],
        pattern: None,
        settings: &[
            param(
                words::TYPE,
                0,
                Scale::Named(&[words::NORMAL, words::REVERSE, "Sweep left", "Sweep right"]),
                0,
            )
            .on(Card::Named(words::REVERB)),
            param(words::PRE_DELAY, 1, Scale::PreDelay, 0).on(Card::Named(words::REVERB)),
            param("Gate time", 2, Scale::GateTime, 59).on(Card::Named(words::REVERB)),
            low_gain(3),
            high_gain(4),
            balance(5, 50),
            level(6).on(Card::Output),
        ],
    },
    EffectType {
        number: 80,
        name: "Bit crusher",
        about: "Creates a lo-fi sound.",
        group: TypeGroup::LoFi,
        switches: &[],
        controls: &["Sample rate", "Bit reduction", words::FILTER],
        pattern: None,
        settings: &[
            param("Sample rate", 0, Scale::Plain(0, 127), 80),
            param("Bit reduction", 1, Scale::Plain(0, 20), 16),
            param(words::FILTER, 2, Scale::Plain(0, 127), 127),
            // The guide lists no EQ for it, unlike the INTEGRA-7's: Level
            // straight after the filter (to hear on the keyboard).
            level(3).on(Card::Output),
        ],
    },
];

/// The type with Roland's number `number`, if the app offers it.
#[must_use]
pub fn find(number: u8) -> Option<&'static EffectType> {
    TYPES.iter().find(|kind| kind.number == number)
}

/// Roland's highest MFX type number (BIT CRUSHER).
pub const LAST_NUMBER: i16 = 80;

impl EffectType {
    /// The 32 parameters that write this type with these settings (`value`
    /// of each), the rest 0: every one is written, so none is left from
    /// another type. A note value is written as its time or rate at
    /// `tempo` (bpm).
    #[must_use]
    pub fn parameters(&self, value: impl Fn(&Param) -> i16, tempo: i16) -> [i16; PARAMETERS] {
        let mut parameters = [0; PARAMETERS];
        for param in self.settings {
            param.write(param.clamp(value(param)), tempo, &mut parameters);
        }
        parameters
    }

    /// The first slots of the settings set to a note value (`value` of
    /// each): their switch and own value, which a new tempo changes.
    pub fn on_notes(&self, value: impl Fn(&Param) -> i16) -> impl Iterator<Item = Slot> {
        self.settings
            .iter()
            .filter(move |param| param.is_note(param.clamp(value(param))))
            .map(|param| Slot(param.slot.0 - 1))
    }

    /// Its setting at `slot`, if it has one there.
    #[must_use]
    pub fn setting(&self, slot: Slot) -> Option<&'static Param> {
        self.settings.iter().find(|param| param.slot == slot)
    }

    /// The switch `param` needs on to be heard: a filter's cutoff needs
    /// the filter, a speaker's type the speaker. `None` for a setting that
    /// always counts.
    #[must_use]
    pub fn needs(&self, param: &Param) -> Option<Slot> {
        self.switches
            .iter()
            .find(|&&(slot, _)| Slot(slot) == param.slot)
            .map(|&(_, switch)| Slot(switch))
    }

    /// The card `param` is shown in: its own, else the type's, under its
    /// name.
    #[must_use]
    pub const fn card(&self, param: &Param) -> Card {
        match param.card {
            Some(card) => card,
            None => Card::Named(self.name),
        }
    }

    /// Its settings' cards in order, each with its settings: as they
    /// first come, EQ and Output last.
    #[must_use]
    pub fn sections(&self) -> Vec<(Card, Vec<&'static Param>)> {
        let mut sections: Vec<(Card, Vec<&'static Param>)> = Vec::new();
        for param in self.settings {
            let name = self.card(param);
            match sections.iter_mut().find(|(found, _)| *found == name) {
                Some((_, members)) => members.push(param),
                None => sections.push((name, Vec::from([param]))),
            }
        }
        sections.sort_by_key(|&(section, _)| match section {
            Card::Eq => 1,
            Card::Output => 2,
            Card::Pattern | Card::Named(_) => 0,
        });
        sections
    }
}

impl Param {
    /// Shown in `card`, not the type's own.
    #[must_use]
    pub const fn on(self, card: Card) -> Self {
        Self {
            card: Some(card),
            ..self
        }
    }

    /// The lowest and highest values.
    #[must_use]
    pub const fn range(&self) -> (i16, i16) {
        self.scale.range()
    }

    /// `value`, kept within the range.
    #[must_use]
    pub fn clamp(&self, value: i16) -> i16 {
        let (low, high) = self.range();
        value.clamp(low, high)
    }

    /// Its choices' names, for a setting that's a choice.
    #[must_use]
    pub const fn names(&self) -> &'static [&'static str] {
        self.scale.names()
    }

    /// A value in words: [`Scale::text`].
    #[must_use]
    pub fn text(&self, value: i16) -> String {
        self.scale.text(value)
    }

    /// Whether `value` is a note value.
    #[must_use]
    pub fn is_note(&self, value: i16) -> bool {
        self.scale.free().is_some_and(|last| value > last)
    }

    /// Puts `value` among the 32 `parameters`: for a rate or time that can
    /// be a note value, its switch, its own value and its note. A note is
    /// written as its own value at `tempo`, the switch off, the note kept.
    fn write(&self, value: i16, tempo: i16, parameters: &mut [i16; PARAMETERS]) {
        let slot = self.slot.index();
        match self.scale.free() {
            Some(last) if value <= last => {
                parameters[slot - 1] = 0;
                parameters[slot] = value;
            }
            Some(last) => {
                parameters[slot - 1] = 0;
                parameters[slot] = at_tempo(self.scale, value - last - 1, tempo);
                parameters[slot + 1] = value - last - 1;
            }
            None => parameters[slot] = value,
        }
    }
}

impl Scale {
    /// The lowest and highest values.
    #[must_use]
    pub const fn range(self) -> (i16, i16) {
        match self {
            Self::Plain(low, high) => (low, high),
            #[expect(
                clippy::cast_possible_wrap,
                clippy::cast_possible_truncation,
                reason = "a short list"
            )]
            Self::Named(names) => (0, names.len() as i16 - 1),
            Self::Switch => (0, 1),
            Self::Gain => (0, 30),
            Self::Pan => (0, 127),
            Self::Hz => (1, LAST_HZ),
            Self::Rate => (1, rate_note(NOTES.len() - 1)),
            #[expect(
                clippy::cast_possible_wrap,
                clippy::cast_possible_truncation,
                reason = "a short list"
            )]
            Self::Time => (0, LAST_MS + NOTES.len() as i16),
            #[expect(
                clippy::cast_possible_wrap,
                clippy::cast_possible_truncation,
                reason = "a short list"
            )]
            Self::LongTime => (0, LAST_LONG_MS + NOTES.len() as i16),
            Self::Decibels(high) | Self::Offset(_, high) => (0, high),
            Self::Cents | Self::Balance => (0, 100),
            Self::Cut => (0, 64),
            Self::Frequency => (0, 16),
            Self::Damping => (0, 17),
            Self::PreDelay => (0, 125),
            Self::GateTime => (0, 99),
            Self::Phase => (0, 90),
            Self::Feedback => (0, 98),
        }
    }

    /// Its choices' names, for a setting that's a choice.
    #[must_use]
    pub const fn names(self) -> &'static [&'static str] {
        match self {
            Self::Named(names) => names,
            Self::Switch => OFF_ON,
            Self::Plain(..)
            | Self::Gain
            | Self::Pan
            | Self::Hz
            | Self::Rate
            | Self::Time
            | Self::LongTime
            | Self::Decibels(_)
            | Self::Cut
            | Self::Offset(..)
            | Self::Cents
            | Self::Frequency
            | Self::Damping
            | Self::PreDelay
            | Self::GateTime
            | Self::Phase
            | Self::Feedback
            | Self::Balance => &[],
        }
    }

    /// A value in words: `1.50 Hz`, `1/8`, `+3 dB`, `D60:40W`, `Bypass`.
    #[must_use]
    pub fn text(self, value: i16) -> String {
        let note = |index: i16| {
            usize::try_from(index)
                .ok()
                .and_then(|index| NOTES.get(index))
                .copied()
                .unwrap_or_default()
                .into()
        };
        let frequency = |index: i16| {
            usize::try_from(index)
                .ok()
                .and_then(|index| FREQUENCIES.get(index))
                .map_or_else(|| words::BYPASS.into(), |hz| format!("{hz} Hz"))
        };
        if let Some(last) = self.free().filter(|&last| value > last) {
            return note(value - last - 1);
        }
        match self {
            Self::Named(_) | Self::Switch => usize::try_from(value)
                .ok()
                .and_then(|index| self.names().get(index))
                .copied()
                .unwrap_or_default()
                .into(),
            Self::Plain(..) => codec::number(value, false),
            Self::Gain => format!("{} dB", codec::number(value - 15, true)),
            Self::Pan => codec::pan(value),
            Self::Hz | Self::Rate => {
                format!("{}.{:02} Hz", value * 5 / 100, value * 5 % 100)
            }
            Self::Time | Self::LongTime => format!("{value} ms"),
            Self::Decibels(_) => format!("{} dB", codec::number(value, true)),
            Self::Cut => format!("{} dB", codec::number(value - 60, true)),
            Self::Offset(middle, _) => codec::number(value - middle, true),
            Self::Cents => format!("{} cents", codec::number((value - 50) * 2, true)),
            Self::Frequency | Self::Damping => frequency(value),
            Self::GateTime => format!("{} ms", (value + 1) * 5),
            Self::PreDelay => {
                let tenths = pre_delay_tenths(value);
                format!("{}.{} ms", tenths / 10, tenths % 10)
            }
            Self::Phase => format!("{}°", value * 2),
            Self::Feedback => format!("{} %", codec::number(value * 2 - 98, true)),
            Self::Balance => format!("D{}:{}W", 100 - value, value),
        }
    }

    /// For a rate or time that can be a note value: its last own value
    /// (past it, the notes).
    #[must_use]
    pub const fn free(self) -> Option<i16> {
        match self {
            Self::Rate => Some(LAST_HZ),
            Self::Time => Some(LAST_MS),
            Self::LongTime => Some(LAST_LONG_MS),
            Self::Plain(..)
            | Self::Named(_)
            | Self::Switch
            | Self::Gain
            | Self::Pan
            | Self::Hz
            | Self::Decibels(_)
            | Self::Cut
            | Self::Offset(..)
            | Self::Cents
            | Self::Frequency
            | Self::Damping
            | Self::PreDelay
            | Self::GateTime
            | Self::Phase
            | Self::Feedback
            | Self::Balance => None,
        }
    }
}

/// A pre-delay's step in tenths of a millisecond.
const fn pre_delay_tenths(value: i16) -> i16 {
    match value {
        ..50 => value,
        50..60 => 50 + (value - 50) * 5,
        60..100 => 100 + (value - 60) * 10,
        _ => 500 + (value - 100) * 20,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_rate_in_hz_turns_its_note_switch_off_and_keeps_the_note() {
        // A rate at slot 8: its switch at 7 (0 Hz, 1 a note), its note at 9.
        use super::*;
        let rate = param(words::RATE, 8, Scale::Rate, 10);
        let mut parameters = [0; PARAMETERS];
        parameters[7] = 1;
        parameters[9] = 5;
        rate.write(10, 120, &mut parameters);
        assert_eq!(parameters[7..=9], [0, 10, 5]);
        // 1/32 at 120: 16 a second, past 10 Hz. The switch off whatever
        // it was.
        parameters[7] = 1;
        rate.write(LAST_HZ + 1 + 3, 120, &mut parameters);
        assert_eq!(parameters[7..=9], [0, LAST_HZ, 3]);
    }

    #[test]
    fn a_note_value_is_its_time_or_rate_at_the_tempo() {
        let quarter = 12;
        assert_eq!(at_tempo(Scale::Time, quarter, 120), 500);
        assert_eq!(at_tempo(Scale::Time, quarter, 70), 857);
        assert_eq!(at_tempo(Scale::Time, 11, 122), 369, "a dotted eighth");
        assert_eq!(at_tempo(Scale::Time, 13, 120), 667, "a half-note triplet");
        assert_eq!(at_tempo(Scale::Time, 15, 70), LAST_MS, "a half at 70, cut");
        assert_eq!(at_tempo(Scale::LongTime, 15, 70), 1714);
        assert_eq!(at_tempo(Scale::Rate, 9, 120), 80, "an eighth at 120: 4 Hz");
        assert_eq!(at_tempo(Scale::Rate, 21, 60), 3, "two bars at 60: 0.125 Hz");
        assert_eq!(at_tempo(Scale::Rate, 21, 20), 1, "at 20: the slowest");
        assert_eq!(at_tempo(Scale::Rate, 0, 250), LAST_HZ, "the fastest");
    }

    #[test]
    fn each_type_has_its_own_roland_number_which_settings_keep() {
        let mut numbers: alloc::vec::Vec<u8> =
            super::TYPES.iter().map(|kind| kind.number).collect();
        numbers.sort_unstable();
        numbers.dedup();
        assert_eq!(numbers.len(), super::TYPES.len());
        assert!(
            numbers
                .iter()
                .all(|&n| (1..=super::LAST_NUMBER).contains(&i16::from(n)))
        );
    }

    #[test]
    fn every_setting_has_a_card_and_eq_and_output_come_last() {
        for kind in &super::TYPES {
            let sections = kind.sections();
            let count: usize = sections.iter().map(|(_, members)| members.len()).sum();
            assert_eq!(count, kind.settings.len(), "{}", kind.name);
            let names: Vec<&str> = sections.iter().map(|&(card, _)| card.title()).collect();
            let tail: Vec<&str> = names
                .iter()
                .copied()
                .skip_while(|name| !matches!(*name, "EQ" | "Output"))
                .collect();
            assert!(
                tail.iter().all(|name| matches!(*name, "EQ" | "Output")),
                "{}: {names:?}",
                kind.name
            );
        }
    }

    #[test]
    fn each_type_s_cards_are_named_as_editors_name_them() {
        let cards: &[(u8, &[&str])] = &[
            (55, &["Heads", "Echo", "Tape", "EQ", "Output"]),
            (11, &["Phaser", "Modulation", "EQ", "Output"]),
            (43, &["Delay", "Feedback", "EQ", "Output"]),
            (21, &["Speed", "Woofer", "Tweeter", "Output"]),
            (1, &["Low", "Mid 1", "Mid 2", "High", "Output"]),
            (40, &["Compressor", "EQ", "Output"]),
            (26, &["Delay", "Modulation", "Spread", "Output"]),
            (47, &["Delay", "Feedback", "Tap levels", "EQ", "Output"]),
            (52, &["Delay", "Feedback", "Tap levels", "EQ", "Output"]),
            (8, &["Wah", "Modulation", "EQ", "Output"]),
            (39, &["Pre-amp", "Tone", "Speaker", "Output"]),
            (62, &["Voice 1", "Voice 2", "EQ", "Output"]),
            (64, &["Reverb", "EQ", "Output"]),
            (2, &["Bands", "Output"]),
            (3, &["Bands", "Anti-phase", "Boost", "Output"]),
            (6, &["Pattern", "Modulation", "Filter", "Output"]),
            (
                9,
                &["Drive", "Vowels", "Modulation", "Trigger", "EQ", "Output"],
            ),
            (10, &["Speaker", "Output"]),
            (78, &["Resonance", "Input", "EQ", "Output"]),
            (50, &["Reverse", "Taps", "Feedback", "EQ", "Output"]),
            (51, &["Delay", "Feedback", "Taps", "EQ", "Output"]),
            (19, &["Pattern", "Modulation", "Trigger", "Output"]),
            (75, &["Chorus", "Delay", "Output"]),
            (56, &["Lo-fi", "Noise", "Disc", "Hum", "EQ", "Output"]),
            (
                22,
                &["Speed", "Woofer", "Tweeter", "Cabinet", "EQ", "Output"],
            ),
            (61, &["Pitch", "Delay", "EQ", "Output"]),
        ];
        for &(number, want) in cards {
            let kind = super::find(number).unwrap();
            let names: Vec<&str> = kind
                .sections()
                .into_iter()
                .map(|(card, _)| card.title())
                .collect();
            assert_eq!(names, want, "{}", kind.name);
        }
    }

    use super::*;

    /// The parameters with each setting's value by its place in the
    /// type's list, as the Parameter Guide lists them.
    fn by_index(kind: &EffectType, value: impl Fn(usize) -> i16) -> [i16; PARAMETERS] {
        kind.parameters(
            |param| {
                let index = kind.settings.iter().position(|p| core::ptr::eq(p, param));
                value(index.unwrap())
            },
            120,
        )
    }

    fn defaults(kind: &EffectType) -> [i16; PARAMETERS] {
        by_index(kind, |index| kind.settings[index].default)
    }

    #[test]
    fn distortion_writes_as_a_sound_s_own_was_read() {
        // SH Sqr Lead's own, read from a GO:KEYS: drive 111, Built-in,
        // +3 dB low, 0 dB high, centre, level 34.
        let distortion = find(36).unwrap();
        let read = [111, 1, 18, 15, 64, 34];
        let parameters = by_index(distortion, |index| read[index]);
        assert_eq!(parameters[..6], read);
        assert!(parameters[6..].iter().all(|&p| p == 0), "nothing left over");
    }

    #[test]
    fn a_rate_set_to_a_note_writes_its_switch_and_note() {
        // The keyboard's own SUPER FILTER: high pass, −36 dB, cutoff 60,
        // resonance 20, no gain, no sweep, triangle, the rate a note
        // (switch 1, Hz 128, note 18), depth 127, attack 0, level 127.
        let filter = find(5).unwrap();
        let read = [2, 2, 60, 20, 0, 0, 0, 128, 127, 0, 127];
        let mut parameters = by_index(filter, |index| read[index]);
        assert_eq!(parameters[7..10], [0, 128, 0], "in Hz: switch 0");
        let with_note = [2, 2, 60, 20, 0, 0, 0, rate_note(18), 127, 0, 127];
        parameters = by_index(filter, |index| with_note[index]);
        // 1/1 at 120: half a hertz, 10 steps of 0.05, the switch off.
        assert_eq!(parameters[7..10], [0, 10, 18]);
        assert_eq!(
            parameters[..13],
            [2, 2, 60, 20, 0, 0, 0, 0, 10, 18, 127, 0, 127]
        );
    }

    #[test]
    fn a_delay_s_time_is_ms_or_a_note() {
        let delay = find(43).unwrap();
        let parameters = by_index(delay, |index| match index {
            0 => 450,
            1 => LAST_MS + 1 + 12, // a quarter note
            other => delay.settings[other].default,
        });
        assert_eq!(
            parameters[..6],
            [0, 450, 0, 0, 500, 12],
            "1/4 at 120: 500 ms"
        );
        assert_eq!(delay.settings[1].text(LAST_MS + 13), "1/4");
        assert_eq!(delay.settings[0].text(450), "450 ms");
    }

    /// A setting's value as a sound's own `read` parameters hold it: a
    /// rate or time set to a note, its note.
    fn read_value(param: &Param, read: &[i16]) -> i16 {
        let slot = param.slot.index();
        match param.scale.free() {
            Some(last) if read[slot - 1] == 1 => last + 1 + read[slot + 1],
            _ => read[slot],
        }
    }

    /// Factory sounds' effects as read from a GO:KEYS (tools/probes/mfx.py
    /// scan): the type, the sound, its parameters.
    const FACTORY: [(u8, &str, &[i16]); 29] = [
        (1, "88StageGrand", &[1, 19, 4, 15, 0, 10, 15, 0, 1, 15, 127]),
        (4, "Fretless Bs1", &[4, 2, 0, 15, 15, 127]),
        (7, "JUNO Piano 2", &[100, 50, 23, 17, 127]),
        (26, "FM EP 1", &[0, 0, 6, 18, 64, 0, 16, 5, 100, 127]),
        (40, "Crummy Organ", &[0, 100, 4, 18, 15, 127]),
        (
            46,
            "EP Stack",
            &[
                1, 600, 7, 1, 600, 4, 0, 59, 17, 0, 10, 18, 20, 90, 25, 18, 50, 127,
            ],
        ),
        (
            47,
            "AmbientPiano",
            &[
                1, 400, 10, 1, 800, 13, 1, 1200, 15, 64, 16, 127, 127, 127, 15, 15, 15, 127,
            ],
        ),
        (
            52,
            "Himalaya Ice",
            &[
                1, 1800, 9, 1, 1800, 12, 1, 1800, 14, 69, 16, 64, 64, 40, 0, 30, 15, 20, 127,
            ],
        ),
        (
            8,
            "Psycho EP 1",
            &[1, 26, 26, 28, 0, 0, 98, 12, 49, 0, 15, 15, 127],
        ),
        (28, "R&B Organ 1", &[25, 0, 9, 12, 127, 90, 15, 21, 50, 127]),
        (
            39,
            "Dist Bee",
            &[
                1, 4, 83, 127, 2, 127, 127, 50, 12, 0, 1, 12, 1, 127, 0, 64, 57,
            ],
        ),
        (57, "LoFi PercOrg", &[1, 5, 1, 13, 25, 16, 100, 55]),
        (
            62,
            "Sax Sect. 1",
            &[
                24, 47, 0, 21, 12, 49, 0, 127, 24, 55, 0, 40, 12, 49, 127, 127, 15, 15, 50, 127,
            ],
        ),
        (64, "Farewell", &[3, 0, 110, 14, 15, 15, 30, 127]),
        (2, "StageEP Trem", &[13, 15, 19, 15, 19, 17, 16, 19, 0, 127]),
        (3, "Mellow Tron", &[55, 64, 58, 0, 127, 0, 127, 0, 64, 127]),
        (
            6,
            "Trevor's Pad",
            &[
                60, 30, 60, 30, 60, 30, 60, 30, 60, 60, 30, 60, 60, 30, 60, 30, 1, 10, 18, 50, 2,
                2, 40, 0, 127,
            ],
        ),
        (
            9,
            "Green Bullet",
            &[1, 57, 0, 3, 0, 4, 12, 16, 0, 60, 50, 15, 15, 64, 117],
        ),
        (10, "StageCabinet", &[8, 1, 127, 65, 80]),
        (14, "Phase Lead", &[0, 140, 80, 127, 64, 30, 11, 127]),
        (
            22,
            "GT Org Stack",
            &[
                0, 0, 8, 140, 97, 77, 107, 18, 170, 107, 87, 127, 10, 15, 15, 107, 1,
            ],
        ),
        (
            29,
            "Masked Opera",
            &[0, 7, 110, 0, 1, 12, 10, 90, 0, 15, 15, 50, 127],
        ),
        (37, "SuperDistOrg", &[20, 50, 1, 2, 16, 16, 64, 107]),
        (38, "Punker 1", &[127, 61, 1, 3, 22, 15, 64, 91]),
        (41, "Harpsy Clavi", &[32, 64, 3, 12, 15, 15, 45]),
        (
            50,
            "Meditate Pno",
            &[
                30, 1, 600, 15, 49, 17, 64, 127, 1, 300, 12, 1, 600, 15, 1, 600, 15, 54, 17, 0,
                127, 127, 64, 15, 18, 25, 127,
            ],
        ),
        (
            53,
            "Repertition",
            &[0, 250, 12, 10, 59, 17, 15, 15, 50, 127],
        ),
        (61, "Scatter", &[36, 100, 0, 500, 12, 59, 30, 15, 50, 127]),
        (
            78,
            "Warm Tune",
            &[
                110, 0, 26, 0, 10, 21, 0, 24, 12, 1, 0, 14, 6, 14, 0, 2, 30, 127,
            ],
        ),
    ];

    #[test]
    fn the_added_types_write_back_what_factory_sounds_hold() {
        // Each read from a GO:KEYS (tools/probes/mfx.py scan): written back
        // as read, but for a rate or time on a note, written as its own
        // value (the switch off, D-72), and its note while it isn't.
        for (number, sound, read) in FACTORY {
            let kind = find(number).unwrap_or_else(|| panic!("type {number}"));
            let written = by_index(kind, |index| read_value(&kind.settings[index], read));
            for (slot, (&got, &want)) in written.iter().zip(read).enumerate() {
                let ignored = kind.settings.iter().any(|param| {
                    let own = param.slot.index();
                    param.scale.free().is_some()
                        && ((own - 1..=own).contains(&slot) && read[own - 1] == 1
                            || own + 1 == slot && read[own - 1] == 0)
                });
                if !ignored {
                    assert_eq!(got, want, "{sound} ({}) slot {slot}", kind.name);
                }
            }
            assert!(written[read.len()..].iter().all(|&p| p == 0), "{sound}");
        }
    }

    #[test]
    fn each_switch_a_setting_needs_is_one_of_its_type_s() {
        for kind in &TYPES {
            for &(slot, switch) in kind.switches {
                let has = |slot| kind.settings.iter().find(|param| param.slot == Slot(slot));
                assert!(has(slot).is_some(), "{}: slot {slot}", kind.name);
                let switch =
                    has(switch).unwrap_or_else(|| panic!("{}: switch {switch}", kind.name));
                assert_eq!(switch.names().first(), Some(&words::OFF), "{}", kind.name);
            }
        }
    }

    #[test]
    fn every_type_is_in_one_of_the_menu_s_groups() {
        let in_group = |group: &str| -> Vec<&str> {
            TYPES
                .iter()
                .filter(|kind| kind.group.title() == group)
                .map(|kind| kind.name)
                .collect()
        };
        assert_eq!(
            in_group("Filter"),
            ["Super filter", "Auto wah", "Step filter", "Humanizer"]
        );
        assert_eq!(
            in_group("Pitch"),
            [
                "2-voice pitch shifter",
                "Pitch shifter",
                "Step pitch shifter"
            ]
        );
        assert_eq!(
            in_group("Lo-fi"),
            [
                "Lo-fi compress",
                "Lo-fi noise",
                "Lo-fi radio",
                "Telephone",
                "Phonograph",
                "Bit crusher"
            ]
        );
    }

    #[test]
    fn a_type_with_steps_says_what_its_bars_are_and_only_then() {
        for kind in &TYPES {
            let steps = kind
                .settings
                .iter()
                .any(|param| kind.card(param) == Card::Pattern);
            assert_eq!(steps, kind.pattern.is_some(), "{}", kind.name);
        }
    }

    #[test]
    fn every_type_fits_and_its_settings_don_t_overlap() {
        for kind in &TYPES {
            let mut used = [false; PARAMETERS];
            for param in kind.settings {
                let slot = param.slot.index();
                let slots = if param.scale.free().is_some() {
                    slot - 1..=slot + 1
                } else {
                    slot..=slot
                };
                for slot in slots {
                    assert!(
                        !used[slot],
                        "{} {}: slot {slot} twice",
                        kind.name, param.label
                    );
                    used[slot] = true;
                }
                let (low, high) = param.range();
                assert!(
                    (low..=high).contains(&param.default),
                    "{} {}: default out of range",
                    kind.name,
                    param.label
                );
            }
            assert!(find(kind.number).is_some());
            assert_ne!(defaults(kind), [0; PARAMETERS], "{}", kind.name);
        }
    }

    #[test]
    fn values_in_words() {
        let chorus = find(23).unwrap();
        let [_, cutoff, pre_delay, rate, _, phase, low, ..] = chorus.settings else {
            panic!("the chorus's settings");
        };
        assert_eq!(cutoff.text(6), "800 Hz");
        assert_eq!(pre_delay.text(20), "2.0 ms");
        assert_eq!(pre_delay.text(125), "100.0 ms");
        assert_eq!(rate.text(1), "0.05 Hz");
        assert_eq!(rate.text(30), "1.50 Hz");
        assert_eq!(rate.text(200), "10.00 Hz");
        assert_eq!(rate.text(201), "1/64T");
        assert_eq!(phase.text(90), "180°");
        assert_eq!(low.text(18), "+3 dB");
        assert_eq!(low.text(15), "0 dB");
        assert_eq!(chorus.settings[8].text(50), "D50:50W");
        let delay = find(43).unwrap();
        assert_eq!(delay.settings[5].text(59), "+20 %");
        assert_eq!(delay.settings[6].text(17), "Bypass");
        assert_eq!(find(36).unwrap().settings[1].text(1), "Built-in");
    }

    #[test]
    fn values_are_kept_in_range() {
        let tremolo = find(17).unwrap();
        let parameters = by_index(tremolo, |index| if index == 2 { 500 } else { 0 });
        assert_eq!(parameters[4], 127, "depth");
        assert_eq!(parameters[1..4], [0, 1, 0], "rate at least 0.05 Hz");
    }

    #[test]
    fn each_type_s_controls_name_its_own_settings() {
        for kind in &TYPES {
            let controls = kind.controls;
            assert!(!controls.is_empty(), "{}: none", kind.name);
            assert!(
                controls.len() <= 16,
                "{}: Control Assign is 0–16",
                kind.name
            );
            for &label in controls {
                assert!(
                    label == RESTART_STEPS
                        || kind.settings.iter().any(|param| param.label == label),
                    "{}: {label}",
                    kind.name
                );
            }
        }
    }

    #[test]
    fn controls_follow_the_parameter_guide_s_marks() {
        // pp. 40–57, the settings marked #, in order.
        assert_eq!(find(21).unwrap().controls, ["Speed", "Level"], "Rotary");
        assert_eq!(find(43).unwrap().controls, ["Feedback", "Balance"], "Delay");
        assert_eq!(find(36).unwrap().controls, ["Drive", "Pan"], "Distortion");
        assert_eq!(
            find(20).unwrap().controls,
            ["Rate", "Attack", "Shuffle", RESTART_STEPS],
            "Slicer"
        );
        assert_eq!(
            find(61).unwrap().controls,
            ["Pitch", "Feedback", "Balance"],
            "Pitch shifter: Coarse and Fine as one"
        );
        let marked: [(u8, &[&str]); 9] = [
            (15, &["Frequency", "Sensitivity", "Balance"]),
            (16, &["Rate", "Attack", "Balance", RESTART_STEPS]),
            (42, &["Threshold", "Balance"]),
            (58, &["Detune", "Noise level", "Balance"]),
            (59, &["Voice quality", "Balance"]),
            (60, &["All noise", "All wow & flutter", "Balance"]),
            (
                63,
                &[
                    "Rate",
                    "Attack",
                    "Gate time",
                    "Feedback",
                    "Balance",
                    RESTART_STEPS,
                ],
            ),
            (65, &["Balance", "Level"]),
            (80, &["Sample rate", "Bit reduction", "Filter"]),
        ];
        for (number, controls) in marked {
            assert_eq!(find(number).unwrap().controls, controls, "{number}");
        }
    }

    #[test]
    fn the_added_types_are_laid_out_as_the_parameter_guide_lists_them() {
        // pp. 44–57, each setting by its slot in the guide's order: a rate
        // or time that can be a note in the middle of its three, Step 1–16
        // first (as the factory scan found every type laid out).
        let steps = |from: u8| (0..16).map(move |slot| slot + from);
        let laid: [(u8, Vec<u8>); 9] = [
            (15, (0..=6).collect()),
            (16, steps(0).chain([17, 19, 20, 21, 22, 23]).collect()),
            (42, (0..=6).collect()),
            (58, (0..=8).collect()),
            (59, (0..=3).collect()),
            (60, (0..=12).collect()),
            (
                63,
                steps(0)
                    .chain([17, 19, 20, 21, 23, 25, 26, 27, 28, 29])
                    .collect(),
            ),
            (65, (0..=6).collect()),
            (80, (0..=3).collect()),
        ];
        for (number, slots) in laid {
            let kind = find(number).unwrap();
            let got: Vec<u8> = kind.settings.iter().map(|param| param.slot.0).collect();
            assert_eq!(got, slots, "{}", kind.name);
        }
        let free = |number: u8| -> Vec<u8> {
            find(number)
                .unwrap()
                .settings
                .iter()
                .filter(|param| param.scale.free().is_some())
                .map(|param| param.slot.0)
                .collect()
        };
        assert_eq!(free(16), [17], "Step ring mod: the rate");
        assert_eq!(free(63), [17, 23], "Step pitch shifter: rate and delay");
    }
}
