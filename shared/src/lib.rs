//! Go:Voices' Crux core: browse, search and pick the sounds of a Roland
//! GO:KEYS, and send the pick to the keyboard over MIDI. Shared by every
//! shell; the Apple one is in `apple/`.
//!
//! Builds without `std` (`default-features = false`).

// Nothing from outside (MIDI, saved settings) may crash the core: no
// unwrap, expect or panic outside tests, except where an exemption says why.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(not(feature = "std"), no_std)]
#![expect(
    clippy::unsafe_derive_deserialize,
    reason = "Facet's derive adds `unsafe` methods to the types serde deserializes"
)]

extern crate alloc;

mod app;
mod browse;
mod changes;
pub mod classics;
pub mod codec;
/// The GO:KEYS' SysEx: sounds, keys and settings.
pub mod go_keys;
mod history;
/// A part's drum kit, a sound on each key, which the Kit editor changes.
pub mod kit;
pub mod layer;
mod layers;
/// The multi-effects the app offers, and how their settings are written.
pub mod mfx;
/// The part and keyboard settings the Edit panel changes.
pub mod part;
mod parts;
mod preset_id;
mod roland;
pub mod schema;
pub mod settings;
mod view;
pub mod words;

/// The wait after a sound is sent: the tests' fake shell tells a sound
/// waiting by it.
#[doc(hidden)]
pub use app::SOUND_PACE;
pub use app::{
    Answer, AskNow, ClipPlayback, ClipView, ClockView, DEFAULT_SOUND, DropClicks, Effect, Event,
    GoVoices, LOOP_DELAY_MS, LoopEvent, LooperView, MOST_DELAY_MS, Micros, Model, Place, Platform,
    PlayClick, PresetGroup, StayAwake, TrackState, TrackView,
};
pub use catalogue::{Bank, Category};
pub use crux_core::Core;
/// MIDI and Bluetooth operations, from [`crux_midi`].
pub use crux_midi::effects as midi;
/// How MIDI travels: whole messages from bytes, and the packets a shell's
/// OS sends, from [`crux_midi`].
pub use crux_midi::wire as midi_wire;
pub use layers::Tab;
pub use settings::{PresetId, Uuid};
pub use view::{
    BankNode, BlockText, BlockView, BluetoothView, Change, ChangedView, ChangesView, ChoiceView,
    CompareView, ConnectionView, ControlKind, ControlView, CurrentView, DeviceState, DeviceView,
    EditorView, EditorWindowView, EffectBlockView, EffectPartView, EffectsView, FlowStop,
    FollowView, GroupView, Kept, KeyPadView, KeyWaveView, KeysView, KitView, KitWindowView,
    LayerCardView, LayersStatus, LayersView, LayersWindowView, LayoutView, LoadedView, Look,
    NoteTick, PartName, PasteView, PlaceView, PointView, PresetView, RouteTargetView, RouteView,
    RowView, SectionView, Setting, SettingText, ShowTexts, TabView, TextSize, ViewModel,
    WavePickerView, WaveRowView, WaveView, ZoneView,
};
