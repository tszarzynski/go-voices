//! What the shells draw: the view model's types, as they cross to Swift.

#[allow(
    clippy::wildcard_imports,
    reason = "the parent's imports and siblings, as one module"
)]
use super::*;
use crate::settings::{PresetId, Uuid};

/// Everything a shell draws.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewModel {
    /// The keyboard the sounds go to.
    pub connection: ConnectionView,
    /// The top of the tree: All sounds, Favourites, Recent.
    pub places: Vec<PlaceView>,
    /// The tree's Presets section: All Presets, then Yours, Demo,
    /// Backing Tracks, Drafts, each with its count; a group
    /// with none left out, but Yours.
    pub preset_groups: Vec<PlaceView>,
    /// The rest of the tree: each bank, and its categories.
    pub banks: Vec<BankNode>,
    /// The tags, machines then kinds, each with its count.
    pub tags: Vec<PlaceView>,
    /// Where the list is, e.g. `JUNO-DS › Organ`.
    pub place_title: String,
    /// What's typed in the search field.
    pub query: String,
    /// The search field's placeholder, e.g. `Search Organ`.
    pub search_prompt: String,
    /// The list, in sections.
    pub sections: Vec<SectionView>,
    /// In Presets, the list: the presets instead of sounds.
    pub presets: Option<Vec<PresetView>>,
    /// What to call a new preset, to start from: its sounds' names.
    pub preset_name: String,
    /// The preset recalled or saved last, which Save updates.
    pub loaded: Option<LoadedView>,
    /// A new preset's name is asked for (`Save`, `NamePreset`), to save it
    /// with `SavePreset`.
    pub naming: bool,
    /// Whether to save what's playing first is asked, before a preset is
    /// recalled or a new one started: changes to [`Self::loaded`], or with
    /// none, a setup never saved. Answered with `Unsaved`.
    pub unsaved: bool,
    /// Whether changes are kept.
    pub kept: Kept,
    /// A sound just picked replaced a part's edits ("Layer edits on Part 2
    /// replaced"): shown with Undo, which brings them back.
    pub notice: Option<String>,
    /// What Undo would take back ("Pick Sound"), if it can now.
    pub undo: Option<String>,
    /// What Redo would do again, if it can now.
    pub redo: Option<String>,
    /// How many are listed, e.g. `1,383 sounds`, `12 matches`.
    pub count: String,
    /// What to say when the list is empty.
    pub empty: Option<String>,
    /// The selected part's sound, if it has one: where the next pick goes.
    pub current: Option<CurrentView>,
    /// The parts on the zone map.
    pub layout: LayoutView,
    /// The Edit panel, while it's showing beside the sound list.
    pub editor: Option<EditorView>,
    /// The part being edited plays a drum kit: its editor is the Drum Kit
    /// Editor, not the Layers Editor.
    pub editing_kit: bool,
    /// Settings shared by every part, while the keyboard sheet is open.
    pub keyboard: Option<Vec<GroupView>>,
    /// Every effect and how the parts reach it, while the Effects sheet is
    /// open.
    pub effects_sheet: Option<EffectsView>,
    /// The part being edited's kit or layers, while the editor window is
    /// open.
    pub editor_window: Option<EditorWindowView>,
    /// The wave picker, while it's showing.
    pub waves: Option<WavePickerView>,
    /// The MIDI channel sounds go on.
    pub channel: u8,
    /// For `SetChannel`: every channel.
    pub channels: Vec<u8>,
    /// Listed devices, then [`BluetoothView::found`] ones being connected;
    /// not a P-6.
    pub devices: Vec<DeviceView>,
    /// The P-6 there, if any, with external MIDI on: `ToggleDevice` connects
    /// or disconnects it.
    pub p6: Option<DeviceView>,
    /// Pairing or scanning for Bluetooth keyboards.
    pub bluetooth: BluetoothView,
    /// Why the last connection or scan failed, until `DismissStatus` or
    /// the next attempt.
    pub status: Option<MidiError>,
    /// The looper: a P-6's loops on parts 1–7.
    pub looper: LooperView,
    /// How big the app draws everything (`SetTextSize`).
    pub text_size: TextSize,
    /// The frame round the panels (`SetLook`).
    pub look: Look,
}

/// How big the app draws everything: the View menu's Text Size.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum TextSize {
    /// A little under the iPad's.
    #[default]
    Comfortable,
    /// As the iPad app looks on a Mac.
    Compact,
}

