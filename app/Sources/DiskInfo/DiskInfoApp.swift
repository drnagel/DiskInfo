import AppKit
import SwiftUI

@main
struct DiskInfoApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate
    @StateObject private var store = DiskStore()
    @AppStorage(Prefs.showSerial) private var showSerial = false
    @AppStorage(Prefs.showMenuBar) private var showMenuBar = true

    init() {
        // Before anything reads preferences or history: bring them over from DiskInfoMac.
        LegacyMigration.runOnce()
    }

    var body: some Scene {
        Window("DiskInfo", id: "main") {
            ContentView()
                .environmentObject(store)
                .environmentObject(store.history)
        }
        .defaultSize(width: 860, height: 880)
        .commands {
            CommandGroup(replacing: .newItem) {}
            CommandGroup(after: .pasteboard) {
                Divider()
                Button("Copy Report") { store.copyReport() }
                    .keyboardShortcut("c", modifiers: [.command, .shift])
            }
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

        MenuBarExtra(isInserted: $showMenuBar) {
            MenuBarMenu(store: store)
        } label: {
            MenuBarLabel(store: store)
        }
        .menuBarExtraStyle(.menu)

        Settings {
            SettingsView()
                .environmentObject(store)
                .environmentObject(store.history)
        }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationWillFinishLaunching(_ notification: Notification) {
        // Opened at login with the menu bar item on: stay in the menu bar only.
        if LoginItem.launchedAtLogin(), UserDefaults.standard.object(forKey: Prefs.showMenuBar) as? Bool ?? true {
            LaunchState.startHidden = true
            NSApp.setActivationPolicy(.accessory)
        }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        Appearance.applyStored()
    }

    /// With the menu bar item on, DiskInfo keeps monitoring after its window closes,
    /// like CrystalDiskInfo in the system tray. Without it, closing the window quits.
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        !UserDefaults.standard.bool(forKey: Prefs.showMenuBar)
    }
}
