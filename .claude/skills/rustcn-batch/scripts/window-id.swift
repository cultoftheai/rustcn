// Prints the id of the first on-screen window of the process whose pid is the argument.
import CoreGraphics
import Foundation

let pid = Int(CommandLine.arguments[1]) ?? -1
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
for window in windows where window[kCGWindowOwnerPID as String] as? Int == pid {
    if let id = window[kCGWindowNumber as String] as? Int, (window[kCGWindowLayer as String] as? Int) == 0 {
        print(id)
        exit(0)
    }
}
exit(1)