/// The frame round the panels: the View menu's Theme.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum Look {
    /// The GO:KEYS red.
    #[default]
    Red,
    /// Dark, easier on the eyes for long sessions.
    Dark,
}

/// Whether changes are kept.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum Kept {
    /// They are, or will be once the settings are read.
    #[default]
    Saved,
    /// The settings kept are a newer build's, in a format this one doesn't
    /// read: nothing changed is kept, so they aren't saved over.
    ByNewerBuild,
    /// The settings kept couldn't be read: put aside, and the app started
    /// fresh. Changes are saved.
    PutAside,
    /// The settings kept couldn't be read: put aside, and the app started
    /// from the newest backup it reads. Changes are saved.
    FromBackup,
}

/// Where a device's connection is.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum DeviceState {
    /// Not connected.
    #[default]
    Disconnected,
    /// Connecting, or pairing.
    Connecting,
    /// Connected: sounds go to it.
    Connected,
}

/// The connection badge in the toolbar.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct ConnectionView {
    /// The best state of any device.
    pub state: DeviceState,
    /// The connected keyboards' names, `Connecting…` or `No keyboard`.
    pub label: String,
}

/// One place in the tree.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PlaceView {
    /// For `Open`.
    pub place: Place,
    /// `All sounds`, `JUNO-DS`, `Acoustic piano` …
    pub label: String,
    /// How many patches it holds, `1,383`.
    pub count: String,
    /// Whether the list shows it.
    pub selected: bool,
}

/// A bank in the tree, with its categories under it.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct BankNode {
    /// The bank itself.
    pub bank: PlaceView,
    /// Its categories, in the keyboard's order.
    pub categories: Vec<PlaceView>,
    /// Whether the place the list shows is in this bank, so a shell can
    /// show it open.
    pub holds_selection: bool,
}

/// A run of the list under one heading.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SectionView {
    /// The category's name, or `Best matches`, `Recent`.
    pub title: String,
    /// The patches.
    pub rows: Vec<RowView>,
}

/// One patch in the list.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct RowView {
    /// For `Select` and `ToggleFavourite`. Stable while the app runs.
    pub id: u32,
    /// The patch's name.
    pub name: String,
    /// Its address, `87·64·004`.
    pub address: String,
    /// What it's built from, its first three tags: `TB-303 · Saw`; not the
    /// tag the list shows.
    pub tags: String,
    /// The first of them, `TB-303`, shown where all won't fit.
    pub first_tag: String,
    /// Its category's name, `Acoustic piano`, where the list isn't
    /// grouped by category (search results, Recent); otherwise empty.
    pub category: String,
    /// Starred.
    pub favourite: bool,
}

/// The selected part's sound: marked in the list, starred on its lane.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CurrentView {
    /// For `ToggleFavourite`, and to find it in the list.
    pub id: u32,
    /// Starred.
    pub favourite: bool,
}

/// One preset in the list.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent marks on its row: a draft, playing, edited, with loops"
)]
pub struct PresetView {
    /// For `RecallPreset`.
    pub id: PresetId,
    /// One of the person's: its UUID, for Rename, Update and Delete. None
    /// for one of the app's, which is never changed (D-76).
    pub mine: Option<Uuid>,
    /// Its name: the person's, or the app's.
    pub name: String,
    /// One of the app's not published yet (only in a build from source),
    /// in a list other than Drafts.
    pub draft: bool,
    /// In All Presets, its group's name over the first of each group
    /// (`Demo`); otherwise empty.
    pub heading: String,
    /// What it plays: `Split C4 · Fretless / JUNO Piano 1`,
    /// `3 parts · …`.
    pub detail: String,
    /// The one loaded: recalled or saved last.
    pub current: bool,
    /// Loaded, and what's playing has changed since.
    pub edited: bool,
    /// It has loops for the Looper: marked.
    pub loops: bool,
    /// Its parts' keys, in part order, for a small zone map.
    pub zones: Vec<KeysView>,
}

/// A part's keys, for a small zone map.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct KeysView {
    /// Its lowest key (0: every key down).
    pub low: u8,
    /// Its highest key (127: every key up).
    pub high: u8,
}

/// The preset recalled or saved last.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LoadedView {
    /// Which.
    pub id: PresetId,
    /// One of the person's: its UUID, for Rename. None for one of the
    /// app's (D-76).
    pub mine: Option<Uuid>,
    /// Its name.
    pub name: String,
    /// What's playing has changed since: there's something to save.
    pub edited: bool,
}

