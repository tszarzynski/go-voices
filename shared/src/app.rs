#![deny(clippy::wildcard_enum_match_arm)]
//! The Crux app: browse the sounds, send the one picked.

#![allow(
    clippy::wildcard_imports,
    reason = "one module, its parts in files: each sees the others as its own"
)]

use alloc::{collections::BTreeSet, string::String, sync::Arc, vec::Vec};
use core::ops::RangeInclusive;

use catalogue::{Bank, Catalogue, Category, Patch, Tag, Waves};
use crux_core::{
    App, Command,
    macros::effect,
    render::{RenderOperation, render},
};
use crux_midi::{
    Connections, MidiEvent, MidiMessage, Notice, Paced, Update,
    effects::{
        ConnectMidi, DisconnectMidi, ForgetDevice, MidiDevice, OpenBluetoothSettings,
        ScanBluetooth, StopBluetoothScan, TransmitMidi, WatchDevices,
    },
    wire::Wire,
};
use crux_time::operation::{ClearTimer, NotifyAfter};
use facet::Facet;
use serde::{Deserialize, Serialize};

use crate::{
    browse::{self, BankTree, Filters},
    classics, go_keys,
    history::Merge,
    kit::{self, KeyControl},
    layer::{self, LayerControl, RoutePart, Section},
    layers::{self, Tab},
    mfx::{EffectType, Param, Slot},
    part::{Control, Edits, EffectBlock, Scope, Target, Unit},
    parts::{self, Part},
    settings::{
        self, ForgetSettings, LoadSettings, PartSetup, Preset, PresetId, SaveSettings, Setup,
        StoredSettings, Uuid,
    },
    view::{self, Change, Look, ShowTexts, TextSize, ViewModel},
};

mod keep;
mod loops;
mod outgoing;
mod places;
mod tempo;
mod undo;
mod update;

use keep::*;
pub use loops::set_delays;
pub use loops::{
    AskNow, ClipPlayback, ClipView, ClockStep, ClockView, DropClicks, LOOP_DELAY_MS, LoopEvent,
    LooperView, MOST_DELAY_MS, Micros, OwnClock, PlayClick, StayAwake, TrackState, TrackView,
};
pub use loops::{is_p6_name, view as looper_view};
pub use loops::{load as load_song, song as loops_song};
use outgoing::*;
pub use places::*;
pub use undo::can_undo;
pub use update::SOUND_PACE;
use update::*;

/// How many picks the Recent tab keeps.
pub const RECENTS: usize = 20;

/// The sound New starts with, by bank (MSB, LSB) and program: the
/// catalogue's first, 88StageGrand.
pub const DEFAULT_SOUND: (u8, u8, u8) = (87, 64, 1);

/// The MIDI channels.
pub const CHANNELS: RangeInclusive<u8> = 1..=16;

