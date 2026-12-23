// Prints the CoreGraphics window id of a process's main window: `swift scripts/window-id.swift <pid>`.
// Used with `screencapture -x -o -l<id> out.png` to screenshot one app window, never the whole screen.
import CoreGraphics
let pid = Int(CommandLine.arguments[1])!
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
for w in list where (w[kCGWindowOwnerPID as String] as? Int) == pid && (w[kCGWindowLayer as String] as? Int) == 0 {
    if let id = w[kCGWindowNumber as String] as? Int { print(id); break }
}
