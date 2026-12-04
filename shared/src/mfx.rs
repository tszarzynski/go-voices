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

use alloc::{format, string::String, vec::Vec};

use crate::codec;

/// How many parameters an effect has.
pub const PARAMETERS: usize = 32;

/// One kind of effect.
#[derive(Debug)]
pub struct EffectType {
    /// Roland's number for it (MFX Type).
    pub number: u8,
    /// What the app calls it.
    pub name: &'static str,
    /// Its settings, in the Parameter Guide's order.
    pub settings: &'static [Param],
}

/// One setting of an effect type.
#[derive(Debug)]
pub struct Param {
    /// What the app calls it.
    pub label: &'static str,
    /// Which of the 32 parameters it is (from 0). A rate or time that can be
    /// a note value also takes the one before (its switch) and after (the
    /// note).
    pub slot: u8,
    /// What its values are.
    pub scale: Scale,
    /// Its value until set.
    pub default: i16,
}

/// What a setting's values are, and how each is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    /// From the first to the second, written as they are.
    Plain(i16, i16),
    /// One of these, written as its index.
    Named(&'static [&'static str]),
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
    /// 0 to 180 degrees, written in 2° steps.
    Phase,
    /// −98 to +98 %, written 0–98 in 2 % steps.
    Feedback,
    /// The dry and the effected sound's balance, D100:0W to D0:100W.
    Balance,
}

/// The note values a rate or a time can be set to.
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

/// A rate or time's own value while it's set to a note: one that sounds
/// right if the switch is ever turned back.
const RATE_WHILE_NOTE: i16 = 20;
const TIME_WHILE_NOTE: i16 = 500;