/// The zone map: the parts and their keys.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct LayoutView {
    /// One lane per part, in order.
    pub zones: Vec<ZoneView>,
    /// The keyboard's first key, to draw.
    pub first: u8,
    /// Its last key.
    pub last: u8,
    /// `AddPart` can add one.
    pub can_add: bool,
    /// The octaves marked under the map: each C's key and name.
    pub ticks: Vec<NoteTick>,
}

/// One part on the zone map.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent things a lane shows: edited, muted, soloed, MIDI only"
)]
pub struct ZoneView {
    /// For `EditPart`, `RemovePart` and `SetKeys`, from 0.
    pub part: u8,
    /// `Part 1`.
    pub title: String,
    /// Whether it can be removed: not the only part.
    pub removable: bool,
    /// Its sound's name; none while it plays nothing.
    pub sound: Option<String>,
    /// Its sound's category, `Acoustic piano`, or empty.
    pub category: String,
    /// Its lowest key (0: every key down).
    pub low: u8,
    /// Its highest key (127: every key up).
    pub high: u8,
    /// `Up to B3`, `All keys`.
    pub keys: String,
    /// Its octave shift, −3 to 3 (0: none).
    pub octave: i8,
    /// The part being edited.
    pub editing: bool,
    /// It's muted (`MutePart`), and not soloed: a solo plays it.
    pub muted: bool,
    /// It's soloed (`SoloPart`): the only part heard.
    pub soloed: bool,
    /// Played only from MIDI on its channel, not the keys (`MidiOnlyPart`).
    pub midi_only: bool,
    /// It can be: another part is played from the keys.
    pub can_midi_only: bool,
    /// Its Looper track is armed for the keys: they play it (alone, or
    /// with other armed parts), MIDI-only or not.
    pub armed: bool,
    /// Another part's track is armed for the keys: they don't play this
    /// one till it's disarmed.
    pub off_the_keys: bool,
}

/// A key marked under the zone map.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct NoteTick {
    /// The MIDI note.
    pub note: u8,
    /// `C4`.
    pub label: String,
}

/// The Edit panel: the settings of the part being edited.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct EditorView {
    /// The tab showing, what it edits: `Part · Part 2 · Fretless`,
    /// `Sound · Fretless`.
    pub title: String,
    /// Mix, Play … for the part being edited.
    pub groups: Vec<GroupView>,
    /// Anything in the tab showing to reset (`ResetEditor`).
    pub edited: bool,
    /// Compare: the sound as it was made.
    pub compare: CompareView,
    /// For `ShowTab`: Part, Layers, Changed.
    pub tabs: Vec<TabView>,
    /// In the Layers tab, for a sound: its layers.
    pub layers: Option<LayersView>,
    /// In the Layers tab, for a drum kit (its Drum Kit tab): its keys.
    pub drum_kit: Option<KitTabView>,
    /// The part plays a drum kit: the Layers tab is its Kit tab.
    pub kit: bool,
    /// In the Changed tab, what's changed.
    pub changed: Option<ChangesView>,
    /// In the Part tab, where the part's sound goes, for the line that
    /// opens the Effects sheet: `Effect 1 · Reverb 75 · Chorus 0`. Empty in
    /// the others.
    pub effects: String,
    /// In the Part tab, for a sound, the line that opens the Layers Editor:
    /// `2 settings changed`. Empty for a drum kit, and in the others.
    pub layers_line: String,
    /// In the Part tab, for a drum kit, the line that opens the Drum Kit
    /// Editor: `As the kit was made`. Empty for a sound, and in the others.
    pub kit_line: String,
}

/// The Effects sheet: the sound's way from the parts through the
/// multi-effects to the keyboard effect, the chorus and reverb beside,
/// and the settings of the block picked.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct EffectsView {
    /// The parts, in order: each joined to its effect.
    /// The effects a part can go through, for its menu: each its Effect
    /// value and name.
    pub routes: Vec<ChoiceView>,
    pub parts: Vec<EffectPartView>,
    /// Effect 1 and Effect 2, which parts pick between.
    pub units: Vec<EffectBlockView>,
    /// The keyboard effect, after them, on every part.
    pub keyboard: EffectBlockView,
    /// How they're wired: side by side (Split) or one after another
    /// (Chain).
    pub chain: ControlView,
    /// Wired as a chain: the window draws it so.
    pub chained: bool,
    /// The chorus and reverb, which the parts' sends reach.
    pub sends: Vec<EffectBlockView>,
    /// The block picked's settings.
    pub groups: Vec<GroupView>,
    /// An effect, the chorus, the reverb or the wiring is changed from the
    /// keyboard's own: Reset Effects puts them back.
    pub edited: bool,
    /// The whole flow in words, for a screen reader: `Part 1 through Effect 1;
    /// Part 2 straight to the keyboard effect`.
    pub flow: String,
}

