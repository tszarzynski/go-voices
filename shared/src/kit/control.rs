//! A kit key's settings: where each is and how it's stored, its range and choices.

use super::*;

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
pub(super) enum At {
    /// In the key's tone.
    Key(u8),
    /// In wave n's settings, from where they start.
    Wave(u8),
}

impl KeyControl {
    /// Where it is and how it's written: the one table of where each key
    /// setting lives (Roland's "Drum Tone"; `01 xx` is 128 + xx).
    pub(super) const fn spec(self) -> (At, Encoding) {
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

    /// A setting of each of the key's waves, not of the key.
    #[must_use]
    pub const fn of_wave(self) -> bool {
        matches!(self.spec().0, At::Wave(_))
    }

    /// Where its first byte is, on key `key`, for wave `wave` (0–3; only
    /// a wave's setting looks at it).
    pub(super) const fn place(self, key: u8, wave: u8) -> Place {
        match self.spec().0 {
            At::Key(index) => (key, index),
            At::Wave(index) => (key, WAVE_FIRST + WAVE_SIZE * wave + index),
        }
    }

    /// Every byte it takes, on key `key` for wave `wave`.
    pub(super) fn places(self, key: u8, wave: u8) -> impl Iterator<Item = Place> {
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
            Self::OneShot | Self::WaveSwitch => Choices::OFF_ON,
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
    pub(super) fn bytes(self, key: u8, wave: u8, value: i16) -> Vec<(Place, u8)> {
        let (low, high) = self.range();
        let encoded = self.spec().1.encode(value.clamp(low, high));
        self.places(key, wave)
            .zip(encoded.into_iter().flatten().map(U7::get))
            .collect()
    }
}
