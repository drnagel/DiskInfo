import AppKit
import SwiftUI

/// Menu bar label: a dot in the worst status color and the highest temperature.
struct MenuBarLabel: View {
    @ObservedObject var store: DiskStore

    var body: some View {
        HStack(spacing: 4) {
            Image(nsImage: StatusDot.image(for: store.overallStatus, diameter: 9))
            Text(store.hottestTemperature.map { "\($0)°" } ?? "--°")
                .monospacedDigit()
        }
        .accessibilityLabel("DiskInfoMac, \(store.overallStatus.label)")
    }
}

/// Menu shown when the menu bar item is clicked.
struct MenuBarMenu: View {
    @ObservedObject var store: DiskStore
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        if store.disks.isEmpty {
            Text(store.isScanning ? LocalizedStringKey("Reading drives…") : LocalizedStringKey("No drives"))
        }
        ForEach(store.disks) { disk in
            Button {
                store.selectedID = disk.id
                showMainWindow()
            } label: {
                Image(nsImage: StatusDot.image(for: disk.health.status, diameter: 9))
                Text(menuTitle(for: disk))
            }
        }
        Divider()
        if let version = store.availableUpdate {
            Link("Version \(version) available…", destination: UpdateChecker.releasesPage)
            Divider()
        }
        Button("Open DiskInfoMac") { showMainWindow() }
        Button("Refresh") { store.refresh() }
        Button("Copy Report") { store.copyReport() }
        Divider()
        Button("Settings…") {
            NSApp.activate(ignoringOtherApps: true)
            NSApp.sendAction(Selector(("showSettingsWindow:")), to: nil, from: nil)
        }
        Button("Quit DiskInfoMac") { NSApp.terminate(nil) }
    }

    private func menuTitle(for disk: Disk) -> String {
        let name = disk.bsdName ?? disk.model
        return "\(name)  \(Format.healthText(disk.health))  \(Format.temperature(disk.health.temperatureCelsius))"
    }

    private func showMainWindow() {
        NSApp.setActivationPolicy(.regular)
        openWindow(id: "main")
        NSApp.activate(ignoringOtherApps: true)
    }
}

/// Colored circles for places where SwiftUI shapes can't be used (menus, the menu bar).
enum StatusDot {
    private static var cache: [String: NSImage] = [:]

    static func image(for status: HealthStatus, diameter: CGFloat) -> NSImage {
        let key = "\(status.rawValue)-\(diameter)"
        if let cached = cache[key] { return cached }
        let size = NSSize(width: diameter, height: diameter)
        let image = NSImage(size: size, flipped: false) { rect in
            NSColor(status.fill).setFill()
            NSBezierPath(ovalIn: rect.insetBy(dx: 0.5, dy: 0.5)).fill()
            return true
        }
        image.isTemplate = false
        cache[key] = image
        return image
    }
}
