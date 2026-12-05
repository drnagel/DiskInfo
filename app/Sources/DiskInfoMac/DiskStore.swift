import AppKit
import Foundation
import SwiftUI

/// User preferences, stored in UserDefaults.
enum Prefs {
    static let showSerial = "showSerialNumbers"
    static let includeVirtual = "includeVirtualDevices"
    static let alarmTemperature = "alarmTemperature"
    static let lifeCaution = "lifeCautionPercent"
    static let refreshMinutes = "autoRefreshMinutes"
    static let showMenuBar = "showMenuBarItem"
    static let notifications = "notifyOnChanges"
    static let appearance = "appearance"
    static let detailPane = "detailPane"
    static let checkUpdates = "checkForUpdates"

    static func registerDefaults() {
        UserDefaults.standard.register(defaults: [
            showSerial: false,
            includeVirtual: false,
            alarmTemperature: 60, // CrystalDiskInfo SSD default
            lifeCaution: 10, // CrystalDiskInfo default
            refreshMinutes: 10, // CrystalDiskInfo default
            showMenuBar: true,
            notifications: true,
            appearance: Appearance.system.rawValue,
            checkUpdates: true,
        ])
    }
}

/// Window appearance. "System" follows macOS light/dark mode.
enum Appearance: String, CaseIterable, Identifiable {
    case system, light, dark

    var id: String { rawValue }

    var label: String {
        switch self {
        case .system: return String(localized: "System")
        case .light: return String(localized: "Light")
        case .dark: return String(localized: "Dark")
        }
    }

    /// Applies the stored preference to the whole app (windows, menus, Settings).
    @MainActor
    static func applyStored() {
        let value = UserDefaults.standard.string(forKey: Prefs.appearance) ?? Appearance.system.rawValue
        switch Appearance(rawValue: value) ?? .system {
        case .system: NSApp.appearance = nil
        case .light: NSApp.appearance = NSAppearance(named: .aqua)
        case .dark: NSApp.appearance = NSAppearance(named: .darkAqua)
        }
    }
}

/// Holds the scanned drives and refreshes them periodically.
@MainActor
final class DiskStore: ObservableObject {
    @Published private(set) var disks: [Disk] = []
    @Published var selectedID: Disk.ID?
    @Published private(set) var errorMessage: String?
    @Published private(set) var isScanning = false
    @Published private(set) var lastUpdated: Date?
    /// Short confirmation shown in the toolbar, e.g. "Report copied".
    @Published private(set) var notice: String?
    /// Newer version found on GitHub, if any.
    @Published private(set) var availableUpdate: String?
    /// Temperature history, recorded on every successful refresh.
    let history = HistoryStore()

    private var timer: Timer?
    private var noticeTask: Task<Void, Never>?

    var selectedDisk: Disk? {
        disks.first { $0.id == selectedID } ?? disks.first
    }

    /// Worst state across all drives, counting health and temperature.
    var overallStatus: HealthStatus {
        let states = disks.flatMap { [$0.health.status, $0.health.temperatureStatus] }
        if states.contains(.bad) { return .bad }
        if states.contains(.caution) { return .caution }
        if states.contains(.good) { return .good }
        return .unknown
    }

    /// Highest reported temperature, for the menu bar.
    var hottestTemperature: Int? {
        disks.compactMap(\.health.temperatureCelsius).max()
    }

    init() {
        Prefs.registerDefaults()
        if UserDefaults.standard.bool(forKey: Prefs.notifications) {
            Notifier.shared.requestAuthorization()
        }
        refresh()
        rescheduleTimer()
        checkForUpdates()
    }

    /// Background check a few seconds after launch; never blocks the window.
    func checkForUpdates() {
        guard UserDefaults.standard.bool(forKey: Prefs.checkUpdates) else {
            availableUpdate = nil
            return
        }
        Task { @MainActor in
            try? await Task.sleep(nanoseconds: 5_000_000_000)
            self.availableUpdate = await UpdateChecker.check()
        }
    }

    private struct ScanSettings {
        let includeVirtual: Bool
        let alarm: Int
        let life: Int
        let showSerial: Bool
    }

    private var settings: ScanSettings {
        let d = UserDefaults.standard
        return ScanSettings(
            includeVirtual: d.bool(forKey: Prefs.includeVirtual),
            alarm: d.integer(forKey: Prefs.alarmTemperature),
            life: d.integer(forKey: Prefs.lifeCaution),
            showSerial: d.bool(forKey: Prefs.showSerial)
        )
    }

    func refresh() {
        guard !isScanning else { return }
        isScanning = true
        let s = settings
        Task.detached(priority: .userInitiated) {
            let result = Result {
                try CoreBridge.scan(includeVirtual: s.includeVirtual, alarmTemperature: s.alarm, lifeCaution: s.life)
            }
            await MainActor.run {
                self.apply(result)
            }
        }
    }

    private func apply(_ result: Result<[Disk], Error>) {
        isScanning = false
        lastUpdated = Date()
        switch result {
        case .success(let scanned):
            errorMessage = nil
            let newDisks = DriveSettings.apply(to: scanned)
            if UserDefaults.standard.bool(forKey: Prefs.notifications), !disks.isEmpty {
                Notifier.shared.notifyChanges(from: disks, to: newDisks)
            }
            disks = newDisks
            history.record(newDisks)
            if selectedID == nil || !newDisks.contains(where: { $0.id == selectedID }) {
                selectedID = newDisks.first?.id
            }
        case .failure(let error):
            errorMessage = error.localizedDescription
        }
    }

    /// Copies the full text report of all drives to the clipboard.
    func copyReport() {
        let s = settings
        Task.detached(priority: .userInitiated) {
            let text = CoreBridge.report(
                includeVirtual: s.includeVirtual,
                alarmTemperature: s.alarm,
                lifeCaution: s.life,
                showSerial: s.showSerial
            )
            await MainActor.run {
                let pasteboard = NSPasteboard.general
                pasteboard.clearContents()
                pasteboard.setString(text, forType: .string)
                self.show(notice: String(localized: "Report copied"))
            }
        }
    }

    private func show(notice text: String) {
        notice = text
        noticeTask?.cancel()
        noticeTask = Task { @MainActor in
            try? await Task.sleep(nanoseconds: 2_500_000_000)
            if !Task.isCancelled { self.notice = nil }
        }
    }

    func rescheduleTimer() {
        timer?.invalidate()
        let minutes = UserDefaults.standard.integer(forKey: Prefs.refreshMinutes)
        guard minutes > 0 else { return }
        timer = Timer.scheduledTimer(withTimeInterval: TimeInterval(minutes * 60), repeats: true) { [weak self] _ in
            Task { @MainActor in self?.refresh() }
        }
    }

    func selectNext(_ offset: Int) {
        guard !disks.isEmpty else { return }
        let index = disks.firstIndex { $0.id == selectedDisk?.id } ?? 0
        let next = (index + offset + disks.count) % disks.count
        selectedID = disks[next].id
    }
}
