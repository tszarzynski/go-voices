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

/// One setting in its table: where it is, how it's written, its range
/// and its choices (none for a knob).
#[derive(Clone, Copy)]
pub(super) struct Spec {
    pub(super) at: At,
    pub(super) encoding: Encoding,
    range: (i16, i16),
    choices: Choices,
}

impl Spec {
    /// A knob from `range.0` to `range.1`.
    const fn knob(at: At, encoding: Encoding, range: (i16, i16)) -> Self {
        Self {
            at,
            encoding,
            range,
            choices: Choices::None,
        }
    }

    /// With these choices, its range kept.
    const fn with(self, choices: Choices) -> Self {
        Self { choices, ..self }
    }
}

impl KeyControl {
    /// A wave's number, each part a word (two bytes) written whole: its
    /// group, its number and its stereo pair's right wave.
    pub const WAVE_WORD: [Self; 3] = [Self::WaveGroup, Self::Wave, Self::WaveRight];
    /// Those with the group's type before them: a wave as it's written
    /// and put back.
    pub const WAVE_NUMBER: [Self; 4] = [
        Self::WaveGroupType,
        Self::WaveGroup,
        Self::Wave,
        Self::WaveRight,
    ];

    /// Where it is, how it's written, its range and its choices: the one
    /// table of every key setting (Roland's "Drum Tone"; `01 xx` is
    /// 128 + xx).
    pub(super) const fn spec(self) -> Spec {
        use Choices::Named;
        use Encoding::{Byte, Signed, Word};
        let knob = Spec::knob;
        match self {
            Self::AssignType => knob(At::Key(0x0C), Byte, (0, 1)).with(Named(&["Multi", "Single"])),
            Self::MuteGroup => knob(At::Key(0x0D), Byte, (0, 31)),
            Self::Level => knob(At::Key(0x0E), Byte, (0, 127)),
            Self::Pitch => knob(At::Key(0x0F), Byte, (0, 127)),
            Self::Fine => knob(At::Key(0x10), Signed, (-50, 50)),
            Self::RandomPitch => knob(At::Key(0x11), Byte, (0, 30)),
            Self::Pan => knob(At::Key(0x12), Byte, (0, 127)),
            Self::RandomPan => knob(At::Key(0x13), Byte, (0, 63)),
            Self::AlternatePan => knob(At::Key(0x14), Signed, (-63, 63)),
            Self::EnvMode => {
                knob(At::Key(0x15), Byte, (0, 1)).with(Named(&[words::DIES_AWAY, words::SUSTAINS]))
            }
            Self::DryLevel => knob(At::Key(0x16), Byte, (0, 127)),
            Self::ChorusLevel => knob(At::Key(0x17), Byte, (0, 127)),
            Self::ReverbLevel => knob(At::Key(0x18), Byte, (0, 127)),
            Self::VelocityControl => knob(At::Key(0x20), Byte, (0, 2)).with(Named(&[
                words::OFF,
                words::ON,
                words::RANDOM,
            ])),
            Self::WaveSwitch => knob(At::Wave(0x00), Byte, (0, 1)).with(Choices::OFF_ON),
            Self::Wave => knob(At::Wave(0x06), Word, (0, 16383)),
            Self::WaveGroup => knob(At::Wave(0x02), Word, (0, 16383)),
            Self::WaveRight => knob(At::Wave(0x0A), Word, (0, 16383)),
            Self::WaveGroupType => knob(At::Wave(0x01), Byte, (0, 127)),
            Self::WaveGain => knob(At::Wave(0x0E), Byte, (0, 3))
                .with(Named(&["−6 dB", "0 dB", "+6 dB", "+12 dB"])),
            Self::WaveCoarse => knob(At::Wave(0x13), Signed, (-48, 48)),
            Self::WaveFine => knob(At::Wave(0x14), Signed, (-50, 50)),
            Self::WavePan => knob(At::Wave(0x15), Byte, (0, 127)),
            Self::WaveLevel => knob(At::Wave(0x18), Byte, (0, 127)),
            Self::WaveVelocityLow => knob(At::Wave(0x19), Byte, (1, 127)),
            Self::WaveVelocityHigh => knob(At::Wave(0x1A), Byte, (1, 127)),
            Self::PitchDepth => knob(At::Key(128 + 0x15), Signed, (-12, 12)),
            Self::PitchAttack => knob(At::Key(128 + 0x19), Byte, (0, 127)),
            Self::PitchDecay => knob(At::Key(128 + 0x1A), Byte, (0, 127)),
            Self::PitchTime3 => knob(At::Key(128 + 0x1B), Byte, (0, 127)),
            Self::PitchRelease => knob(At::Key(128 + 0x1C), Byte, (0, 127)),
            Self::PitchLevel0 => knob(At::Key(128 + 0x1D), Signed, (-63, 63)),
            Self::PitchLevel1 => knob(At::Key(128 + 0x1E), Signed, (-63, 63)),
            Self::PitchLevel2 => knob(At::Key(128 + 0x1F), Signed, (-63, 63)),
            Self::PitchLevel3 => knob(At::Key(128 + 0x20), Signed, (-63, 63)),
            Self::PitchLevel4 => knob(At::Key(128 + 0x21), Signed, (-63, 63)),
            Self::FilterType => knob(At::Key(128 + 0x22), Byte, (0, 6)).with(Named(&[
                words::OFF,
                words::LOW_PASS,
                words::BAND_PASS,
                words::HIGH_PASS,
                words::PEAKING,
                words::LOW_PASS_2,
                words::LOW_PASS_3,
            ])),
            Self::Cutoff => knob(At::Key(128 + 0x23), Byte, (0, 127)),
            Self::CutoffVelocity => knob(At::Key(128 + 0x25), Signed, (-63, 63)),
            Self::Resonance => knob(At::Key(128 + 0x26), Byte, (0, 127)),
            Self::FilterDepth => knob(At::Key(128 + 0x28), Signed, (-63, 63)),
            Self::FilterAttack => knob(At::Key(128 + 0x2D), Byte, (0, 127)),
            Self::FilterDecay => knob(At::Key(128 + 0x2E), Byte, (0, 127)),
            Self::FilterTime3 => knob(At::Key(128 + 0x2F), Byte, (0, 127)),
            Self::FilterLevel0 => knob(At::Key(128 + 0x31), Byte, (0, 127)),
            Self::FilterLevel1 => knob(At::Key(128 + 0x32), Byte, (0, 127)),
            Self::FilterLevel2 => knob(At::Key(128 + 0x33), Byte, (0, 127)),
            Self::FilterLevel4 => knob(At::Key(128 + 0x35), Byte, (0, 127)),
            Self::FilterRelease => knob(At::Key(128 + 0x30), Byte, (0, 127)),
            Self::FilterSustain => knob(At::Key(128 + 0x34), Byte, (0, 127)),
            Self::AmpVelocity => knob(At::Key(128 + 0x37), Signed, (-63, 63)),
            Self::AmpAttack => knob(At::Key(128 + 0x3A), Byte, (0, 127)),
            Self::AmpDecay => knob(At::Key(128 + 0x3B), Byte, (0, 127)),
            Self::AmpTime3 => knob(At::Key(128 + 0x3C), Byte, (0, 127)),
            Self::AmpRelease => knob(At::Key(128 + 0x3D), Byte, (0, 127)),
            Self::AmpLevel1 => knob(At::Key(128 + 0x3E), Byte, (0, 127)),
            Self::AmpLevel2 => knob(At::Key(128 + 0x3F), Byte, (0, 127)),
            Self::AmpSustain => knob(At::Key(128 + 0x40), Byte, (0, 127)),
            Self::OneShot => knob(At::Key(128 + 0x41), Byte, (0, 1)).with(Choices::OFF_ON),
        }
    }

