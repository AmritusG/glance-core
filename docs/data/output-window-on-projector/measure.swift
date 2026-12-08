// Where a process's windows are, and where the displays are (points, as macOS's window server keeps them):
//   swift docs/data/output-window-on-projector/measure.swift <pid>
// Prints every display (CGDisplayBounds, the NSScreen backing scale, main or not) and every on-screen window of <pid>
// (kCGWindowBounds, layer), then for each window the display whose bounds equal its bounds, if any.
import AppKit
import CoreGraphics

guard CommandLine.arguments.count > 1, let pid = Int32(CommandLine.arguments[1]) else {
    print("usage: measure.swift <pid>"); exit(2)
}
var ids = [CGDirectDisplayID](repeating: 0, count: 16)
var n: UInt32 = 0
CGGetActiveDisplayList(16, &ids, &n)
var displays: [(CGDirectDisplayID, CGRect)] = []
for id in ids.prefix(Int(n)) {
    let b = CGDisplayBounds(id)
    let scale = NSScreen.screens.first { ($0.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber)?.uint32Value == id }?.backingScaleFactor ?? 0
    print("DISPLAY \(id) bounds (\(Int(b.minX)), \(Int(b.minY))) \(Int(b.width)) x \(Int(b.height)) pt scale \(scale)\(CGDisplayIsMain(id) != 0 ? " main" : "")")
    displays.append((id, b))
}
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
for w in list where (w[kCGWindowOwnerPID as String] as? Int32) == pid {
    guard let d = w[kCGWindowBounds as String] as? NSDictionary, let r = CGRect(dictionaryRepresentation: d) else { continue }
    let layer = w[kCGWindowLayer as String] as? Int ?? 0
    let on = displays.first { $0.1 == r }.map { "== bounds of display \($0.0)" } ?? "matches no display's bounds"
    print("WINDOW layer \(layer) bounds (\(Int(r.minX)), \(Int(r.minY))) \(Int(r.width)) x \(Int(r.height)) pt \(on)")
}
