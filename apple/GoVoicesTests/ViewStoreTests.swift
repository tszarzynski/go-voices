import App
import Observation
@testable import GoVoices
import Testing

/// The store takes in only what changed, so a view reading one field isn't
/// redrawn when another changes (D-63, invariant 33).
@MainActor
struct ViewStoreTests {
    /// Set when what was read is about to change.
    private final class Flag: @unchecked Sendable {
        var raised = false
    }

    /// The core's first view model, before anything is sent.
    private static func firstView() throws -> ViewModel {
        try ViewModel.bincodeDeserialize(input: FfiBridge().view())
    }

    /// Raises a flag once anything `read` reads is about to change.
    private static func watch(_ read: @escaping () -> Void) -> Flag {
        let flag = Flag()
        withObservationTracking(read) { flag.raised = true }
        return flag
    }

    @Test("A render changing another field leaves the menus alone")
    func otherFieldsLeaveMenusAlone() throws {
        let store = ViewStore(try Self.firstView())
        // What the menu bar reads.
        let menus = Self.watch {
            _ = store.undo
            _ = store.redo
            _ = store.editingKit
            _ = store.parts
        }
        var view = store.view
        view.count = view.count + " more"
        view.looper.scenes.append("Scene")
        store.take(view)
        #expect(!menus.raised)
        view.undo = "Pick Sound"
        store.take(view)
        #expect(menus.raised)
    }

    @Test("A key played leaves the Part menu alone; a mute changes it")
    func partMenuReadsOnlyItsParts() throws {
        let store = ViewStore(try Self.firstView())
        let menu = Self.watch { _ = store.parts }
        var view = store.view
        #expect(!view.layout.zones.isEmpty)
        view.layout.ticks.append(NoteTick(note: 60, label: "C4"))
        view.count = view.count + " more"
        store.take(view)
        #expect(!menu.raised)
        view.layout.zones[0].muted.toggle()
        store.take(view)
        #expect(menu.raised)
        #expect(store.parts[0].muted == view.layout.zones[0].muted)
    }

    @Test("A render of the same model changes nothing")
    func sameModelChangesNothing() throws {
        let store = ViewStore(try Self.firstView())
        let all = Self.watch { _ = store.view }
        store.take(store.view)
        #expect(!all.raised)
    }

    @Test("The store gives back the model it took, every field")
    func givesBackWhatItTook() throws {
        let store = ViewStore(try Self.firstView())
        let first = store.view
        var view = first
        view.connection.label += " more"
        view.places = Array(first.places.dropFirst())
        view.presetGroups = first.presetGroups.isEmpty ? first.places : []
        view.banks = Array(first.banks.dropFirst())
        view.tags = Array(first.tags.dropFirst())
        view.placeTitle += " more"
        view.query = "piano"
        view.searchPrompt += " more"
        view.sections = Array(first.sections.dropFirst())
        view.presets = first.presets == nil ? [] : nil
        view.presetName += " more"
        view.loaded = first.loaded == nil ? LoadedView(id: .app("femme-rhodes"), mine: nil, name: "Mine", edited: true) : nil
        view.naming.toggle()
        view.unsaved.toggle()
        view.kept = first.kept == .saved ? .byNewerBuild : .saved
        view.notice = first.notice == nil ? "Notice" : nil
        view.undo = "Pick Sound"
        view.redo = "Pick Sound"
        view.count += " more"
        view.empty = first.empty == nil ? "Nothing" : nil
        view.current = first.current == nil ? CurrentView(id: 1, favourite: true) : nil
        view.layout.canAdd.toggle()
        view.editingKit.toggle()
        // The sheets and windows, none at first: as the core draws them open.
        let opened = try Self.opened()
        view.editor = first.editor == nil ? opened.editor : nil
        view.keyboard = first.keyboard == nil ? opened.keyboard : nil
        view.effectsSheet = first.effectsSheet == nil ? opened.effectsSheet : nil
        view.editorWindow = first.editorWindow == nil ? opened.editorWindow : nil
        view.waves = first.waves == nil ? opened.waves : nil
        view.channel += 1
        view.channels = Array(first.channels.dropFirst())
        view.devices = first.devices.isEmpty
            ? [DeviceView(id: "1", name: "GO:KEYS", transport: .bluetooth, state: .connected)]
            : []
        view.p6 = first.p6 == nil ? DeviceView(id: "2", name: "P-6", transport: .usb, state: .connected) : nil
        view.bluetooth.scanning.toggle()
        view.status = first.status == nil ? .notFound : nil
        view.looper.external.toggle()
        view.textSize = first.textSize == .comfortable ? .compact : .comfortable
        view.look = first.look == .red ? .dark : .red

        // A field the core adds fails here until it's changed above, and
        // then below until `take` takes it.
        let unchanged = zip(Mirror(reflecting: first).children, Mirror(reflecting: view).children)
            .filter { String(describing: $0.value) == String(describing: $1.value) }
            .compactMap(\.0.label)
        #expect(unchanged.isEmpty, "fields left as they were: \(unchanged)")

        // Text Size and Theme are drawn app-wide: put back after.
        let (size, look) = (Appearance.shared.size, Appearance.shared.look)
        defer { (Appearance.shared.size, Appearance.shared.look) = (size, look) }
        store.take(view)
        #expect(store.view == view)
        #expect(store.externalMidi == view.looper.external)
        #expect(store.parts == PartItem.items(view.layout))
    }

    /// A core's view model with the editor, the keyboard's sheet, the
    /// effects, the editor window and the waves open.
    private static func opened() throws -> ViewModel {
        let bridge = FfiBridge()
        let events: [Event] = [
            .toggleEditor, .showKeyboard(true), .showEffects(true), .showEditorWindow(true), .searchWaves(""),
        ]
        for event in events {
            _ = bridge.update(try event.bincodeSerialize())
        }
        return try ViewModel.bincodeDeserialize(input: bridge.view())
    }
}
