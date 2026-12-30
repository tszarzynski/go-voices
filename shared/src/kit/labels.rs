//! A kit key's settings in words: their labels, what each does, Roland's names.

use super::*;

impl KeyControl {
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
}
