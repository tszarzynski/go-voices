//! Undo and Redo: what a preset keeps, step by step.
//!
//! A step is what was kept before a change: what plays (parts, settings,
//! effects and the looper's clips) and the presets. Whatever made the
//! change, it's kept the same way, so every change to them can be undone,
//! with nothing to say how. What isn't kept (what's shown, what plays
//! live, preferences) isn't undone.

use alloc::{collections::VecDeque, sync::Arc, vec::Vec};

use crate::{
    kit::KeyControl,
    layer::LayerControl,
    part::{Control, Unit},
    settings::{Preset, Setup, Song},
};

/// The most steps kept to undo: past these, the oldest goes.
pub const MOST: usize = 100;

/// A preset list, shared by the steps that hold the same one.
pub type Presets = Arc<Vec<Preset>>;

/// What Undo and Redo put back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// What plays.
    pub setup: Setup,
    /// The presets: shared with the model until either changes them.
    pub presets: Presets,
    /// The preset loaded, if any.
    pub loaded: Option<u32>,
}

/// One change, to undo or redo: what it was called, and what was kept
/// the other side of it.
#[derive(Clone, Debug)]
struct Step {
    name: StepName,
    kept: Kept,
}

/// What made a change, for its step's name and for merging a run of the
/// same change into one step: a knob turned through many values, a
/// sound picked after sound while browsing, an overdub's notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cause {
    /// What the Edit menu calls it: "Pick Sound", "Change Cutoff".
    pub name: StepName,
    /// Changes in a row with the same are one step.
    pub merge: Option<Merge>,
}

impl Cause {
    /// A change of its own: never merged.
    pub const fn new(name: StepName) -> Self {
        Self { name, merge: None }
    }

    /// A change merged with others like it in a row.
    pub const fn merged(name: StepName, merge: Merge) -> Self {
        Self {
            name,
            merge: Some(merge),
        }
    }
}

/// What a step is called: worded for the Edit menu by
/// [`crate::words::step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepName {
    /// Anything kept that has no name of its own.
    Change,
    /// A sound picked.
    PickSound,
    /// A part added.
    AddPart,
    /// A part removed.
    RemovePart,
    /// A part duplicated.
    DuplicatePart,
    /// A part muted or unmuted.
    MutePart,
    /// A part made MIDI only, or not.
    MidiOnly,
    /// A part's keys set.
    SetKeys,
    /// A part's settings copied to another.
    CopySettings,
    /// A preset saved.
    SavePreset,
    /// A preset recalled.
    RecallPreset,
    /// A new preset started.
    NewPreset,
    /// What plays put back as the preset loaded keeps it.
    RevertToSaved,
    /// A preset updated to what plays.
    UpdatePreset,
    /// A preset renamed.
    RenamePreset,
    /// A preset deleted.
    DeletePreset,
    /// A stroke across steps' bars.
    ChangeSteps,
    /// A part's or the keyboard's setting changed.
    ChangeSetting(Control),
    /// A part's or the keyboard's setting reset.
    ResetSetting(Control),
    /// A drum key's setting changed.
    ChangeKeySetting(KeyControl),
    /// A drum key's setting reset.
    ResetKeySetting(KeyControl),
    /// A drum key reset.
    ResetKey,
    /// A drum kit reset.
    ResetKit,
    /// A sound's layers reset.
    ResetLayers,
    /// A drum key pasted.
    PasteKey,
    /// A layer's or a drum key's wave changed.
    ChangeWave,
    /// A layer's setting changed.
    ChangeLayerSetting(LayerControl),
    /// A layer's setting reset.
    ResetLayerSetting(LayerControl),
    /// A layer reset.
    ResetLayer,
    /// A section of a layer reset.
    ResetSection,
    /// A layer switched on or off.
    SwitchLayer,
    /// A modulation route changed, or whether a layer follows them.
    ChangeModulation,
    /// A layer's keys set.
    SetLayerKeys,
    /// A layer's velocities set.
    SetVelocities,
    /// A layer's keys reset.
    ResetLayerKeys,
    /// A modulation route reset.
    ResetModulation,
    /// A modulation route added.
    AddModulation,
    /// A modulation route removed.
    RemoveModulation,
    /// A layer pasted.
    PasteLayer,
    /// An effect reset.
    ResetEffect,
    /// Every effect reset.
    ResetEffects,
    /// An effect copied to another.
    CopyEffect,
    /// One change reset.
    ResetChange,
    /// Every change in the editor reset.
    ResetChanges,
    /// A looper clip recorded.
    Record,
    /// A looper clip overdubbed.
    Overdub,
    /// What was played captured into a looper clip.
    Capture,
    /// A looper clip renamed.
    RenameClip,
    /// A looper track muted or unmuted.
    MuteTrack,
    /// A looper clip set to play once.
    PlayOnce,
    /// A looper clip set to stop after it plays.
    ThenStop,
    /// A looper clip quantised.
    Quantise,
    /// A looper clip doubled.
    Double,
    /// A looper clip deleted.
    DeleteClip,
    /// A looper track's source changed.
    ChangeSource,
    /// A looper clip's length set.
    SetLength,
    /// A looper scene renamed.
    RenameScene,
    /// The looper's launch quantise set.
    LaunchQuantise,
}