/// What the shells tell the core, and what effects answer with.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum Event {
    // From the shell
    /// Sent once at launch.
    Start {
        /// Where the app runs.
        platform: Platform,
        /// 32 random bytes, new each launch: what new presets' UUIDs are
        /// made from (the core has no randomness of its own).
        seed: Vec<u8>,
    },
    /// What's typed in the search field.
    Search(String),
    /// List this place in the tree.
    Open(Place),
    /// Pick a patch (by [`crate::RowView::id`]) and send it to the keyboard.
    Select(u32),
    /// Pick the next patch in the list (wrapping around).
    Next,
    /// Pick the previous patch in the list (wrapping around).
    Previous,
    /// Star a patch, or unstar it.
    ToggleFavourite(u32),
    /// The MIDI channel to send on, 1–16.
    SetChannel(u8),
    /// Which part a pick (or Next, Previous) and the Edit panel change.
    EditPart(u8),
    /// Add a part on every key, layered over the others, which stay as
    /// they are.
    AddPart,
    /// Take a part away: a neighbour takes over its keys.
    RemovePart(u8),
    /// Add a copy of a part (from 0) after the others: its sound, settings,
    /// layers and kit, on its keys (MIDI only, if it is). The copy is
    /// edited next.
    DuplicatePart(u8),
    /// Silence a part (from 0), or let it sound again.
    MutePart(u8),
    /// Hear only this part (from 0), or every part again.
    SoloPart(u8),
    /// Play a part (from 0) only from MIDI on its channel, not the keys, or
    /// from the keys again.
    MidiOnlyPart(u8),
    /// Stop every sound now, on every channel: for notes that hang.
    StopAll,
    /// Set a part's lowest and highest keys (MIDI notes), on its own: other
    /// parts stay where they are. At the keyboard's ends, every key past
    /// them too.
    SetKeys {
        /// Which part, from 0.
        part: u8,
        /// Its lowest key.
        low: u8,
        /// Its highest key.
        high: u8,
    },
    /// Give part `to` part `from`'s settings (the Part tab's), both from
    /// 0: not its sound, its layers or its keys.
    CopyPartSettings {
        /// The part copied.
        from: u8,
        /// The part given them.
        to: u8,
    },
    /// Keep what's playing as a new preset.
    SavePreset {
        /// What to call it.
        name: String,
    },
    /// Save the preset loaded if it's changed; with none loaded, ask for a
    /// new one's name ([`crate::ViewModel::naming`]).
    Save,
    /// Ask for a new preset's name, or stop asking.
    NamePreset(bool),
    /// Play a preset (by [`crate::PresetView::id`]). Asks first if what's
    /// playing has unsaved changes ([`crate::ViewModel::unsaved`]).
    RecallPreset(PresetId),
    /// Start again from a clean slate: one part on every key, with this
    /// sound (by [`crate::RowView::id`]) or with none, [`DEFAULT_SOUND`];
    /// every setting the keyboard's own, nothing loaded. Asks first, as
    /// `RecallPreset` does.
    NewPreset(Option<u32>),
    /// The answer to whether to save the changes first.
    Unsaved(Answer),
    /// Throw away the loaded preset's changes: play it as saved.
    Revert,
    /// Keep what's playing in one of the person's presets, in place of
    /// what it had. Only the person's: the app's are never changed (D-76).
    UpdatePreset(Uuid),
    /// Call one of the person's presets something else.
    RenamePreset {
        /// Which.
        id: Uuid,
        /// Its new name.
        name: String,
    },
    /// Forget one of the person's presets.
    DeletePreset(Uuid),
    /// Show a tab of the Edit panel.
    ShowTab(Tab),
    /// Edit this layer (0–3) in the Layers tab.
    SelectLayer(u8),
    /// Edit this key (a MIDI note) of the part's kit.
    SelectKey(u8),
    /// Change a setting of the kit's key being edited.
    SetKeyControl {
        /// For a wave's setting, which wave (0–3).
        wave: u8,
        /// Which.
        control: KeyControl,
        /// The new value, in its range.
        value: i16,
    },
    /// Put a setting of the kit's key being edited back as the kit had it.
    ResetKeyControl {
        /// For a wave's setting, which wave (0–3).
        wave: u8,
        /// Which.
        control: KeyControl,
    },
    /// Put this key (a MIDI note) of the part's kit back as the kit had it.
    ResetKey(u8),
    /// Put every key of the part's kit back as the kit had it.
    ResetKit,
    /// Put every layer of the part's sound back as the sound had it.
    ResetLayers,
    /// A while after the panel's tempo was read (that read, by number): if
    /// no answer has come, it's lost.
    #[serde(skip)]
    #[facet(skip)]
    PanelTempoLost(u32),
    /// A while after a kit's read (`read`) was asked more of, with
    /// `heard` replies: if none has come since, those out are lost.
    #[serde(skip)]
    #[facet(skip)]
    CheckKitRead {
        /// Which read.
        read: u32,
        /// How many replies it had.
        heard: u32,
    },
    /// Write the settings kept now, if a change waits to be: the shell
    /// sends it as the app quits or goes to the background; the core, a
    /// moment after a change.
    SaveNow,
    /// Take back the last change to what's kept (what plays, the looper's
    /// clips, the presets).
    Undo,
    /// Close the notice that a sound replaced a part's edits.
    DismissNotice,
    /// The wait after change `n` has run out: the settings are written,
    /// unless a change came since (its own wait writes them).
    #[serde(skip)]
    #[facet(skip)]
    SaveDue(u32),
    /// The run of changes started by change `n` has waited as long as it
    /// may: written, if it's still waiting.
    #[serde(skip)]
    #[facet(skip)]
    SaveLatest(u32),
    /// Text Size and Theme as the Mac app kept them itself, before the
    /// core did: carried over once, then forgotten.
    #[serde(skip)]
    #[facet(skip)]
    ShellLooksRead {
        /// Text Size's: `compact` or `comfortable`.
        text_size: Option<String>,
        /// Theme's: `red` or `dark`.
        look: Option<String>,
    },
    /// The notice `n` has shown long enough.
    #[serde(skip)]
    #[facet(skip)]
    NoticeDue(u32),
    /// Make the last change undone again.
    Redo,
    /// A drag on a control (a knob, a range) ended: whatever changes
    /// next is a step of its own, even the same knob turned again.
    DragEnded,
    /// The change just sent came from a key (↑ or ↓ on a knob): a run of
    /// them is one step until a second without one.
    Nudged,
    /// The pause after the nudge made at change `n`: the run ends there,
    /// unless a change came since.
    #[serde(skip)]
    #[facet(skip)]
    NudgePaused(u32),
    /// Show each key hit on the keyboard (or keep the key shown).
    FollowKeys(bool),
    /// Draw everything this big: the View menu's Text Size.
    SetTextSize(TextSize),
    /// The frame round the panels: the View menu's Theme.
    SetLook(Look),
    /// Copy this key (a MIDI note) of the part's kit: all of it.
    CopyKey(u8),
    /// Make this key (a MIDI note) of the part's kit the key copied.
    PasteKey(u8),
    /// Give a wave (0–3) of the kit's key being edited the next wave (or
    /// the previous one).
    StepKeyWave {
        /// Which of the key's waves.
        wave: u8,
        /// The next, or the previous.
        forward: bool,
    },
    /// Show the wave picker for a wave (0–3) of the kit's key being
    /// edited: `SetWave` then gives it the wave picked.
    ChooseKeyWave(u8),
    /// Change the selected layer's setting.
    SetLayerControl {
        /// Which.
        control: LayerControl,
        /// The new value, in its range.
        value: i16,
    },
    /// Put the selected layer's setting back as the sound had it.
    ResetLayerControl(LayerControl),
    /// Put this layer's own settings (from 0) back as the sound had them.
    ResetLayer(u8),
    /// Put a block of the Layers diagram back as the sound had it: a
    /// layer's block on the layers an edit reaches (the selected one, or
    /// with All every playing one); the Mix or Modulation whole.
    ResetSection(Section),
    /// Play one layer alone, or with `None`, all of them again.
    SoloLayer(Option<u8>),
    /// Show this part of the layer in the Layers tab.
    ShowSection(Section),
    /// Edit every layer that plays at once (true), or only the selected
    /// one: a knob moves each by the same amount, a choice sets each alike.
    EditAllLayers(bool),
    /// This layer (0–3) follows the red pad's modulation, or stops.
    ToggleFollowsModulation(u8),
    /// Edit this layer and switch it on, or off.
    ToggleLayer(u8),
    /// Set the selected layer's lowest and highest keys (MIDI notes) at
    /// once, as when its range is moved whole. At the keyboard's ends,
    /// every key past them too.
    SetLayerKeys {
        /// Its lowest key.
        low: u8,
        /// Its highest key.
        high: u8,
    },
    /// Put the selected layer's keys back as the sound had them.
    ResetLayerKeys,
    /// Set the selected layer's softest and hardest velocities (1–127) at
    /// once, as when its range is moved whole.
    SetLayerVelocities {
        /// Its softest.
        low: u8,
        /// Its hardest.
        high: u8,
    },
    /// Set a part of one of the sound's routes other than the red pad's.
    SetRoute {
        /// Which route (0–3).
        route: u8,
        /// Its source, a target, an amount or a layer's switch.
        part: RoutePart,
        /// The new value: an amount ±63, the rest as Roland writes them.
        value: i16,
    },
    /// Put a part of one of the sound's other routes back as the sound had
    /// it.
    ResetRoutePart {
        /// Which route (0–3).
        route: u8,
        /// Which part.
        part: RoutePart,
    },
    /// Start a route of the sound's own, if it has one free.
    AddRoute,
    /// Take this route of the sound's other than the red pad's away.
    RemoveRoute(u8),
    /// Copy this layer, to paste onto another.
    CopyLayer(u8),
    /// Paste the layer copied onto this one.
    PasteLayer(u8),
    /// Give the selected layer the next wave (or the previous one).
    StepWave(bool),
    /// Give the selected layer this wave.
    SetWave {
        /// Its group.
        group: u16,
        /// Its number.
        number: u16,
    },
    /// Show the wave picker, searching for this; `None` hides it.
    SearchWaves(Option<String>),
    /// Show the Edit panel in place of the sound list, or hide it.
    ToggleEditor,
    /// Opens the Edit panel on this part (from 0), whether it was open or
    /// not.
    OpenEditor(u8),
    /// Open the keyboard sheet, or close it.
    ShowKeyboard(bool),
    /// Open the Effects sheet, or close it.
    ShowEffects(bool),
    /// The editor window opened, or closed: the part being edited's kit, or
    /// its layers.
    ShowEditorWindow(bool),
    /// The Looper's window opened, or closed.
    ShowLooper(bool),
    /// Show this block's settings in the Effects sheet: a part's edits
    /// that part from then on, as `EditPart` does.
    ShowEffectBlock(EffectBlock),
    /// Change a setting: of the part being edited, or of the whole
    /// keyboard.
    SetControl {
        /// Which.
        control: Control,
        /// The new value, in the control's range.
        value: i16,
    },
    /// Put a setting back to the keyboard's own.
    ResetControl(Control),
    /// Put an effect (its type, settings, controls and sends), the chorus or
    /// the reverb back as the keyboard has it. Not a part's: those are its
    /// own settings.
    ResetEffect(EffectBlock),
    /// Put every effect, the chorus, the reverb and how the effects are
    /// wired back as the keyboard has them. The parts' own effect and sends
    /// stay.
    ResetEffects,
    /// Give effect `to` effect `from`'s type and every setting, as they
    /// are. Not from an effect left to the sound or off.
    CopyEffect {
        /// The effect copied.
        from: Unit,
        /// The effect given it.
        to: Unit,
    },
    /// Put back one change the Changed tab lists, whichever layer is
    /// selected.
    ResetChange(Change),
    /// Put back everything the Edit panel's tab showing changes: the part's
    /// settings, its sound's layers, or in the Changed tab both.
    ResetEditor,
    /// Hear the part being edited's sound as it was made (true), without
    /// its settings or layer edits, or hear them again (false). Changes
    /// nothing kept; any other change ends it first.
    Compare(bool),
    /// Connect to a device, or disconnect it, or stop connecting to it.
    ToggleDevice {
        /// The device's id, as the shell listed it.
        device_id: String,
    },
    /// Find Bluetooth keyboards: scan, or open the system's pairing UI.
    StartBluetoothScan,
    /// Stop scanning.
    StopBluetoothScan,
    /// Hide the error message.
    DismissStatus,
    /// A looper control (a P-6 on USB playing GO:KEYS parts).
    Loop(LoopEvent),
    /// Switch on or off a MIDI device leading the Looper (a P-6), in About:
    /// off, one plugged in is left alone, and nothing's shown for it. Off by
    /// default.
    SwitchExternalMidi(bool),

    // Internal
    /// The shell's answer to a MIDI request.
    #[serde(skip)]
    #[facet(skip)]
    Midi(#[facet(opaque)] MidiEvent),
    /// The settings kept at the last launch, under `schema::KEY`.
    #[serde(skip)]
    #[facet(skip)]
    Loaded(#[facet(opaque)] StoredSettings),
    /// The settings kept couldn't be read: the backups, read to count on
    /// from the newest.
    #[serde(skip)]
    #[facet(skip)]
    BackupsRead(#[facet(opaque)] settings::Unreadable),
    /// A keyboard's gap after a message has passed: its next one.
    #[serde(skip)]
    #[facet(skip)]
    Paced(#[facet(opaque)] Paced),
    /// A while after a sound went: the newest one held back since, if any.
    #[serde(skip)]
    #[facet(skip)]
    SoundPaced,
    /// The app's own clock, with no P-6 to lead: a step of its run.
    #[serde(skip)]
    #[facet(skip)]
    OwnClock(#[facet(opaque)] ClockStep),
}

/// What to do with unsaved changes before a preset is recalled or a new
/// one started.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum Answer {
    /// Keep them: update the preset loaded, or save a new one, named first.
    Save,
    /// Throw them away.
    Discard,
    /// Do neither: nothing changes.
    Cancel,
}

/// What waits for the answer about unsaved changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    /// A new preset, with this sound or none.
    New(Option<usize>),
    /// The preset with this id.
    Recall(PresetId),
}

impl From<MidiEvent> for Event {
    fn from(event: MidiEvent) -> Self {
        Self::Midi(event)
    }
}

impl From<Paced> for Event {
    fn from(paced: Paced) -> Self {
        Self::Paced(paced)
    }
}

/// What the core asks the shell to do.
#[effect(facet_typegen)]
#[derive(Debug)]
pub enum Effect {
    /// Draw the view model again.
    Render(RenderOperation),
    /// See [`WatchDevices`].
    WatchDevices(WatchDevices),
    /// See [`ConnectMidi`].
    ConnectMidi(ConnectMidi),
    /// See [`DisconnectMidi`].
    DisconnectMidi(DisconnectMidi),
    /// See [`ForgetDevice`].
    ForgetDevice(ForgetDevice),
    /// See [`ScanBluetooth`].
    ScanBluetooth(ScanBluetooth),
    /// See [`StopBluetoothScan`].
    StopBluetoothScan(StopBluetoothScan),
    /// See [`OpenBluetoothSettings`].
    OpenBluetoothSettings(OpenBluetoothSettings),
    /// See [`TransmitMidi`].
    TransmitMidi(TransmitMidi),
    /// A timer, pacing what goes to a keyboard.
    NotifyAfter(NotifyAfter),
    /// A timer no longer wanted.
    ClearTimer(ClearTimer),
    /// See [`LoadSettings`].
    LoadSettings(LoadSettings),
    /// See [`SaveSettings`].
    SaveSettings(SaveSettings),
    /// See [`ForgetSettings`].
    ForgetSettings(ForgetSettings),
    /// See [`AskNow`].
    AskNow(AskNow),
    /// See [`PlayClick`].
    PlayClick(PlayClick),
    /// See [`DropClicks`].
    DropClicks(DropClicks),
    /// See [`StayAwake`].
    StayAwake(StayAwake),
    /// See [`ShowTexts`].
    ShowTexts(ShowTexts),
}

/// The app's state, between events.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent things showing or switched on: the editor, the keyboard sheet, a preset's name asked for, a part soloed since launch, editing every layer"
)]
pub struct Model {
    pub(crate) catalogue: Catalogue,
    /// The sidebar's banks and categories with their counts: the catalogue
    /// doesn't change, so counted once.
    pub(crate) tree: Vec<BankTree>,
    pub(crate) platform: Platform,
    pub(crate) filters: Filters,
    /// What the list shows, from `filters`: patch ids, best match first.
    pub(crate) results: Vec<usize>,
    /// The parts the keyboard plays, 1 to 4: sent to every keyboard that
    /// connects.
    pub(crate) parts: Vec<Part>,
    /// The part picks and the Edit panel change.
    pub(crate) editing: usize,
    /// The keyboard's own playing preferences, as read from it or set
    /// here since: kept nowhere.
    pub(crate) own: Edits,
    /// The preferences set here since they were last asked for: an answer
    /// to that ask is older than them.
    pub(crate) own_set: BTreeSet<Control>,
    /// The whole keyboard's changed settings.
    pub(crate) system: Edits,
    /// The keyboard's settings the app has written since launch, so they're
    /// written again on connect even back at their defaults: the keyboard
    /// may still have the app's earlier value.
    pub(crate) touched: BTreeSet<Control>,
    /// A part was soloed since launch: which one (or none) is written again
    /// as parts move, the keyboard may still have it.
    pub(crate) solo_set: bool,
    /// The Edit panel is showing.
    pub(crate) editor: bool,
    /// Whether the keyboard sheet is open: its settings are only built
    /// while it is.
    pub(crate) keyboard_sheet: bool,
    /// Whether the Effects sheet is open, built only while it is.
    pub(crate) effects_sheet: bool,
    /// The editor window is open.
    pub(crate) editor_window: bool,
    /// The Looper's window is open, or to be opened by the shell.
    pub(crate) looper_window: bool,
    /// The block whose settings the Effects sheet shows; a part's being
    /// the part edited.
    pub(crate) effect_block: EffectBlock,
    /// Whether the settings kept have been read: until they are, or if
    /// they can't be, nothing is saved over them.
    pub(crate) stored: Stored,
    /// The settings kept couldn't be read this launch: kept as they were,
    /// the app started fresh.
    pub(crate) put_aside: bool,
    /// The settings kept couldn't be read this launch: kept as they were,
    /// the app started from the newest backup it reads.
    pub(crate) from_backup: bool,
    /// This launch's number, counted in the settings: which backup it keeps.
    pub(crate) launches: u32,
    /// A change not yet written to the settings kept: they're written
    /// [`SAVE_DELAY`] after the last of a run, all at once.
    pub(crate) save_waiting: bool,
    /// The changes kept so far: the wait after change `n` writes them
    /// only if no change came since ([`Event::SaveDue`]).
    pub(crate) changes_kept: u32,
    /// The wait after the last change, cleared by the next.
    pub(crate) save_wait: Option<crux_time::TimerHandle>,
    /// The pause after the last nudge, cleared by the next.
    pub(crate) nudge_wait: Option<crux_time::TimerHandle>,
    /// The change that started the run waiting to be written: its
    /// [`Event::SaveLatest`] writes it, if it's still waiting.
    pub(crate) run_from: u32,
    /// The changes to undo and redo.
    pub(crate) history: crate::history::History,
    /// What the event being handled is, as a step to undo.
    pub(crate) cause: crate::history::Cause,
    /// How many things have been asked: what the looper takes in between
    /// two is one step.
    pub(crate) asked: u32,
    /// What the looper's taking in is called as a step: as the control
    /// that started it (Record, Overdub, Capture).
    pub(crate) take: crate::history::StepName,
    /// Undo or Redo is putting a step back: what's kept after isn't a
    /// change to undo.
    pub(crate) undoing: bool,
    /// A sound just picked replaced a part's layer or kit edits: what to
    /// say, until something else is done or a while passes; and which
    /// notice it is, for its timer.
    pub(crate) notice: Option<(String, u32)>,
    /// Its tab.
    pub(crate) tab: Tab,
    /// The layer the Layers tab edits, 0–3.
    pub(crate) layer: u8,
    /// The key of a kit the Layers tab edits, a MIDI note.
    pub(crate) key: u8,
    /// The wave of that key (0–3) the wave picker chooses for, while it's
    /// open for one.
    pub(crate) key_wave: Option<u8>,
    /// A key hit on the keyboard is shown in the kit; off, the key shown
    /// stays.
    pub(crate) kit_follow: bool,
    /// A kit's key copied, every byte, to paste on another (in any kit).
    pub(crate) copied_key: Option<Vec<u8>>,
    /// The layer playing alone, if one is.
    pub(crate) solo: Option<u8>,
    /// The part heard as its sound was made (`Compare`), if one is: its
    /// edits stay as they are, unsent.
    pub(crate) comparing: Option<usize>,
    /// Every playing layer is edited at once (`EditAllLayers`).
    pub(crate) all_layers: bool,
    /// The part of the layer the Layers tab shows (`ShowSection`).
    pub(crate) section: Section,
    /// The layer copied, if one is. Kept across sounds, not relaunches.
    pub(crate) copied: Option<layers::Copied>,
    /// The waves a layer can have.
    pub(crate) waves: Waves,
    /// The wave picker's search, while it's showing.
    pub(crate) wave_query: Option<String>,
    /// The sound reads asked of the keyboard, their replies still to come.
    pub(crate) reads: layers::Reads,
    /// The person's presets, in the order they were saved.
    pub(crate) presets: Arc<Vec<Preset>>,
    /// Where new presets' UUIDs come from.
    pub(crate) uuids: crate::preset_id::Uuids,
    /// The app's own, as this build comes with them: read at launch, never
    /// saved, never changed (D-76).
    pub(crate) app_presets: Arc<Vec<Preset>>,
    /// The preset recalled or saved last, which Save updates if it's the
    /// person's.
    pub(crate) loaded: Option<PresetId>,
    /// The loaded preset differs from what's playing: worked out once a
    /// change, not every render.
    pub(crate) preset_edited: bool,
    /// The sound New last started with, if not [`DEFAULT_SOUND`]: what's
    /// playing is unchanged while it's still that alone.
    pub(crate) fresh: Option<usize>,
    /// Sounds picked in quick succession, as when stepping through the
    /// list: sent at most one every [`SOUND_PACE`].
    pub(crate) sound_pace: SoundPace,
    /// A new preset's name is asked for.
    pub(crate) naming: bool,
    /// What waits for the answer about unsaved changes: asked about, or
    /// done once the new preset's named.
    pub(crate) pending: Option<Pending>,
    pub(crate) favourites: BTreeSet<usize>,
    /// Most recent first.
    pub(crate) recents: Vec<usize>,
    pub(crate) channel: u8,
    /// The MIDI devices and their connections.
    pub(crate) midi: Connections,
    /// The P-6's loops on parts 1–7.
    pub(crate) looper: looper::Looper,
    /// The looper's scenes' names, scene 1's first; "" for none.
    pub(crate) scene_names: Vec<String>,
    /// What the looper gave as a song was loaded (its loops let go), to
    /// send with the change.
    pub(crate) loop_out: Vec<looper::Out>,
    /// The P-6 connected, by its link: known after it's unplugged too.
    pub(crate) p6: Option<String>,
    /// The P-6's tempo, while it's connected: the keyboard's follows it.
    pub(crate) p6_tempo: Option<i16>,
    /// The tempo the keyboard was last set to, to follow the P-6's.
    pub(crate) tempo_sent: Option<i16>,
    /// Where the keyboard's own tempo, the panel's, is being brought (D-71).
    pub(crate) panel_tempo: tempo::PanelTempo,
    /// How early loop notes go, in milliseconds.
    pub(crate) loop_delay_ms: u8,
    /// How late the GO:KEYS' notes come to the looper, in milliseconds.
    pub(crate) loop_input_delay_ms: u8,
    /// Whether the click sounds each beat, with no P-6.
    pub(crate) loop_click: bool,
    /// Whether a P-6 leads the Looper ([`Event::SwitchExternalMidi`]).
    pub(crate) external_midi: bool,
    /// How big the app draws everything.
    pub(crate) text_size: TextSize,
    /// The frame round the panels.
    pub(crate) look: Look,
    /// The app's own clock while it runs, with no P-6.
    pub(crate) own_clock: Option<OwnClock>,
    /// Counts the own clock's runs: a step from one stopped since is
    /// dropped.
    pub(crate) clock_runs: u32,
}

