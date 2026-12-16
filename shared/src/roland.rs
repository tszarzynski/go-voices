//! Each setting's name in Roland's JUNO-DS documents (the MIDI
//! Implementation's address map, which the Parameter Guide follows), for its
//! tooltip: the app's labels are a synth player's words, and these let
//! someone holding Roland's guide find the same setting.

use crate::{layer::LayerControl, part::Control};

const MFX_SOURCE: [&str; 4] = [
    "MFX Control 1 Source",
    "MFX Control 2 Source",
    "MFX Control 3 Source",
    "MFX Control 4 Source",
];
const MFX_ASSIGN: [&str; 4] = [
    "MFX Control Assign 1",
    "MFX Control Assign 2",
    "MFX Control Assign 3",
    "MFX Control Assign 4",
];
const MFX_SENS: [&str; 4] = [
    "MFX Control 1 Sens",
    "MFX Control 2 Sens",
    "MFX Control 3 Sens",
    "MFX Control 4 Sens",
];
const STEPS: [&str; 16] = [
    "LFO Step1",
    "LFO Step2",
    "LFO Step3",
    "LFO Step4",
    "LFO Step5",
    "LFO Step6",
    "LFO Step7",
    "LFO Step8",
    "LFO Step9",
    "LFO Step10",
    "LFO Step11",
    "LFO Step12",
    "LFO Step13",
    "LFO Step14",
    "LFO Step15",
    "LFO Step16",
];

/// Roland's name for part or keyboard setting `control`, if it has one.
#[must_use]
pub fn part(control: Control) -> Option<&'static str> {
    use Control as C;
    Some(match control {
        C::Level => "Part Level",
        C::Pan => "Part Pan",
        C::Mono => "Part Mono/Poly",
        C::Legato => "Part Legato Switch",
        C::Glide => "Part Portamento Switch",
        C::GlideTime => "Part Portamento Time",
        C::VelocitySens => "Part Velocity Sens Offset",
        C::Cutoff => "Part Cutoff Offset",
        C::Resonance => "Part Resonance Offset",
        C::Attack => "Part Attack Time Offset",
        C::Decay => "Part Decay Time Offset",
        C::Release => "Part Release Time Offset",
        C::VibratoRate => "Part Vibrato Rate",
        C::VibratoDepth => "Part Vibrato Depth",
        C::VibratoDelay => "Part Vibrato Delay",
        C::ReverbSend => "Part Reverb Send Level",
        C::ChorusSend => "Part Chorus Send Level",
        C::ReverbLevel => "Reverb Level",
        C::ChorusLevel => "Chorus Level",
        C::ReverbType => "Reverb Type",
        C::ChorusType => "Chorus Type",
        C::Octave => "Zone Octave Shift",
        C::CoarseTune => "Part Coarse Tune",
        C::FineTune => "Part Fine Tune",
        C::BendRange => "Part Pitch Bend Range",
        C::Temperament => "Part Scale Tune",
        C::Tempo => "Recommended Tempo",
        C::AnalogFeel => "Analog Feel",
        C::StretchTune => "Stretch Tune Depth",
        C::LegatoRetrigger => "Legato Retrigger",
        C::GlideMode => "Portamento Mode",
        C::GlideType => "Portamento Type",
        C::GlideStart => "Portamento Start",
        C::Effect => "Part Output MFX Select",
        C::EffectType(_) => "MFX Type",
        C::EffectReverb(_) => "MFX Reverb Send Level",
        C::EffectChorus(_) => "MFX Chorus Send Level",
        C::EffectControlSource(_, n) => MFX_SOURCE.get(usize::from(n))?,
        C::EffectControlTarget(_, n) => MFX_ASSIGN.get(usize::from(n))?,
        C::EffectControlAmount(_, n) => MFX_SENS.get(usize::from(n))?,
        C::EffectChain => "MFX Structure",
        C::KeyVelocity => "Keyboard Velocity",
        C::KeyCurve => "Keyboard Velocity Curve",
        C::MasterTune => "Master Tune",
        C::ReverbSwitch => "Reverb Switch",
        C::ChorusSwitch => "Chorus Switch",
        C::Transpose => "Master Key Shift",
        C::TuningKey
        | C::ReverbTime
        | C::ReverbFeedback
        | C::ChorusDepth
        | C::ChorusRate
        | C::ChorusFeedback
        | C::EffectSetting(..)
        | C::JunoDepth
        | C::JunoRate
        | C::JunoPreDelay => return None,
    })
}

