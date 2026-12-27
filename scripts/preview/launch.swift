// Yalnız yeni, gizli ve geçici editör örneğinin normal açılışını doğrula.
import AppKit
import Foundation

guard CommandLine.arguments.count == 3 else { exit(2) }
let app = URL(fileURLWithPath: CommandLine.arguments[1]).resolvingSymlinksInPath()
let home = CommandLine.arguments[2]
let id = "local.luma.editor"
guard Bundle(url: app)?.bundleIdentifier == id,
      FileManager.default.fileExists(atPath: home) else { exit(2) }

let previous = Set(NSRunningApplication.runningApplications(withBundleIdentifier: id).map(\.processIdentifier))
let config = NSWorkspace.OpenConfiguration()
config.activates = false
config.hides = true
config.addsToRecentItems = false
config.createsNewApplicationInstance = true
config.promptsUserIfNeeded = false
config.environment = [
    "HOME": home,
    "LUMA_EDITOR_EDITS": home+"/edits",
    "LUMA_EDITOR_LAYOUT": home+"/layout",
    "LUMA_EDITOR_PROJECTS": home+"/recents.json",
    "LUMA_EDITOR_LANG": "tr"
]

let started = Date()
var instance: NSRunningApplication?
var finished: Date?
var closing: Date?

NSWorkspace.shared.openApplication(at: app, configuration: config) { opened, error in
    guard let opened, opened.bundleIdentifier == id,
          opened.processIdentifier > 0, !previous.contains(opened.processIdentifier),
          opened.bundleURL?.resolvingSymlinksInPath().path == app.path else {
        print(error?.localizedDescription ?? "Yeni editör doğrulanamadı.")
        exit(3)
    }
    instance = opened
}

_ = Timer.scheduledTimer(withTimeInterval: 0.25, repeats: true) { _ in
    guard let editor = instance else {
        if Date().timeIntervalSince(started) > 40 { exit(4) }
        return
    }
    if editor.isTerminated {
        guard closing != nil else { exit(5) }
        print("Luma Editor | LaunchServices | Ready | Closed")
        exit(0)
    }
    if let sent = closing {
        if Date().timeIntervalSince(sent) > 15 {
            editor.forceTerminate()
            exit(6)
        }
        return
    }
    if editor.isFinishedLaunching {
        if let time = finished {
            if Date().timeIntervalSince(time) > 4 {
                guard editor.terminate() else { exit(7) }
                closing = Date()
            }
        } else { finished = Date() }
    } else if Date().timeIntervalSince(started) > 55 {
        editor.terminate()
        exit(8)
    }
}
RunLoop.main.run()
