import AppKit
import Foundation
let pasteboard = NSPasteboard.general
var backup: [[NSPasteboard.PasteboardType: Data]] = []
for item in pasteboard.pasteboardItems ?? [] {
    var values: [NSPasteboard.PasteboardType: Data] = [:]
    for type in item.types {
        guard let data = item.data(forType: type) else { fatalError("Cannot preserve clipboard; aborted") }
        values[type] = data
    }
    backup.append(values)
}
let root = ProcessInfo.processInfo.environment["LIGHTPASTE_TEMP_DIR"].map { URL(fileURLWithPath: $0) } ?? FileManager.default.temporaryDirectory
let folder = root.appendingPathComponent("lightpaste-smoke-" + UUID().uuidString)
try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
let report = folder.appendingPathComponent("report.json")
let process = Process()
process.executableURL = URL(fileURLWithPath: ProcessInfo.processInfo.environment["LIGHTPASTE_SMOKE_BINARY"] ?? (FileManager.default.currentDirectoryPath + "/src-tauri/target/debug/lightpaste"))
var env = ProcessInfo.processInfo.environment
env["LIGHTPASTE_SMOKE_DATA"] = folder.appendingPathComponent("data").path
env["LIGHTPASTE_SMOKE_REPORT"] = report.path
process.environment = env
try process.run()
let deadline = Date().addingTimeInterval(30)
while process.isRunning && Date() < deadline { Thread.sleep(forTimeInterval: 0.1) }
if process.isRunning { process.terminate(); process.waitUntilExit() }
pasteboard.clearContents()
let restored = backup.map { values -> NSPasteboardItem in
    let item = NSPasteboardItem(); for (type, data) in values { item.setData(data, forType: type) }; return item
}
if !restored.isEmpty { pasteboard.writeObjects(restored) }
print("Clipboard restored. Smoke artifacts: \(folder.path)")
if let data = try? Data(contentsOf: report) { print(String(data: data, encoding: .utf8) ?? "invalid report") } else { print("No smoke report: desktop timed out or failed to start") }
exit(FileManager.default.fileExists(atPath: report.path) ? process.terminationStatus : 1)