/// What a run of changes merged into one step has in common.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Merge {
    /// A part's sound picked, again and again.
    Sound(usize),
    /// Presets stepped through.
    Presets,
    /// A part's or the keyboard's setting.
    Setting(Option<usize>, Control),
    /// A layer's setting.
    Layer(usize, u8, LayerControl),
    /// A layer's step LFO steps, one bar or another: a stroke across them.
    Steps(usize, u8),
    /// An effect's pattern steps, one bar or another: a stroke across them.
    Pattern(Unit),
    /// A drum key's setting, of one of its waves.
    Key(usize, u8, u8, KeyControl),
    /// A drum key's wave stepped through.
    KeyWave(usize, u8, u8),
    /// A part's keys.
    Keys(usize),
    /// A layer's keys.
    LayerKeys(usize, u8),
    /// A layer's velocities.
    Velocities(usize, u8),
    /// A modulation route.
    Route(usize, u8),
    /// A layer's wave stepped through.
    Wave(usize, u8),
    /// What the looper took in between two things asked of it: an
    /// overdub's notes, a recording's.
    Take(u32),
    /// What one thing asked changed, however many times it's kept: saving
    /// a preset, then recalling another, from one answer.
    Once(u32),
}

/// The steps to undo and redo.
#[derive(Debug, Default)]
pub struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    /// What's kept now: the far side of the last step.
    now: Option<Kept>,
    /// What made the last step, while more of it may merge into it.
    merge: Option<Merge>,
}

impl History {
    /// Starts again from `kept`, with nothing to undo: the settings read
    /// at launch.
    pub fn start(&mut self, kept: Kept) {
        *self = Self {
            now: Some(kept),
            ..Self::default()
        };
    }

    /// Presets added to what's kept now and at every step, as the app's own
    /// songs are once the Looper's on (D-64): a step of their own, they'd
    /// be undone, and lost, as already added.
    /// Steps that shared a list share the longer one: each list is copied
    /// once, not once a step.
    pub fn add_presets(&mut self, added: &[Preset]) {
        // Each list as it was, and as it is now.
        let mut grown: Vec<(Presets, Presets)> = Vec::new();
        let steps = self.undo.iter_mut().chain(self.redo.iter_mut());
        for kept in self.now.iter_mut().chain(steps.map(|step| &mut step.kept)) {
            if let Some((_, longer)) = grown
                .iter()
                .find(|(was, _)| Arc::ptr_eq(was, &kept.presets))
            {
                kept.presets = Arc::clone(longer);
            } else {
                let was = Arc::clone(&kept.presets);
                let mut longer = (*was).clone();
                longer.extend_from_slice(added);
                kept.presets = Arc::new(longer);
                grown.push((was, Arc::clone(&kept.presets)));
            }
        }
    }