const WAVES: &[&str] = &["Triangle", "Square", "Sine", "Saw up", "Saw down"];
const OFF_ON: &[&str] = &["Off", "On"];
const VOWELS: &[&str] = &["a", "e", "i", "o", "u"];
/// Nearest the speaker first.
const MIC_DISTANCES: &[&str] = &["1", "2", "3"];
/// The guitar amp's and the speaker simulator's cabinets.
const SPEAKERS: &[&str] = &[
    "Small 1",
    "Small 2",
    "Middle",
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
const NORMAL_INVERT: &[&str] = &["Normal", "Invert"];
const AMPS: &[&str] = &["Small", "Built-in", "2-stack", "3-stack"];
const FILTER_OFF_LOW_HIGH: &[&str] = &["Off", "Low pass", "High pass"];
const OUTPUT_MODES: &[&str] = &["Speakers", "Headphones"];
const LOFI: &[&str] = &["1", "2", "3", "4", "5", "6", "7", "8", "9"];
/// 16 Hz to 15 kHz in third-octaves, then none: a low pass's cutoffs.
const THIRDS_BYPASS: &[&str] = &[
    "16 Hz", "20 Hz", "25 Hz", "31.5 Hz", "40 Hz", "50 Hz", "63 Hz", "80 Hz", "100 Hz", "125 Hz",
    "160 Hz", "200 Hz", "250 Hz", "315 Hz", "400 Hz", "500 Hz", "630 Hz", "800 Hz", "1000 Hz",
    "1250 Hz", "1600 Hz", "2000 Hz", "2500 Hz", "3150 Hz", "4000 Hz", "5000 Hz", "6300 Hz",
    "8000 Hz", "10000 Hz", "12500 Hz", "15000 Hz", "Bypass",
];
/// None, then 16 Hz to 15 kHz in third-octaves: a high pass's cutoffs.
const BYPASS_THIRDS: &[&str] = &[
    "Bypass", "16 Hz", "20 Hz", "25 Hz", "31.5 Hz", "40 Hz", "50 Hz", "63 Hz", "80 Hz", "100 Hz",
    "125 Hz", "160 Hz", "200 Hz", "250 Hz", "315 Hz", "400 Hz", "500 Hz", "630 Hz", "800 Hz",
    "1000 Hz", "1250 Hz", "1600 Hz", "2000 Hz", "2500 Hz", "3150 Hz", "4000 Hz", "5000 Hz",
    "6300 Hz", "8000 Hz", "10000 Hz", "12500 Hz", "15000 Hz",
];

const fn param(label: &'static str, slot: u8, scale: Scale, default: i16) -> Param {
    Param {
        label,
        slot,
        scale,
        default,
    }
}

const fn level(slot: u8) -> Param {
    param("Level", slot, Scale::Plain(0, 127), 127)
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
const NORMAL_CROSS: &[&str] = &["Normal", "Cross"];

/// The effects the app offers, in the order it lists them.
pub const TYPES: [EffectType; 47] = [
    EffectType {
        number: 5,
        name: "Super filter",
        settings: &[
            param(
                "Filter",
                0,
                Scale::Named(&["Low pass", "Band pass", "High pass", "Notch"]),
                0,
            ),
            param("Slope", 1, Scale::Named(&["−12 dB", "−24 dB", "−36 dB"]), 1),
            param("Cutoff", 2, Scale::Plain(0, 127), 60),
            param("Resonance", 3, Scale::Plain(0, 127), 40),
            param("Gain", 4, Scale::Plain(0, 12), 0),
            param("Sweep", 5, Scale::Named(OFF_ON), 1),
            param("Wave", 6, Scale::Named(WAVES), 0),
            param("Rate", 8, Scale::Rate, rate_note(15)),
            param("Depth", 10, Scale::Plain(0, 127), 80),
            param("Attack", 11, Scale::Plain(0, 127), 50),
            level(12),
        ],
    },
    EffectType {
        number: 11,
        name: "Phaser",
        settings: &[
            param("Stages", 0, Scale::Named(&["4", "8", "12"]), 2),
            param("Manual", 1, Scale::Plain(0, 127), 64),
            param("Rate", 3, Scale::Rate, 10),
            param("Depth", 5, Scale::Plain(0, 127), 40),
            param("Polarity", 6, Scale::Named(&["Inverse", "Synchro"]), 1),
            param("Resonance", 7, Scale::Plain(0, 127), 40),
            param("Cross feedback", 8, Scale::Feedback, 49),
            param("Mix", 9, Scale::Plain(0, 127), 127),
            param("Low gain", 10, Scale::Gain, 15),
            param("High gain", 11, Scale::Gain, 15),
            level(12),
        ],
    },
    EffectType {
        number: 24,
        name: "Flanger",
        settings: &[
            param("Filter", 0, Scale::Named(FILTER_OFF_LOW_HIGH), 2),
            param("Cutoff", 1, Scale::Frequency, 6),
            param("Pre-delay", 2, Scale::PreDelay, 20),
            param("Rate", 4, Scale::Rate, 10),
            param("Depth", 6, Scale::Plain(0, 127), 40),
            param("Phase", 7, Scale::Phase, 90),
            param("Feedback", 8, Scale::Feedback, 79),
            param("Low gain", 9, Scale::Gain, 15),
            param("High gain", 10, Scale::Gain, 15),
            param("Balance", 11, Scale::Balance, 50),
            level(12),
        ],
    },
    EffectType {
        number: 23,
        name: "Chorus",
        settings: &[
            param("Filter", 0, Scale::Named(FILTER_OFF_LOW_HIGH), 2),
            param("Cutoff", 1, Scale::Frequency, 6),
            param("Pre-delay", 2, Scale::PreDelay, 20),
            param("Rate", 4, Scale::Rate, 10),
            param("Depth", 6, Scale::Plain(0, 127), 30),
            param("Phase", 7, Scale::Phase, 90),
            param("Low gain", 8, Scale::Gain, 15),
            param("High gain", 9, Scale::Gain, 15),
            param("Balance", 10, Scale::Balance, 50),
            level(11),
        ],
    },
    EffectType {
        number: 17,
        name: "Tremolo",
        settings: &[
            param("Wave", 0, Scale::Named(WAVES), 0),
            param("Rate", 2, Scale::Rate, 80),
            param("Depth", 4, Scale::Plain(0, 127), 96),
            param("Low gain", 5, Scale::Gain, 15),
            param("High gain", 6, Scale::Gain, 15),
            level(7),
        ],
    },
    EffectType {
        number: 18,
        name: "Auto pan",
        settings: &[
            param("Wave", 0, Scale::Named(WAVES), 0),
            param("Rate", 2, Scale::Rate, 80),
            param("Depth", 4, Scale::Plain(0, 127), 96),
            param("Low gain", 5, Scale::Gain, 15),
            param("High gain", 6, Scale::Gain, 15),
            level(7),
        ],
    },
    EffectType {
        number: 20,
        name: "Slicer",
        settings: &[
            param("Step 1", 0, Scale::Plain(0, 127), 127),
            param("Step 2", 1, Scale::Plain(0, 127), 0),
            param("Step 3", 2, Scale::Plain(0, 127), 30),
            param("Step 4", 3, Scale::Plain(0, 127), 127),
            param("Step 5", 4, Scale::Plain(0, 127), 127),
            param("Step 6", 5, Scale::Plain(0, 127), 0),
            param("Step 7", 6, Scale::Plain(0, 127), 30),
            param("Step 8", 7, Scale::Plain(0, 127), 0),
            param("Step 9", 8, Scale::Plain(0, 127), 127),
            param("Step 10", 9, Scale::Plain(0, 127), 0),
            param("Step 11", 10, Scale::Plain(0, 127), 30),
            param("Step 12", 11, Scale::Plain(0, 127), 127),
            param("Step 13", 12, Scale::Plain(0, 127), 0),
            param("Step 14", 13, Scale::Plain(0, 127), 0),
            param("Step 15", 14, Scale::Plain(0, 127), 30),
            param("Step 16", 15, Scale::Plain(0, 127), 0),
            // A whole bar for the 16 steps: sixteenths.
            param("Rate", 17, Scale::Rate, rate_note(18)),
            param("Attack", 19, Scale::Plain(0, 127), 50),
            param("Sync to notes", 20, Scale::Named(OFF_ON), 0),
            param("Threshold", 21, Scale::Plain(0, 127), 60),
            param("Mode", 22, Scale::Named(&["Legato", "Slash"]), 0),
            param("Shuffle", 23, Scale::Plain(0, 127), 0),
            level(24),
        ],
    },
    EffectType {
        number: 21,
        name: "Rotary",
        settings: &[
            param("Speed", 0, Scale::Named(&["Slow", "Fast"]), 0),
            param("Woofer slow", 1, Scale::Hz, 8),
            param("Woofer fast", 2, Scale::Hz, 120),
            param("Woofer accel", 3, Scale::Plain(0, 15), 3),
            param("Woofer level", 4, Scale::Plain(0, 127), 127),
            param("Tweeter slow", 5, Scale::Hz, 10),
            param("Tweeter fast", 6, Scale::Hz, 140),
            param("Tweeter accel", 7, Scale::Plain(0, 15), 11),
            param("Tweeter level", 8, Scale::Plain(0, 127), 127),
            param("Separation", 9, Scale::Plain(0, 127), 96),
            level(10),
        ],
    },
    EffectType {
        number: 35,
        name: "Overdrive",
        settings: &[
            param("Drive", 0, Scale::Plain(0, 127), 80),
            param("Amp", 1, Scale::Named(AMPS), 1),
            param("Low gain", 2, Scale::Gain, 15),
            param("High gain", 3, Scale::Gain, 15),
            param("Pan", 4, Scale::Pan, 64),
            param("Level", 5, Scale::Plain(0, 127), 64),
        ],
    },
    EffectType {
        number: 36,
        name: "Distortion",
        settings: &[
            param("Drive", 0, Scale::Plain(0, 127), 80),
            param("Amp", 1, Scale::Named(AMPS), 1),
            param("Low gain", 2, Scale::Gain, 15),
            param("High gain", 3, Scale::Gain, 15),
            param("Pan", 4, Scale::Pan, 64),
            param("Level", 5, Scale::Plain(0, 127), 48),
        ],
    },
    EffectType {
        number: 43,
        name: "Delay",
        settings: &[
            param("Left", 1, Scale::Time, 600),
            param("Right", 4, Scale::Time, 600),
            param("Left phase", 6, Scale::Named(NORMAL_INVERT), 0),
            param("Right phase", 7, Scale::Named(NORMAL_INVERT), 0),
            param("Feedback mode", 8, Scale::Named(NORMAL_CROSS), 0),
            param("Feedback", 9, Scale::Feedback, 59),
            param("Damping", 10, Scale::Damping, 17),
            param("Low gain", 11, Scale::Gain, 15),
            param("High gain", 12, Scale::Gain, 15),
            param("Balance", 13, Scale::Balance, 50),
            level(14),
        ],
    },
    EffectType {
        number: 55,
        name: "Tape echo",
        settings: &[
            param(
                "Heads",
                0,
                Scale::Named(&["S", "M", "L", "S+M", "S+L", "M+L", "S+M+L"]),
                3,
            ),
            param("Repeat rate", 1, Scale::Plain(0, 127), 64),
            param("Intensity", 2, Scale::Plain(0, 127), 60),
            param("Bass", 3, Scale::Gain, 15),
            param("Treble", 4, Scale::Gain, 15),
            param("Head S pan", 5, Scale::Pan, 64),
            param("Head M pan", 6, Scale::Pan, 64),
            param("Head L pan", 7, Scale::Pan, 64),
            param("Distortion", 8, Scale::Plain(0, 5), 1),
            param("Wow rate", 9, Scale::Plain(0, 127), 64),
            param("Wow depth", 10, Scale::Plain(0, 127), 20),
            param("Echo level", 11, Scale::Plain(0, 127), 100),
            param("Direct level", 12, Scale::Plain(0, 127), 127),
            level(13),
        ],
    },
    // Added after the first twelve, the factory sounds' most used: a
    // preset keeps a type by its place in this list, so new ones go last.
    EffectType {
        number: 1,
        name: "Equalizer",
        settings: &[
            param("Low freq", 0, Scale::Named(&["200 Hz", "400 Hz"]), 1),
            param("Low gain", 1, Scale::Gain, 15),
            param("Mid 1 freq", 2, Scale::Frequency, 7),
            param("Mid 1 gain", 3, Scale::Gain, 15),
            param("Mid 1 Q", 4, Scale::Named(EQ_Q), 0),
            param("Mid 2 freq", 5, Scale::Frequency, 10),
            param("Mid 2 gain", 6, Scale::Gain, 15),
            param("Mid 2 Q", 7, Scale::Named(EQ_Q), 0),
            param(
                "High freq",
                8,
                Scale::Named(&["2 kHz", "4 kHz", "8 kHz"]),
                1,
            ),
            param("High gain", 9, Scale::Gain, 15),
            level(10),
        ],
    },
    EffectType {
        number: 4,
        name: "Low boost",
        settings: &[
            param(
                "Frequency",
                0,
                Scale::Named(&[
                    "50 Hz", "56 Hz", "63 Hz", "71 Hz", "80 Hz", "90 Hz", "100 Hz", "112 Hz",
                    "125 Hz",
                ]),
                4,
            ),
            param("Boost", 1, Scale::Decibels(12), 6),
            param("Width", 2, Scale::Named(&["Wide", "Mid", "Narrow"]), 0),
            param("Low gain", 3, Scale::Gain, 15),
            param("High gain", 4, Scale::Gain, 15),
            level(5),
        ],
    },
    EffectType {
        number: 7,
        name: "Enhancer",
        settings: &[
            param("Sensitivity", 0, Scale::Plain(0, 127), 64),
            param("Amount", 1, Scale::Plain(0, 127), 64),
            param("Low gain", 2, Scale::Gain, 15),
            param("High gain", 3, Scale::Gain, 15),
            level(4),
        ],
    },
    EffectType {
        number: 40,
        name: "Compressor",
        settings: &[
            param("Attack", 0, Scale::Plain(0, 127), 20),
            param("Threshold", 1, Scale::Plain(0, 127), 64),
            param("Post gain", 2, Scale::Decibels(18), 6),
            param("Low gain", 3, Scale::Gain, 15),
            param("High gain", 4, Scale::Gain, 15),
            level(5),
        ],
    },
    EffectType {
        number: 26,
        name: "Hexa-chorus",
        settings: &[
            param("Pre-delay", 0, Scale::PreDelay, 20),
            param("Rate", 2, Scale::Rate, 10),
            param("Depth", 4, Scale::Plain(0, 127), 30),
            param("Pre-delay spread", 5, Scale::Plain(0, 20), 0),
            param("Depth spread", 6, Scale::Offset(20, 40), 20),
            param("Pan spread", 7, Scale::Plain(0, 20), 20),
            param("Balance", 8, Scale::Balance, 50),
            level(9),
        ],
    },
    EffectType {
        number: 46,
        name: "Mod delay",
        settings: &[
            param("Left", 1, Scale::Time, time_note(12, false)),
            param("Right", 4, Scale::Time, time_note(12, false)),
            param("Feedback mode", 6, Scale::Named(NORMAL_CROSS), 0),
            param("Feedback", 7, Scale::Feedback, 59),
            param("Damping", 8, Scale::Damping, 17),
            param("Rate", 10, Scale::Rate, 10),
            param("Depth", 12, Scale::Plain(0, 127), 20),
            param("Phase", 13, Scale::Phase, 90),
            param("Low gain", 14, Scale::Gain, 15),
            param("High gain", 15, Scale::Gain, 15),
            param("Balance", 16, Scale::Balance, 50),
            level(17),
        ],
    },
    EffectType {
        number: 47,
        name: "3-tap delay",
        settings: &[
            // An eighth, a quarter and a half, as most factory sounds have.
            param("Left", 1, Scale::LongTime, time_note(9, true)),
            param("Right", 4, Scale::LongTime, time_note(12, true)),
            param("Centre", 7, Scale::LongTime, time_note(15, true)),
            param("Feedback", 9, Scale::Feedback, 59),
            param("Damping", 10, Scale::Damping, 17),
            param("Left level", 11, Scale::Plain(0, 127), 127),
            param("Right level", 12, Scale::Plain(0, 127), 127),
            param("Centre level", 13, Scale::Plain(0, 127), 127),
            param("Low gain", 14, Scale::Gain, 15),
            param("High gain", 15, Scale::Gain, 15),
            param("Balance", 16, Scale::Balance, 50),
            level(17),
        ],
    },
    // The Parameter Guide (p. 52): the 3-tap delay's, placed 90° left and
    // right, with an output mode for speakers or headphones before its EQ.
    // The taps and their levels as most factory sounds have them.
    EffectType {
        number: 52,
        name: "3D delay",
        settings: &[
            param("Left", 1, Scale::LongTime, time_note(9, true)),
            param("Right", 4, Scale::LongTime, time_note(12, true)),
            param("Centre", 7, Scale::LongTime, time_note(15, true)),
            param("Feedback", 9, Scale::Feedback, 59),
            param("Damping", 10, Scale::Damping, 17),
            param("Left level", 11, Scale::Plain(0, 127), 64),
            param("Right level", 12, Scale::Plain(0, 127), 64),
            param("Centre level", 13, Scale::Plain(0, 127), 40),
            param("Output mode", 14, Scale::Named(OUTPUT_MODES), 0),
            param("Low gain", 15, Scale::Gain, 15),
            param("High gain", 16, Scale::Gain, 15),
            param("Balance", 17, Scale::Balance, 50),
            level(18),
        ],
    },
    // Six more from the Parameter Guide (pp. 41–55), each matched to the
    // factory sounds that use it; their defaults as those sounds have
    // them, or enough to hear.
    EffectType {
        number: 8,
        name: "Auto wah",
        settings: &[
            param("Filter", 0, Scale::Named(&["Low pass", "Band pass"]), 1),
            param("Manual", 1, Scale::Plain(0, 127), 60),
            param("Peak", 2, Scale::Plain(0, 127), 50),
            param("Sensitivity", 3, Scale::Plain(0, 127), 0),
            param("Polarity", 4, Scale::Named(&["Up", "Down"]), 0),
            param("Rate", 6, Scale::Rate, 40),
            param("Depth", 8, Scale::Plain(0, 127), 60),
            param("Phase", 9, Scale::Phase, 0),
            param("Low gain", 10, Scale::Gain, 15),
            param("High gain", 11, Scale::Gain, 15),
            level(12),
        ],
    },
    EffectType {
        number: 28,
        name: "Space-D",
        settings: &[
            param("Pre-delay", 0, Scale::PreDelay, 10),
            param("Rate", 2, Scale::Rate, 10),
            param("Depth", 4, Scale::Plain(0, 127), 40),
            param("Phase", 5, Scale::Phase, 90),
            param("Low gain", 6, Scale::Gain, 15),
            param("High gain", 7, Scale::Gain, 15),
            param("Balance", 8, Scale::Balance, 50),
            level(9),
        ],
    },
    EffectType {
        number: 39,
        name: "Guitar amp",
        settings: &[
            param("Pre-amp", 0, Scale::Named(OFF_ON), 1),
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
                    "Distortion",
                    "Fuzz",
                ]),
                11,
            ),
            param("Volume", 2, Scale::Plain(0, 127), 90),
            param("Master", 3, Scale::Plain(0, 127), 100),
            param("Gain", 4, Scale::Named(&["Low", "Middle", "High"]), 1),
            param("Bass", 5, Scale::Plain(0, 127), 64),
            param("Middle", 6, Scale::Plain(0, 127), 64),
            param("Treble", 7, Scale::Plain(0, 127), 75),
            param("Presence", 8, Scale::Plain(0, 127), 0),
            param("Bright", 9, Scale::Named(OFF_ON), 0),
            param("Speaker", 10, Scale::Named(OFF_ON), 1),
            param("Speaker type", 11, Scale::Named(SPEAKERS), 14),
            param("Mic distance", 12, Scale::Named(MIC_DISTANCES), 1),
            param("Mic level", 13, Scale::Plain(0, 127), 127),
            param("Direct level", 14, Scale::Plain(0, 127), 0),
            param("Pan", 15, Scale::Pan, 64),
            param("Level", 16, Scale::Plain(0, 127), 80),
        ],
    },
    EffectType {
        number: 57,
        name: "Lo-fi compress",
        settings: &[
            param(
                "Pre-filter",
                0,
                Scale::Named(&["1 (no compressor)", "2", "3", "4", "5", "6"]),
                5,
            ),
            param("Lo-fi", 1, Scale::Named(LOFI), 5),
            param("Post filter", 2, Scale::Named(FILTER_OFF_LOW_HIGH), 1),
            param("Cutoff", 3, Scale::Frequency, 13),
            param("Low gain", 4, Scale::Gain, 15),
            param("High gain", 5, Scale::Gain, 15),
            param("Balance", 6, Scale::Balance, 100),
            param("Level", 7, Scale::Plain(0, 127), 80),
        ],
    },
    EffectType {
        number: 62,
        name: "2-voice pitch shifter",
        settings: &[
            // An octave up on one side, an octave down on the other.
            param("Pitch 1", 0, Scale::Offset(24, 36), 36),
            param("Fine 1", 1, Scale::Cents, 50),
            param("Delay 1", 3, Scale::Time, 0),
            param("Feedback 1", 5, Scale::Feedback, 49),
            param("Pan 1", 6, Scale::Pan, 0),
            param("Level 1", 7, Scale::Plain(0, 127), 127),
            param("Pitch 2", 8, Scale::Offset(24, 36), 12),
            param("Fine 2", 9, Scale::Cents, 50),
            param("Delay 2", 11, Scale::Time, 0),
            param("Feedback 2", 13, Scale::Feedback, 49),
            param("Pan 2", 14, Scale::Pan, 127),
            param("Level 2", 15, Scale::Plain(0, 127), 127),
            param("Low gain", 16, Scale::Gain, 15),
            param("High gain", 17, Scale::Gain, 15),
            param("Balance", 18, Scale::Balance, 50),
            level(19),
        ],
    },
    // A reverb of its own, apart from the keyboard's shared one.
    EffectType {
        number: 64,
        name: "Room & hall",
        settings: &[
            param(
                "Room",
                0,
                Scale::Named(&["Room 1", "Room 2", "Stage 1", "Stage 2", "Hall 1", "Hall 2"]),
                4,
            ),
            param("Pre-delay", 1, Scale::PreDelay, 0),
            param("Time", 2, Scale::Plain(0, 127), 110),
            param("Damping", 3, Scale::Damping, 17),
            param("Low gain", 4, Scale::Gain, 15),
            param("High gain", 5, Scale::Gain, 15),
            param("Balance", 6, Scale::Balance, 30),
            level(7),
        ],
    },
    // The rest of the guide's filters (pp. 41–43), each matched to a
    // factory sound that uses it.
    EffectType {
        number: 2,
        name: "Spectrum",
        settings: &[
            // A nasal shape: the mids up, the ends down.
            param("250 Hz", 0, Scale::Gain, 9),
            param("500 Hz", 1, Scale::Gain, 15),
            param("1 kHz", 2, Scale::Gain, 24),
            param("1.25 kHz", 3, Scale::Gain, 24),
            param("2 kHz", 4, Scale::Gain, 15),
            param("3.15 kHz", 5, Scale::Gain, 15),
            param("4 kHz", 6, Scale::Gain, 12),
            param("8 kHz", 7, Scale::Gain, 9),
            param("Q", 8, Scale::Named(EQ_Q), 1),
            level(9),
        ],
    },
    EffectType {
        number: 3,
        name: "Isolator",
        settings: &[
            param("Low", 0, Scale::Cut, 60),
            param("Mid", 1, Scale::Cut, 60),
            param("High", 2, Scale::Cut, 60),
            param("Anti-phase low", 3, Scale::Named(OFF_ON), 0),
            param("Anti-phase low level", 4, Scale::Plain(0, 127), 127),
            param("Anti-phase mid", 5, Scale::Named(OFF_ON), 0),
            param("Anti-phase mid level", 6, Scale::Plain(0, 127), 127),
            param("Low boost", 7, Scale::Named(OFF_ON), 0),
            param("Low boost level", 8, Scale::Plain(0, 127), 64),
            level(9),
        ],
    },
    EffectType {
        number: 6,
        name: "Step filter",
        settings: &[
            param("Step 1", 0, Scale::Plain(0, 127), 127),
            param("Step 2", 1, Scale::Plain(0, 127), 32),
            param("Step 3", 2, Scale::Plain(0, 127), 96),
            param("Step 4", 3, Scale::Plain(0, 127), 0),
            param("Step 5", 4, Scale::Plain(0, 127), 127),
            param("Step 6", 5, Scale::Plain(0, 127), 32),
            param("Step 7", 6, Scale::Plain(0, 127), 96),
            param("Step 8", 7, Scale::Plain(0, 127), 0),
            param("Step 9", 8, Scale::Plain(0, 127), 64),
            param("Step 10", 9, Scale::Plain(0, 127), 127),
            param("Step 11", 10, Scale::Plain(0, 127), 32),
            param("Step 12", 11, Scale::Plain(0, 127), 96),
            param("Step 13", 12, Scale::Plain(0, 127), 0),
            param("Step 14", 13, Scale::Plain(0, 127), 127),
            param("Step 15", 14, Scale::Plain(0, 127), 64),
            param("Step 16", 15, Scale::Plain(0, 127), 32),
            // A whole bar for the 16 steps, as the slicer's.
            param("Rate", 17, Scale::Rate, rate_note(18)),
            param("Attack", 19, Scale::Plain(0, 127), 50),
            param(
                "Filter",
                20,
                Scale::Named(&["Low pass", "Band pass", "High pass", "Notch"]),
                0,
            ),
            param(
                "Slope",
                21,
                Scale::Named(&["−12 dB", "−24 dB", "−36 dB"]),
                1,
            ),
            param("Resonance", 22, Scale::Plain(0, 127), 40),
            param("Gain", 23, Scale::Plain(0, 12), 0),
            level(24),
        ],
    },
    EffectType {
        number: 9,
        name: "Humanizer",
        settings: &[
            param("Drive on", 0, Scale::Named(OFF_ON), 0),
            param("Drive", 1, Scale::Plain(0, 127), 64),
            param("Vowel 1", 2, Scale::Named(VOWELS), 0),
            param("Vowel 2", 3, Scale::Named(VOWELS), 3),
            param("Rate", 5, Scale::Rate, 20),
            param("Depth", 7, Scale::Plain(0, 127), 127),
            param("Sync to notes", 8, Scale::Named(OFF_ON), 0),
            param("Threshold", 9, Scale::Plain(0, 127), 60),
            param("Manual", 10, Scale::Plain(0, 100), 50),
            param("Low gain", 11, Scale::Gain, 15),
            param("High gain", 12, Scale::Gain, 15),
            param("Pan", 13, Scale::Pan, 64),
            level(14),
        ],
    },
    EffectType {
        number: 10,
        name: "Speaker simulator",
        settings: &[
            param("Speaker type", 0, Scale::Named(SPEAKERS), 8),
            param("Mic distance", 1, Scale::Named(MIC_DISTANCES), 1),
            param("Mic level", 2, Scale::Plain(0, 127), 127),
            param("Direct level", 3, Scale::Plain(0, 127), 0),
            level(4),
        ],
    },
    // The factory sounds' next most used (Parameter Guide pp. 43–57), and
    // a few for ambient and house: long, analog, shuffled and reversed
    // delays, a step pan, chorus into delay, and noise.
    EffectType {
        number: 29,
        name: "3D chorus",
        settings: &[
            param("Filter", 0, Scale::Named(FILTER_OFF_LOW_HIGH), 0),
            param("Cutoff", 1, Scale::Frequency, 7),
            param("Pre-delay", 2, Scale::PreDelay, 20),
            param("Rate", 4, Scale::Rate, 10),
            param("Depth", 6, Scale::Plain(0, 127), 40),
            param("Phase", 7, Scale::Phase, 90),
            param("Output mode", 8, Scale::Named(OUTPUT_MODES), 0),
            param("Low gain", 9, Scale::Gain, 15),
            param("High gain", 10, Scale::Gain, 15),
            param("Balance", 11, Scale::Balance, 50),
            level(12),
        ],
    },
    EffectType {
        number: 78,
        name: "Sympathetic reso",
        settings: &[
            param("Depth", 0, Scale::Plain(0, 127), 110),
            param("Damper", 1, Scale::Plain(0, 127), 0),
            param("Pre low pass", 2, Scale::Named(THIRDS_BYPASS), 26),
            param("Pre high pass", 3, Scale::Named(BYPASS_THIRDS), 0),
            param("Peak freq", 4, Scale::Frequency, 10),
            param("Peak gain", 5, Scale::Gain, 21),
            param("Peak Q", 6, Scale::Named(EQ_Q), 0),
            param("Damping", 7, Scale::Named(THIRDS_BYPASS), 24),
            param("Low damping", 8, Scale::Named(BYPASS_THIRDS), 12),
            param("Lid", 9, Scale::Named(&["1", "2", "3", "4", "5", "6"]), 1),
            param("EQ low freq", 10, Scale::Named(&["200 Hz", "400 Hz"]), 0),
            param("EQ low gain", 11, Scale::Gain, 14),
            param("EQ mid freq", 12, Scale::Frequency, 6),
            param("EQ mid gain", 13, Scale::Gain, 14),
            param("EQ mid Q", 14, Scale::Named(EQ_Q), 0),
            param(
                "EQ high freq",
                15,
                Scale::Named(&["2 kHz", "4 kHz", "8 kHz"]),
                2,
            ),
            param("EQ high gain", 16, Scale::Gain, 17),
            level(17),
        ],
    },
    EffectType {
        number: 41,
        name: "Limiter",
        settings: &[
            param("Release", 0, Scale::Plain(0, 127), 32),
            param("Threshold", 1, Scale::Plain(0, 127), 64),
            param(
                "Ratio",
                2,
                Scale::Named(&["1.5:1", "2:1", "4:1", "100:1"]),
                2,
            ),
            param("Post gain", 3, Scale::Decibels(18), 6),
            param("Low gain", 4, Scale::Gain, 15),
            param("High gain", 5, Scale::Gain, 15),
            level(6),
        ],
    },
    EffectType {
        number: 22,
        name: "VK rotary",
        settings: &[
            param("Speed", 0, Scale::Named(&["Slow", "Fast"]), 0),
            param("Brake", 1, Scale::Named(OFF_ON), 0),
            param("Woofer slow", 2, Scale::Hz, 8),
            param("Woofer fast", 3, Scale::Hz, 140),
            param("Woofer up", 4, Scale::Plain(0, 127), 97),
            param("Woofer down", 5, Scale::Plain(0, 127), 77),
            param("Woofer level", 6, Scale::Plain(0, 127), 107),
            param("Tweeter slow", 7, Scale::Hz, 18),
            param("Tweeter fast", 8, Scale::Hz, 170),
            param("Tweeter up", 9, Scale::Plain(0, 127), 107),
            param("Tweeter down", 10, Scale::Plain(0, 127), 87),
            param("Tweeter level", 11, Scale::Plain(0, 127), 127),
            param("Spread", 12, Scale::Plain(0, 10), 10),
            param("Low gain", 13, Scale::Gain, 15),
            param("High gain", 14, Scale::Gain, 15),
            param("Level", 15, Scale::Plain(0, 127), 107),
            param(
                "Cabinet",
                16,
                Scale::Named(&["Standard", "Stack", "Clean"]),
                0,
            ),
        ],
    },
    EffectType {
        number: 38,
        name: "VS distortion",
        settings: &[
            param("Drive", 0, Scale::Plain(0, 127), 127),
            param("Tone", 1, Scale::Plain(0, 127), 61),
            param("Amp on", 2, Scale::Named(OFF_ON), 1),
            param("Amp", 3, Scale::Named(AMPS), 3),
            param("Low gain", 4, Scale::Gain, 15),
            param("High gain", 5, Scale::Gain, 15),
            param("Pan", 6, Scale::Pan, 64),
            param("Level", 7, Scale::Plain(0, 127), 80),
        ],
    },
    EffectType {
        number: 61,
        name: "Pitch shifter",
        settings: &[
            // A fifth up.
            param("Pitch", 0, Scale::Offset(24, 36), 31),
            param("Fine", 1, Scale::Cents, 50),
            param("Delay", 3, Scale::Time, 0),
            param("Feedback", 5, Scale::Feedback, 49),
            param("Low gain", 6, Scale::Gain, 15),
            param("High gain", 7, Scale::Gain, 15),
            param("Balance", 8, Scale::Balance, 50),
            level(9),
        ],
    },
    EffectType {
        number: 37,
        name: "VS overdrive",
        settings: &[
            param("Drive", 0, Scale::Plain(0, 127), 64),
            param("Tone", 1, Scale::Plain(0, 127), 64),
            param("Amp on", 2, Scale::Named(OFF_ON), 1),
            param("Amp", 3, Scale::Named(AMPS), 1),
            param("Low gain", 4, Scale::Gain, 15),
            param("High gain", 5, Scale::Gain, 15),
            param("Pan", 6, Scale::Pan, 64),
            param("Level", 7, Scale::Plain(0, 127), 100),
        ],
    },
    EffectType {
        number: 50,
        name: "Reverse delay",
        settings: &[
            param("Threshold", 0, Scale::Plain(0, 127), 30),
            param("Reverse time", 2, Scale::Time, time_note(15, false)),
            param("Reverse feedback", 4, Scale::Feedback, 49),
            param("Reverse damping", 5, Scale::Damping, 17),
            param("Reverse pan", 6, Scale::Pan, 64),
            param("Reverse level", 7, Scale::Plain(0, 127), 127),
            param("Delay 1", 9, Scale::Time, time_note(12, false)),
            param("Delay 2", 12, Scale::Time, time_note(15, false)),
            param("Delay 3", 15, Scale::Time, time_note(15, false)),
            param("Feedback", 17, Scale::Feedback, 54),
            param("Damping", 18, Scale::Damping, 17),
            param("Delay 1 pan", 19, Scale::Pan, 0),
            param("Delay 2 pan", 20, Scale::Pan, 127),
            param("Delay 1 level", 21, Scale::Plain(0, 127), 127),
            param("Delay 2 level", 22, Scale::Plain(0, 127), 64),
            param("Low gain", 23, Scale::Gain, 15),
            param("High gain", 24, Scale::Gain, 15),
            param("Balance", 25, Scale::Balance, 40),
            level(26),
        ],
    },
    EffectType {
        number: 53,
        name: "Analog delay",
        settings: &[
            param("Time", 1, Scale::Time, 400),
            param("Acceleration", 3, Scale::Plain(0, 15), 10),
            param("Feedback", 4, Scale::Feedback, 69),
            param("Damping", 5, Scale::Damping, 10),
            param("Low gain", 6, Scale::Gain, 15),
            param("High gain", 7, Scale::Gain, 15),
            param("Balance", 8, Scale::Balance, 40),
            level(9),
        ],
    },
    EffectType {
        number: 14,
        name: "Infinite phaser",
        settings: &[
            param("Mode", 0, Scale::Named(&["1", "2", "3", "4"]), 3),
            // Up, slowly: −100 to +100, the sign its way.
            param("Speed", 1, Scale::Offset(100, 200), 120),
            param("Resonance", 2, Scale::Plain(0, 127), 80),
            param("Mix", 3, Scale::Plain(0, 127), 127),
            param("Pan", 4, Scale::Pan, 64),
            param("Low gain", 5, Scale::Gain, 15),
            param("High gain", 6, Scale::Gain, 15),
            level(7),
        ],
    },
    EffectType {
        number: 44,
        name: "Long delay",
        settings: &[
            param("Time", 1, Scale::LongTime, 1200),
            param("Phase", 3, Scale::Named(NORMAL_INVERT), 0),
            param("Feedback", 4, Scale::Feedback, 69),
            param("Damping", 5, Scale::Damping, 12),
            param("Pan", 6, Scale::Pan, 64),
            param("Low gain", 7, Scale::Gain, 15),
            param("High gain", 8, Scale::Gain, 15),
            param("Balance", 9, Scale::Balance, 40),
            level(10),
        ],
    },
    EffectType {
        number: 54,
        name: "Analog long delay",
        settings: &[
            param("Time", 1, Scale::LongTime, 1200),
            param("Acceleration", 3, Scale::Plain(0, 15), 10),
            param("Feedback", 4, Scale::Feedback, 69),
            param("Damping", 5, Scale::Damping, 10),
            param("Pan", 6, Scale::Pan, 64),
            param("Low gain", 7, Scale::Gain, 15),
            param("High gain", 8, Scale::Gain, 15),
            param("Balance", 9, Scale::Balance, 40),
            level(10),
        ],
    },
    EffectType {
        number: 51,
        name: "Shuffle delay",
        settings: &[
            param("Time", 1, Scale::LongTime, 375),
            param("Shuffle", 3, Scale::Plain(0, 100), 60),
            param("Acceleration", 4, Scale::Plain(0, 15), 10),
            param("Feedback", 5, Scale::Feedback, 59),
            param("Damping", 6, Scale::Damping, 17),
            param("Pan A", 7, Scale::Pan, 0),
            param("Pan B", 8, Scale::Pan, 127),
            param("Level A", 9, Scale::Plain(0, 127), 127),
            param("Level B", 10, Scale::Plain(0, 127), 127),
            param("Low gain", 11, Scale::Gain, 15),
            param("High gain", 12, Scale::Gain, 15),
            param("Balance", 13, Scale::Balance, 40),
            level(14),
        ],
    },
    EffectType {
        number: 19,
        name: "Step pan",
        settings: &[
            param("Step 1", 0, Scale::Pan, 0),
            param("Step 2", 1, Scale::Pan, 127),
            param("Step 3", 2, Scale::Pan, 32),
            param("Step 4", 3, Scale::Pan, 96),
            param("Step 5", 4, Scale::Pan, 0),
            param("Step 6", 5, Scale::Pan, 127),
            param("Step 7", 6, Scale::Pan, 32),
            param("Step 8", 7, Scale::Pan, 96),
            param("Step 9", 8, Scale::Pan, 0),
            param("Step 10", 9, Scale::Pan, 127),
            param("Step 11", 10, Scale::Pan, 32),
            param("Step 12", 11, Scale::Pan, 96),
            param("Step 13", 12, Scale::Pan, 0),
            param("Step 14", 13, Scale::Pan, 127),
            param("Step 15", 14, Scale::Pan, 64),
            param("Step 16", 15, Scale::Pan, 64),
            // A whole bar for the 16 steps, as the slicer's.
            param("Rate", 17, Scale::Rate, rate_note(18)),
            param("Attack", 19, Scale::Plain(0, 127), 50),
            param("Sync to notes", 20, Scale::Named(OFF_ON), 0),
            param("Threshold", 21, Scale::Plain(0, 127), 60),
            level(22),
        ],
    },
    EffectType {
        number: 75,
        name: "Chorus → delay",
        settings: &[
            param("Pre-delay", 0, Scale::PreDelay, 20),
            param("Rate", 2, Scale::Rate, 10),
            param("Depth", 4, Scale::Plain(0, 127), 40),
            param("Chorus balance", 5, Scale::Balance, 50),
            param("Time", 7, Scale::LongTime, 500),
            param("Feedback", 9, Scale::Feedback, 69),
            param("Damping", 10, Scale::Damping, 12),
            param("Delay balance", 11, Scale::Balance, 30),
            level(12),
        ],
    },
    EffectType {
        number: 56,
        name: "Lo-fi noise",
        settings: &[
            param("Lo-fi", 0, Scale::Named(LOFI), 1),
            param("Post filter", 1, Scale::Named(FILTER_OFF_LOW_HIGH), 0),
            param("Cutoff", 2, Scale::Frequency, 13),
            param("Noise type", 3, Scale::Named(&["White", "Pink"]), 1),
            param("Noise filter", 4, Scale::Damping, 10),
            param("Noise level", 5, Scale::Plain(0, 127), 20),
            param(
                "Disc type",
                6,
                Scale::Named(&["LP", "EP", "SP", "Random"]),
                0,
            ),
            param("Disc filter", 7, Scale::Damping, 17),
            param("Disc level", 8, Scale::Plain(0, 127), 64),
            param("Hum frequency", 9, Scale::Named(&["50 Hz", "60 Hz"]), 0),
            param("Hum filter", 10, Scale::Damping, 17),
            param("Hum level", 11, Scale::Plain(0, 127), 0),
            param("Low gain", 12, Scale::Gain, 15),
            param("High gain", 13, Scale::Gain, 15),
            param("Balance", 14, Scale::Balance, 100),
            level(15),
        ],
    },
];

