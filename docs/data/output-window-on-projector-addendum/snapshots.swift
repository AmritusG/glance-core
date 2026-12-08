// Every 20 ms, where a process's show window is (the window server's own numbers, points):
//   swiftc -O docs/data/output-window-on-projector-addendum/snapshots.swift -o <scratch>/snapshots
//   <scratch>/snapshots <owner name> <seconds>
// Start it before the process opens its window. Prints every display (CGDisplayBounds, scale, main), then every 20 ms
// snapshot in which a layer-1000 window of <owner name> is on screen (CGWindowListCopyWindowInfo kCGWindowBounds): the
// time since the window's first appearance, its bounds, whether they equal a display's bounds, and the displays it
// covers any part of. Ends with a summary: snapshots with the window, how many equal a display's bounds, how many
// cover more than one display.
import AppKit
import CoreGraphics

guard CommandLine.arguments.count > 2, let seconds = Double(CommandLine.arguments[2]) else {
    print("usage: snapshots <owner name> <seconds>"); exit(2)
}
let owner = CommandLine.arguments[1]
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
func fmt(_ r: CGRect) -> String {
    func f(_ v: CGFloat) -> String { v == v.rounded() ? "\(Int(v))" : String(format: "%.1f", Double(v)) }
    return "(\(f(r.minX)), \(f(r.minY))) \(f(r.width)) x \(f(r.height))"
}
let start = Date()
var first: Date?
var seen = 0, exact = 0, spanning = 0
var k = 0
while Date().timeIntervalSince(start) < seconds {
    // On a fixed 20 ms schedule (start + k x 20 ms), so the time a snapshot takes does not stretch the interval.
    let tick = Date()
    k += 1
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    for w in list where (w[kCGWindowOwnerName as String] as? String) == owner && (w[kCGWindowLayer as String] as? Int) == 1000 {
        guard let d = w[kCGWindowBounds as String] as? NSDictionary, let r = CGRect(dictionaryRepresentation: d) else { continue }
        if first == nil { first = tick }
        seen += 1
        let on = displays.first { $0.1 == r }
        if on != nil { exact += 1 }
        let covers = displays.filter { let i = $0.1.intersection(r); return !i.isNull && i.width > 0 && i.height > 0 }
        if covers.count > 1 { spanning += 1 }
        let t = Int((tick.timeIntervalSince(first ?? tick) * 1000).rounded())
        let verdict = on.map { "== bounds of display \($0.0)" } ?? "matches no display's bounds"
        print(String(format: "SNAP +%4d ms ", t) + "bounds \(fmt(r)) \(verdict); covers display " + covers.map { "\($0.0)" }.joined(separator: ", "))
    }
    let wait = start.addingTimeInterval(0.020 * Double(k)).timeIntervalSinceNow
    if wait > 0 { Thread.sleep(forTimeInterval: wait) }
}
print("SUMMARY snapshots \(seen), equal to a display's bounds \(exact), covering more than one display \(spanning)")
