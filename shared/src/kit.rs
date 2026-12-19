#![deny(clippy::wildcard_enum_match_arm)]
//! A part's drum kit: a sound on each key (Roland's drum tones), read from
//! the keyboard and changed there.
//!
//! A kit is the JUNO-DS's "Drum": its common settings (name, level), then a
//! tone for each of 88 keys, A0 to C8 (MIDI 21–108), each with up to four
//! waves (its wave mix table), a pitch envelope, a filter and an amp. The
//! layout is the JUNO-DS MIDI Implementation's "Drum Common" and "Drum
//! Tone"; what was checked on the GO:KEYS is in `docs/notes/plans/drums.md`.

use crate::words;
use alloc::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    string::String,
    vec,
    vec::Vec,
};
use core::{iter, ops::RangeInclusive};

use facet::Facet;
use serde::{Deserialize, Serialize};

use crate::{
    app::Model,
    codec::{self, Choices, Encoding, U7},
    go_keys,
    layers::RETRIES,
    parts,
};

/// The block of the kit's common settings.
pub const COMMON: u8 = 0;

/// The keys a kit has a tone for, as MIDI notes: each one's block.
pub const KEYS: RangeInclusive<u8> = 21..=108;

/// How many keys a kit has.
const KEY_COUNT: usize = 88;

/// The size of one key's tone, in bytes (`01 43` in Roland's 7-bit sizes).
pub const KEY_SIZE: usize = 128 + 0x43;

/// The size of the common settings, in bytes.
pub const COMMON_SIZE: usize = 0x12;

/// A name's bytes, first in the common block and in each key's.
pub const NAME_SIZE: usize = 12;

/// The size of block `block`, in bytes.
#[must_use]
pub const fn block_size(block: u8) -> usize {
    if block == COMMON {
        COMMON_SIZE
    } else {
        KEY_SIZE
    }
}

/// A kit's blocks: the common settings, then each key.
pub fn blocks() -> impl Iterator<Item = u8> {
    iter::once(COMMON).chain(KEYS)
}

/// The keys the GO:KEYS plays with no octave shift, C2 to C7.
const PLAYED: RangeInclusive<u8> = 36..=96;

/// How many of a kit's blocks are asked for at once. Asked all at once
/// (89 requests), the keyboard drops some: the probe, asking one at a time,
/// lost none. Each reply asks for the next.
pub const AT_ONCE: usize = 4;

/// A kit's blocks in the order they're asked for: the common settings, the
/// key shown, the keys the keyboard plays, then the rest.
fn read_order(shown: u8) -> impl Iterator<Item = u8> {
    iter::once(COMMON)
        .chain(KEYS.contains(&shown).then_some(shown))
        .chain(PLAYED.filter(move |&key| key != shown))
        .chain(KEYS.filter(move |&key| key != shown && !PLAYED.contains(&key)))
}

/// Where a byte of a kit is: its block ([`COMMON`], or a key's MIDI note)
/// and its index there.
pub type Place = (u8, u8);

/// Bytes of a kit, by place.
pub type Bytes = BTreeMap<Place, u8>;

/// How many waves a key can stack (Roland's wave mix table).
pub const WAVES: u8 = 4;

/// Where a key's wave `n`'s settings start, and how far apart they are.
const WAVE_FIRST: u8 = 0x21;
const WAVE_SIZE: u8 = 0x1D;

/// The key a kit's editor shows first: C2, the GO:KEYS' lowest, a kick
/// in most kits.
pub const FIRST_SHOWN: u8 = 36;

/// One setting of a kit's key.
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
pub enum KeyControl {
    /// Its volume.
    Level,
    /// The note its waves play at: 60 as recorded, each step a semitone.
    Pitch,
    /// Its pitch in cents.
    Fine,
    /// How far each hit's pitch strays, at random (an index, as a layer's).
    RandomPitch,
    /// Left to right.
    Pan,
    /// How far each hit's pan strays, at random.
    RandomPan,
    /// How far hits alternate left and right.
    AlternatePan,
    /// The keys that cut each other off (a closed hat the open one): 0
    /// none, or a group 1–31.
    MuteGroup,
    /// A hit again while one sounds: both ring (Multi), or the first is cut
    /// (Single).
    AssignType,
    /// Plays through whatever the key's release: a hit, not a held note.
    OneShot,
    /// Whether a held key sustains, or dies away.
    EnvMode,
    /// How velocity picks the waves: off, by their ranges, at random.
    VelocityControl,
    /// How much goes out as it is.
    DryLevel,
    /// How much goes to the chorus.
    ChorusLevel,
    /// How much goes to the reverb.
    ReverbLevel,
    /// How far the pitch envelope bends, in semitones.
    PitchDepth,
    /// The pitch envelope's attack time.
    PitchAttack,
    /// Its decay time.
    PitchDecay,
    /// Its second decay time.
    PitchTime3,
    /// Its release time.
    PitchRelease,
    /// Its pitch at the start, −63 to +63 of its depth.
    PitchLevel0,
    /// After the attack.
    PitchLevel1,
    /// After the decay.
    PitchLevel2,
    /// Held.
    PitchLevel3,
    /// After the release.
    PitchLevel4,
    /// The filter: off, low pass, band pass …
    FilterType,
    /// Where the filter cuts.
    Cutoff,
    /// The peak at the cutoff.
    Resonance,
    /// How much harder hits open the filter.
    CutoffVelocity,
    /// How far the filter envelope moves the cutoff.
    FilterDepth,
    /// The filter envelope's attack time.
    FilterAttack,
    /// Its decay time.
    FilterDecay,
    /// Its second decay time.
    FilterTime3,
    /// Its level at the start.
    FilterLevel0,
    /// After the attack.
    FilterLevel1,
    /// After the decay.
    FilterLevel2,
    /// After the release.
    FilterLevel4,
    /// Its sustain level.
    FilterSustain,
    /// Its release time.
    FilterRelease,
    /// How much harder hits raise the level.
    AmpVelocity,
    /// The amp envelope's attack time.
    AmpAttack,
    /// Its decay time.
    AmpDecay,
    /// Its second decay time.
    AmpTime3,
    /// Its release time.
    AmpRelease,
    /// Its level after the attack.
    AmpLevel1,
    /// Its level after the first decay.
    AmpLevel2,
    /// Its sustain level.
    AmpSustain,
    /// A wave plays, or not.
    WaveSwitch,
    /// Which wave: its number in its group.
    Wave,
    /// The wave's group (1 for the keyboard's own).
    WaveGroup,
    /// A stereo pair's right wave, 0 for none.
    WaveRight,
    /// The wave's group type: the keyboard's own (0).
    WaveGroupType,
    /// The wave's gain: −6, 0, +6 or +12 dB.
    WaveGain,
    /// The wave's pitch in semitones.
    WaveCoarse,
    /// The wave's pitch in cents.
    WaveFine,
    /// The wave left to right.
    WavePan,
    /// The wave's volume.
    WaveLevel,
    /// The softest hit it plays at.
    WaveVelocityLow,
    /// The hardest.
    WaveVelocityHigh,
}