impl Default for Model {
    fn default() -> Self {
        let catalogue = Catalogue::builtin();
        // Listed as any refresh lists them: each bank's categories grouped.
        let results = browse::results(&catalogue, &Filters::default(), &BTreeSet::new(), &[]);
        Self {
            tree: browse::tree(&catalogue),
            catalogue,
            platform: Platform::default(),
            filters: Filters::default(),
            results,
            parts: Vec::from([Part::new(None)]),
            editing: 0,
            system: Edits::new(),
            own: Edits::new(),
            own_set: BTreeSet::new(),
            touched: BTreeSet::new(),
            solo_set: false,
            editor: false,
            keyboard_sheet: false,
            effects_sheet: false,
            editor_window: false,
            looper_window: false,
            effect_block: EffectBlock::Unit(Unit::One),
            stored: Stored::Loading,
            put_aside: false,
            from_backup: false,
            launches: 0,
            save_waiting: false,
            changes_kept: 0,
            save_wait: None,
            nudge_wait: None,
            run_from: 0,
            history: crate::history::History::default(),
            cause: crate::history::Cause::new(crate::history::StepName::Change),
            asked: 0,
            take: crate::history::StepName::Record,
            undoing: false,
            notice: None,
            tab: Tab::Part,
            layer: 0,
            key: kit::FIRST_SHOWN,
            key_wave: None,
            kit_follow: true,
            copied_key: None,
            solo: None,
            comparing: None,
            all_layers: false,
            section: Section::Wave,
            copied: None,
            waves: Waves::builtin(),
            wave_query: None,
            reads: layers::Reads::default(),
            presets: Arc::default(),
            app_presets: Arc::new(Vec::new()),
            uuids: crate::preset_id::Uuids::default(),
            loaded: None,
            preset_edited: false,
            fresh: None,
            sound_pace: SoundPace::default(),
            naming: false,
            pending: None,
            favourites: BTreeSet::new(),
            recents: Vec::new(),
            channel: 1,
            midi: Connections::default(),
            looper: loops::new_looper(),
            scene_names: Vec::new(),
            loop_out: Vec::new(),
            p6: None,
            p6_tempo: None,
            tempo_sent: None,
            panel_tempo: tempo::PanelTempo::default(),
            loop_delay_ms: LOOP_DELAY_MS,
            loop_input_delay_ms: LOOP_DELAY_MS,
            loop_click: false,
            external_midi: false,
            text_size: TextSize::default(),
            look: Look::default(),
            own_clock: None,
            clock_runs: 0,
        }
    }
}