/// A part in the Effects sheet.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct EffectPartView {
    /// For `ShowEffectBlock`, from 0.
    pub part: u8,
    /// `Part 1`.
    pub title: String,
    /// Its sound's name; none while it plays nothing.
    pub sound: Option<String>,
    /// The effect it goes through: Effect 1 or 2, or straight to the
    /// keyboard effect (None).
    pub route: Unit,
    /// Its Effect setting's value: which of [`EffectsView::routes`] it is.
    pub effect: i16,
    /// What it passes on its way to the keyboard effect, as the diagram
    /// draws it.
    pub through: Vec<FlowStop>,
    /// Its sends: `Reverb 75 · Chorus 0`.
    pub sends: String,
    /// The part being edited, while it's the block picked.
    pub selected: bool,
    /// Its effect or sends changed from the keyboard's own.
    pub edited: bool,
    /// It's muted, and not soloed.
    pub muted: bool,
}

/// A card's own icon.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum CardIcon {
    /// None of its own.
    #[default]
    None,
    /// The tempo's.
    Tempo,
    /// The keyboard's own keys settings'.
    Keys,
}

/// A stop on a part's way to the keyboard effect, in the Effects sheet's
/// diagram.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum FlowStop {
    /// Through Effect 1 or 2.
    Unit(Unit),
    /// Beside Effect 1, in a chain.
    PastEffect1,
    /// Beside Effect 2, in a chain.
    PastEffect2,
    /// Straight on, no effect.
    Straight,
}

/// An effect in the Effects sheet, drawn as a block.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent things a block shows: on, picked, edited, copyable, resettable"
)]
pub struct EffectBlockView {
    /// For `ShowEffectBlock`.
    pub block: EffectBlock,
    /// `Effect 1`, `Reverb`.
    pub name: String,
    /// What it is: its type, `From sound` or `Off`.
    pub summary: String,
    /// More of it: `drive 110 · Built-in`, `JUNO Piano 1's own`. May be
    /// empty.
    pub detail: String,
    /// It does something: on, and for Effect 1 and 2, a part goes through
    /// it.
    pub on: bool,
    /// The block picked.
    pub selected: bool,
    /// Changed from the keyboard's own.
    pub edited: bool,
    /// An effect with a type of its own, which can be copied to another.
    pub copyable: bool,
    /// Its settings are changed from its type's own: Reset puts them back,
    /// keeping the type.
    pub resettable: bool,
    /// Where its own sound goes besides out: for an effect with a type,
    /// the chorus and reverb its sends reach.
    pub feeds: Vec<EffectBlock>,
}

/// The Changed tab: every changed setting of the part being edited and of
/// its sound's layers, each to reset on its own.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangesView {
    /// The part's, in the Part tab's order.
    pub part: Vec<ChangedView>,
    /// The layers', in the Layers tab's order: layer by layer, then the
    /// whole sound's.
    pub layers: Vec<ChangedView>,
    /// The kit's, key by key, low to high.
    pub kit: Vec<ChangedView>,
}

/// A changed setting, in the Changed tab.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ChangedView {
    /// For `ResetChange`.
    pub change: Change,
    /// Named whole, away from its card: `Vibrato rate`,
    /// `Layer 2 · Filter · Cutoff`, `Mix · Velocity layers`.
    pub label: String,
    /// Its value in words: `+12`.
    pub text: String,
}

/// One tab of the Edit panel.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct TabView {
    /// For `ShowTab`.
    pub tab: Tab,
    /// Showing.
    pub selected: bool,
}

/// The Drum Kit tab, where there's no Drum Kit Editor window: the part's
/// kit, or why it isn't shown yet.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct KitTabView {
    /// Why the kit isn't shown yet.
    pub status: Option<LayersStatus>,
    /// Its keys, and the one shown.
    pub kit: Option<KitView>,
}