    /// The highest preset id kept at any step: a new one goes above it, so
    /// none put back shares its id.
    pub fn most_preset_id(&self) -> Option<u32> {
        let steps = self.undo.iter().chain(self.redo.iter());
        self.now
            .iter()
            .chain(steps.map(|step| &step.kept))
            .flat_map(|kept| kept.presets.iter().map(|preset| preset.id))
            .max()
    }

    /// What's kept is now `kept`, by `cause`: a step to undo, if anything
    /// changed. Merged into the last if it's more of the same; a run that
    /// comes back to where it started leaves no step.
    pub fn note(&mut self, kept: Kept, cause: Cause) {
        let Some(now) = self.now.as_mut() else {
            self.now = Some(kept);
            return;
        };
        if *now == kept {
            return;
        }
        let before = core::mem::replace(now, kept);
        self.redo.clear();
        let more = cause.merge.is_some() && cause.merge == self.merge;
        if !more || self.undo.is_empty() {
            self.undo.push_back(Step {
                name: cause.name,
                kept: before,
            });
            if self.undo.len() > MOST {
                self.undo.pop_front();
            }
        }
        self.merge = cause.merge;
        if self
            .undo
            .back()
            .is_some_and(|step| Some(&step.kept) == self.now.as_ref())
        {
            self.undo.pop_back();
            self.merge = None;
        }
    }

    /// Ends the run of changes merging into the last step: the next is a
    /// step of its own, even if it's more of the same.
    pub const fn end_run(&mut self) {
        self.merge = None;
    }

    /// Whether `song` differs from the looper's as kept now.
    pub fn song_changed(&self, song: &Song) -> bool {
        self.now.as_ref().is_none_or(|now| now.setup.song != *song)
    }

    /// What's kept is now `kept`, as a step was put back: no step of its
    /// own, whatever tidying made it differ.
    pub fn settle(&mut self, kept: Kept) {
        self.now = Some(kept);
    }

    /// Takes the last step back: what was kept before it, now kept again.
    pub fn undo(&mut self) -> Option<&Kept> {
        let step = self.undo.pop_back()?;
        let now = self.now.replace(step.kept)?;
        self.redo.push(Step {
            name: step.name,
            kept: now,
        });
        self.merge = None;
        self.now.as_ref()
    }

    /// Takes the last step undone again.
    pub fn redo(&mut self) -> Option<&Kept> {
        let step = self.redo.pop()?;
        let now = self.now.replace(step.kept)?;
        self.undo.push_back(Step {
            name: step.name,
            kept: now,
        });
        self.merge = None;
        self.now.as_ref()
    }

    /// What Undo would take back, if anything.
    pub fn undo_name(&self) -> Option<StepName> {
        self.undo.back().map(|step| step.name)
    }

