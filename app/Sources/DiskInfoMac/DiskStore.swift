import Foundation
import SwiftUI

/// User preferences, stored in UserDefaults.
enum Prefs {
    static let showSerial = "showSerialNumbers"
    static let includeVirtual = "includeVirtualDevices"
    static let alarmTemperature = "alarmTemperature"
    static let lifeCaution = "lifeCautionPercent"
    static let refreshMinutes = "autoRefreshMinutes"

    static func registerDefaults() {
        UserDefaults.standard.register(defaults: [
            showSerial: false,
            includeVirtual: false,
            alarmTemperature: 60, // CrystalDiskInfo SSD default
            lifeCaution: 10, // CrystalDiskInfo default
            refreshMinutes: 10, // CrystalDiskInfo default
        ])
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

    private var timer: Timer?

    var selectedDisk: Disk? {
        disks.first { $0.id == selectedID } ?? disks.first
    }

    init() {
        Prefs.registerDefaults()
        refresh()
        rescheduleTimer()
    }

    func refresh() {
        guard !isScanning else { return }
        isScanning = true
        let defaults = UserDefaults.standard
        let includeVirtual = defaults.bool(forKey: Prefs.includeVirtual)
        let alarm = defaults.integer(forKey: Prefs.alarmTemperature)
        let life = defaults.integer(forKey: Prefs.lifeCaution)

        Task.detached(priority: .userInitiated) {
            let result = Result {
                try CoreBridge.scan(includeVirtual: includeVirtual, alarmTemperature: alarm, lifeCaution: life)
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
        case .success(let disks):
            errorMessage = nil
            self.disks = disks
            if selectedID == nil || !disks.contains(where: { $0.id == selectedID }) {
                selectedID = disks.first?.id
            }
        case .failure(let error):
            errorMessage = error.localizedDescription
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