/// The type menu's groups, in its order.
pub const GROUPS: [&str; 6] = [
    "Filter",
    "Tone & dynamics",
    "Modulation",
    "Drive & amp",
    "Delay & reverb",
    "Pitch",
];

/// The type with Roland's number `number`, if the app offers it.
#[must_use]
pub fn find(number: u8) -> Option<&'static EffectType> {
    TYPES.iter().find(|kind| kind.number == number)
}

impl EffectType {
    /// The 32 parameters that write this type with these settings (`value`
    /// of each, by its index in [`Self::settings`]), the rest 0: every one
    /// is written, so none is left from another type.
    #[must_use]
    pub fn parameters(&self, value: impl Fn(usize) -> i16) -> [i16; PARAMETERS] {
        let mut parameters = [0; PARAMETERS];
        for (index, param) in self.settings.iter().enumerate() {
            param.write(param.clamp(value(index)), &mut parameters);
        }
        parameters
    }

    /// What an effect control can move (its Control Assign 1–4 from 1, in
    /// this order): the settings the Parameter Guide marks `#`, by their
    /// labels, a pitch shifter's Pitch with its Fine (`#1`), and
    /// [`RESTART_STEPS`] for a step sequence. Checked against the
    /// INTEGRA-7 Editor's lists for the types the two share; Overdrive and
    /// Distortion have no Tone here, as the JUNO-DS's lack it.
    #[must_use]
    pub const fn controls(&self) -> &'static [&'static str] {
        match self.number {
            1 => &["Low gain", "High gain", "Level"],
            2 => &["Level"],
            3 => &["Low", "Mid", "High"],
            4 => &["Frequency", "Boost"],
            5 => &["Cutoff", "Resonance", "Rate", "Attack"],
            6 => &["Rate", "Attack", "Resonance", RESTART_STEPS],
            7 => &["Sensitivity", "Amount"],
            8 => &["Manual", "Sensitivity", "Rate", "Depth", "Phase"],
            9 => &["Drive", "Rate", "Depth", "Manual", "Pan"],
            10 => &["Mic level", "Direct level", "Level"],
            11 => &["Manual", "Rate", "Resonance", "Mix"],
            14 => &["Speed", "Resonance", "Mix", "Pan"],
            17 | 18 => &["Rate", "Depth"],
            19 => &["Rate", "Attack", RESTART_STEPS],
            20 => &["Rate", "Attack", "Shuffle", RESTART_STEPS],
            21 => &["Speed", "Level"],
            22 => &["Speed", "Brake", "Level"],
            23 | 26 | 28 | 29 => &["Rate", "Balance"],
            24 => &["Rate", "Feedback", "Balance"],
            35 | 36 => &["Drive", "Pan"],
            37 | 38 => &["Drive", "Tone", "Pan"],
            39 => &["Volume", "Master", "Pan", "Level"],
            40 => &["Attack", "Threshold", "Level"],
            41 => &["Release", "Threshold", "Level"],
            43 | 47 | 52 => &["Feedback", "Balance"],
            44 => &["Feedback", "Pan", "Balance"],
            46 => &["Feedback", "Rate", "Balance"],
            50 => &["Reverse feedback", "Feedback", "Balance"],
            51 => &["Time", "Shuffle", "Feedback", "Balance"],
            53 => &["Time", "Feedback", "Balance"],
            54 => &["Time", "Feedback", "Pan", "Balance"],
            55 => &["Repeat rate", "Intensity", "Echo level", "Direct level"],
            56 => &["Noise level", "Disc level", "Hum level", "Balance"],
            57 => &["Balance", "Level"],
            61 => &["Pitch", "Feedback", "Balance"],
            62 => &[
                "Pitch 1",
                "Feedback 1",
                "Pan 1",
                "Pitch 2",
                "Feedback 2",
                "Pan 2",
                "Balance",
            ],
            64 => &["Time", "Balance"],
            75 => &["Rate", "Chorus balance", "Feedback", "Delay balance"],
            78 => &["Depth", "Damper"],
            _ => &[],
        }
    }

    /// Which of [`GROUPS`] the type menu lists it under.
    #[must_use]
    pub fn group(&self) -> &'static str {
        match self.name {
            "Super filter" | "Auto wah" | "Step filter" | "Humanizer" => GROUPS[0],
            "Equalizer" | "Spectrum" | "Isolator" | "Low boost" | "Enhancer" | "Compressor"
            | "Limiter" => GROUPS[1],
            "Overdrive" | "Distortion" | "VS overdrive" | "VS distortion" | "Guitar amp"
            | "Speaker simulator" | "Lo-fi compress" | "Lo-fi noise" => GROUPS[3],
            "Delay" | "Mod delay" | "3-tap delay" | "3D delay" | "Long delay" | "Analog delay"
            | "Analog long delay" | "Shuffle delay" | "Reverse delay" | "Chorus → delay"
            | "Tape echo" | "Room & hall" | "Sympathetic reso" => GROUPS[4],
            "2-voice pitch shifter" | "Pitch shifter" => GROUPS[5],
            _ => GROUPS[2],
        }
    }

    /// The card setting `param` goes in, as effect editors group them:
    /// what the type is built round (its filter, delay, drive, speakers or
    /// tape), its modulation, then its EQ and output, always last.
    #[must_use]
    pub fn section(&self, param: &Param) -> &'static str {
        match (self.name, param.label) {
            ("Sympathetic reso", label) if label.starts_with("EQ") => "EQ",
            ("Sympathetic reso", label)
                if label.starts_with("Pre") || label.starts_with("Peak") =>
            {
                "Input"
            }
            ("Sympathetic reso", "Depth" | "Damper" | "Damping" | "Low damping" | "Lid") => {
                "Resonance"
            }
            ("Limiter", "Release" | "Threshold" | "Ratio" | "Post gain") => "Limiter",
            ("VK rotary", "Speed" | "Brake") => "Speed",
            ("VK rotary", "Spread" | "Cabinet") => "Cabinet",
            ("VS overdrive" | "VS distortion", "Tone" | "Amp on") => "Drive",
            ("Pitch shifter", "Pitch" | "Fine") => "Pitch",
            ("Reverse delay", label) if label.starts_with("Reverse") || label == "Threshold" => {
                "Reverse"
            }
            ("Reverse delay", label) if label.starts_with("Delay") => "Taps",
            ("Shuffle delay", label) if label.ends_with(" A") || label.ends_with(" B") => "Taps",
            (
                "Long delay" | "Analog delay" | "Analog long delay" | "Shuffle delay",
                "Time" | "Phase" | "Acceleration" | "Shuffle",
            )
            | ("Pitch shifter", "Delay" | "Feedback")
            | ("Chorus → delay", "Time" | "Feedback" | "Damping" | "Delay balance") => "Delay",
            ("Chorus → delay", "Pre-delay" | "Rate" | "Depth" | "Chorus balance") => "Chorus",
            ("Lo-fi noise", label) if label.starts_with("Noise") => "Noise",
            ("Lo-fi noise", label) if label.starts_with("Disc") => "Disc",
            ("Lo-fi noise", label) if label.starts_with("Hum") => "Hum",
            ("Infinite phaser", "Mode" | "Speed" | "Resonance") => "Phaser",
            ("Auto wah", "Filter" | "Manual" | "Peak" | "Sensitivity" | "Polarity") => "Wah",
            ("Guitar amp", "Bass" | "Middle" | "Treble" | "Presence") => "Tone",
            ("Guitar amp", "Speaker")
            | ("Guitar amp" | "Speaker simulator", "Speaker type" | "Mic distance" | "Mic level") => {
                "Speaker"
            }
            ("Guitar amp", "Direct level" | "Pan" | "Level") => "Output",
            ("Guitar amp", _) => "Pre-amp",
            ("Humanizer", "Vowel 1" | "Vowel 2" | "Manual") => "Vowels",
            ("Spectrum", _) if param.label != "Level" => "Bands",
            ("Isolator", "Low" | "Mid" | "High") => "Bands",
            ("Isolator", label) if label.starts_with("Anti-phase") => "Anti-phase",
            ("Isolator", label) if label.starts_with("Low boost") => "Boost",
            (
                "Lo-fi compress" | "Lo-fi noise",
                "Pre-filter" | "Lo-fi" | "Post filter" | "Cutoff",
            ) => "Lo-fi",
            ("2-voice pitch shifter", label) if label.ends_with(" 1") => "Voice 1",
            ("2-voice pitch shifter", label) if label.ends_with(" 2") => "Voice 2",
            ("Room & hall", "Room" | "Pre-delay" | "Time" | "Damping") => "Reverb",
            ("Equalizer", "Low freq" | "Low gain") => "Low",
            ("Equalizer", "High freq" | "High gain") => "High",
            ("Equalizer", label) if label.starts_with("Mid 1") => "Mid 1",
            ("Equalizer", label) if label.starts_with("Mid 2") => "Mid 2",
            ("Compressor", "Attack" | "Threshold" | "Post gain") => "Compressor",
            ("Enhancer", "Sensitivity" | "Amount") => "Enhancer",
            ("Low boost", "Frequency" | "Boost" | "Width") => "Boost",
            (_, label) if label.ends_with("spread") => "Spread",
            ("3-tap delay" | "3D delay", label) if label.ends_with("level") && label != "Level" => {
                "Tap levels"
            }
            ("3D delay", "Output mode") => "Output",
            (_, label) if label.starts_with("Step") => "Pattern",
            (_, label) if label.starts_with("Woofer") => "Woofer",
            (_, label) if label.starts_with("Tweeter") => "Tweeter",
            (_, label)
                if label.starts_with("Head") && !label.ends_with("pan") || label == "Heads" =>
            {
                "Heads"
            }
            (_, "Low gain" | "High gain" | "Bass" | "Treble") => "EQ",
            (
                _,
                "Level" | "Balance" | "Mix" | "Pan" | "Separation" | "Echo level" | "Direct level",
            ) => "Output",
            ("Tape echo", label) if label.ends_with("pan") => "Heads",
            ("Phaser", "Stages" | "Manual" | "Resonance" | "Cross feedback") => "Phaser",
            ("Slicer" | "Humanizer" | "Step pan", "Sync to notes" | "Threshold") => "Trigger",
            ("Slicer", _) => "Slicer",
            ("Rotary", _) => "Speed",
            (
                "Delay" | "Mod delay" | "3-tap delay" | "3D delay" | "Long delay" | "Analog delay"
                | "Analog long delay" | "Shuffle delay" | "Reverse delay",
                "Feedback mode" | "Feedback" | "Damping",
            ) => "Feedback",
            (
                _,
                "Pre-delay" | "Feedback" | "Left" | "Right" | "Centre" | "Left phase"
                | "Right phase",
            ) => "Delay",
            (_, "Filter" | "Slope" | "Cutoff" | "Resonance" | "Gain") => "Filter",
            (_, "Wave" | "Rate" | "Depth" | "Phase" | "Sweep" | "Attack" | "Polarity") => {
                "Modulation"
            }
            (_, "Drive on" | "Drive" | "Amp") => "Drive",
            (_, "Repeat rate" | "Intensity") => "Echo",
            (_, "Distortion" | "Wow rate" | "Wow depth") => "Tape",
            (name, _) => name,
        }
    }

    /// Its settings' cards in order, each with its settings (by index): as
    /// they first come, EQ and Output last.
    #[must_use]
    pub fn sections(&self) -> Vec<(&'static str, Vec<usize>)> {
        let mut sections: Vec<(&'static str, Vec<usize>)> = Vec::new();
        for (index, param) in self.settings.iter().enumerate() {
            let name = self.section(param);
            match sections.iter_mut().find(|(found, _)| *found == name) {
                Some((_, members)) => members.push(index),
                None => sections.push((name, Vec::from([index]))),
            }
        }
        sections.sort_by_key(|&(name, _)| match name {
            "EQ" => 1,
            "Output" => 2,
            _ => 0,
        });
        sections
    }
}

