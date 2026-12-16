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
            _ = store.looperOn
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
        var view = store.view
        view.undo = "Pick Sound"
        view.query = "piano"
        view.looper.on.toggle()
        view.editingKit.toggle()
        store.take(view)
        #expect(store.view == view)
        #expect(store.looperOn == view.looper.on)
    }
}