/// Where a key setting is: in the key's tone, or in one of its waves'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    /// In the key's tone.
    Key(u8),
    /// In wave n's settings, from where they start.
    Wave(u8),
}

impl KeyControl {
    /// Where it is and how it's written: the one table of where each key
    /// setting lives (Roland's "Drum Tone"; `01 xx` is 128 + xx).
    const fn spec(self) -> (At, Encoding) {
        use Encoding::{Byte, Signed, Word};
        match self {
            Self::AssignType => (At::Key(0x0C), Byte),
            Self::MuteGroup => (At::Key(0x0D), Byte),
            Self::Level => (At::Key(0x0E), Byte),
            Self::Pitch => (At::Key(0x0F), Byte),
            Self::Fine => (At::Key(0x10), Signed),
            Self::RandomPitch => (At::Key(0x11), Byte),
            Self::Pan => (At::Key(0x12), Byte),
            Self::RandomPan => (At::Key(0x13), Byte),
            Self::AlternatePan => (At::Key(0x14), Signed),
            Self::EnvMode => (At::Key(0x15), Byte),
            Self::DryLevel => (At::Key(0x16), Byte),
            Self::ChorusLevel => (At::Key(0x17), Byte),
            Self::ReverbLevel => (At::Key(0x18), Byte),
            Self::VelocityControl => (At::Key(0x20), Byte),
            Self::WaveSwitch => (At::Wave(0x00), Byte),
            Self::Wave => (At::Wave(0x06), Word),
            Self::WaveGroup => (At::Wave(0x02), Word),
            Self::WaveRight => (At::Wave(0x0A), Word),
            Self::WaveGroupType => (At::Wave(0x01), Byte),
            Self::WaveGain => (At::Wave(0x0E), Byte),
            Self::WaveCoarse => (At::Wave(0x13), Signed),
            Self::WaveFine => (At::Wave(0x14), Signed),
            Self::WavePan => (At::Wave(0x15), Byte),
            Self::WaveLevel => (At::Wave(0x18), Byte),
            Self::WaveVelocityLow => (At::Wave(0x19), Byte),
            Self::WaveVelocityHigh => (At::Wave(0x1A), Byte),
            Self::PitchDepth => (At::Key(128 + 0x15), Signed),
            Self::PitchAttack => (At::Key(128 + 0x19), Byte),
            Self::PitchDecay => (At::Key(128 + 0x1A), Byte),
            Self::PitchTime3 => (At::Key(128 + 0x1B), Byte),
            Self::PitchRelease => (At::Key(128 + 0x1C), Byte),
            Self::PitchLevel0 => (At::Key(128 + 0x1D), Signed),
            Self::PitchLevel1 => (At::Key(128 + 0x1E), Signed),
            Self::PitchLevel2 => (At::Key(128 + 0x1F), Signed),
            Self::PitchLevel3 => (At::Key(128 + 0x20), Signed),
            Self::PitchLevel4 => (At::Key(128 + 0x21), Signed),
            Self::FilterType => (At::Key(128 + 0x22), Byte),
            Self::Cutoff => (At::Key(128 + 0x23), Byte),
            Self::CutoffVelocity => (At::Key(128 + 0x25), Signed),
            Self::Resonance => (At::Key(128 + 0x26), Byte),
            Self::FilterDepth => (At::Key(128 + 0x28), Signed),
            Self::FilterAttack => (At::Key(128 + 0x2D), Byte),
            Self::FilterDecay => (At::Key(128 + 0x2E), Byte),
            Self::FilterTime3 => (At::Key(128 + 0x2F), Byte),
            Self::FilterLevel0 => (At::Key(128 + 0x31), Byte),
            Self::FilterLevel1 => (At::Key(128 + 0x32), Byte),
            Self::FilterLevel2 => (At::Key(128 + 0x33), Byte),
            Self::FilterLevel4 => (At::Key(128 + 0x35), Byte),
            Self::FilterRelease => (At::Key(128 + 0x30), Byte),
            Self::FilterSustain => (At::Key(128 + 0x34), Byte),
            Self::AmpVelocity => (At::Key(128 + 0x37), Signed),
            Self::AmpAttack => (At::Key(128 + 0x3A), Byte),
            Self::AmpDecay => (At::Key(128 + 0x3B), Byte),
            Self::AmpTime3 => (At::Key(128 + 0x3C), Byte),
            Self::AmpRelease => (At::Key(128 + 0x3D), Byte),
            Self::AmpLevel1 => (At::Key(128 + 0x3E), Byte),
            Self::AmpLevel2 => (At::Key(128 + 0x3F), Byte),
            Self::AmpSustain => (At::Key(128 + 0x40), Byte),
            Self::OneShot => (At::Key(128 + 0x41), Byte),
        }
    }