impl Param {
    /// The lowest and highest values.
    #[must_use]
    pub const fn range(&self) -> (i16, i16) {
        match self.scale {
            Scale::Plain(low, high) => (low, high),
            #[expect(
                clippy::cast_possible_wrap,
                clippy::cast_possible_truncation,
                reason = "a short list"
            )]
            Scale::Named(names) => (0, names.len() as i16 - 1),
            Scale::Gain => (0, 30),
            Scale::Pan => (0, 127),
            Scale::Hz => (1, LAST_HZ),
            Scale::Rate => (1, rate_note(NOTES.len() - 1)),
            #[expect(
                clippy::cast_possible_wrap,
                clippy::cast_possible_truncation,
                reason = "a short list"
            )]
            Scale::Time => (0, LAST_MS + NOTES.len() as i16),
            #[expect(
                clippy::cast_possible_wrap,
                clippy::cast_possible_truncation,
                reason = "a short list"
            )]
            Scale::LongTime => (0, LAST_LONG_MS + NOTES.len() as i16),
            Scale::Decibels(high) | Scale::Offset(_, high) => (0, high),
            Scale::Cents | Scale::Balance => (0, 100),
            Scale::Cut => (0, 64),
            Scale::Frequency => (0, 16),
            Scale::Damping => (0, 17),
            Scale::PreDelay => (0, 125),
            Scale::Phase => (0, 90),
            Scale::Feedback => (0, 98),
        }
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
        match self.scale {
            Scale::Named(names) => names,
            _ => &[],
        }
    }

    /// A value in words: `1.50 Hz`, `1/8`, `+3 dB`, `D60:40W`, `Bypass`.
    #[must_use]
    pub fn text(&self, value: i16) -> String {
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
                .map_or_else(|| "Bypass".into(), |hz| format!("{hz} Hz"))
        };
        match self.scale {
            Scale::Named(names) => usize::try_from(value)
                .ok()
                .and_then(|index| names.get(index))
                .copied()
                .unwrap_or_default()
                .into(),
            Scale::Plain(..) => codec::number(value, false),
            Scale::Gain => format!("{} dB", codec::number(value - 15, true)),
            Scale::Pan => codec::pan(value),
            Scale::Rate if value > LAST_HZ => note(value - LAST_HZ - 1),
            Scale::Hz | Scale::Rate => {
                format!("{}.{:02} Hz", value * 5 / 100, value * 5 % 100)
            }
            Scale::Time if value > LAST_MS => note(value - LAST_MS - 1),
            Scale::LongTime if value > LAST_LONG_MS => note(value - LAST_LONG_MS - 1),
            Scale::Time | Scale::LongTime => format!("{value} ms"),
            Scale::Decibels(_) => format!("{} dB", codec::number(value, true)),
            Scale::Cut => format!("{} dB", codec::number(value - 60, true)),
            Scale::Offset(middle, _) => codec::number(value - middle, true),
            Scale::Cents => format!("{} cents", codec::number((value - 50) * 2, true)),
            Scale::Frequency | Scale::Damping => frequency(value),
            Scale::PreDelay => {
                let tenths = pre_delay_tenths(value);
                format!("{}.{} ms", tenths / 10, tenths % 10)
            }
            Scale::Phase => format!("{}°", value * 2),
            Scale::Feedback => format!("{} %", codec::number(value * 2 - 98, true)),
            Scale::Balance => format!("D{}:{}W", 100 - value, value),
        }
    }

    /// Puts `value` among the 32 `parameters`: its switch, its own value
    /// and its note, for a rate or time that can be a note value.
    fn write(&self, value: i16, parameters: &mut [i16; PARAMETERS]) {
        let slot = usize::from(self.slot);
        match self.scale.free() {
            Some((last, _)) if value <= last => {
                parameters[slot - 1] = 0;
                parameters[slot] = value;
            }
            Some((last, own)) => {
                parameters[slot - 1] = 1;
                parameters[slot] = own;
                parameters[slot + 1] = value - last - 1;
            }
            None => parameters[slot] = value,
        }
    }
}

