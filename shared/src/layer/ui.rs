//! What the editor shows of a sound's settings: the Layers tab's parts
//! and their groups, the Sound tab's, and each setting's name and tooltip.
//! Where the settings are and how they're written is [`super`]'s.

use crate::words;
use alloc::{format, string::String};

use facet::Facet;
use serde::{Deserialize, Serialize};

use super::LayerControl;

/// A part of a layer, as the sound flows through it: what the Layers tab
/// shows one at a time.
#[derive(
    Facet,
    Serialize,
    Deserialize,
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    strum::EnumIter,
)]
#[repr(C)]
pub enum Section {
    /// The wave it starts from, its gain and FXM.
    #[default]
    Wave,
    /// Its tuning and pitch envelope.
    Pitch,
    /// Its filter and filter envelope.
    Filter,
    /// Its level, pan and amp envelope, and when it starts.
    Amp,
    /// LFO 1.
    Lfo1,
    /// LFO 2.
    Lfo2,
    /// The step LFO's pattern.
    Step,
    /// How the layers combine into the sound, Roland's Tone Mix Table:
    /// the whole sound's structures, boosters and velocity layers, and
    /// each layer's keys and velocities.
    Mix,
    /// What the keyboard's modulation (its red pad) moves, and whether
    /// the layers follow it.
    Modulation,
}

impl Section {
    /// Whether its Reset puts back the whole sound's: the Mix every
    /// layer's, Modulation its routes whole; the rest the layers selected.
    #[must_use]
    pub const fn resets_whole_sound(self) -> bool {
        match self {
            Self::Mix | Self::Modulation => true,
            Self::Wave
            | Self::Pitch
            | Self::Filter
            | Self::Amp
            | Self::Lfo1
            | Self::Lfo2
            | Self::Step => false,
        }
    }

