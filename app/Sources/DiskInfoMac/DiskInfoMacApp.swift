import AppKit
import SwiftUI

@main
struct DiskInfoMacApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate
    @StateObject private var store = DiskStore()
    @AppStorage(Prefs.showSerial) private var showSerial = false

    var body: some Scene {
        Window("DiskInfoMac", id: "main") {
            ContentView()
                .environmentObject(store)
        }
        .defaultSize(width: 860, height: 880)
        .commands {
            CommandGroup(replacing: .newItem) {}
            CommandMenu("Disk") {
                Button("Refresh") { store.refresh() }
                    .keyboardShortcut("r")
                Divider()
                Button("Next Drive") { store.selectNext(1) }
                    .keyboardShortcut("]")
                Button("Previous Drive") { store.selectNext(-1) }
                    .keyboardShortcut("[")
                Divider()
                Toggle("Show Serial Numbers", isOn: $showSerial)
            }
        }

        Settings {
            SettingsView()
                .environmentObject(store)
        }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }
}
