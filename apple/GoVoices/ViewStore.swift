import App
import Observation
import SwiftUI

/// The core's view model, a property for each of its fields, each taken in
/// only when it changes (D-63). The core sends the whole model after every
/// change, and `Core.view` is one observable property, so a view reading
/// any of it redraws after every render (each Looper bar, each knob tick).
/// Read from here, a view redraws only when a field it reads changes.
///
/// A copy of what the core sent and nothing else: no decisions, nothing
/// worded. Only the scene roots and the menus read it, passing values down
/// (`just invariants` keeps `core.view` here alone).
@MainActor @Observable
final class ViewStore {
    private(set) var connection: ConnectionView
    private(set) var places: [PlaceView]
    private(set) var presetGroups: [PlaceView]
    private(set) var banks: [BankNode]
    private(set) var tags: [PlaceView]
    private(set) var placeTitle: String
    private(set) var query: String
    private(set) var searchPrompt: String
    private(set) var sections: [SectionView]
    private(set) var presets: [PresetView]?
    private(set) var presetName: String
    private(set) var loaded: LoadedView?
    private(set) var naming: Bool
    private(set) var unsaved: Bool
    private(set) var kept: Kept
    private(set) var notice: String?
    private(set) var undo: String?
    private(set) var redo: String?
    private(set) var count: String
    private(set) var empty: String?
    private(set) var current: CurrentView?
    private(set) var layout: LayoutView
    private(set) var editor: EditorView?
    private(set) var editingKit: Bool
    private(set) var keyboard: [GroupView]?
    private(set) var effectsSheet: EffectsView?
    private(set) var editorWindow: EditorWindowView?
    private(set) var waves: WavePickerView?
    private(set) var channel: UInt8
    private(set) var channels: [UInt8]
    private(set) var devices: [DeviceView]
    private(set) var p6: DeviceView?
    private(set) var bluetooth: BluetoothView
    private(set) var status: MidiError?
    private(set) var looper: LooperView

    /// Whether the Looper is switched on (About), apart from the rest of
    /// `looper`, which changes as it plays: the menus and About read
    /// only this.
    private(set) var externalMidi: Bool

    /// The parts, as the Part menu shows them, apart from the rest of
    /// `layout`, which changes as keys are played (its ticks).
    private(set) var parts: [PartItem]

    @ObservationIgnored private var core: Core?

    /// A store of one view model, for tests and previews.
    init(_ view: ViewModel) {
        connection = view.connection
        places = view.places
        presetGroups = view.presetGroups
        banks = view.banks
        tags = view.tags
        placeTitle = view.placeTitle
        query = view.query
        searchPrompt = view.searchPrompt
        sections = view.sections
        presets = view.presets
        presetName = view.presetName
        loaded = view.loaded
        naming = view.naming
        unsaved = view.unsaved
        kept = view.kept
        notice = view.notice
        undo = view.undo
        redo = view.redo
        count = view.count
        empty = view.empty
        current = view.current
        layout = view.layout
        editor = view.editor
        editingKit = view.editingKit
        keyboard = view.keyboard
        effectsSheet = view.effectsSheet
        editorWindow = view.editorWindow
        waves = view.waves
        channel = view.channel
        channels = view.channels
        devices = view.devices
        p6 = view.p6
        bluetooth = view.bluetooth
        status = view.status
        looper = view.looper
        externalMidi = view.looper.external
        parts = PartItem.items(view.layout)
    }

    /// The core's store: follows its renders from now on.
    convenience init(core: Core) {
        self.init(core.view)
        self.core = core
        Appearance.shared.take(core.view)
        follow()
    }

    /// Tells the core, then takes in what it rendered at once: a text field
    /// reads back what was typed, never an older value.
    func send(_ event: Event) {
        guard let core else { return }
        core.update(event)
        take(core.view)
    }

