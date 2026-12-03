import AppKit
import Foundation
// Preserve all available clipboard item types, not only text.
let pasteboard = NSPasteboard.general
var backup: [[NSPasteboard.PasteboardType: Data]] = []
for item in pasteboard.pasteboardItems ?? [] {
    var values: [NSPasteboard.PasteboardType: Data] = [:]
    for type in item.types {
        guard let data = item.data(forType: type) else {
            fputs("Cannot safely preserve clipboard type; test not started.\n", stderr)
            exit(1)
        }
        values[type] = data
    }
    backup.append(values)
}
let process = Process()
process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
process.arguments = ["cargo", "test", "--manifest-path", "src-tauri/Cargo.toml", "--features", "desktop", "--test", "system_clipboard", "--", "--ignored", "--test-threads=1"]
try process.run()
process.waitUntilExit()
pasteboard.clearContents()
let restored = backup.map { values -> NSPasteboardItem in
    let item = NSPasteboardItem()
    for (type, data) in values { item.setData(data, forType: type) }
    return item
}
if !restored.isEmpty { pasteboard.writeObjects(restored) }
print("System clipboard restored (\(backup.count) items).")
exit(process.terminationStatus)