impl Model {
    /// The patch with this id.
    pub(crate) fn patch(&self, id: usize) -> Option<&Patch> {
        self.catalogue.get(id)
    }

    /// The part picks and the Edit panel change.
    pub(crate) fn editing(&self) -> usize {
        self.part_index(self.editing)
    }

    /// `index`, or the last part if there are fewer.
    pub(crate) fn part_index(&self, index: usize) -> usize {
        index.min(self.parts.len().saturating_sub(1))
    }

    /// The part being edited.
    pub(crate) fn edited(&self) -> &Part {
        &self.parts[self.editing()]
    }

    /// The part being edited, to change.
    pub(crate) fn edited_mut(&mut self) -> &mut Part {
        let index = self.editing();
        &mut self.parts[index]
    }

    /// Whose setting `control` is: the part being edited's, or the whole
    /// keyboard's.
    pub(crate) fn scope(&self, control: Control) -> Scope {
        control.scope(parts::number(self.editing()))
    }

    /// Whether the effects are wired one after another.
    pub(crate) fn chained(&self) -> bool {
        self.value(Control::EffectChain) == crate::part::CHAIN
    }

    /// Whether part `index`'s sound goes through effect `unit`: the one it
    /// joins at, and in a chain those after it; side by side, the
    /// keyboard effect too.
    pub(crate) fn reaches(&self, index: usize, unit: Unit) -> bool {
        let joins = self.part_value(index, Control::Effect);
        let at = i16::from(unit.index());
        joins == at || (self.chained() || unit == Unit::Keyboard) && joins < at
    }

