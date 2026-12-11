// drag X1 Y1 X2 Y2
import CoreGraphics
import Foundation
let home = CGEvent(source: nil)?.location // the user's cursor, put back after
let a = CommandLine.arguments.dropFirst().map { Double($0)! }
let p1 = CGPoint(x: a[0], y: a[1]), p2 = CGPoint(x: a[2], y: a[3])
func post(_ t: CGEventType, _ p: CGPoint) { CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: .left)!.post(tap: .cghidEventTap) }
post(.mouseMoved, p1); usleep(150_000)
post(.leftMouseDown, p1); usleep(150_000)
for i in 1...30 { let t = Double(i) / 30; post(.leftMouseDragged, CGPoint(x: p1.x + (p2.x - p1.x) * t, y: p1.y + (p2.y - p1.y) * t)); usleep(16_000) }
usleep(150_000); post(.leftMouseUp, p2)
if let home { CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: home, mouseButton: .left)?.post(tap: .cghidEventTap) }