    /// The whole view model, for the main window, which shows most of it:
    /// reading it depends on every field. Built from every field, so a
    /// field the core adds is a build error here until the store takes it.
    var view: ViewModel {
        ViewModel(
            connection: connection,
            places: places,
            presetGroups: presetGroups,
            banks: banks,
            tags: tags,
            placeTitle: placeTitle,
            query: query,
            searchPrompt: searchPrompt,
            sections: sections,
            presets: presets,
            presetName: presetName,
            loaded: loaded,
            naming: naming,
            unsaved: unsaved,
            kept: kept,
            notice: notice,
            undo: undo,
            redo: redo,
            count: count,
            empty: empty,
            current: current,
            layout: layout,
            editor: editor,
            editingKit: editingKit,
            keyboard: keyboard,
            effectsSheet: effectsSheet,
            editorWindow: editorWindow,
            waves: waves,
            channel: channel,
            channels: channels,
            devices: devices,
            p6: p6,
            bluetooth: bluetooth,
            status: status,
            looper: looper,
            // Kept by `Appearance`, which every window reads.
            textSize: Appearance.shared.size,
            look: Appearance.shared.look
        )
    }

    /// The fields that changed, written; the rest left alone, so their
    /// readers aren't redrawn.
    func take(_ view: ViewModel) {
        if view.connection != connection { connection = view.connection }
        if view.places != places { places = view.places }
        if view.presetGroups != presetGroups { presetGroups = view.presetGroups }
        if view.banks != banks { banks = view.banks }
        if view.tags != tags { tags = view.tags }
        if view.placeTitle != placeTitle { placeTitle = view.placeTitle }
        if view.query != query { query = view.query }
        if view.searchPrompt != searchPrompt { searchPrompt = view.searchPrompt }
        if view.sections != sections { sections = view.sections }
        if view.presets != presets { presets = view.presets }
        if view.presetName != presetName { presetName = view.presetName }
        if view.loaded != loaded { loaded = view.loaded }
        if view.naming != naming { naming = view.naming }
        if view.unsaved != unsaved { unsaved = view.unsaved }
        if view.kept != kept { kept = view.kept }
        if view.notice != notice { notice = view.notice }
        if view.undo != undo { undo = view.undo }
        if view.redo != redo { redo = view.redo }
        if view.count != count { count = view.count }
        if view.empty != empty { empty = view.empty }
        if view.current != current { current = view.current }
        if view.layout != layout { layout = view.layout }
        if view.editor != editor { editor = view.editor }
        if view.editingKit != editingKit { editingKit = view.editingKit }
        if view.keyboard != keyboard { keyboard = view.keyboard }
        if view.effectsSheet != effectsSheet { effectsSheet = view.effectsSheet }
        if view.editorWindow != editorWindow { editorWindow = view.editorWindow }
        if view.waves != waves { waves = view.waves }
        if view.channel != channel { channel = view.channel }
        if view.channels != channels { channels = view.channels }
        if view.devices != devices { devices = view.devices }
        if view.p6 != p6 { p6 = view.p6 }
        if view.bluetooth != bluetooth { bluetooth = view.bluetooth }
        if view.status != status { status = view.status }
        if view.looper != looper { looper = view.looper }
        if view.looper.external != externalMidi { externalMidi = view.looper.external }
        let parts = PartItem.items(view.layout)
        if parts != self.parts { self.parts = parts }
        Appearance.shared.take(view)
    }

    /// Renders the core starts itself (MIDI answers, timers, the Looper's
    /// bars) taken in as they come: observation says the model will change,
    /// so it's read on the next turn of the main loop, once it has.
    private func follow() {
        guard let core else { return }
        withObservationTracking {
            _ = core.view
        } onChange: { [weak self] in
            Task { @MainActor [weak self] in
                guard let self, let core = self.core else { return }
                take(core.view)
                follow()
            }
        }
    }
}

/// A part as the Part menu shows it: picked, muted, its sound.
struct PartItem: Equatable, Identifiable {
    let part: UInt8
    let title: String
    let sound: String?
    let editing: Bool
    let muted: Bool

    var id: UInt8 { part }

    static func items(_ layout: LayoutView) -> [Self] {
        layout.zones.map {
            Self(part: $0.part, title: $0.title, sound: $0.sound, editing: $0.editing, muted: $0.muted)
        }
    }
}