    /// What Redo would do again, if anything.
    pub fn redo_name(&self) -> Option<StepName> {
        self.redo.last().map(|step| step.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What's kept, told apart by the preset loaded.
    fn kept(n: u32) -> Kept {
        Kept {
            setup: Setup::default(),
            presets: Arc::default(),
            loaded: Some(n),
        }
    }

    fn started() -> History {
        let mut history = History::default();
        history.start(kept(0));
        history
    }

    #[test]
    fn a_step_undone_can_be_redone_till_something_else_changes() {
        let mut history = started();
        history.note(kept(1), Cause::new(StepName::AddPart));
        history.note(kept(2), Cause::new(StepName::MutePart));
        assert_eq!(history.undo_name(), Some(StepName::MutePart));
        assert_eq!(history.undo(), Some(&kept(1)));
        assert_eq!(history.redo_name(), Some(StepName::MutePart));
        assert_eq!(history.undo(), Some(&kept(0)));
        assert_eq!(history.undo(), None);
        assert_eq!(history.redo(), Some(&kept(1)));
        history.note(kept(3), Cause::new(StepName::RemovePart));
        assert_eq!(history.redo_name(), None, "a new change clears Redo");
        assert_eq!(history.undo(), Some(&kept(1)));
    }

    #[test]
    fn what_s_settled_is_kept_with_no_step_and_the_next_step_undoes_to_it() {
        let mut history = started();
        history.note(kept(1), Cause::new(StepName::AddPart));
        history.settle(kept(2));
        assert_eq!(
            history.undo_name(),
            Some(StepName::AddPart),
            "no step of its own"
        );
        history.note(kept(3), Cause::new(StepName::MutePart));
        assert_eq!(history.undo(), Some(&kept(2)));
    }

    #[test]
    fn presets_added_leave_steps_that_shared_a_list_sharing_one() {
        let list = Arc::new(vec![Preset::default()]);
        let with = |n| Kept {
            presets: Arc::clone(&list),
            ..kept(n)
        };
        let mut history = History::default();
        history.start(with(0));
        history.note(with(1), Cause::new(StepName::AddPart));
        history.note(with(2), Cause::new(StepName::MutePart));
        history.add_presets(&[Preset::default()]);
        let one = Arc::clone(&history.undo().unwrap().presets);
        let other = Arc::clone(&history.undo().unwrap().presets);
        assert_eq!(one.len(), 2);
        assert!(Arc::ptr_eq(&one, &other), "one copy, not one a step");
    }

    #[test]
    fn nothing_changed_is_no_step() {
        let mut history = started();
        history.note(kept(0), Cause::new(StepName::MutePart));
        assert_eq!(history.undo_name(), None);
    }

    #[test]
    fn a_run_of_the_same_change_is_one_step() {
        let mut history = started();
        let turn = || {
            Cause::merged(
                StepName::ChangeSetting(Control::Cutoff),
                Merge::Setting(Some(0), Control::Cutoff),
            )
        };
        for n in 1..=5 {
            history.note(kept(n), turn());
        }
        assert_eq!(history.undo(), Some(&kept(0)), "the whole turn");
        assert_eq!(history.undo_name(), None);

        // Another change between: two steps.
        let mut history = started();
        history.note(kept(1), turn());
        history.note(kept(2), Cause::new(StepName::MutePart));
        history.note(kept(3), turn());
        assert_eq!(history.undo(), Some(&kept(2)));

        // After an undo, the same change again is a step of its own.
        history.note(kept(4), turn());
        history.note(kept(5), turn());
        assert_eq!(history.undo(), Some(&kept(2)));
        assert_eq!(history.undo(), Some(&kept(1)));
    }

    #[test]
    fn a_run_ended_is_a_step_of_its_own_after() {
        let mut history = started();
        let turn = || {
            Cause::merged(
                StepName::ChangeSetting(Control::Cutoff),
                Merge::Setting(Some(0), Control::Cutoff),
            )
        };
        history.note(kept(1), turn());
        history.note(kept(2), turn());
        history.end_run();
        history.note(kept(3), turn());
        history.note(kept(4), turn());
        assert_eq!(history.undo(), Some(&kept(2)), "the second run");
        assert_eq!(history.undo(), Some(&kept(0)), "the first");
    }

    #[test]
    fn a_turn_back_to_where_it_started_leaves_no_step() {
        let mut history = started();
        let turn = || {
            Cause::merged(
                StepName::ChangeSetting(Control::Cutoff),
                Merge::Setting(Some(0), Control::Cutoff),
            )
        };
        history.note(kept(1), turn());
        history.note(kept(0), turn());
        assert_eq!(history.undo_name(), None);
    }

    #[test]
    fn past_the_most_steps_the_oldest_go() {
        let mut history = started();
        for n in 1..=u32::try_from(MOST).unwrap() + 10 {
            history.note(kept(n), Cause::new(StepName::MutePart));
        }
        let mut undone = 0;
        let mut last = None;
        while let Some(kept) = history.undo() {
            last = Some(kept.clone());
            undone += 1;
        }
        assert_eq!(undone, MOST);
        assert_eq!(last, Some(kept(10)));
    }

    #[test]
    fn each_step_is_worded_as_the_edit_menu_always_said_it() {
        use crate::{kit::KeyControl, layer::LayerControl, words::step};
        use StepName as S;
        let worded = [
            (S::Change, "Change"),
            (S::PickSound, "Pick Sound"),
            (S::AddPart, "Add Part"),
            (S::RemovePart, "Remove Part"),
            (S::DuplicatePart, "Duplicate Part"),
            (S::MutePart, "Mute Part"),
            (S::MidiOnly, "MIDI Only"),
            (S::SetKeys, "Set Keys"),
            (S::CopySettings, "Copy Settings"),
            (S::SavePreset, "Save Preset"),
            (S::RecallPreset, "Recall Preset"),
            (S::NewPreset, "New Preset"),
            (S::RevertToSaved, "Revert to Saved"),
            (S::UpdatePreset, "Update Preset"),
            (S::RenamePreset, "Rename Preset"),
            (S::DeletePreset, "Delete Preset"),
            (S::ChangeSteps, "Change Steps"),
            (S::ChangeSetting(Control::Cutoff), "Change Cutoff"),
            (S::ResetSetting(Control::Cutoff), "Reset Cutoff"),
            (S::ChangeKeySetting(KeyControl::Pitch), "Change Pitch"),
            (
                S::ResetKeySetting(KeyControl::RandomPan),
                "Reset Random pan",
            ),
            (S::ResetKey, "Reset Key"),
            (S::ResetKit, "Reset Kit"),
            (S::ResetLayers, "Reset Layers"),
            (S::PasteKey, "Paste Key"),
            (S::ChangeWave, "Change Wave"),
            (S::ChangeLayerSetting(LayerControl::Level), "Change Level"),
            (S::ResetLayerSetting(LayerControl::DryLevel), "Reset Dry"),
            (S::ResetLayer, "Reset Layer"),
            (S::ResetSection, "Reset Section"),
            (S::SwitchLayer, "Switch Layer"),
            (S::ChangeModulation, "Change Modulation"),
            (S::SetLayerKeys, "Set Layer Keys"),
            (S::SetVelocities, "Set Velocities"),
            (S::ResetLayerKeys, "Reset Layer Keys"),
            (S::ResetModulation, "Reset Modulation"),
            (S::AddModulation, "Add Modulation"),
            (S::RemoveModulation, "Remove Modulation"),
            (S::PasteLayer, "Paste Layer"),
            (S::ResetEffect, "Reset Effect"),
            (S::ResetEffects, "Reset Effects"),
            (S::CopyEffect, "Copy Effect"),
            (S::ResetChange, "Reset Change"),
            (S::ResetChanges, "Reset Changes"),
            (S::Record, "Record"),
            (S::Overdub, "Overdub"),
            (S::Capture, "Capture"),
            (S::RenameClip, "Rename Clip"),
            (S::MuteTrack, "Mute Track"),
            (S::PlayOnce, "Play Once"),
            (S::ThenStop, "Then Stop"),
            (S::Quantise, "Quantise"),
            (S::Double, "Double"),
            (S::DeleteClip, "Delete Clip"),
            (S::ChangeSource, "Change Source"),
            (S::SetLength, "Set Length"),
            (S::RenameScene, "Rename Scene"),
            (S::LaunchQuantise, "Launch Quantise"),
        ];
        for (name, words) in worded {
            assert_eq!(step(name), words);
        }
    }
}