/// Roland's name for layer or sound setting `control`: each has one.
#[must_use]
#[expect(clippy::too_many_lines, reason = "a name for each setting")]
pub const fn layer(control: LayerControl) -> &'static str {
    use LayerControl as L;
    match control {
        L::Switch => "TMT Tone Switch",
        L::Level => "Tone Level",
        L::Pan => "Tone Pan",
        L::Coarse => "Tone Coarse Tune",
        L::Fine => "Tone Fine Tune",
        L::RandomPitch => "Tone Random Pitch Depth",
        L::PanKeyfollow => "Tone Pan Keyfollow",
        L::RandomPan => "Tone Random Pan Depth",
        L::AlternatePan => "Tone Alternate Pan Depth",
        L::EnvMode => "Tone Env Mode",
        L::DelayMode => "Tone Delay Mode",
        L::DelayTime => "Tone Delay Time",
        L::DryLevel => "Tone Dry Send Level",
        L::ChorusLevel => "Tone Chorus Send Level",
        L::ReverbLevel => "Tone Reverb Send Level",
        L::FollowsModulation => "Tone Control Switch",
        L::WaveGain => "Wave Gain",
        L::FxmSwitch => "Wave FXM Switch",
        L::FxmColor => "Wave FXM Color",
        L::FxmDepth => "Wave FXM Depth",
        L::PitchKeyfollow => "Wave Pitch Keyfollow",
        L::PitchDepth => "Pitch Env Depth",
        L::PitchVelocity => "Pitch Env Velocity Sens",
        L::PitchTimeKeyfollow => "Pitch Env Time Keyfollow",
        L::PitchAttack => "Pitch Env Time 1",
        L::PitchDecay => "Pitch Env Time 2",
        L::PitchTime3 => "Pitch Env Time 3",
        L::PitchRelease => "Pitch Env Time 4",
        L::PitchLevel0 => "Pitch Env Level 0",
        L::PitchLevel1 => "Pitch Env Level 1",
        L::PitchLevel2 => "Pitch Env Level 2",
        L::PitchLevel3 => "Pitch Env Level 3",
        L::PitchLevel4 => "Pitch Env Level 4",
        L::FilterType => "TVF Filter Type",
        L::Cutoff => "TVF Cutoff Frequency",
        L::CutoffKeyfollow => "TVF Cutoff Keyfollow",
        L::CutoffVelocityCurve => "TVF Cutoff Velocity Curve",
        L::CutoffVelocity => "TVF Cutoff Velocity Sens",
        L::Resonance => "TVF Resonance",
        L::ResonanceVelocity => "TVF Resonance Velocity Sens",
        L::FilterDepth => "TVF Env Depth",
        L::FilterEnvVelocityCurve => "TVF Env Velocity Curve",
        L::FilterEnvVelocity => "TVF Env Velocity Sens",
        L::FilterAttackVelocity => "TVF Env Time 1 Velocity Sens",
        L::FilterTimeKeyfollow => "TVF Env Time Keyfollow",
        L::FilterAttack => "TVF Env Time 1",
        L::FilterDecay => "TVF Env Time 2",
        L::FilterTime3 => "TVF Env Time 3",
        L::FilterRelease => "TVF Env Time 4",
        L::FilterLevel0 => "TVF Env Level 0",
        L::FilterLevel1 => "TVF Env Level 1",
        L::FilterLevel2 => "TVF Env Level 2",
        L::FilterSustain => "TVF Env Level 3",
        L::FilterLevel4 => "TVF Env Level 4",
        L::BiasLevel => "Bias Level",
        L::BiasPosition => "Bias Position",
        L::BiasDirection => "Bias Direction",
        L::AmpVelocityCurve => "TVA Level Velocity Curve",
        L::AmpVelocity => "TVA Level Velocity Sens",
        L::AmpAttackVelocity => "TVA Env Time 1 Velocity Sens",
        L::AmpTimeKeyfollow => "TVA Env Time Keyfollow",
        L::AmpAttack => "TVA Env Time 1",
        L::AmpDecay => "TVA Env Time 2",
        L::AmpTime3 => "TVA Env Time 3",
        L::AmpRelease => "TVA Env Time 4",
        L::AmpLevel1 => "TVA Env Level 1",
        L::AmpLevel2 => "TVA Env Level 2",
        L::AmpSustain => "TVA Env Level 3",
        L::Lfo1Wave => "LFO1 Waveform",
        L::Lfo1Rate => "LFO1 Rate",
        L::Lfo1Offset => "LFO1 Offset",
        L::Lfo1RateDetune => "LFO1 Rate Detune",
        L::Lfo1Delay => "LFO1 Delay Time",
        L::Lfo1DelayKeyfollow => "LFO1 Delay Time Keyfollow",
        L::Lfo1FadeMode => "LFO1 Fade Mode",
        L::Lfo1FadeTime => "LFO1 Fade Time",
        L::Lfo1KeyTrigger => "LFO1 Key Trigger",
        L::Lfo1Pitch => "LFO1 Pitch Depth",
        L::Lfo1Filter => "LFO1 TVF Depth",
        L::Lfo1Amp => "LFO1 TVA Depth",
        L::Lfo1Pan => "LFO1 Pan Depth",
        L::Lfo2Wave => "LFO2 Waveform",
        L::Lfo2Rate => "LFO2 Rate",
        L::Lfo2Offset => "LFO2 Offset",
        L::Lfo2RateDetune => "LFO2 Rate Detune",
        L::Lfo2Delay => "LFO2 Delay Time",
        L::Lfo2DelayKeyfollow => "LFO2 Delay Time Keyfollow",
        L::Lfo2FadeMode => "LFO2 Fade Mode",
        L::Lfo2FadeTime => "LFO2 Fade Time",
        L::Lfo2KeyTrigger => "LFO2 Key Trigger",
        L::Lfo2Pitch => "LFO2 Pitch Depth",
        L::Lfo2Filter => "LFO2 TVF Depth",
        L::Lfo2Amp => "LFO2 TVA Depth",
        L::Lfo2Pan => "LFO2 Pan Depth",
        L::StepType => "LFO Step Type",
        L::Step1 => STEPS[0],
        L::Step2 => STEPS[1],
        L::Step3 => STEPS[2],
        L::Step4 => STEPS[3],
        L::Step5 => STEPS[4],
        L::Step6 => STEPS[5],
        L::Step7 => STEPS[6],
        L::Step8 => STEPS[7],
        L::Step9 => STEPS[8],
        L::Step10 => STEPS[9],
        L::Step11 => STEPS[10],
        L::Step12 => STEPS[11],
        L::Step13 => STEPS[12],
        L::Step14 => STEPS[13],
        L::Step15 => STEPS[14],
        L::Step16 => STEPS[15],
        L::Structure12 => "Structure Type 1 & 2",
        L::Booster12 => "Booster 1 & 2",
        L::Structure34 => "Structure Type 3 & 4",
        L::Booster34 => "Booster 3 & 4",
        L::VelocityControl => "TMT Velocity Control",
        L::KeyLow => "TMT Keyboard Range Lower",
        L::KeyHigh => "TMT Keyboard Range Upper",
        L::KeyFadeLow => "TMT Keyboard Fade Width Lower",
        L::KeyFadeHigh => "TMT Keyboard Fade Width Upper",
        L::VelocityLow => "TMT Velocity Range Lower",
        L::VelocityHigh => "TMT Velocity Range Upper",
        L::VelocityFadeLow => "TMT Velocity Fade Width Lower",
        L::VelocityFadeHigh => "TMT Velocity Fade Width Upper",
        L::AnalogFeel => "Analog Feel",
        L::StretchTune => "Stretch Tune Depth",
        L::LegatoRetrigger => "Legato Retrigger",
        L::PortamentoMode => "Portamento Mode",
        L::PortamentoType => "Portamento Type",
        L::PortamentoStart => "Portamento Start",
        L::ModTarget1 | L::ModTarget2 | L::ModTarget3 | L::ModTarget4 => {
            "Matrix Control Destination"
        }
        L::ModAmount1 | L::ModAmount2 | L::ModAmount3 | L::ModAmount4 => "Matrix Control Sens",
    }
}