impl Scale {
    /// For a rate or time that can be a note value: its last own value
    /// (past it, the notes), and the own value written while it's a note.
    #[must_use]
    pub const fn free(self) -> Option<(i16, i16)> {
        match self {
            Self::Rate => Some((LAST_HZ, RATE_WHILE_NOTE)),
            Self::Time => Some((LAST_MS, TIME_WHILE_NOTE)),
            Self::LongTime => Some((LAST_LONG_MS, TIME_WHILE_NOTE)),
            _ => None,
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
    fn every_setting_has_a_card_and_eq_and_output_come_last() {
        for kind in &super::TYPES {
            let sections = kind.sections();
            let count: usize = sections.iter().map(|(_, members)| members.len()).sum();
            assert_eq!(count, kind.settings.len(), "{}", kind.name);
            let names: Vec<&str> = sections.iter().map(|&(name, _)| name).collect();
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
            let names: Vec<&str> = kind.sections().into_iter().map(|(name, _)| name).collect();
            assert_eq!(names, want, "{}", kind.name);
        }
    }

    use super::*;

    fn defaults(kind: &EffectType) -> [i16; PARAMETERS] {
        kind.parameters(|index| kind.settings[index].default)
    }

    #[test]
    fn distortion_writes_as_a_sound_s_own_was_read() {
        // SH Sqr Lead's own, read from a GO:KEYS: drive 111, Built-in,
        // +3 dB low, 0 dB high, centre, level 34.
        let distortion = find(36).unwrap();
        let read = [111, 1, 18, 15, 64, 34];
        let parameters = distortion.parameters(|index| read[index]);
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
        let mut parameters = filter.parameters(|index| read[index]);
        assert_eq!(parameters[7..10], [0, 128, 0], "in Hz: switch 0");
        let with_note = [2, 2, 60, 20, 0, 0, 0, rate_note(18), 127, 0, 127];
        parameters = filter.parameters(|index| with_note[index]);
        assert_eq!(parameters[7..10], [1, RATE_WHILE_NOTE, 18]);
        assert_eq!(
            parameters[..13],
            [2, 2, 60, 20, 0, 0, 0, 1, RATE_WHILE_NOTE, 18, 127, 0, 127]
        );
    }

    #[test]
    fn a_delay_s_time_is_ms_or_a_note() {
        let delay = find(43).unwrap();
        let parameters = delay.parameters(|index| match index {
            0 => 450,
            1 => LAST_MS + 1 + 12, // a quarter note
            other => delay.settings[other].default,
        });
        assert_eq!(parameters[..6], [0, 450, 0, 1, TIME_WHILE_NOTE, 12]);
        assert_eq!(delay.settings[1].text(LAST_MS + 13), "1/4");
        assert_eq!(delay.settings[0].text(450), "450 ms");
    }

    /// A setting's value as a sound's own `read` parameters hold it: a
    /// rate or time set to a note, its note.
    fn read_value(param: &Param, read: &[i16]) -> i16 {
        let slot = usize::from(param.slot);
        match param.scale.free() {
            Some((last, _)) if read[slot - 1] == 1 => last + 1 + read[slot + 1],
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
        // as read, but for the half of a rate or time the keyboard ignores:
        // its own value while it's on a note, its note while it isn't.
        for (number, sound, read) in FACTORY {
            let kind = find(number).unwrap_or_else(|| panic!("type {number}"));
            let written = kind.parameters(|index| read_value(&kind.settings[index], read));
            for (slot, (&got, &want)) in written.iter().zip(read).enumerate() {
                let ignored = kind.settings.iter().any(|param| {
                    let own = usize::from(param.slot);
                    param.scale.free().is_some()
                        && (own == slot && read[own - 1] == 1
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
    fn every_type_is_in_one_of_the_menu_s_groups() {
        for kind in &TYPES {
            assert!(GROUPS.contains(&kind.group()), "{}", kind.name);
        }
        let in_group = |group| -> Vec<&str> {
            TYPES
                .iter()
                .filter(|kind| kind.group() == group)
                .map(|kind| kind.name)
                .collect()
        };
        assert_eq!(
            in_group("Filter"),
            ["Super filter", "Auto wah", "Step filter", "Humanizer"]
        );
        assert_eq!(
            in_group("Pitch"),
            ["2-voice pitch shifter", "Pitch shifter"]
        );
    }

    #[test]
    fn every_type_fits_and_its_settings_don_t_overlap() {
        for kind in &TYPES {
            let mut used = [false; PARAMETERS];
            for param in kind.settings {
                let slot = usize::from(param.slot);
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
        let parameters = tremolo.parameters(|index| if index == 2 { 500 } else { 0 });
        assert_eq!(parameters[4], 127, "depth");
        assert_eq!(parameters[1..4], [0, 1, 0], "rate at least 0.05 Hz");
    }

    #[test]
    fn each_type_s_controls_name_its_own_settings() {
        for kind in &TYPES {
            let controls = kind.controls();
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
        assert_eq!(find(21).unwrap().controls(), ["Speed", "Level"], "Rotary");
        assert_eq!(
            find(43).unwrap().controls(),
            ["Feedback", "Balance"],
            "Delay"
        );
        assert_eq!(find(36).unwrap().controls(), ["Drive", "Pan"], "Distortion");
        assert_eq!(
            find(20).unwrap().controls(),
            ["Rate", "Attack", "Shuffle", RESTART_STEPS],
            "Slicer"
        );
        assert_eq!(
            find(61).unwrap().controls(),
            ["Pitch", "Feedback", "Balance"],
            "Pitch shifter: Coarse and Fine as one"
        );
    }
}