    /// Its name, as the Layers tab shows it.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Wave => words::WAVE,
            Self::Pitch => words::PITCH,
            Self::Filter => words::FILTER,
            Self::Amp => words::AMP,
            Self::Lfo1 => words::LFO_1,
            Self::Lfo2 => words::LFO_2,
            Self::Step => "Step LFO",
            Self::Mix => words::MIX,
            Self::Modulation => words::MODULATION,
        }
    }

    /// What it does to the sound, in a few words.
    #[must_use]
    pub const fn what(self) -> &'static str {
        match self {
            Self::Wave => "the sound the layer starts from",
            Self::Pitch => "its tuning, and how the pitch moves over a note",
            Self::Filter => "its brightness, and how it opens and closes",
            Self::Amp => "its loudness and place, the shape of each note, and when it starts",
            Self::Lfo1 | Self::Lfo2 => {
                "a steady movement of pitch, filter, level or pan: vibrato, wah, tremolo, auto-pan"
            }
            Self::Step => "a 16-step pattern an LFO plays when its wave is Step",
            Self::Mix => {
                "how the layers combine into the sound: in pairs, through the booster or ring modulation, and which keys and how hard you play for each to sound (Roland's Tone Mix Table)"
            }
            Self::Modulation => {
                "what the keyboard's red pad (modulation) moves as you hold it, for the whole sound, and which layers follow it"
            }
        }
    }

    /// Its settings in groups by what they do: the main ones, how they
    /// respond to playing, the envelope's stages in order, and the rest.
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "a table: every setting, once, in its group"
    )]
    pub const fn groups(self) -> &'static [(&'static str, &'static [LayerControl])] {
        use LayerControl as C;
        match self {
            Self::Wave => &[(
                "Strength & grit",
                &[C::WaveGain, C::FxmSwitch, C::FxmColor, C::FxmDepth],
            )],
            Self::Pitch => &[
                (
                    "Tuning",
                    &[C::Coarse, C::Fine, C::RandomPitch, C::PitchKeyfollow],
                ),
                (
                    words::ENVELOPE,
                    &[
                        C::PitchLevel0,
                        C::PitchAttack,
                        C::PitchLevel1,
                        C::PitchDecay,
                        C::PitchLevel2,
                        C::PitchTime3,
                        C::PitchLevel3,
                        C::PitchRelease,
                        C::PitchLevel4,
                    ],
                ),
                (
                    words::ENVELOPE_RESPONSE,
                    &[C::PitchDepth, C::PitchVelocity, C::PitchTimeKeyfollow],
                ),
            ],
            Self::Filter => &[
                (words::TONE, &[C::FilterType, C::Cutoff, C::Resonance]),
                (
                    "Keys & velocity",
                    &[
                        C::CutoffKeyfollow,
                        C::CutoffVelocity,
                        C::CutoffVelocityCurve,
                        C::ResonanceVelocity,
                    ],
                ),
                (
                    words::ENVELOPE,
                    &[
                        C::FilterLevel0,
                        C::FilterAttack,
                        C::FilterLevel1,
                        C::FilterDecay,
                        C::FilterLevel2,
                        C::FilterTime3,
                        C::FilterSustain,
                        C::FilterRelease,
                        C::FilterLevel4,
                    ],
                ),
                (
                    words::ENVELOPE_RESPONSE,
                    &[
                        C::FilterDepth,
                        C::FilterEnvVelocity,
                        C::FilterEnvVelocityCurve,
                        C::FilterAttackVelocity,
                        C::FilterTimeKeyfollow,
                    ],
                ),
            ],
            Self::Amp => &[
                ("Loudness", &[C::Level, C::AmpVelocity, C::AmpVelocityCurve]),
                (
                    words::PAN,
                    &[C::Pan, C::PanKeyfollow, C::RandomPan, C::AlternatePan],
                ),
                (words::SENDS, &[C::DryLevel, C::ChorusLevel, C::ReverbLevel]),
                (
                    words::ENVELOPE,
                    &[
                        C::AmpAttack,
                        C::AmpLevel1,
                        C::AmpDecay,
                        C::AmpLevel2,
                        C::AmpTime3,
                        C::AmpSustain,
                        C::AmpRelease,
                    ],
                ),
                (
                    words::ENVELOPE_RESPONSE,
                    &[C::EnvMode, C::AmpAttackVelocity, C::AmpTimeKeyfollow],
                ),
                ("Bias", &[C::BiasLevel, C::BiasPosition, C::BiasDirection]),
                ("Delayed start", &[C::DelayMode, C::DelayTime]),
            ],
            Self::Lfo1 => &[
                (
                    "Shape",
                    &[
                        C::Lfo1Wave,
                        C::Lfo1Rate,
                        C::Lfo1RateDetune,
                        C::Lfo1Offset,
                        C::Lfo1KeyTrigger,
                    ],
                ),
                (
                    "Timing",
                    &[
                        C::Lfo1Delay,
                        C::Lfo1DelayKeyfollow,
                        C::Lfo1FadeMode,
                        C::Lfo1FadeTime,
                    ],
                ),
                (
                    words::MOVES,
                    &[C::Lfo1Pitch, C::Lfo1Filter, C::Lfo1Amp, C::Lfo1Pan],
                ),
            ],
            Self::Lfo2 => &[
                (
                    "Shape",
                    &[
                        C::Lfo2Wave,
                        C::Lfo2Rate,
                        C::Lfo2RateDetune,
                        C::Lfo2Offset,
                        C::Lfo2KeyTrigger,
                    ],
                ),
                (
                    "Timing",
                    &[
                        C::Lfo2Delay,
                        C::Lfo2DelayKeyfollow,
                        C::Lfo2FadeMode,
                        C::Lfo2FadeTime,
                    ],
                ),
                (
                    words::MOVES,
                    &[C::Lfo2Pitch, C::Lfo2Filter, C::Lfo2Amp, C::Lfo2Pan],
                ),
            ],
            Self::Step => &[(
                "Steps",
                &[
                    C::StepType,
                    C::Step1,
                    C::Step2,
                    C::Step3,
                    C::Step4,
                    C::Step5,
                    C::Step6,
                    C::Step7,
                    C::Step8,
                    C::Step9,
                    C::Step10,
                    C::Step11,
                    C::Step12,
                    C::Step13,
                    C::Step14,
                    C::Step15,
                    C::Step16,
                ],
            )],
            // The whole sound's, then the layer picked's keys and
            // velocities (their ends dragged on the mix's lanes): each its
            // own.
            Self::Mix => &[
                (
                    "Combining",
                    &[
                        C::VelocityControl,
                        C::Structure12,
                        C::Booster12,
                        C::Structure34,
                        C::Booster34,
                    ],
                ),
                (
                    "Fades",
                    &[
                        C::KeyLow,
                        C::KeyHigh,
                        C::KeyFadeLow,
                        C::KeyFadeHigh,
                        C::VelocityLow,
                        C::VelocityHigh,
                        C::VelocityFadeLow,
                        C::VelocityFadeHigh,
                    ],
                ),
            ],
            Self::Modulation => &[(
                words::MOVES,
                &[
                    C::ModTarget1,
                    C::ModAmount1,
                    C::ModTarget2,
                    C::ModAmount2,
                    C::ModTarget3,
                    C::ModAmount3,
                    C::ModTarget4,
                    C::ModAmount4,
                ],
            )],
        }
    }
}