/// The Layers tab: a sound's four layers, and the selected one's settings.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct LayersView {
    /// Why there's nothing to edit yet.
    pub status: Option<LayersStatus>,
    /// The layers, for `SelectLayer` and `SoloLayer`. Empty until read.
    pub cards: Vec<LayerCardView>,
    /// The selected layer's wave.
    pub wave: Option<WaveView>,
    /// Every playing layer is edited at once (`EditAllLayers`).
    pub all: bool,
    /// Over the diagram: `Layer 2 · how the sound flows`.
    pub flow: String,
    /// The sound's path through the layer: wave, pitch, filter, amp.
    pub path: Vec<BlockView>,
    /// What moves it, and its range: the LFOs, the step LFO, the keys.
    pub movers: Vec<BlockView>,
    /// Where the layers meet, the whole sound's: the mix, then the red
    /// pad.
    pub shared: Vec<BlockView>,
    /// The part shown (`ShowSection`).
    pub section: Section,
    /// Why the part shown has no settings, if it hasn't: a layer's range
    /// with every layer edited at once. Empty otherwise.
    pub note: String,
    /// The part shown's settings, in groups. With every layer edited at
    /// once, not the keys and velocities (each layer's own).
    pub groups: Vec<GroupView>,
    /// With the red pad shown, the sound's layers, for
    /// `ToggleFollowsModulation`; empty otherwise, or if the sound has no
    /// route for the red pad.
    pub follows: Vec<FollowView>,
    /// While the Modulation block is shown: the sound's other routes, to
    /// edit.
    pub routes: Vec<RouteView>,
    /// While the Modulation block is shown, a route is free for
    /// `AddRoute`.
    pub route_free: bool,
    /// The sound picks its layers by velocity (the mix's Velocity layers
    /// on): their velocity ranges count.
    pub velocity_layers: bool,
    /// How each pair of layers combines, 1 & 2 then 3 & 4.
    pub pairs: Vec<PairView>,
    /// The part's keys: a layer sounds only where they and its own meet
    /// (the Parameter Guide, p. 20).
    pub part: KeysView,
    /// The layer `PasteLayer` would paste.
    pub paste: Option<PasteView>,
    /// The keyboard's first key, to draw layers' keys on.
    pub first: u8,
    /// Its last key.
    pub last: u8,
}

/// A drum kit in the Layers tab: a pad for each key with a drum, and the
/// key shown's settings.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct KitView {
    /// The kit's name, as the keyboard has it; empty until it's back.
    pub name: String,
    /// Every key in whole octaves from the lowest drum to the highest, as
    /// far as they're back.
    pub pads: Vec<KeyPadView>,
    /// Over the settings: `C2 · 808 Kick 2`.
    pub title: String,
    /// The key shown's settings, in cards; empty until it's back.
    pub groups: Vec<GroupView>,
    /// The key shown's four waves; empty until it's back.
    pub waves: Vec<KeyWaveView>,
    /// The kit has come back whole.
    pub whole: bool,
    /// The name of the key copied, to paste: empty if none is.
    pub copied: String,
}

/// A part as its lane names it, for the editor windows' headings: `[1]`,
/// its sound, its category.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PartName {
    /// From 0.
    pub part: u8,
    /// Its sound's name; none while it plays nothing.
    pub sound: Option<String>,
    /// Its sound's category, `Organ`, or empty.
    pub category: String,
}

/// Compare, wherever it is (the Edit panel, the editor windows): held, the
/// part plays its sound as it was made.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompareView {
    /// The part has a sound and edits to hear it without.
    pub available: bool,
    /// It's held.
    pub held: bool,
}

/// What the editor window shows, the Drum Kit Editor or the Layers Editor: the part being edited's kit, if it plays
/// one, else its layers. Each as its own view.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum EditorWindowView {
    /// A drum kit's keys.
    Kit(KitWindowView),
    /// A sound's layers.
    Layers(LayersWindowView),
}

/// The Layers Editor: the part being edited, and its layers.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LayersWindowView {
    /// The part, as its lane names it.
    pub name: PartName,
    /// Its layers, or why they aren't shown yet.
    pub layers: LayersView,
    /// Puts every layer back as the sound had it: something is changed.
    pub edited: bool,
    /// Compare: the sound as it was made.
    pub compare: CompareView,
}

