// type "text" : types into the focused field with key events; type --key N [cmd] presses a key code
import CoreGraphics
import Foundation
let a = CommandLine.arguments
let src = CGEventSource(stateID: .hidSystemState)
if a[1] == "--key" {
    let code = CGKeyCode(Int(a[2])!)
    let flags: CGEventFlags = a.count > 3 ? (a[3] == "cmd" ? .maskCommand : a[3] == "shiftcmd" ? [.maskCommand, .maskShift] : []) : []
    let d = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: true)!; d.flags = flags; d.post(tap: .cghidEventTap)
    usleep(30_000)
    let u = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: false)!; u.flags = flags; u.post(tap: .cghidEventTap)
    exit(0)
}
for ch in a[1].utf16 {
    var c = ch
    let d = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: true)!; d.keyboardSetUnicodeString(stringLength: 1, unicodeString: &c); d.post(tap: .cghidEventTap)
    let u = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: false)!; u.keyboardSetUnicodeString(stringLength: 1, unicodeString: &c); u.post(tap: .cghidEventTap)
    usleep(20_000)
}
