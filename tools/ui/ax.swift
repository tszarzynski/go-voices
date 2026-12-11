// ax set <title-prefix> <label> <value> | ax size <title-prefix> W H [X Y] | ax tree <title-prefix> [depth] | ax press <title-prefix> <label> [n]
import AppKit
import ApplicationServices
let args = CommandLine.arguments
guard let app = NSRunningApplication.runningApplications(withBundleIdentifier: "").first ?? NSWorkspace.shared.runningApplications.first(where: { $0.localizedName?.contains("Voices") == true }) else { print("no app"); exit(1) }
let ax = AXUIElementCreateApplication(app.processIdentifier)
func attr(_ e: AXUIElement, _ a: String) -> AnyObject? { var v: AnyObject?; AXUIElementCopyAttributeValue(e, a as CFString, &v); return v }
func str(_ e: AXUIElement, _ a: String) -> String { (attr(e, a) as? String) ?? "" }
func kids(_ e: AXUIElement) -> [AXUIElement] { (attr(e, kAXChildrenAttribute) as? [AXUIElement]) ?? [] }
let windows = (attr(ax, kAXWindowsAttribute) as? [AXUIElement]) ?? []
if args.count > 1 && args[1] == "menu" {
    // menu View Theme Dark
    var e: AXUIElement = attr(ax, kAXMenuBarAttribute) as! AXUIElement
    for name in args.dropFirst(2) {
        func find(_ x: AXUIElement, _ d: Int) -> AXUIElement? {
            if d > 3 { return nil }
            for k in kids(x) { if str(k, kAXTitleAttribute) == name { return k }; if let f = find(k, d + 1) { return f } }
            return nil
        }
        guard let next = find(e, 0) else { print("no menu \(name)"); exit(1) }
        AXUIElementPerformAction(next, kAXPressAction as CFString); usleep(300_000)
        e = next
    }
    print("menu done"); exit(0)
}
if args.count < 2 || args[1] == "list" { for w in windows { print("[" + str(w, kAXTitleAttribute) + "]") }; exit(0) }
guard let win = windows.first(where: { str($0, kAXTitleAttribute).hasPrefix(args[2]) }) else { print("no window \(args[2])"); exit(1) }
func label(_ e: AXUIElement) -> String { [str(e, kAXTitleAttribute), str(e, kAXDescriptionAttribute), str(e, kAXValueAttribute), str(e, kAXHelpAttribute)].filter { !$0.isEmpty }.joined(separator: " | ") }
func frame(_ e: AXUIElement) -> CGRect {
    var p = CGPoint.zero, s = CGSize.zero
    if let v = attr(e, kAXPositionAttribute) { AXValueGetValue(v as! AXValue, .cgPoint, &p) }
    if let v = attr(e, kAXSizeAttribute) { AXValueGetValue(v as! AXValue, .cgSize, &s) }
    return CGRect(origin: p, size: s)
}
switch args[1] {
case "raise":
    app.activate()
    AXUIElementPerformAction(win, kAXRaiseAction as CFString)
    AXUIElementSetAttributeValue(win, kAXMainAttribute as CFString, kCFBooleanTrue)
    print("raised")
case "size":
    var s = CGSize(width: Double(args[3])!, height: Double(args[4])!)
    if args.count > 6 { var p = CGPoint(x: Double(args[5])!, y: Double(args[6])!); AXUIElementSetAttributeValue(win, kAXPositionAttribute as CFString, AXValueCreate(.cgPoint, &p)!) }
    AXUIElementSetAttributeValue(win, kAXSizeAttribute as CFString, AXValueCreate(.cgSize, &s)!)
    print(frame(win))
case "tree":
    let maxd = args.count > 3 ? Int(args[3])! : 30
    func walk(_ e: AXUIElement, _ d: Int) {
        if d > maxd { return }
        let f = frame(e)
        print(String(repeating: " ", count: d) + str(e, kAXRoleAttribute) + " " + label(e) + " @\(Int(f.minX)),\(Int(f.minY)) \(Int(f.width))x\(Int(f.height))")
        kids(e).forEach { walk($0, d + 1) }
    }
    walk(win, 0)
case "press":
    let want = args[3]; let nth = args.count > 4 ? Int(args[4])! : 0
    var found: [AXUIElement] = []
    func walk(_ e: AXUIElement) { if label(e).contains(want) { found.append(e) }; kids(e).forEach(walk) }
    walk(win)
    guard nth < found.count else { print("not found: \(want) (\(found.count))"); exit(1) }
    let e = found[nth]
    let r = AXUIElementPerformAction(e, kAXPressAction as CFString)
    print("pressed", str(e, kAXRoleAttribute), label(e), r.rawValue)
case "set":
    // set <win> <label> <value>: a field's text or a slider's number, without the pointer
    var found: [AXUIElement] = []
    func walk(_ e: AXUIElement) { if label(e).contains(args[3]) { found.append(e) }; kids(e).forEach(walk) }
    walk(win)
    guard let e = found.first else { print("not found: \(args[3])"); exit(1) }
    let v: CFTypeRef = Double(args[4]).map { $0 as NSNumber } ?? args[4] as NSString
    let r = AXUIElementSetAttributeValue(e, kAXValueAttribute as CFString, v)
    print("set", str(e, kAXRoleAttribute), label(e), r.rawValue)
case "act":
    // act <win> <label> <AXAction> [times]
    var found: [AXUIElement] = []
    func walk(_ e: AXUIElement) { if label(e).hasPrefix(args[3]) { found.append(e) }; kids(e).forEach(walk) }
    walk(win)
    guard let e = found.first else { print("not found"); exit(1) }
    var names: CFArray?; AXUIElementCopyActionNames(e, &names); print("actions", names as? [String] ?? [])
    let n = args.count > 5 ? Int(args[5])! : 1
    for _ in 0..<n { AXUIElementPerformAction(e, args[4] as CFString); usleep(60_000) }
    print(label(e))
default: print("?")
}