/// The Drum Kit Editor: the part being edited, and its kit.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct KitWindowView {
    /// The part, as its lane names it.
    pub name: PartName,
    /// The part plays a kit, so it's edited here.
    pub kit: Option<KitView>,
    /// Why the kit isn't shown yet, if it isn't.
    pub status: Option<LayersStatus>,
    /// Puts every key back as the kit had it: something is changed.
    pub edited: bool,
    /// Compare: the kit as it was made.
    pub compare: CompareView,
    /// A key hit on the keyboard is shown; off, the key shown stays.
    pub follow: bool,
}

/// A wave of a kit's key, for `StepKeyWave` and `ChooseKeyWave`.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct KeyWaveView {
    /// Which, 0–3.
    pub wave: u8,
    /// `Wave 1`.
    pub title: String,
    /// `TR808 Snr 1`; `Wave 2190` for one the app has no name for.
    pub name: String,
    /// `Group 1 · 761`; `Group 1 · 2190, not on the GO:KEYS`.
    pub detail: String,
    /// It plays.
    pub on: bool,
    /// Its wave is changed from the kit's.
    pub edited: bool,
    /// Its settings: on, level, tune, pan.
    pub group: GroupView,
}

/// A key of a kit, for `SelectKey`.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent things a key shows"
)]
pub struct KeyPadView {
    /// Its MIDI note.
    pub key: u8,
    /// `C2`.
    pub note: String,
    /// The drum on it: `808 Kick 2`.
    pub name: String,
    /// It plays a drum: one of its waves is on.
    pub drum: bool,
    /// A black key.
    pub black: bool,
    /// Shown below.
    pub selected: bool,
    /// Changed from the kit's own.
    pub edited: bool,
    /// Its choke group: keys sharing one cut each other off; 0 for none.
    pub choke: u8,
}

/// A block of the Layers tab's diagram: a part of the layer, summed up.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct BlockView {
    /// For `ShowSection`.
    pub section: Section,
    /// `Filter`.
    pub name: String,
    /// Its main settings: `Low pass · 86`.
    pub summary: String,
    /// More of them: `reso 39 · env +33`.
    pub detail: String,
    /// What moves it (`moved by LFO 2`) or what it moves (`moves Pitch ·
    /// Filter`); may be empty.
    pub link: String,
    /// The blocks it moves, for the diagram's lines: an LFO's targets (its
    /// pan moves the amp), or the LFOs that play the step LFO.
    pub targets: Vec<Section>,
    /// For the amp, its envelope's shape, drawn small (as its card draws
    /// it). Empty otherwise.
    pub shape: Vec<PointView>,
    /// The part shown.
    /// Its Reset puts back the whole sound's, not one layer's.
    pub resets_whole_sound: bool,
    pub selected: bool,
    /// Changed from the sound's.
    pub edited: bool,
}

/// How a pair of layers combines.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PairView {
    /// Its two layers, from 0.
    pub layers: Vec<u8>,
    /// Its structure, short: `Separate`, `Ring, 2 filters`.
    pub label: String,
    /// It combines (a structure of 2 to 10), yet some notes reach only one
    /// of its layers (one off, or their keys apart, or their velocities
    /// while they count): those play as Separate (the Parameter Guide,
    /// p. 7).
    pub partly_apart: bool,
}

/// A route of the sound's other than the red pad's, to edit.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct RouteView {
    /// 0–3, for `RemoveRoute`.
    pub route: u8,
    /// `Route 3`.
    pub title: String,
    /// What drives it: a choice.
    pub source: ControlView,
    /// Its four targets, in order.
    pub targets: Vec<RouteTargetView>,
    /// Changed from the sound's own.
    pub edited: bool,
    /// Why it does nothing as it is, if it doesn't (its source is one the
    /// GO:KEYS never sends). Empty otherwise.
    pub note: String,
}

/// One target of a route: what it moves, how far, and on which layers.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct RouteTargetView {
    /// What it moves: a choice.
    pub target: ControlView,
    /// How far, ±63: negative the other way.
    pub amount: ControlView,
    /// Each layer's switch for it (Off, On, Reverse), layer 1 first.
    pub layers: Vec<ControlView>,
}

/// One layer, following the red pad or not.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct FollowView {
    /// 0–3, for `ToggleFollowsModulation`.
    pub layer: u8,
    /// `Layer 1`.
    pub label: String,
    /// Its wave's name.
    pub wave: String,
    /// It follows the red pad.
    pub on: bool,
    /// It plays (switched on).
    pub plays: bool,
}

