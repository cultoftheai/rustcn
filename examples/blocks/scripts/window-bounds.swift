// Prints the bounds of the first on-screen window of the process whose pid is the argument, in
// screen points, the title bar included, and its window number: "x y width height id".
import CoreGraphics
import Foundation

let pid = Int(CommandLine.arguments[1]) ?? -1
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
for window in windows where window[kCGWindowOwnerPID as String] as? Int == pid {
    if (window[kCGWindowLayer as String] as? Int) == 0,
        let bounds = window[kCGWindowBounds as String] as? [String: Double],
        let x = bounds["X"], let y = bounds["Y"], let width = bounds["Width"], let height = bounds["Height"],
        let id = window[kCGWindowNumber as String] as? Int
    {
        print(Int(x), Int(y), Int(width), Int(height), id)
        exit(0)
    }
}
exit(1)