    /// The part the part being edited plays on, for writing `control`; or
    /// the whole keyboard.
    fn target(&self, control: Control) -> Scope {
        control.scope(parts::number(self.editing()))
    }

    /// The edits `control` is among.
    fn edits_for(&self, control: Control) -> &Edits {
        match self.scope(control) {
            Scope::Keyboard if control.is_preference() => &self.own,
            Scope::Keyboard => &self.system,
            Scope::Part(_) => &self.edited().edits,
        }
    }

    fn edits_for_mut(&mut self, control: Control) -> &mut Edits {
        match self.scope(control) {
            Scope::Keyboard if control.is_preference() => &mut self.own,
            Scope::Keyboard => &mut self.system,
            Scope::Part(_) => &mut self.edited_mut().edits,
        }
    }

    /// A setting's keyboard's own value, for the part being edited; an
    /// effect's setting's, its type's.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "an effect setting's default is its type's; every other is the setting's own, an exhaustive match"
    )]
    pub(crate) fn default_value(&self, control: Control) -> i16 {
        match control {
            Control::EffectSetting(unit, slot) => self
                .effect_param(unit, slot)
                .map_or(0, |param| param.default),
            _ => control.default(self.scope(control)),
        }
    }

    /// `value`, kept within `control`'s range: an effect's setting's, its
    /// type's.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "an effect setting's range is its type's; every other is the setting's own, an exhaustive match"
    )]
    pub(crate) fn clamp(&self, control: Control, value: i16) -> i16 {
        match control {
            Control::EffectSetting(unit, slot) => self
                .effect_param(unit, slot)
                .map_or(0, |param| param.clamp(value)),
            Control::EffectControlTarget(unit, _) => {
                let count = self.effect(unit).map_or(0, |kind| kind.controls.len());
                value.clamp(0, i16::try_from(count).unwrap_or_default())
            }
            _ => control.clamp(value),
        }
    }

    /// Effect `unit`'s type, if one is picked: not the sound's own, nor
    /// off.
    pub(crate) fn effect(&self, unit: Unit) -> Option<&'static EffectType> {
        Unit::kind(self.value(Control::EffectType(unit)))
    }

    /// The settings `block`'s Reset puts back, its type (and on or off)
    /// kept: an effect's own settings, controls and sends; the chorus's or
    /// reverb's level and settings. None for a part's, or for an effect
    /// left to the sound or off.
    pub(crate) fn reset_controls(&self, block: EffectBlock) -> Vec<Control> {
        match block {
            EffectBlock::Unit(unit) => self.effect(unit).map_or_else(Vec::new, |kind| {
                Control::of_effect(unit, Some(kind)).skip(1).collect()
            }),
            // Not the switch or the type.
            EffectBlock::Chorus | EffectBlock::Reverb => {
                match (Control::send_group(block), Control::send_controls(block)) {
                    (Some(group), Some(send)) => group
                        .controls
                        .iter()
                        .copied()
                        .filter(|&control| control != send.switch && control != send.kind)
                        .collect(),
                    _ => Vec::new(),
                }
            }
            EffectBlock::Part(_) => Vec::new(),
        }
    }

    /// Whether `block`'s Reset would change anything.
    pub(crate) fn resettable(&self, block: EffectBlock) -> bool {
        self.reset_controls(block)
            .into_iter()
            .any(|control| self.value(control) != self.default_value(control))
    }

    /// Effect `unit`'s setting at `slot`, as its type has it.
    pub(crate) fn effect_param(&self, unit: Unit, slot: Slot) -> Option<&'static Param> {
        self.effect(unit)?.setting(slot)
    }

    /// Whether the P-6 sets `control` now, not the app: the tempo, while
    /// it's connected.
    pub(crate) const fn led_by_p6(&self, control: Control) -> bool {
        matches!(control, Control::Tempo) && self.p6_tempo.is_some()
    }

    /// The tempo the keyboard plays at (D-71, D-72): the app's Tempo, or
    /// while the P-6 leads, its tempo as passed on at the last bar line, so
    /// the keyboard doesn't chase its drift; the app's own till then.
    pub(crate) fn keyboard_tempo(&self) -> i16 {
        self.p6_tempo.and(self.tempo_sent).unwrap_or_else(|| {
            self.edits_for(Control::Tempo)
                .get(&Control::Tempo)
                .copied()
                .unwrap_or_else(|| self.default_value(Control::Tempo))
        })
    }

    /// A setting's value: of the part being edited, or of the keyboard.
    pub(crate) fn value(&self, control: Control) -> i16 {
        // The P-6 leads: the keyboard's tempo is its.
        if let Some(tempo) = self.p6_tempo.filter(|_| self.led_by_p6(control)) {
            return self.clamp(control, tempo);
        }
        self.edits_for(control)
            .get(&control)
            .copied()
            .unwrap_or_else(|| self.default_value(control))
    }

    /// Part `index`'s value of `control`: as changed, or the keyboard's
    /// own for that part.
    pub(crate) fn part_value(&self, index: usize, control: Control) -> i16 {
        self.parts[index]
            .edits
            .get(&control)
            .copied()
            .unwrap_or_else(|| control.default(parts::scope(index)))
    }

    /// Part `index` has a sound of the app's and edits to compare it
    /// without: its settings or its layers.
    pub(crate) fn comparable(&self, index: usize) -> bool {
        self.sound(index).is_some()
            && self.parts.get(index).is_some_and(|part| {
                !part.edits.is_empty()
                    || !part.layers.edits.is_empty()
                    || !part.kit.edits.is_empty()
            })
    }

    /// The sound picked for part `index`.
    pub(crate) fn picked(&self, index: usize) -> Option<usize> {
        self.parts.get(index)?.sound
    }

    /// Part `index`'s sound.
    pub(crate) fn sound(&self, index: usize) -> Option<&Patch> {
        self.patch(self.picked(index)?)
    }

    /// The connected links that are keyboards: all but a P-6, which the
    /// looper alone talks to.
    pub(crate) fn keyboards(&self) -> impl Iterator<Item = &str> {
        self.midi.connected().filter(|id| !loops::from_p6(self, id))
    }

    /// [`Self::keyboards`], owned.
    pub(crate) fn keyboard_links(&self) -> Vec<String> {
        self.keyboards().map(String::from).collect()
    }

    /// The preset recalled or saved last, and whether what's playing has
    /// changed since.
    pub(crate) fn loaded(&self) -> Option<(&Preset, bool)> {
        Some((self.preset(self.loaded.as_ref()?)?, self.preset_edited))
    }

    /// Whether what's playing has changes not kept in a preset: the preset
    /// loaded is edited, or with none, it isn't the clean slate New started
    /// (with its sound) nor the first launch's, which has no sound picked.
    pub(crate) fn unsaved(&self) -> bool {
        self.loaded().map_or_else(
            || {
                let setup = settings::setup(self);
                let first = Setup {
                    parts: Vec::from([PartSetup::default()]),
                    ..Setup::default()
                };
                setup != settings::clean(self, self.fresh) && setup != first
            },
            |(_, edited)| edited,
        )
    }

    /// The preset `id`, the person's or the app's.
    pub(crate) fn preset(&self, id: &PresetId) -> Option<&Preset> {
        self.list(id).iter().find(|preset| preset.id == *id)
    }

    /// The list a preset of `id` is in: the person's or the app's.
    const fn list(&self, id: &PresetId) -> &Arc<Vec<Preset>> {
        match id {
            PresetId::Mine(_) => &self.presets,
            PresetId::App(_) => &self.app_presets,
        }
    }

    /// The list a preset of `id` is in, to change.
    const fn list_mut(&mut self, id: &PresetId) -> &mut Arc<Vec<Preset>> {
        match id {
            PresetId::Mine(_) => &mut self.presets,
            PresetId::App(_) => &mut self.app_presets,
        }
    }

    /// The preset of `id`, the app's too, to change: copied from what
    /// Undo's steps share only if it's there.
    pub(crate) fn preset_any_mut(&mut self, id: &PresetId) -> Option<&mut Preset> {
        let at = self.list(id).iter().position(|preset| preset.id == *id)?;
        Arc::make_mut(self.list_mut(id)).get_mut(at)
    }

    /// The preset loaded, if it's the person's: what Save updates.
    pub(crate) fn loaded_mine(&self) -> Option<Uuid> {
        self.loaded()
            .and_then(|(preset, _)| preset.id.mine().cloned())
    }

    /// The person's preset `id`, to change: the app's are never changed
    /// (D-76).
    pub(crate) fn preset_mut(&mut self, id: &Uuid) -> Option<&mut Preset> {
        self.preset_any_mut(&PresetId::Mine(id.clone()))
    }

    /// The presets, to change: copied first if a step to undo holds them,
    /// so it keeps them as they were.
    pub(crate) fn presets_mut(&mut self) -> &mut Vec<Preset> {
        Arc::make_mut(&mut self.presets)
    }

    /// Whether the loaded preset differs from `setup`, what's playing.
    fn note_preset_edited(&mut self, setup: &Setup) {
        self.preset_edited = self
            .loaded
            .as_ref()
            .and_then(|id| self.preset(id))
            .is_some_and(|preset| preset.setup != *setup);
    }

    /// The presets the browser shows: the person's, then the app's.
    pub(crate) fn shown_presets(&self) -> impl Iterator<Item = &Preset> {
        self.presets.iter().chain(self.app_presets.iter())
    }

    /// The presets the list shows: the place's group's, or all, group by
    /// group (Yours first), each group's in the order added; those whose
    /// name matches the search.
    pub(crate) fn listed_presets(&self) -> Vec<&Preset> {
        let query = catalogue::Query::new(&self.filters.query);
        let group = self.filters.place.group();
        let mut listed: Vec<&Preset> = self
            .shown_presets()
            .filter(|preset| group.is_none_or(|group| preset.in_group(group)))
            .filter(|preset| query.matches(&preset.name))
            .collect();
        listed.sort_by_key(|preset| preset.group());
        listed
    }

    /// Lists again what the filters pick, after they or the favourites or
    /// recents change.
    pub(crate) fn refresh(&mut self) {
        self.results = browse::results(
            &self.catalogue,
            &self.filters,
            &self.favourites,
            &self.recents,
        );
    }
}