/// Why the Layers tab has nothing to edit yet.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum LayersStatus {
    /// No keyboard to read the sound from.
    NotConnected,
    /// Reading the sound from the keyboard.
    Reading,
    /// The keyboard didn't send it all back, even when asked again.
    Failed,
}

/// A layer copied, to paste onto another.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PasteView {
    /// Its layer, from 0.
    pub layer: u8,
    /// Its sound's name, if it had one.
    pub sound: Option<String>,
}

/// One layer, in the row of layers.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four independent things a card shows"
)]
pub struct LayerCardView {
    /// 0–3, for `SelectLayer` and `SoloLayer`.
    pub layer: u8,
    /// `Layer 1`.
    pub label: String,
    /// Its wave's name.
    pub wave: String,
    /// It plays.
    pub on: bool,
    /// Its level, `100`.
    pub level: String,
    /// It follows the red pad.
    pub follows: bool,
    /// An edit reaches it: the one being edited, or with every layer at
    /// once, each that plays.
    pub selected: bool,
    /// The one picked to edit (not with every layer at once): its pad lit.
    pub chosen: bool,
    /// Playing alone.
    pub soloed: bool,
    /// Heard: on, or soloed (even switched off); not while another layer
    /// is soloed.
    pub heard: bool,
    /// Changed from the sound's.
    pub edited: bool,
    /// The lowest key it plays (a MIDI note, may be past the keyboard's
    /// end).
    pub low: u8,
    /// The highest key it plays.
    pub high: u8,
    /// Its keys in words, for its lane: `Up to B3`, `All keys`.
    pub keys: String,
    /// Keys below its lowest it fades in over (0 none).
    pub fade_low: u8,
    /// Keys above its highest it fades out over.
    pub fade_high: u8,
    /// The softest it sounds at (1–127).
    pub velocity_low: u8,
    /// The hardest.
    pub velocity_high: u8,
    /// Velocities below its softest it fades in over.
    pub velocity_fade_low: u8,
    /// Velocities above its hardest it fades out over.
    pub velocity_fade_high: u8,
    /// Which keys, and how hard it must be played if not at any velocity:
    /// `Up to B3 · Velocity 122–127`, `All keys`.
    pub detail: String,
}

/// The selected layer's wave.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct WaveView {
    /// `Fng.EB1 mf A`.
    pub name: String,
    /// `Group 1 · 291`, `Group 1 · 1–2 stereo`.
    pub detail: String,
}

/// The wave picker: every wave a layer can have, as searched.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct WavePickerView {
    /// What's typed.
    pub query: String,
    /// `Search 1,045 waves`.
    pub prompt: String,
    /// The waves listed, for `SetWave`.
    pub rows: Vec<WaveRowView>,
    /// What to say when none match.
    pub empty: Option<String>,
    /// It chooses a kit key's wave (shown by the Kit window), not a layer's.
    pub kit: bool,
}

/// One wave in the picker.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct WaveRowView {
    /// For `SetWave`.
    pub group: u16,
    /// For `SetWave`.
    pub number: u16,
    /// `Fng.EB1 mf A`.
    pub name: String,
    /// `1 · 291`.
    pub detail: String,
    /// The selected layer's.
    pub current: bool,
}

/// A point of an envelope's shape: 0–1000 across and up.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointView {
    /// Across: time.
    pub x: u16,
    /// Up: level.
    pub y: u16,
}

/// A row of settings under a heading.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct GroupView {
    /// The settings that start a new line in its card.
    pub lines: Vec<Setting>,
    /// `Mix`, `Play`.
    /// The icon its card shows, if it has its own.
    pub icon: CardIcon,
    pub title: String,
    /// What the settings do, where the title doesn't say. May be empty.
    pub note: String,
    /// The settings.
    pub controls: Vec<ControlView>,
    /// For an envelope, its shape. Empty otherwise.
    pub envelope: Vec<PointView>,
    /// For the step LFO, its steps in order, drawn as bars to drag (its
    /// controls are the rest). Empty otherwise.
    pub steps: Vec<ControlView>,
    /// The value the steps' bars rise or fall from: the step LFO's and a
    /// step pan's middle, the slicer's bottom.
    pub steps_from: i16,
}