/// `help`, then Roland's name for the setting when it has one.
#[must_use]
pub fn with_name(help: &str, name: Option<&str>) -> alloc::string::String {
    name.map_or_else(
        || help.into(),
        |name| alloc::format!("{help}\nRoland: {name}."),
    )
}

/// Roland's JUNO-DS MIDI Implementation, as `tools/roland-tables.py` read
/// it: the independent list of where each setting is, that the tables of
/// where the app writes are checked against.
#[cfg(test)]
pub mod implementation {
    const TABLES: &str = concat!(
        include_str!("../tests/fixtures/juno-ds-midi-implementation.txt"),
        include_str!("../tests/fixtures/juno-ds-midi-implementation-map.txt"),
    );

    /// The name Roland gives offset `index` of block `section` (`01 xx`
    /// is 128 + xx), its "(MFX)" left off: the app's parts all send
    /// through their effects, so its names don't say so.
    pub fn name(section: &str, index: u8) -> Option<&'static str> {
        let heading = alloc::format!("[{section}]");
        let mut rows = TABLES
            .lines()
            .skip_while(|line| *line != heading)
            .skip(1)
            .take_while(|line| !line.starts_with('['));
        rows.find_map(|row| {
            let (high, rest) = row.split_once(' ')?;
            let (low, name) = rest.split_once(' ')?;
            let at =
                u16::from_str_radix(high, 16).ok()? * 128 + u16::from_str_radix(low, 16).ok()?;
            (at == u16::from(index)).then(|| name.trim_end_matches(" (MFX)"))
        })
    }

    /// The name Roland gives the byte at `address`, found through its
    /// address map: the block it's in, the block inside that, then the
    /// offset there. Only the Setup, System and performance blocks.
    pub fn at(address: [u8; 4]) -> Option<&'static str> {
        let linear = address
            .iter()
            .fold(0u32, |sum, &byte| sum * 128 + u32::from(byte));
        let (top, rest) = within("Address map", linear)?;
        let (section, offset) = match top.strip_prefix("Temporary ").unwrap_or(top) {
            "Setup" => ("Setup", rest),
            "System" => within("Blocks of System", rest)?,
            "Performance" => within("Blocks of Performance (Pattern)", rest)?,
            _ => return None,
        };
        name(section, u8::try_from(offset).ok()?)
    }

    /// The block of map `heading` that `at` falls in, and where in it.
    /// The map lists a run of like blocks by its first, second and last
    /// ("Part 1", "Part 2", "Part 16"): the rest are as far apart. A
    /// block's name leaves off which one it is ("(Part 2)", MFX "2").
    fn within(heading: &str, at: u32) -> Option<(&'static str, u32)> {
        let heading = alloc::format!("[{heading}]");
        let rows: alloc::vec::Vec<(u32, &str)> = TABLES
            .lines()
            .skip_while(|line| *line != heading)
            .skip(1)
            .take_while(|line| !line.starts_with('['))
            .filter_map(|row| {
                let bytes = row.split(' ').take_while(|word| word.len() == 2);
                let start = bytes
                    .clone()
                    .map(|byte| u32::from_str_radix(byte, 16).ok())
                    .try_fold(0u32, |sum, byte| Some(sum * 128 + byte?))?;
                let name = row.splitn(bytes.count() + 1, ' ').last()?;
                let name = name.split(" (").next()?;
                Some((start, name.trim_end_matches(|c: char| c.is_ascii_digit())))
            })
            .collect();
        let mut index = 0;
        while index < rows.len() {
            let (start, name) = rows[index];
            let run = rows[index..].iter().take_while(|row| row.1 == name).count();
            let next = rows.get(index + run).map_or(u32::MAX, |row| row.0);
            let apart = if run > 1 {
                rows[index + 1].0 - start
            } else {
                next - start
            };
            let end = if run > 1 {
                rows[index + run - 1].0 + apart
            } else {
                next
            };
            if (start..end).contains(&at) {
                return Some((name, (at - start) % apart));
            }
            index += run;
        }
        None
    }
}