/// Where an event comes from, which says what it counts as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Asked for by the user: a step to undo, and it ends a compare.
    User,
    /// From outside: the keyboard, or the looper's own clock. What it
    /// brings in is a step of its own.
    Outside,
    /// The app's own: launch, the settings read, timers, pacing.
    App,
}

impl Event {
    /// Where it comes from. Each named: a new event is placed here, never
    /// taken for the user's by default.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "every event named, one a line")]
    pub const fn origin(&self) -> Origin {
        match self {
            // The keyboard, or the looper's own clock.
            Self::Midi(..) | Self::OwnClock(..) => Origin::Outside,
            // The app's own: launch, loads, timers, pacing.
            Self::Start { .. }
            | Self::CheckKitRead { .. }
            | Self::PanelTempoLost(..)
            | Self::SaveNow
            | Self::SaveDue(..)
            | Self::SaveLatest(..)
            | Self::ShellLooksRead { .. }
            | Self::NoticeDue(..)
            | Self::DragEnded
            | Self::Nudged
            | Self::NudgePaused(..)
            | Self::Loaded(..)
            | Self::BackupsRead(..)
            | Self::Paced(..)
            | Self::SoundPaced => Origin::App,
            // Asked for by the user.
            Self::Search(..)
            | Self::Open(..)
            | Self::Select(..)
            | Self::Next
            | Self::Previous
            | Self::ToggleFavourite(..)
            | Self::SetChannel(..)
            | Self::EditPart(..)
            | Self::AddPart
            | Self::RemovePart(..)
            | Self::DuplicatePart(..)
            | Self::MutePart(..)
            | Self::SoloPart(..)
            | Self::MidiOnlyPart(..)
            | Self::StopAll
            | Self::SetKeys { .. }
            | Self::CopyPartSettings { .. }
            | Self::SavePreset { .. }
            | Self::Save
            | Self::NamePreset(..)
            | Self::RecallPreset(..)
            | Self::NewPreset(..)
            | Self::Unsaved(..)
            | Self::Revert
            | Self::UpdatePreset(..)
            | Self::RenamePreset { .. }
            | Self::DeletePreset(..)
            | Self::ShowTab(..)
            | Self::SelectLayer(..)
            | Self::SelectKey(..)
            | Self::SetKeyControl { .. }
            | Self::ResetKeyControl { .. }
            | Self::ResetKey(..)
            | Self::ResetKit
            | Self::ResetLayers
            | Self::Undo
            | Self::DismissNotice
            | Self::Redo
            | Self::FollowKeys(..)
            | Self::SetTextSize(..)
            | Self::SetLook(..)
            | Self::CopyKey(..)
            | Self::PasteKey(..)
            | Self::StepKeyWave { .. }
            | Self::ChooseKeyWave(..)
            | Self::SetLayerControl { .. }
            | Self::ResetLayerControl(..)
            | Self::ResetLayer(..)
            | Self::ResetSection(..)
            | Self::SoloLayer(..)
            | Self::ShowSection(..)
            | Self::EditAllLayers(..)
            | Self::ToggleFollowsModulation(..)
            | Self::ToggleLayer(..)
            | Self::SetLayerKeys { .. }
            | Self::ResetLayerKeys
            | Self::SetLayerVelocities { .. }
            | Self::SetRoute { .. }
            | Self::ResetRoutePart { .. }
            | Self::AddRoute
            | Self::RemoveRoute(..)
            | Self::CopyLayer(..)
            | Self::PasteLayer(..)
            | Self::StepWave(..)
            | Self::SetWave { .. }
            | Self::SearchWaves(..)
            | Self::ToggleEditor
            | Self::OpenEditor(..)
            | Self::ShowKeyboard(..)
            | Self::ShowEffects(..)
            | Self::ShowEditorWindow(..)
            | Self::ShowLooper(..)
            | Self::ShowEffectBlock(..)
            | Self::SetControl { .. }
            | Self::ResetControl(..)
            | Self::ResetEffect(..)
            | Self::ResetEffects
            | Self::CopyEffect { .. }
            | Self::ResetChange(..)
            | Self::ResetEditor
            | Self::Compare(..)
            | Self::ToggleDevice { .. }
            | Self::StartBluetoothScan
            | Self::StopBluetoothScan
            | Self::DismissStatus
            | Self::Loop(..)
            | Self::SwitchExternalMidi(..) => Origin::User,
        }
    }
}