impl LayerControl {
    /// What it does to the sound, for its tooltip.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "a sentence or two for each setting")]
    pub const fn help(self) -> &'static str {
        match self {
            Self::Switch => "Whether this layer sounds.",
            Self::Level => "How loud this layer is in the sound's mix.",
            Self::Pan => "Where this layer sits between left and right.",
            Self::DryLevel => {
                "How much of this layer is heard as it is, besides the chorus and reverb."
            }
            Self::ChorusLevel => {
                "How much of this layer goes to the chorus. Turning a part's Chorus up sets every layer's to full, unless you've set it here."
            }
            Self::ReverbLevel => "How much of this layer goes to the reverb.",
            Self::Coarse => {
                "Transposes this layer in semitones: 12 is an octave. Layers an octave or a fifth apart thicken a sound."
            }
            Self::Fine => {
                "Detunes this layer in cents. A few cents against another layer gives a thick, chorused sound."
            }
            Self::PitchDepth => {
                "How far each note's pitch starts away from the note, in semitones: a blip or swoop into it. 0 for none."
            }
            Self::PitchAttack => "How long the pitch takes to move from its Start to its Peak.",
            Self::PitchDecay => "How long the pitch takes to move from its Peak to its Break.",
            Self::FilterType => {
                "Low pass cuts the highs (warm: the classic synth filter); high pass cuts the lows (thin); band pass keeps a middle band; peaking boosts one. Low pass 2 is gentler, and 2 and 3 suit acoustic sounds; both ignore Resonance."
            }
            Self::Cutoff => {
                "Where the filter starts to cut: lower is darker and softer, higher brighter."
            }
            Self::Resonance => {
                "A ringing peak at the cutoff: higher gives the squelchy, vocal synth sound."
            }
            Self::CutoffKeyfollow => {
                "How the cutoff rises with higher notes: +100 keeps the tone even across the keys, 0 leaves high notes duller, negative makes them darker still."
            }
            Self::CutoffVelocity => {
                "How much harder playing opens the filter: soft notes darker, hard ones brighter."
            }
            Self::ResonanceVelocity => "How much harder playing raises the resonance.",
            Self::FilterDepth => {
                "How far the filter envelope opens the filter on each note; negative closes it instead."
            }
            Self::FilterAttack => "How long the filter takes to open after a note starts.",
            Self::FilterDecay => "How long it then takes to fall to the sustain.",
            Self::FilterSustain => "How open the filter stays while you hold the note.",
            Self::FilterRelease => "How long the filter takes to close after you let go.",
            Self::AmpVelocity => {
                "How much louder this layer plays when you play harder; 0 plays every note alike."
            }
            Self::AmpAttack => {
                "How long a note takes to reach full volume: 0 is instant, higher fades in like strings."
            }
            Self::AmpDecay => "How long the volume then takes to fall to the sustain.",
            Self::AmpSustain => {
                "The volume while you hold a note: 0 makes notes die away, like a pluck or a piano."
            }
            Self::AmpRelease => "How long a note rings on after you let go.",
            Self::Lfo1Wave | Self::Lfo2Wave => {
                "The LFO's shape: a sine moves smoothly, a square jumps between two values, random jumps anywhere (sample & hold). Bend up and down need Key trigger on; Chaos ignores Rate; Step plays the Step LFO's pattern."
            }
            Self::Lfo1Rate | Self::Lfo2Rate => {
                "How fast the LFO moves. Past 127 it keeps time with the tempo, in note values."
            }
            Self::Lfo1Delay | Self::Lfo2Delay => {
                "How long after a note starts the LFO comes in: vibrato that blooms on long notes. With Fade on release, how long after you let go."
            }
            Self::Lfo1Pitch | Self::Lfo2Pitch => "How far the LFO moves the pitch: vibrato.",
            Self::Lfo1Filter | Self::Lfo2Filter => {
                "How far the LFO moves the cutoff: a wah or wobble."
            }
            Self::Lfo1Amp | Self::Lfo2Amp => "How far the LFO moves the volume: tremolo.",
            Self::Lfo1Pan | Self::Lfo2Pan => {
                "How far the LFO moves the sound between left and right: auto-pan."
            }
            Self::KeyLow => "The lowest key this layer plays.",
            Self::KeyHigh => "The highest key this layer plays.",
            Self::KeyFadeLow => {
                "Over how many keys below its lowest the layer fades in, so a split blends rather than cuts."
            }
            Self::KeyFadeHigh => {
                "Over how many keys above its highest the layer fades out, so a split blends rather than cuts."
            }
            Self::VelocityLow => {
                "The softest you can play and still hear this layer: raise it for a layer that comes in only when you dig in."
            }
            Self::VelocityHigh => {
                "The hardest you can play and still hear this layer: lower it for a layer heard only when you play softly."
            }
            Self::VelocityFadeLow => {
                "Over how much softer than its softest the layer fades in, so it blends in rather than switching on."
            }
            Self::VelocityFadeHigh => {
                "Over how much harder than its hardest the layer fades out, so it blends out rather than switching off."
            }
            Self::FollowsModulation => {
                "Whether this layer follows the modulation: the keyboard's red pad."
            }
            Self::ModTarget1 | Self::ModTarget2 | Self::ModTarget3 | Self::ModTarget4 => {
                "What the red pad moves as its modulation builds up while you hold it."
            }
            Self::ModAmount1 | Self::ModAmount2 | Self::ModAmount3 | Self::ModAmount4 => {
                "How far it goes once the red pad's modulation has built up (hold the pad: it rises wherever you touch); negative moves it the other way, e.g. pan left instead of right."
            }
            Self::RandomPitch => {
                "How far each note's pitch strays, at random: a little for an analogue, slightly-out feel; a lot for effects."
            }
            Self::FxmSwitch => {
                "FXM (frequency cross modulation): the wave modulates itself, for a grittier, metallic or bell-like edge."
            }
            Self::FxmColor => "FXM's character: higher is grainier, lower more metallic.",
            Self::FxmDepth => "How much FXM: higher is harsher.",
            Self::Lfo1FadeMode | Self::Lfo2FadeMode => {
                "When the LFO fades in or out: from each note, or from when you let it go. In on note makes vibrato swell in on long notes."
            }
            Self::Lfo1FadeTime | Self::Lfo2FadeTime => "How long the LFO takes to fade.",
            Self::StepType => {
                "Jumps moves from step to step at once, like a sequencer; Slopes glides between them."
            }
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
            | Self::Step16 => {
                "A step of the pattern an LFO plays when its wave is Step: drag it up or down. How far it moves the pitch, filter … is the LFO's depth: at Pitch +63 each step is 50 cents, so 24 is an octave."
            }
            Self::AnalogFeel => {
                "Slight, ever-changing drift in pitch and tone, as an old analogue synth's."
            }
            Self::Structure12 | Self::Structure34 => {
                "How the pair of layers combine. 1 keeps them separate. 2 runs them through both filters in turn, for a stronger filter. 3 and 4 distort them through the booster (set Boost). 5 to 10 ring-modulate them for new, clangy overtones; 6, 8 and 10 also mix in the second layer as it is. The first layer's level sets the balance. Both must play (on the same keys and velocities), or the one that does plays as 1."
            }
            Self::Booster12 | Self::Booster34 => {
                "How hard the booster drives the pair (structures 3 and 4): more is rougher. For real distortion, set the layers' Gain to +12 dB too."
            }
            Self::PitchTime3 => "How long the pitch takes to move from its Break to its Sustain.",
            Self::PitchLevel2 => {
                "Where the pitch is after the first decay, before Decay 2 takes it to the Sustain."
            }
            Self::FilterTime3 => "How long the filter takes to move from its Break to its Sustain.",
            Self::FilterLevel0 => "How open the filter envelope starts, when you play.",
            Self::FilterLevel1 => "How open the filter envelope gets at the end of the attack.",
            Self::FilterLevel2 => {
                "How open the filter is after the first decay, before Decay 2 takes it to the Sustain."
            }
            Self::FilterLevel4 => "Where the filter envelope ends after you let go.",
            Self::AmpTime3 => "How long the volume takes to move from its Break to its Sustain.",
            Self::AmpLevel1 => "How loud the note gets at the end of the attack.",
            Self::AmpLevel2 => {
                "How loud the note is after the first decay, before Decay 2 takes it to the Sustain."
            }
            Self::EnvMode => {
                "Sustains: a looped wave plays on while you hold the key. Dies away: it fades out on its own even if you hold it, like a pluck. A wave that decays by itself never sustains."
            }
            Self::LegatoRetrigger => {
                "In Mono with Legato, On starts each joined note again (its attack heard); Off only changes the pitch, for smooth wind and string lines. For big jumps, Roland suggests On."
            }
            Self::PortamentoMode => {
                "When the glide happens: Always, or only between joined notes (Legato), played before you let go of the last. With the Part's Glide set to Sound or On."
            }
            Self::PortamentoType => {
                "Rate: a longer jump glides for longer. Time: every glide takes the same time, however far."
            }
            Self::PortamentoStart => {
                "A new note in the middle of a glide: Pitch starts the next glide from wherever the pitch is; Note from where the last glide was heading."
            }
            Self::StretchTune => {
                "Tunes the low notes a little flat and the high ones a little sharp, as pianos are tuned, so octaves across the keyboard sound in tune: 1 to 3 stretch more. Off is exact equal tuning."
            }
            Self::VelocityControl => {
                "How the layers are picked as you play. On: each plays only within its Velocity range. Random and Cycle: one layer for each note, at random or in turn, however hard you play. Off: every layer plays at any velocity, whatever its range."
            }
            Self::WaveGain => {
                "How hard the wave drives the rest of the layer: louder, and into the filter harder."
            }
            Self::PitchKeyfollow => {
                "How the pitch follows the keys: +100 as normal, 0 the same pitch on every key (drones, drums, effects), +200 twice as far."
            }
            Self::PitchLevel0 => {
                "Where the pitch starts when you play, against the note: with the depth, a swoop into it."
            }
            Self::PitchLevel1 => "Where the pitch is at the end of the attack.",
            Self::PitchLevel3 => "Where the pitch stays while you hold the note.",
            Self::PitchLevel4 => {
                "Where the pitch goes after you let go: a fall or rise at the end of a note."
            }
            Self::PitchRelease => "How long the pitch takes to reach its end after you let go.",
            Self::PitchVelocity => {
                "How much harder playing makes the pitch envelope bend further; negative, less far."
            }
            Self::PitchTimeKeyfollow => {
                "Shorter pitch-envelope times for higher notes (positive) or longer (negative); from C4, and all but the attack."
            }
            Self::CutoffVelocityCurve | Self::FilterEnvVelocityCurve | Self::AmpVelocityCurve => {
                "The shape of the response to playing harder: Fixed ignores how hard you play; 1 to 7 are Roland's curves, from gentle to steep."
            }
            Self::FilterEnvVelocity => {
                "How much harder playing makes the filter envelope open the filter further; negative, less far."
            }
            Self::FilterAttackVelocity => {
                "Harder playing makes the filter envelope's attack faster (positive) or slower (negative)."
            }
            Self::FilterTimeKeyfollow => {
                "Shorter filter-envelope times for higher notes (positive) or longer (negative), as real instruments do; from C4, and all but the attack."
            }
            Self::AmpAttackVelocity => {
                "Harder playing makes notes start faster (positive) or slower (negative)."
            }
            Self::AmpTimeKeyfollow => {
                "Shorter amp-envelope times for higher notes (positive), as a piano's high notes die sooner; negative, longer. From C4, and all but the attack."
            }
            Self::PanKeyfollow => {
                "Higher notes further right (positive) or left (negative), as across a piano's keys. With a Structure of 2 to 10, a pair's pan comes from its second layer."
            }
            Self::RandomPan => {
                "Each note somewhere else between left and right, at random: 0 for none. With a Structure of 2 to 10, a pair's pan comes from its second layer."
            }
            Self::AlternatePan => {
                "Notes alternate left and right, one after the other; L starts on the other side, so two layers at L and R swap places. With a Structure of 2 to 10, a pair's pan comes from its second layer."
            }
            Self::BiasLevel => {
                "How the level changes away from the bias key: negative fades the layer out, positive brings it up. With two layers, a crossfade across the keys."
            }
            Self::BiasPosition => "The key the bias changes the level from.",
            Self::BiasDirection => {
                "Which keys the bias changes: below the bias key, above it, both sides, or the whole keyboard."
            }
            Self::DelayMode => {
                "When the layer comes in: Normal after the delay time, even if you've let go; Hold after it only if you're still holding the key; On release after you let go; Release decay after you let go, its envelope having run meanwhile, so often only its release is heard."
            }
            Self::DelayTime => {
                "How long before the layer comes in. Try 10 to 60: near 127 it's longer than most notes. Past 127 it keeps time with the tempo."
            }
            Self::Lfo1RateDetune | Self::Lfo2RateDetune => {
                "How much the LFO's speed varies from note to note, so chords don't wobble in step. Not while the rate is a note value."
            }
            Self::Lfo1DelayKeyfollow | Self::Lfo2DelayKeyfollow => {
                "A shorter LFO delay for higher notes (positive) or longer (negative)."
            }
            Self::Lfo1KeyTrigger | Self::Lfo2KeyTrigger => {
                "On: the LFO starts again from the same point with each note, so every note moves alike. Off: it runs on its own."
            }
            Self::Lfo1Offset | Self::Lfo2Offset => {
                "Where the LFO swings around: 0 either side of the setting; +100 only up (vibrato only sharp), −100 only down."
            }
        }
    }

    /// What the editor calls it: a known synth name, short in its card.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "a word or two for each setting")]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Switch => words::ON,
            // In the Bias card: Roland's Bias Level.
            Self::Level | Self::BiasLevel => words::LEVEL,
            Self::DryLevel => words::DRY,
            Self::ChorusLevel => words::CHORUS,
            Self::ReverbLevel => words::REVERB,
            // In their cards, Pan and Bias: Roland's Bias Position.
            Self::Pan | Self::BiasPosition => "Position",
            Self::Lfo1Pan | Self::Lfo2Pan => words::PAN,
            Self::Coarse => words::COARSE,
            Self::Fine => words::FINE,
            Self::FilterType => words::TYPE,
            Self::Cutoff => words::CUTOFF,
            Self::Resonance => words::RESONANCE,
            Self::FilterDepth | Self::FxmDepth | Self::PitchDepth => words::DEPTH,
            Self::FilterAttack | Self::AmpAttack | Self::PitchAttack => words::ATTACK,
            Self::FilterDecay | Self::AmpDecay | Self::PitchDecay => words::DECAY,
            Self::PitchTime3 | Self::FilterTime3 | Self::AmpTime3 => words::DECAY_2,
            Self::PitchLevel2 | Self::FilterLevel2 | Self::AmpLevel2 => words::BREAK,
            Self::EnvMode => "Held note",
            Self::LegatoRetrigger => words::RETRIGGER,
            Self::PortamentoMode => words::GLIDE_WHEN,
            Self::PortamentoType => words::GLIDE_BY,
            Self::PortamentoStart => words::GLIDE_FROM,
            Self::FilterSustain | Self::AmpSustain | Self::PitchLevel3 => words::SUSTAIN,
            Self::FilterRelease | Self::AmpRelease | Self::PitchRelease => words::RELEASE,
            Self::Lfo1Wave | Self::Lfo2Wave => words::WAVE,
            Self::Lfo1Rate | Self::Lfo2Rate => words::RATE,
            Self::Lfo1Delay | Self::Lfo2Delay => words::DELAY,
            // In its card, Delayed start: Roland's Tone Delay Time.
            Self::DelayTime => words::TIME,
            // Their depths, by what they move, as synths name them.
            Self::Lfo1Pitch | Self::Lfo2Pitch => words::PITCH,
            Self::Lfo1Filter | Self::Lfo2Filter => words::FILTER,
            Self::Lfo1Amp | Self::Lfo2Amp => words::AMP,
            Self::KeyLow => "Lowest",
            Self::KeyHigh => "Highest",
            Self::VelocityLow => words::SOFTEST,
            Self::VelocityHigh => words::HARDEST,
            Self::KeyFadeLow => "Low fade",
            Self::KeyFadeHigh => "High fade",
            Self::VelocityFadeLow => "Soft fade",
            Self::VelocityFadeHigh => "Hard fade",
            // In the Pan card, the pan's: Roland's Pan Keyfollow.
            Self::CutoffKeyfollow | Self::PitchKeyfollow | Self::PanKeyfollow => words::KEY_FOLLOW,
            // In the filter's Keys & velocity card, the cutoff's.
            Self::CutoffVelocity
            | Self::AmpVelocity
            | Self::PitchVelocity
            | Self::FilterEnvVelocity => words::VELOCITY,
            Self::ResonanceVelocity => "Reso velocity",
            Self::FollowsModulation => words::MODULATION,
            // Each amount beside its target, numbered as it.
            Self::ModTarget1 => "Target 1",
            Self::ModTarget2 => "Target 2",
            Self::ModTarget3 => "Target 3",
            Self::ModTarget4 => "Target 4",
            Self::ModAmount1 => "Amount 1",
            Self::ModAmount2 => "Amount 2",
            Self::ModAmount3 => "Amount 3",
            Self::ModAmount4 => "Amount 4",
            // In the Pan card, Roland's Random Pan Depth.
            Self::RandomPitch | Self::RandomPan => words::RANDOM,
            Self::FxmSwitch => words::FXM,
            Self::FxmColor => "Colour",
            Self::Lfo1FadeMode | Self::Lfo2FadeMode => "Fade",
            Self::Lfo1FadeTime | Self::Lfo2FadeTime => "Fade time",
            // In the Steps card: how one step goes to the next.
            Self::StepType => "Step type",
            Self::Step1 => "1",
            Self::Step2 => "2",
            Self::Step3 => "3",
            Self::Step4 => "4",
            Self::Step5 => "5",
            Self::Step6 => "6",
            Self::Step7 => "7",
            Self::Step8 => "8",
            Self::Step9 => "9",
            Self::Step10 => "10",
            Self::Step11 => "11",
            Self::Step12 => "12",
            Self::Step13 => "13",
            Self::Step14 => "14",
            Self::Step15 => "15",
            Self::Step16 => "16",
            Self::AnalogFeel => words::ANALOG_FEEL,
            Self::Structure12 => "1 & 2",
            Self::Booster12 => "Boost 1 & 2",
            Self::Structure34 => "3 & 4",
            Self::Booster34 => "Boost 3 & 4",
            Self::VelocityControl => "Velocity layers",
            Self::StretchTune => words::STRETCH_TUNING,
            Self::WaveGain => words::GAIN,
            Self::PitchLevel0 | Self::FilterLevel0 => words::START,
            Self::DelayMode => words::MODE,
            Self::PitchLevel1 | Self::FilterLevel1 | Self::AmpLevel1 => words::PEAK,
            Self::PitchLevel4 | Self::FilterLevel4 => words::END,
            Self::PitchTimeKeyfollow | Self::FilterTimeKeyfollow | Self::AmpTimeKeyfollow => {
                "Time follow"
            }
            Self::CutoffVelocityCurve | Self::FilterEnvVelocityCurve | Self::AmpVelocityCurve => {
                "Velocity curve"
            }
            // Roland's Env T1 V-Sens: velocity on the attack's time.
            Self::FilterAttackVelocity | Self::AmpAttackVelocity => "Atk time velo",
            // In the Pan card: Roland's Alternate Pan Depth.
            Self::AlternatePan => "Alternate",
            // In the Bias card: Roland's Bias Direction.
            Self::BiasDirection => "Direction",
            Self::Lfo1RateDetune | Self::Lfo2RateDetune => "Rate detune",
            Self::Lfo1DelayKeyfollow | Self::Lfo2DelayKeyfollow => "Delay follow",
            Self::Lfo1KeyTrigger | Self::Lfo2KeyTrigger => "Key trigger",
            Self::Lfo1Offset | Self::Lfo2Offset => "Offset",
        }
    }
}

/// How hard a layer must be played, in words; empty for any velocity.
#[must_use]
pub fn velocity_text(low: u8, high: u8) -> String {
    if low <= 1 && high >= 127 {
        String::new()
    } else {
        format!("Velocity {low}–{high}")
    }
}