/// What a row of the Changed tab puts back.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum Change {
    /// A setting of the part.
    Part(Control),
    /// A layer's (from 0) own setting.
    Layer {
        /// Which layer.
        layer: u8,
        /// Which setting.
        control: LayerControl,
    },
    /// A layer's (from 0) wave.
    Wave(u8),
    /// A setting of the whole sound.
    Sound(LayerControl),
    /// One of the sound's routes but the red pad's (0–3), whole.
    Route(u8),
    /// A setting of a kit's key.
    Key {
        /// Which key, a MIDI note.
        key: u8,
        /// For a wave's setting, which wave (0–3).
        wave: u8,
        /// Which setting; `Wave` for the wave itself.
        control: KeyControl,
    },
    /// A kit's key's name (a MIDI note), changed by a paste.
    KeyName(u8),
}

/// Which setting a control changes.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum Setting {
    /// A part's or the keyboard's: `SetControl`, `ResetControl`.
    Part(Control),
    /// The selected layer's: `SetLayerControl`, `ResetLayerControl`.
    Layer(LayerControl),
    /// The kit's key shown's: `SetKeyControl`, `ResetKeyControl`.
    Key {
        /// For a wave's setting, which wave (0–3).
        wave: u8,
        /// Which.
        control: KeyControl,
    },
    /// A part of one of the sound's other routes: `SetRoute`,
    /// `ResetRoutePart`.
    Route {
        /// Which route (0–3).
        route: u8,
        /// Which part of it.
        part: RoutePart,
    },
}

/// One setting: a knob, or with `choices`, a choice.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ControlView {
    /// What it changes.
    pub setting: Setting,
    /// `Level`, `Pan`.
    pub label: String,
    /// The value in words: `100`, `L20`, `Sound`.
    pub text: String,
    /// The value.
    pub value: i16,
    /// The lowest value.
    pub min: i16,
    /// The highest value.
    pub max: i16,
    /// Changed from the keyboard's own.
    pub edited: bool,
    /// It changes the sound with the other settings as they are: shown
    /// dimmed when not, still to be set (a booster without a structure that
    /// boosts, a filter's settings while it's off …).
    pub active: bool,
    /// The value that leaves it to the sound ("From sound"), if it has one:
    /// a knob keeps it apart from its values (its `max` the last real one)
    /// and offers it on its own.
    pub sound_value: Option<i16>,
    /// For a choice: its options, in order. Empty for a knob.
    pub choices: Vec<ChoiceView>,
    /// How it's set.
    pub kind: ControlKind,
}

/// How a setting is set.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum ControlKind {
    /// Turned: it has no choices.
    Knob,
    /// Two choices, as one pad that switches between them.
    Toggle {
        /// At the second choice (On).
        on: bool,
        /// The value a press sets.
        next: i16,
    },
    /// A run of numbers (an octave), stepped with − and +.
    Steps,
    /// Picked from its choices.
    Choices,
    /// Picked from its choices, each drawn: a velocity curve.
    Curves,
}

/// The editor's words that don't change: what each setting does to the
/// sound and what each block of the Layers diagram is, for their
/// tooltips. Sent to the shell once, at start, so no render carries them.
#[derive(Operation, Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[operation(notify)]
pub struct ShowTexts {
    /// Each setting's.
    pub settings: Vec<SettingText>,
    /// Each block's, by its section, never its name.
    pub blocks: Vec<BlockText>,
}

/// What a setting does to the sound.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SettingText {
    /// Which.
    pub setting: Setting,
    /// What it does.
    pub help: String,
}

/// What a block of the Layers diagram is.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct BlockText {
    /// Which, as its `BlockView`'s.
    pub section: Section,
    /// What it does to the sound.
    pub what: String,
}

/// One option of a choice.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ChoiceView {
    /// For `SetControl`.
    pub value: i16,
    /// `Sound`, `Poly`, `Mono`.
    pub label: String,
    /// The heading it's listed under, for a long menu (an effect's type:
    /// `Modulation`); empty for none.
    pub group: String,
}

/// One row of the device list.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct DeviceView {
    /// For `ToggleDevice`.
    pub id: String,
    /// What to call it.
    pub name: String,
    /// How it's attached.
    pub transport: Transport,
    /// Where its connection is: `ToggleDevice` connects, cancels or
    /// disconnects.
    pub state: DeviceState,
}

/// Finding Bluetooth keyboards.
#[derive(Facet, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct BluetoothView {
    /// Whether a scan is running: `StopBluetoothScan` stops it, and
    /// `StartBluetoothScan` scans or, where the system pairs, opens that.
    pub scanning: bool,
    /// Devices found by the scan that aren't listed (or being connected).
    pub found: Vec<DeviceView>,
}