    /// A setting of each of the key's waves, not of the key.
    #[must_use]
    pub const fn of_wave(self) -> bool {
        matches!(self.spec().at, At::Wave(_))
    }

    /// Where its first byte is, on key `key`, for wave `wave` (0–3; only
    /// a wave's setting looks at it).
    pub(super) const fn place(self, key: u8, wave: u8) -> Place {
        match self.spec().at {
            At::Key(index) => (key, index),
            At::Wave(index) => (key, WAVE_FIRST + WAVE_SIZE * wave + index),
        }
    }

    /// Every byte it takes, on key `key` for wave `wave`.
    pub(super) fn places(self, key: u8, wave: u8) -> impl Iterator<Item = Place> {
        let (block, first) = self.place(key, wave);
        (0..self.spec().encoding.size()).map(move |n| (block, first + n))
    }

    /// The lowest and highest values.
    #[must_use]
    pub const fn range(self) -> (i16, i16) {
        self.spec().range
    }

    /// The choices, for a setting that's a choice rather than a knob.
    #[must_use]
    pub const fn choices(self) -> Choices {
        self.spec().choices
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
        Some(self.spec().encoding.decode(|n| bytes[usize::from(n)]))
    }

    /// The bytes that set it to `value` on key `key` (for wave `wave`),
    /// held in its range; none if its encoding can't write it.
    pub(super) fn bytes(self, key: u8, wave: u8, value: i16) -> Vec<(Place, u8)> {
        let (low, high) = self.range();
        let encoded = self.spec().encoding.encode(value.clamp(low, high));
        self.places(key, wave)
            .zip(encoded.into_iter().flatten().map(U7::get))
            .collect()
    }
}