/// Go:Voices: the GO:KEYS sounds, browsed and sent over MIDI.
#[derive(Default)]
pub struct GoVoices;

impl App for GoVoices {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        let origin = event.origin();
        // What this is as a step to undo: something asked, or what the
        // looper takes in on the clock.
        match origin {
            Origin::Outside => model.cause = undo::take_cause(model),
            Origin::App => {}
            // Undo is what the notice offers: done, it goes.
            Origin::User if matches!(event, Event::Undo | Event::Redo) => model.notice = None,
            Origin::User => {
                model.asked = model.asked.wrapping_add(1);
                model.cause = undo::cause(&event, model);
                // What one thing asked changes is one step, however many
                // times it's kept.
                if model.cause.merge.is_none() {
                    model.cause.merge = Some(Merge::Once(model.asked));
                }
                if let Event::Loop(asked) = &event
                    && let Some(take) = undo::take_name(asked)
                {
                    model.take = take;
                }
                // Picking on, the notice stays: Undo still brings the
                // edits back. Anything else closes it.
                let browsing = matches!(model.cause.merge, Some(Merge::Sound(_)));
                if !browsing {
                    model.notice = None;
                }
            }
        }
        if let Event::Compare(on) = event {
            return compare(model, on);
        }
        // Anything else from the shell ends a compare first, so the
        // keyboard has the edits again before they change.
        let end = match origin {
            // The looper's controls play on without ending it.
            Origin::User if matches!(event, Event::Loop(_)) => Command::done(),
            Origin::User => end_compare(model),
            // Only what the user does ends one (D-62): the app's own
            // timers and the looper's clock leave it held.
            Origin::App | Origin::Outside => Command::done(),
        };
        let command = end.and(Self::handle(event, model));
        // Whatever moved the app's Tempo, the keyboard's own follows.
        command
            .and(tempo::follow(model))
            .and(tempo::effects_follow(model))
    }

    fn view(&self, model: &Model) -> ViewModel {
        view::view_model(model)
    }
}