    /// What it does, for its tooltip.
    #[must_use]
    pub const fn help(self) -> &'static str {
        match self {
            Self::Level => "The drum's volume.",
            Self::Pitch => {
                "The note its waves play at: lower for a deeper drum, higher for a tighter one. C4 plays them as recorded."
            }
            Self::Fine => "Its pitch in cents, to tune it between notes.",
            Self::RandomPitch => {
                "Each hit a little off in pitch, at random: less mechanical repeats."
            }
            Self::Pan => "Where it sits, left to right.",
            Self::RandomPan => "Each hit placed somewhere else, at random.",
            Self::AlternatePan => "Hits swap sides, left then right; L starts on the other side.",
            Self::MuteGroup => {
                "Keys in the same choke group cut each other off: an open hi-hat stopped by the closed one. None plays over the others."
            }
            Self::AssignType => {
                "Hit again while it rings: Multi lets both ring, Single stops the first."
            }
            Self::OneShot => {
                "On: it plays to its end however short you hold the key. Off: it stops when you let go, after its release."
            }
            Self::EnvMode => {
                "Dies away: it fades on its own, held or not. Sustains: it holds while the key does."
            }
            Self::VelocityControl => {
                "Which of its waves a hit plays: Off plays them all, On picks by how hard you hit (each wave's softest and hardest), Random one at random."
            }
            Self::DryLevel => "How much of it goes straight out, past the part's effect.",
            Self::ChorusLevel => "How much goes to the chorus.",
            Self::ReverbLevel => "How much goes to the reverb.",
            Self::PitchDepth => {
                "How far the pitch envelope bends it, up to an octave either way: a falling kick's thump, a laser zap."
            }
            Self::PitchAttack => "How long the pitch takes to reach its peak.",
            Self::PitchDecay => "How long it takes from the peak to the break.",
            Self::PitchTime3 => "How long the pitch takes from the break to the sustain.",
            Self::PitchRelease => "How long after you let go the pitch takes to reach its end.",
            Self::PitchLevel0 => "The pitch it starts at, as a share of the depth.",
            Self::PitchLevel1 => "The pitch at its peak.",
            Self::PitchLevel2 => "The pitch at the break.",
            Self::PitchLevel3 => "The pitch it holds at.",
            Self::PitchLevel4 => "The pitch it ends at.",
            Self::FilterType => {
                "The filter: low pass darkens it, high pass thins it, band pass leaves the middle, peaking boosts at the cutoff."
            }
            Self::Cutoff => "Where the filter cuts.",
            Self::Resonance => "A peak at the cutoff: more for a ringing, synthetic edge.",
            Self::CutoffVelocity => "How much harder hits open the filter: brighter when hit hard.",
            Self::FilterDepth => {
                "How far the filter envelope moves the cutoff; negative moves it down."
            }
            Self::FilterAttack => "How long the filter takes to open to its peak.",
            Self::FilterDecay => "How long from the peak to the break.",
            Self::FilterTime3 => "How long from the break to the sustain.",
            Self::FilterRelease => "How long after you let go it takes to reach its end.",
            Self::FilterLevel0 => "Where the cutoff starts.",
            Self::FilterLevel1 => "Where it peaks.",
            Self::FilterLevel2 => "Where it is at the break.",
            Self::FilterSustain => "Where it holds.",
            Self::FilterLevel4 => "Where it ends.",
            Self::AmpVelocity => "How much louder harder hits are; 0 plays every hit the same.",
            Self::AmpAttack => {
                "How long it takes to reach its peak: 0 for a hard hit, more to fade it in."
            }
            Self::AmpDecay => "How long from the peak to the break: short for a tight drum.",
            Self::AmpTime3 => "How long from the break to the sustain: the tail.",
            Self::AmpRelease => "How long it rings after you let go (with One-shot off).",
            Self::AmpLevel1 => "Its level at the peak.",
            Self::AmpLevel2 => "Its level at the break.",
            Self::AmpSustain => "The level it holds at (with Held on Sustains).",
            Self::WaveSwitch => "This wave plays, or not. A drum can stack up to four.",
            Self::WaveGain => "The wave's gain, before its level.",
            Self::WaveCoarse => "This wave's pitch in semitones, from the drum's.",
            Self::WaveFine => "This wave's pitch in cents.",
            Self::WavePan => "Where this wave sits, left to right.",
            Self::WaveLevel => "This wave's volume, in the drum.",
            Self::WaveVelocityLow => "The softest hit it plays at, with Waves by velocity on.",
            Self::WaveVelocityHigh => "The hardest.",
            Self::Wave | Self::WaveGroup | Self::WaveRight | Self::WaveGroupType => "",
        }
    }

    /// Roland's name for it, as in the JUNO-DS's manuals.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Roland's name, where it has one: none for the rest"
    )]
    pub const fn roland(self) -> Option<&'static str> {
        match self {
            Self::Level => Some("Tone Level"),
            Self::Pitch => Some("Tone Coarse Tune"),
            Self::Fine => Some("Tone Fine Tune"),
            Self::RandomPitch => Some("Tone Random Pitch Depth"),
            Self::Pan => Some("Tone Pan"),
            Self::RandomPan => Some("Tone Random Pan Depth"),
            Self::AlternatePan => Some("Tone Alternate Pan Depth"),
            Self::MuteGroup => Some("Mute Group"),
            Self::AssignType => Some("Assign Type"),
            Self::OneShot => Some("One Shot Mode"),
            Self::EnvMode => Some("Tone Env Mode"),
            Self::VelocityControl => Some("WMT Velocity Control"),
            Self::DryLevel => Some("Tone Dry Send Level"),
            Self::ChorusLevel => Some("Tone Chorus Send Level"),
            Self::ReverbLevel => Some("Tone Reverb Send Level"),
            Self::PitchDepth => Some("Pitch Env Depth"),
            Self::PitchAttack => Some("Pitch Env Time 1"),
            Self::PitchDecay => Some("Pitch Env Time 2"),
            Self::PitchTime3 => Some("Pitch Env Time 3"),
            Self::PitchRelease => Some("Pitch Env Time 4"),
            Self::PitchLevel0 => Some("Pitch Env Level 0"),
            Self::PitchLevel1 => Some("Pitch Env Level 1"),
            Self::PitchLevel2 => Some("Pitch Env Level 2"),
            Self::PitchLevel3 => Some("Pitch Env Level 3"),
            Self::PitchLevel4 => Some("Pitch Env Level 4"),
            Self::FilterType => Some("TVF Filter Type"),
            Self::Cutoff => Some("TVF Cutoff Frequency"),
            Self::Resonance => Some("TVF Resonance"),
            Self::CutoffVelocity => Some("TVF Cutoff Velocity Sens"),
            Self::FilterDepth => Some("TVF Env Depth"),
            Self::FilterAttack => Some("TVF Env Time 1"),
            Self::FilterDecay => Some("TVF Env Time 2"),
            Self::FilterTime3 => Some("TVF Env Time 3"),
            Self::FilterRelease => Some("TVF Env Time 4"),
            Self::FilterLevel0 => Some("TVF Env Level 0"),
            Self::FilterLevel1 => Some("TVF Env Level 1"),
            Self::FilterLevel2 => Some("TVF Env Level 2"),
            Self::FilterSustain => Some("TVF Env Level 3"),
            Self::FilterLevel4 => Some("TVF Env Level 4"),
            Self::AmpVelocity => Some("TVA Level Velocity Sens"),
            Self::AmpAttack => Some("TVA Env Time 1"),
            Self::AmpDecay => Some("TVA Env Time 2"),
            Self::AmpTime3 => Some("TVA Env Time 3"),
            Self::AmpRelease => Some("TVA Env Time 4"),
            Self::AmpLevel1 => Some("TVA Env Level 1"),
            Self::AmpLevel2 => Some("TVA Env Level 2"),
            Self::AmpSustain => Some("TVA Env Level 3"),
            Self::WaveSwitch => Some("WMT Wave Switch"),
            Self::WaveGain => Some("WMT Wave Gain"),
            Self::WaveCoarse => Some("WMT Wave Coarse Tune"),
            Self::WaveFine => Some("WMT Wave Fine Tune"),
            Self::WavePan => Some("WMT Wave Pan"),
            Self::WaveLevel => Some("WMT Wave Level"),
            Self::WaveVelocityLow => Some("WMT Velocity Range Lower"),
            Self::WaveVelocityHigh => Some("WMT Velocity Range Upper"),
            _ => None,
        }
    }

    /// A setting of each of the key's waves, not of the key.
    #[must_use]
    pub const fn of_wave(self) -> bool {
        matches!(self.spec().0, At::Wave(_))
    }

    /// Where its first byte is, on key `key`, for wave `wave` (0–3; only
    /// a wave's setting looks at it).
    const fn place(self, key: u8, wave: u8) -> Place {
        match self.spec().0 {
            At::Key(index) => (key, index),
            At::Wave(index) => (key, WAVE_FIRST + WAVE_SIZE * wave + index),
        }
    }

    /// Every byte it takes, on key `key` for wave `wave`.
    fn places(self, key: u8, wave: u8) -> impl Iterator<Item = Place> {
        let (block, first) = self.place(key, wave);
        (0..self.spec().1.size()).map(move |n| (block, first + n))
    }

    /// The lowest and highest values.
    #[must_use]
    pub const fn range(self) -> (i16, i16) {
        match self {
            Self::AssignType | Self::OneShot | Self::EnvMode | Self::WaveSwitch => (0, 1),
            Self::VelocityControl => (0, 2),
            Self::WaveGain => (0, 3),
            Self::MuteGroup => (0, 31),
            Self::RandomPitch => (0, 30),
            Self::RandomPan => (0, 63),
            Self::Fine | Self::WaveFine => (-50, 50),
            Self::WaveCoarse => (-48, 48),
            Self::PitchDepth => (-12, 12),
            Self::FilterType => (0, 6),
            Self::AlternatePan
            | Self::CutoffVelocity
            | Self::FilterDepth
            | Self::AmpVelocity
            | Self::PitchLevel0
            | Self::PitchLevel1
            | Self::PitchLevel2
            | Self::PitchLevel3
            | Self::PitchLevel4 => (-63, 63),
            Self::WaveVelocityLow | Self::WaveVelocityHigh => (1, 127),
            Self::Wave | Self::WaveGroup | Self::WaveRight => (0, 16383),
            Self::Level
            | Self::Pitch
            | Self::Pan
            | Self::DryLevel
            | Self::ChorusLevel
            | Self::ReverbLevel
            | Self::PitchAttack
            | Self::PitchDecay
            | Self::PitchTime3
            | Self::PitchRelease
            | Self::Cutoff
            | Self::Resonance
            | Self::FilterAttack
            | Self::FilterDecay
            | Self::FilterTime3
            | Self::FilterLevel0
            | Self::FilterLevel1
            | Self::FilterLevel2
            | Self::FilterLevel4
            | Self::FilterSustain
            | Self::FilterRelease
            | Self::AmpAttack
            | Self::AmpDecay
            | Self::AmpTime3
            | Self::AmpRelease
            | Self::AmpLevel1
            | Self::AmpLevel2
            | Self::AmpSustain
            | Self::WaveGroupType
            | Self::WavePan
            | Self::WaveLevel => (0, 127),
        }
    }

    /// The choices, for a setting that's a choice rather than a knob.
    #[must_use]
    pub const fn choices(self) -> Choices {
        use Choices::Named;
        match self {
            Self::AssignType => Named(&["Multi", "Single"]),
            Self::OneShot | Self::WaveSwitch => Choices::Switch(&[words::OFF, words::ON]),
            Self::EnvMode => Named(&[words::DIES_AWAY, words::SUSTAINS]),
            Self::VelocityControl => Named(&[words::OFF, words::ON, words::RANDOM]),
            Self::WaveGain => Named(&["−6 dB", "0 dB", "+6 dB", "+12 dB"]),
            Self::FilterType => Named(&[
                words::OFF,
                words::LOW_PASS,
                words::BAND_PASS,
                words::HIGH_PASS,
                words::PEAKING,
                words::LOW_PASS_2,
                words::LOW_PASS_3,
            ]),
            Self::Level
            | Self::Pitch
            | Self::Fine
            | Self::RandomPitch
            | Self::Pan
            | Self::RandomPan
            | Self::AlternatePan
            | Self::MuteGroup
            | Self::DryLevel
            | Self::ChorusLevel
            | Self::ReverbLevel
            | Self::PitchDepth
            | Self::PitchAttack
            | Self::PitchDecay
            | Self::PitchTime3
            | Self::PitchRelease
            | Self::PitchLevel0
            | Self::PitchLevel1
            | Self::PitchLevel2
            | Self::PitchLevel3
            | Self::PitchLevel4
            | Self::Cutoff
            | Self::Resonance
            | Self::CutoffVelocity
            | Self::FilterDepth
            | Self::FilterAttack
            | Self::FilterDecay
            | Self::FilterTime3
            | Self::FilterLevel0
            | Self::FilterLevel1
            | Self::FilterLevel2
            | Self::FilterLevel4
            | Self::FilterSustain
            | Self::FilterRelease
            | Self::AmpVelocity
            | Self::AmpAttack
            | Self::AmpDecay
            | Self::AmpTime3
            | Self::AmpRelease
            | Self::AmpLevel1
            | Self::AmpLevel2
            | Self::AmpSustain
            | Self::Wave
            | Self::WaveGroup
            | Self::WaveRight
            | Self::WaveGroupType
            | Self::WaveCoarse
            | Self::WaveFine
            | Self::WavePan
            | Self::WaveLevel
            | Self::WaveVelocityLow
            | Self::WaveVelocityHigh => Choices::None,
        }
    }

    /// What to call it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Level | Self::WaveLevel => words::LEVEL,
            Self::Pitch => words::PITCH,
            Self::Fine | Self::WaveFine => words::FINE,
            Self::RandomPitch => "Random pitch",
            Self::Pan | Self::WavePan => words::PAN,
            Self::RandomPan => "Random pan",
            Self::AlternatePan => "Alternate pan",
            Self::MuteGroup => "Choke group",
            Self::AssignType => "Hit again",
            Self::OneShot => "One-shot",
            Self::EnvMode => "Held",
            Self::VelocityControl => "Waves by velocity",
            Self::DryLevel => words::DRY,
            Self::ChorusLevel => words::CHORUS,
            Self::ReverbLevel => words::REVERB,
            Self::PitchDepth | Self::FilterDepth => words::DEPTH,
            Self::PitchAttack | Self::FilterAttack | Self::AmpAttack => words::ATTACK,
            Self::PitchDecay | Self::FilterDecay | Self::AmpDecay => words::DECAY,
            Self::AmpTime3 | Self::FilterTime3 | Self::PitchTime3 => words::DECAY_2,
            Self::FilterSustain | Self::AmpSustain | Self::PitchLevel3 => words::SUSTAIN,
            Self::FilterRelease | Self::AmpRelease | Self::PitchRelease => words::RELEASE,
            Self::FilterLevel0 | Self::PitchLevel0 => words::START,
            Self::AmpLevel1 | Self::FilterLevel1 | Self::PitchLevel1 => words::PEAK,
            Self::AmpLevel2 | Self::FilterLevel2 | Self::PitchLevel2 => words::BREAK,
            Self::FilterLevel4 | Self::PitchLevel4 => words::END,
            Self::FilterType => words::TYPE,
            Self::Cutoff => words::CUTOFF,
            Self::Resonance => words::RESONANCE,
            Self::CutoffVelocity | Self::AmpVelocity => words::VELOCITY,
            Self::WaveSwitch => words::ON,
            Self::Wave => words::WAVE,
            Self::WaveGroup => "Group",
            Self::WaveRight => "Right wave",
            Self::WaveGroupType => "Group type",
            Self::WaveGain => words::GAIN,
            Self::WaveCoarse => words::COARSE,
            Self::WaveVelocityLow => words::SOFTEST,
            Self::WaveVelocityHigh => words::HARDEST,
        }
    }

    /// A value in words: a choice's name, the pitch as a note, a pan as
    /// L/R, a signed amount with its sign.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "words for a value: the plain number for the rest"
    )]
    pub fn text(self, value: i16) -> String {
        if let Some(name) = self.choices().name(value) {
            return name.into();
        }
        match self {
            Self::Pitch => go_keys::note_name(u8::try_from(value).unwrap_or_default()),
            Self::Pan | Self::WavePan => codec::pan(value),
            Self::MuteGroup if value == 0 => words::NONE.into(),
            // Worded as a layer's.
            Self::RandomPitch => crate::layer::random_pitch(value),
            Self::AlternatePan => codec::pan_offset(value),
            _ => {
                let (low, _) = self.range();
                codec::number(value, low < 0)
            }
        }
    }

    /// Its value on key `key` (for wave `wave`), each byte read by `byte`;
    /// none if a byte isn't known.
    pub fn value(self, key: u8, wave: u8, byte: impl Fn(Place) -> Option<u8>) -> Option<i16> {
        let bytes: Vec<u8> = self.places(key, wave).map(byte).collect::<Option<_>>()?;
        Some(self.spec().1.decode(|n| bytes[usize::from(n)]))
    }

    /// The bytes that set it to `value` on key `key` (for wave `wave`),
    /// held in its range; none if its encoding can't write it.
    fn bytes(self, key: u8, wave: u8, value: i16) -> Vec<(Place, u8)> {
        let (low, high) = self.range();
        let encoded = self.spec().1.encode(value.clamp(low, high));
        self.places(key, wave)
            .zip(encoded.into_iter().flatten().map(U7::get))
            .collect()
    }
}

