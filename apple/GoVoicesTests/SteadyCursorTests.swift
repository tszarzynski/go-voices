import AppKit
@testable import GoVoices
import Testing

@MainActor
struct SteadyCursorTests {
    /// The cursor's blink holds a full screen window to 10 frames a second:
    /// it's kept steady when macOS has it blink again (as after each key),
    /// left hidden when hidden, and blinks again after. One never made steady
    /// isn't touched.
    @Test func cursorStaysSteadyUntilPutBack() {
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 200, height: 60), styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        let field = NSTextField(frame: NSRect(x: 10, y: 10, width: 180, height: 24))
        window.contentView?.addSubview(field)
        #expect(window.makeFirstResponder(field))
        // macOS gives a field its cursor only in the window in front, which
        // a test's isn't: this one's put in by hand.
        let cursor = NSTextInsertionIndicator(frame: NSRect(x: 0, y: 0, width: 2, height: 17))
        field.addSubview(cursor)

        let steady = SteadyCursor()
        for mode in [NSTextInsertionIndicator.DisplayMode.hidden, .visible] {
            cursor.displayMode = mode
            steady.set(steady: false, in: window)
            #expect(cursor.displayMode == mode)
        }
        cursor.displayMode = .automatic
        steady.set(steady: true, in: window)
        #expect(cursor.displayMode == .visible)
        cursor.displayMode = .automatic
        #expect(cursor.displayMode == .visible)
        cursor.displayMode = .hidden
        #expect(cursor.displayMode == .hidden)
        steady.set(steady: false, in: window)
        #expect(cursor.displayMode == .hidden)

        cursor.displayMode = .automatic
        steady.set(steady: true, in: window)
        steady.set(steady: false, in: window)
        #expect(cursor.displayMode == .automatic)
    }
}
