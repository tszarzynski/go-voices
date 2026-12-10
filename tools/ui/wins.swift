import CoreGraphics
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
for w in list where (w["kCGWindowOwnerName"] as? String) == "GoVoices" || (w["kCGWindowOwnerName"] as? String) == "Go:Voices" {
    let b = w["kCGWindowBounds"] as! [String: Any]
    print(w["kCGWindowNumber"]!, w["kCGWindowLayer"]!, w["kCGWindowName"] ?? "", b["X"]!, b["Y"]!, b["Width"]!, b["Height"]!)
}