/// A kit's bytes, as read from the keyboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitData {
    /// The common settings.
    common: [u8; COMMON_SIZE],
    /// Each key's tone, from [`KEYS`]' first.
    keys: Vec<[u8; KEY_SIZE]>,
}

impl Default for KitData {
    fn default() -> Self {
        Self {
            common: [0; COMMON_SIZE],
            keys: vec![[0; KEY_SIZE]; KEY_COUNT],
        }
    }
}

impl KitData {
    /// Block `block`'s bytes, if there's such a block.
    fn block(&self, block: u8) -> Option<&[u8]> {
        if block == COMMON {
            return Some(&self.common);
        }
        let key = usize::from(block.checked_sub(*KEYS.start())?);
        self.keys.get(key).map(<[u8; KEY_SIZE]>::as_slice)
    }

    /// Block `block`'s bytes to change, if there's such a block.
    fn block_mut(&mut self, block: u8) -> Option<&mut [u8]> {
        if block == COMMON {
            return Some(&mut self.common);
        }
        let key = usize::from(block.checked_sub(*KEYS.start())?);
        self.keys.get_mut(key).map(<[u8; KEY_SIZE]>::as_mut_slice)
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

/// The name a key's bytes carry.
#[must_use]
pub fn key_name_of(bytes: &[u8]) -> String {
    name(bytes)
}

/// A name of 12 ASCII bytes, without its trailing spaces.
fn name(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take(12)
        .map(|&byte| char::from(byte))
        .collect::<String>()
        .trim_end()
        .into()
}

/// A part's kit in the editor: as read, and what's changed.
#[derive(Clone, Debug, Default)]
pub struct Kit {
    /// As read from the keyboard, once all of it has come back.
    read: Option<KitData>,
    /// Coming back: what has so far.
    incoming: KitData,
    /// The blocks whole in `incoming`.
    received: BTreeSet<u8>,
    /// Of blocks partly back, which bytes have come.
    arrived: BTreeMap<u8, Vec<bool>>,
    /// The blocks still to ask for, in order.
    queue: VecDeque<u8>,
    /// How many blocks are asked for and not back.
    out: usize,
    /// How many replies have come for it: a check finding none since
    /// takes those out as lost.
    pub(crate) heard: u32,
    /// Asked for from this keyboard part, not all back yet.
    pub(crate) reading: Option<u8>,
    /// Which read it asked for: a reply to any other is another kit's.
    pub(crate) read_id: u32,
    /// Bytes changed: each one's value, and what it was.
    pub(crate) edits: BTreeMap<Place, (u8, u8)>,
    /// Blocks asked for again, a reply lost: how many times each.
    tries: BTreeMap<u8, u8>,
    /// A block asked for again [`RETRIES`] times and still lost: not asked
    /// again until it's picked again, shown again or a keyboard connects.
    pub(crate) failed: bool,
}

impl Kit {
    /// Where block `block` is known: the kit read, or that block come back.
    fn data(&self, block: u8) -> Option<&KitData> {
        self.read
            .as_ref()
            .or_else(|| self.received.contains(&block).then_some(&self.incoming))
    }

    /// A byte as it was read, if it's come back.
    fn read_byte(&self, place: Place) -> Option<u8> {
        self.data(place.0)?.get(place)
    }

    /// A byte as it is now: changed, or as read.
    #[must_use]
    pub fn byte(&self, place: Place) -> Option<u8> {
        self.edits
            .get(&place)
            .map(|&(value, _)| value)
            .or_else(|| self.read_byte(place))
    }

    /// What a byte was before any change.
    #[must_use]
    pub fn was(&self, place: Place) -> Option<u8> {
        self.edits
            .get(&place)
            .map(|&(_, was)| was)
            .or_else(|| self.read_byte(place))
    }

    /// Read from the keyboard, all of it.
    #[must_use]
    pub const fn ready(&self) -> bool {
        self.read.is_some()
    }

    /// Block `block`, the common settings or a key's, has come back: it
    /// can be shown and changed. No other block is the kit's.
    #[must_use]
    pub fn has(&self, block: u8) -> bool {
        (block == COMMON || KEYS.contains(&block)) && self.data(block).is_some()
    }

    /// The kit's name, once its common settings are back.
    #[must_use]
    pub fn name(&self) -> Option<String> {
        self.data(COMMON).map(|data| name(&data.common))
    }

    /// Key `key`'s name (the drum on it), as it is now, once it's back.
    #[must_use]
    pub fn key_name(&self, key: u8) -> Option<String> {
        let bytes = (0..12)
            .map(|index| self.byte((key, index)))
            .collect::<Option<Vec<u8>>>()?;
        Some(name(&bytes))
    }

    /// A new sound: nothing read, nothing changed. Replies still to come
    /// answer a read it no longer waits for.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// To be read from keyboard part `part` (read `read`): the blocks not
    /// back yet, `shown` first. What came back of an earlier read of the
    /// same kit stays.
    pub(crate) fn ask(&mut self, part: u8, read: u32, shown: u8) {
        self.tries.clear();
        self.reading = Some(part);
        self.read_id = read;
        self.queue = read_order(shown)
            .filter(|block| !self.received.contains(block))
            .collect();
        self.out = 0;
    }

    /// The next blocks to ask for, so that at most [`AT_ONCE`] are out.
    pub(crate) fn next_blocks(&mut self) -> Vec<u8> {
        let mut next = Vec::new();
        while self.out < AT_ONCE {
            let Some(block) = self.queue.pop_front() else {
                break;
            };
            self.out += 1;
            next.push(block);
        }
        next
    }

    /// A key to have soon (one shown): asked for next, if it's still to ask.
    pub(crate) fn prefer(&mut self, key: u8) {
        if let Some(at) = self.queue.iter().position(|&block| block == key) {
            self.queue.remove(at);
            self.queue.push_front(key);
        }
    }

    /// Blocks are asked for and not all back.
    pub(crate) const fn waiting(&self) -> bool {
        self.out > 0
    }

    /// A block asked for whose reply was lost: asked for again first.
    pub(crate) fn lost(&mut self, block: u8) {
        // Given up already: the other blocks out go with it.
        if self.failed || self.received.contains(&block) || self.queue.contains(&block) {
            return;
        }
        let tries = self.tries.entry(block).or_default();
        if *tries >= RETRIES {
            self.failed = true;
            self.reading = None;
            self.queue.clear();
            self.out = 0;
            return;
        }
        *tries += 1;
        self.queue.push_front(block);
        self.out = self.out.saturating_sub(1);
    }

    /// Lets a failed read be asked again.
    pub(crate) fn retry(&mut self) {
        self.failed = false;
        self.tries.clear();
    }

    /// Part of the kit came back. True once its block is whole, the first
    /// time (another link may answer too).
    pub(crate) fn receive(&mut self, block: u8, index: usize, data: &[u8]) -> bool {
        if self.read.is_some() {
            return false;
        }
        self.incoming.fill(block, index, data);
        self.heard = self.heard.wrapping_add(1);
        // Whole once every byte has come: a reply lost before the last
        // one leaves it partly back.
        let size = block_size(block);
        let bytes = self
            .arrived
            .entry(block)
            .or_insert_with(|| alloc::vec![false; size]);
        for slot in bytes.iter_mut().skip(index).take(data.len()) {
            *slot = true;
        }
        let whole = bytes.iter().all(|&byte| byte);
        if whole {
            self.arrived.remove(&block);
        }
        let done = whole && self.received.insert(block);
        if done {
            self.out = self.out.saturating_sub(1);
        }
        if blocks().all(|block| self.received.contains(&block)) {
            self.read = Some(core::mem::take(&mut self.incoming));
            self.received.clear();
            self.queue.clear();
            self.reading = None;
        }
        done
    }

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
    fn change(&mut self, bytes: &[(Place, u8)]) {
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
    fn originals(&self, which: impl Fn(Place) -> bool) -> Vec<(Place, u8)> {
        self.edits
            .iter()
            .filter(|&(&place, _)| which(place))
            .map(|(&place, &(_, was))| (place, was))
            .collect()
    }

    /// Puts these bytes back as they were: no longer changes.
    fn put_back(&mut self, bytes: &[(Place, u8)]) {
        for (place, _) in bytes {
            self.edits.remove(place);
        }
    }
}

/// The part being edited's kit, to change, with its keyboard part.
fn editing(model: &mut Model) -> (u8, &mut Kit) {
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
    let played = bytes.windows(3).rev().find_map(|message| {
        let &[status, key, velocity] = message else {
            return None;
        };
        (status == note_on && KEYS.contains(&key) && (1..0x80).contains(&velocity)).then_some(key)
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
    let Some(chosen) = model.waves.get(group, number).copied() else {
        return Vec::new();
    };
    let right = model
        .waves
        .right_of(&chosen)
        .map_or(0, |right| right.number);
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
    let waves: Vec<(u16, u16)> = crate::layers::choosable(model)
        .map(|wave| (wave.group, wave.number))
        .collect();
    let next = if waves.contains(&now) {
        crate::browse::step(&waves, Some(now), forward)
    } else if forward {
        waves
            .iter()
            .find(|&&each| each > now)
            .or_else(|| waves.first())
            .copied()
    } else {
        waves
            .iter()
            .rev()
            .find(|&&each| each < now)
            .or_else(|| waves.last())
            .copied()
    };
    next.map_or_else(Vec::new, |(group, number)| {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roland::implementation;

    #[test]
    fn a_drum_key_s_alternate_pan_and_random_pitch_read_as_a_layer_s() {
        use crate::layer::LayerControl;
        for (key, layer) in [
            (KeyControl::AlternatePan, LayerControl::AlternatePan),
            (KeyControl::RandomPitch, LayerControl::RandomPitch),
        ] {
            let (low, high) = key.range();
            for value in low..=high {
                assert_eq!(key.text(value), layer.text(value), "{key:?} at {value}");
            }
        }
    }

    #[test]
    fn each_setting_is_written_where_roland_s_midi_implementation_names_it() {
        // Checked against Roland's own table, not the app's: a setting's
        // byte moved writes another setting, and the tests that go through
        // the app's table would agree with it. Each wave's setting is
        // checked on all four waves.
        for control in <KeyControl as strum::IntoEnumIterator>::iter() {
            for wave in 0..4 {
                let (key, index) = control.place(36, wave);
                assert_eq!(key, 36, "{control:?}: on the key's own block");
                let n = wave + 1;
                let expected = if control == KeyControl::Wave {
                    alloc::format!("WMT{n} Wave Number L (Mono)")
                } else if control == KeyControl::WaveRight {
                    alloc::format!("WMT{n} Wave Number R")
                } else if [KeyControl::WaveGroupType, KeyControl::WaveGroup].contains(&control) {
                    // Reserved in Roland's table, laid out as a patch's wave
                    // has them (`docs/go-keys-midi.md`).
                    "(reserve) <*>".into()
                } else {
                    let name = control
                        .roland()
                        .unwrap_or_else(|| panic!("{control:?}: no Roland name for its tooltip"));
                    if control.of_wave() {
                        name.replacen("WMT ", &alloc::format!("WMT{n} "), 1)
                    } else {
                        name.into()
                    }
                };
                assert_eq!(
                    implementation::name("Drum Tone", index),
                    Some(expected.as_str()),
                    "{control:?}, wave {n}: at {index:#04X}"
                );
                if !control.of_wave() {
                    break;
                }
            }
        }
    }

    #[test]
    fn each_setting_s_range_is_one_its_encoding_can_write() {
        // Else a value in range would be refused, or (before) written as a
        // byte with its top bit set: a status byte, the message cut short.
        for control in <KeyControl as strum::IntoEnumIterator>::iter() {
            let (low, high) = control.range();
            let (span_low, span_high) = control.spec().1.span();
            assert!(
                span_low <= low && high <= span_high,
                "{control:?}: {low}–{high}, written {span_low}–{span_high}"
            );
        }
    }

    /// A key's tone named `name`.
    fn tone(name: &[u8; 12]) -> [u8; KEY_SIZE] {
        let mut tone = [0; KEY_SIZE];
        tone[..12].copy_from_slice(name);
        tone
    }

    #[test]
    fn a_kit_is_read_block_by_block() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        assert!(!kit.receive(COMMON, 0, b"808 Kit     "));
        assert_eq!(kit.name().as_deref(), None, "not whole yet");
        assert!(kit.receive(COMMON, 12, &[0; COMMON_SIZE - 12]));
        assert_eq!(kit.name().as_deref(), Some("808 Kit"));
        // A key in two replies, as the keyboard may split it.
        let snare = tone(b"808 Snare 1 ");
        assert!(!kit.receive(38, 0, &snare[..128]));
        assert!(!kit.has(38));
        assert!(kit.receive(38, 128, &snare[128..]));
        assert_eq!(kit.key_name(38).as_deref(), Some("808 Snare 1"));
        assert_eq!(kit.key_name(36), None);
        for key in KEYS.filter(|&key| key != 38) {
            assert!(!kit.ready());
            kit.receive(key, 0, &tone(b"Off         "));
        }
        assert!(kit.ready());
        assert_eq!(kit.reading, None);
        assert_eq!(kit.key_name(36).as_deref(), Some("Off"));
        assert_eq!(kit.key_name(38).as_deref(), Some("808 Snare 1"));
    }

    /// A kit with key 38 back: level 100, wave 1 on as wave 2190.
    fn snare() -> Kit {
        let mut kit = Kit::default();
        kit.ask(1, 1, 36);
        let mut tone = tone(b"808 Snare 1 ");
        tone[0x0E] = 100;
        tone[0x21] = 1;
        tone[0x27..0x2B].copy_from_slice(&[0, 8, 8, 14]);
        kit.receive(38, 0, &tone);
        kit
    }

    #[test]
    fn a_key_whose_first_reply_is_lost_isn_t_back() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        let snare = tone(b"808 Snare 1 ");
        assert!(!kit.receive(38, 128, &snare[128..]), "its end alone");
        assert!(!kit.has(38));
        assert!(kit.receive(38, 0, &snare[..128]));
        assert_eq!(kit.key_name(38).as_deref(), Some("808 Snare 1"));
    }

    #[test]
    fn once_a_read_fails_the_other_blocks_lost_aren_t_asked_again() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        let out = kit.next_blocks();
        for _ in 0..=RETRIES {
            kit.lost(out[0]);
            kit.next_blocks();
        }
        assert!(kit.failed);
        for &block in &out[1..] {
            kit.lost(block);
        }
        assert!(kit.queue.is_empty());
        assert_eq!((kit.reading, kit.out), (None, 0));
    }

    #[test]
    fn a_key_shown_is_asked_for_next_once_the_ones_out_are_back() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        assert_eq!(kit.next_blocks(), [COMMON, 38, 36, 37]);
        assert!(kit.waiting());
        for block in [COMMON, 36, 37] {
            kit.receive(block, 0, &tone(b"Drum        "));
        }
        kit.receive(38, 0, &tone(b"Snare       "));
        assert!(!kit.waiting(), "all back");
        kit.prefer(60);
        assert_eq!(kit.next_blocks(), [60, 39, 40, 41]);
        // A key back already, or asked for, stays where it is.
        kit.prefer(38);
        kit.prefer(61);
        kit.prefer(61);
        kit.receive(60, 0, &tone(b"Drum        "));
        assert_eq!(kit.next_blocks(), [61]);
    }

    #[test]
    fn a_reply_lost_for_a_key_back_or_still_to_ask_is_not_asked_again() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        kit.next_blocks();
        kit.receive(38, 0, &tone(b"Snare       "));
        kit.lost(38);
        kit.lost(50);
        assert_eq!(kit.next_blocks(), [39]);
    }

    #[test]
    fn a_kit_is_asked_for_a_few_blocks_at_a_time_the_key_shown_first() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 38);
        assert_eq!(kit.next_blocks(), [COMMON, 38, 36, 37]);
        assert_eq!(kit.next_blocks(), Vec::<u8>::new(), "four out");
        kit.receive(38, 0, &tone(b"Snare       "));
        assert_eq!(kit.next_blocks(), [39]);
        // 36's reply lost: asked again first, 38 kept.
        kit.lost(36);
        assert_eq!(kit.next_blocks(), [36]);
        kit.ask(1, 2, 38);
        assert_eq!(kit.next_blocks(), [COMMON, 36, 37, 39], "38 is back");
        assert_eq!(kit.key_name(38).as_deref(), Some("Snare"));
    }