impl GoVoices {
    /// What an event does, a compare ended.
    #[expect(clippy::too_many_lines, reason = "a table: one arm for each event")]
    fn handle(event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::Start { platform, seed } => start(model, platform, &seed),
            Event::Loaded(StoredSettings(json)) => loaded(model, json.as_deref()),
            Event::BackupsRead(unreadable) => backups_read(model, unreadable),
            Event::Search(query) => {
                model.filters.query = query;
                model.refresh();
                render()
            }
            Event::Open(place) => open(model, place),
            Event::Select(id) => select(model, id as usize),
            Event::Next | Event::Previous if model.filters.place.presets() => {
                step_presets(model, event == Event::Next)
            }
            Event::Next | Event::Previous => {
                let forward = event == Event::Next;
                let from = model.picked(model.editing());
                browse::step(&model.results, from, forward)
                    .map_or_else(Command::done, |id| select(model, id))
            }
            Event::ToggleFavourite(id) => toggle_favourite(model, id as usize),
            Event::SetChannel(channel) => {
                if !CHANNELS.contains(&channel) || channel == model.channel {
                    return Command::done();
                }
                model.channel = channel;
                commit(model, sound(model, 0))
            }
            Event::AddPart => add_part(model),
            Event::DuplicatePart(part) => duplicate_part(model, usize::from(part)),
            Event::RemovePart(part) => remove_part(model, usize::from(part)),
            Event::SetKeys { part, low, high } => set_keys(model, usize::from(part), low, high),
            Event::CopyPartSettings { from, to } => {
                copy_part_settings(model, usize::from(from), usize::from(to))
            }
            Event::MutePart(part) => mute_part(model, usize::from(part)),
            Event::SoloPart(part) => solo_part(model, usize::from(part)),
            Event::MidiOnlyPart(part) => midi_only_part(model, usize::from(part)),
            // Nothing kept: what sounds isn't a setting.
            Event::StopAll => send_now(model, &go_keys::stop_all()),
            Event::RecallPreset(id) => ask(model, Pending::Recall(id)),
            Event::NewPreset(sound) => new(model, sound.map(|id| id as usize)),
            Event::Unsaved(answer) => unsaved(model, answer),
            Event::Revert => revert(model),
            Event::Save => save(model),
            Event::NamePreset(naming) => name_preset(model, naming),
            Event::SavePreset { name } => save_preset(model, &name),
            Event::UpdatePreset(id) => update_preset(model, &id),
            Event::RenamePreset { id, name } => rename_preset(model, &id, &name),
            Event::DeletePreset(id) => delete_preset(model, &id),
            Event::EditPart(part) => show(model, layers::end_solo, |model| {
                edit_part(model, usize::from(part), false);
            }),
            Event::OpenEditor(part) => show(model, layers::end_solo, |model| {
                edit_part(model, usize::from(part), true);
            }),
            Event::ToggleEditor => show(model, layers::end_solo, |model| {
                model.editor = !model.editor;
                layers::ask_again(model);
            }),
            Event::ShowTab(tab) => show(model, layers::end_solo, |model| show_tab(model, tab)),
            Event::ShowEffectBlock(block) => {
                let play = match block {
                    EffectBlock::Part(_) => layers::end_solo,
                    EffectBlock::Unit(_) | EffectBlock::Chorus | EffectBlock::Reverb => nothing,
                };
                show(model, play, |model| show_effect_block(model, block))
            }
            // The keyboard's menu may have changed them since.
            Event::ShowKeyboard(open) => {
                let play = if open { ask_preferences } else { nothing };
                show(model, play, |model| model.keyboard_sheet = open)
            }
            Event::ShowEffects(open) => show(model, nothing, |model| model.effects_sheet = open),
            Event::ShowLooper(open) => show(model, nothing, |model| model.looper_window = open),
            Event::ShowEditorWindow(open) => show(model, nothing, |model| {
                model.editor_window = open;
                layers::ask_again(model);
            }),
            Event::SoloLayer(layer) => show(model, |model| layers::solo(model, layer), |_| {}),
            // Picking a layer edits it alone.
            Event::SelectLayer(layer) => show(model, nothing, |model| {
                model.layer = layer.min(layer::LAYERS - 1);
                model.all_layers = false;
            }),
            Event::EditAllLayers(all) => show(model, nothing, |model| model.all_layers = all),
            Event::ShowSection(section) => show(model, nothing, |model| model.section = section),
            Event::CopyLayer(layer) => show(model, nothing, |model| layers::copy(model, layer)),
            Event::SearchWaves(query) => show(model, nothing, |model| search_waves(model, query)),
            Event::SetWave { group, number } if model.key_wave.is_some() => {
                let wave = model.key_wave.unwrap_or_default();
                let bytes = kit::set_wave(model, wave, group, number);
                commit(model, bytes)
            }
            Event::SetLayerControl { control, value } => {
                edited(model, |model| layers::set(model, control, value))
            }
            Event::ResetLayerControl(control) => {
                edited(model, |model| layers::reset(model, control))
            }
            Event::ResetLayer(layer) => edited(model, |model| layers::reset_layer(model, layer)),
            Event::ResetSection(section) => {
                edited(model, |model| layers::reset_section(model, section))
            }
            Event::PasteLayer(layer) => edited(model, |model| layers::paste(model, layer)),
            Event::ToggleLayer(layer) => edited(model, |model| layers::toggle(model, layer)),
            Event::ToggleFollowsModulation(layer) => {
                edited(model, |model| layers::toggle_follows(model, layer))
            }
            Event::SetLayerKeys { low, high } => {
                edited(model, |model| layers::set_keys(model, low, high))
            }
            Event::ResetLayerKeys => edited(model, layers::reset_keys),
            Event::SetLayerVelocities { low, high } => {
                edited(model, |model| layers::set_velocities(model, low, high))
            }
            Event::StepWave(forward) => edited(model, |model| layers::step_wave(model, forward)),
            Event::SetWave { group, number } => {
                edited(model, |model| layers::set_wave(model, group, number))
            }
            Event::SetRoute { route, part, value } => {
                edited(model, |model| layers::set_route(model, route, part, value))
            }
            Event::ResetRoutePart { route, part } => {
                edited(model, |model| layers::reset_route_part(model, route, part))
            }
            Event::AddRoute => edited(model, layers::add_route),
            Event::RemoveRoute(route) => edited(model, |model| layers::remove_route(model, route)),
            Event::SelectKey(key) => {
                kit::show(model, key);
                render()
            }
            Event::SetKeyControl {
                wave,
                control,
                value,
            } => {
                let bytes = kit::set(model, wave, control, value);
                commit(model, bytes)
            }
            Event::ResetKeyControl { wave, control } => {
                let bytes = kit::reset(model, wave, control);
                commit(model, bytes)
            }
            Event::ResetKey(key) => {
                let bytes = kit::reset_key(model, key);
                commit(model, bytes)
            }
            Event::CheckKitRead { read, heard } => {
                let bytes = layers::kit_check(model, read, heard);
                look(model, bytes)
            }
            Event::PanelTempoLost(read) => tempo::lost(model, read),
            Event::FollowKeys(on) => {
                model.kit_follow = on;
                commit(model, Vec::new())
            }
            Event::SetTextSize(size) => {
                model.text_size = size;
                keep(model).and(render())
            }
            Event::SetLook(look) => {
                model.look = look;
                keep(model).and(render())
            }
            Event::ShellLooksRead { text_size, look } => {
                update::shell_looks_read(model, text_size.as_deref(), look.as_deref())
            }
            Event::CopyKey(key) => {
                model.copied_key = kit::copy_key(model, key);
                render()
            }
            Event::PasteKey(key) => {
                let Some(copied) = model.copied_key.clone() else {
                    return render();
                };
                let bytes = kit::paste_key(model, key, &copied);
                commit(model, bytes)
            }
            Event::ResetKit => {
                let bytes = kit::reset_where(model, |_| true);
                commit(model, bytes)
            }
            Event::ResetLayers => {
                let bytes = layers::reset_where(model, |_| true);
                commit(model, bytes)
            }
            Event::StepKeyWave { wave, forward } => {
                let bytes = kit::step_wave(model, wave, forward);
                commit(model, bytes)
            }
            Event::ChooseKeyWave(wave) => {
                model.key_wave = Some(wave.min(kit::WAVES - 1));
                model.wave_query = Some(String::new());
                render()
            }
            Event::SetControl { control, value } => set_control(model, control, value),
            Event::ResetControl(control) => {
                let value = model.default_value(control);
                set_control(model, control, value)
            }
            Event::ResetEffect(block) => reset_effect(model, block),
            Event::ResetEffects => reset_effects(model),
            Event::CopyEffect { from, to } => copy_effect(model, from, to),
            Event::ResetChange(change) => reset_change(model, change),
            Event::ResetEditor => reset_editor(model),
            Event::ToggleDevice { device_id } => {
                let let_go = if model.p6.as_ref() == Some(&device_id) {
                    loops::let_go_of_p6(model)
                } else {
                    Command::done()
                };
                let update = model.midi.toggle(device_id);
                let toggled = apply(model, update);
                // Of two P-6s, the other leads.
                let_go.and(toggled).and(loops::next_p6(model))
            }
            Event::StartBluetoothScan => {
                let update = model.midi.start_scan();
                apply(model, update)
            }
            Event::StopBluetoothScan => {
                let update = model.midi.stop_scan();
                apply(model, update)
            }
            Event::DismissNotice => {
                model.notice = None;
                render()
            }
            Event::NoticeDue(n) => {
                if model.notice.as_ref().is_some_and(|&(_, shown)| shown == n) {
                    model.notice = None;
                }
                render()
            }
            Event::DismissStatus => {
                model.midi.dismiss_status();
                render()
            }
            Event::Midi(event) => {
                let update = model.midi.update(event);
                apply(model, update)
            }
            Event::Paced(paced) => model.midi.paced(paced),
            Event::Loop(event) => loops::handle(model, event),
            Event::SwitchExternalMidi(on) => loops::switch_external(model, on),
            Event::SoundPaced => sound_paced(model),
            Event::SaveNow => save_now(model),
            Event::SaveDue(n) if n == model.changes_kept => save_now(model),
            Event::SaveLatest(n) if n == model.run_from => save_now(model),
            Event::Undo => undo::undo(model, false),
            Event::Redo => undo::undo(model, true),
            Event::DragEnded => {
                model.history.end_run();
                Command::done()
            }
            Event::Nudged => nudged(model),
            Event::NudgePaused(at) if at == model.changes_kept => {
                model.history.end_run();
                Command::done()
            }
            Event::OwnClock(step) => loops::own_clock(model, step),
            Event::SaveDue(_)
            | Event::SaveLatest(_)
            | Event::NudgePaused(_)
            | Event::Compare(_) => Command::done(),
        }
    }
}

#[cfg(test)]
mod tests {
    /// This file, to read what it declares.
    const SOURCE: &str = include_str!("app.rs");

    #[test]
    fn an_event_the_shell_never_sends_is_never_the_user_s() {
        // Those kept out of what the shell sends (`serde(skip)`): the app's
        // own, or from outside. Taken for the user's, one would be a step
        // to undo and would end a compare.
        let events = &SOURCE[SOURCE.find("pub enum Event {").unwrap()..];
        let events = &events[..events.find("\n}\n").unwrap()];
        let origin = &SOURCE[SOURCE.find("pub const fn origin").unwrap()..];
        let not_user = &origin[..origin.find("=> Origin::User").unwrap()];
        let not_user = &not_user[..not_user.rfind("=> Origin::App").unwrap()];
        let lines: alloc::vec::Vec<&str> = events.lines().collect();
        let mut skipped = 0;
        for (n, line) in lines.iter().enumerate() {
            if !line.contains("serde(skip)") {
                continue;
            }
            let variant = lines[n + 1..]
                .iter()
                .map(|line| line.trim())
                .find(|line| line.starts_with(|c: char| c.is_ascii_uppercase()))
                .unwrap();
            let name: alloc::string::String = variant
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            assert!(
                not_user.contains(&alloc::format!("Self::{name}")),
                "{name} is the shell's never, but counts as the user's"
            );
            skipped += 1;
        }
        assert!(skipped >= 8, "found {skipped}");
    }
}
