// scroll X Y DY (lines; negative = down)
import CoreGraphics
import Foundation
let home = CGEvent(source: nil)?.location // the user's cursor, put back after
let a = CommandLine.arguments
let p = CGPoint(x: Double(a[1])!, y: Double(a[2])!)
CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: p, mouseButton: .left)!.post(tap: .cghidEventTap)
usleep(100_000)
let dy = Int32(a[3])!
let step: Int32 = dy < 0 ? -1 : 1
for _ in 0..<abs(dy) { CGEvent(scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: step, wheel2: 0, wheel3: 0)!.post(tap: .cghidEventTap); usleep(15_000) }
if let home { CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: home, mouseButton: .left)?.post(tap: .cghidEventTap) }