    #[test]
    fn a_setting_is_read_where_the_drum_tone_has_it() {
        let kit = snare();
        assert_eq!(kit.value(38, 0, KeyControl::Level), Some(100));
        assert_eq!(kit.value(38, 0, KeyControl::WaveSwitch), Some(1));
        assert_eq!(kit.value(38, 0, KeyControl::Wave), Some(2190));
        assert_eq!(kit.value(38, 1, KeyControl::WaveSwitch), Some(0));
        assert_eq!(kit.value(36, 0, KeyControl::Level), None, "not back");
        // 01 3B, the amp's decay: 128 + 0x3B.
        assert_eq!(KeyControl::AmpDecay.place(38, 0), (38, 187));
        assert_eq!(KeyControl::OneShot.place(38, 0), (38, 193));
        assert_eq!(KeyControl::WaveLevel.place(38, 3), (38, 0x78 + 0x18));
    }

    #[test]
    fn a_value_of_several_bytes_is_changed_whole() {
        let mut kit = snare();
        // 761, TR808 Snr 1: only the low bytes differ from 2190's.
        kit.change(&KeyControl::Wave.bytes(38, 0, 761));
        assert_eq!(kit.value(38, 0, KeyControl::Wave), Some(761));
        assert_eq!(kit.bytes().len(), 4, "all four written");
        kit.change(&KeyControl::Wave.bytes(38, 0, 2190));
        assert!(kit.bytes().is_empty(), "back as it was");
    }

    #[test]
    fn a_value_is_held_in_its_range() {
        let mut kit = snare();
        kit.change(&KeyControl::Level.bytes(38, 0, 200));
        assert_eq!(kit.value(38, 0, KeyControl::Level), Some(127));
        assert_eq!(kit.value_was(38, 0, KeyControl::Level), Some(100));
    }

    #[test]
    fn a_changed_byte_keeps_what_it_was() {
        let mut kit = Kit::default();
        kit.ask(1, 1, 36);
        kit.receive(36, 0, &tone(b"Kick        "));
        kit.edits.insert((36, 0x0E), (90, 0));
        assert_eq!(kit.byte((36, 0x0E)), Some(90));
        assert_eq!(kit.was((36, 0x0E)), Some(0));
        assert_eq!(kit.byte((37, 0x0E)), None, "not back yet");
        kit.forget();
        assert_eq!(kit.byte((36, 0x0E)), None);
    }
}
