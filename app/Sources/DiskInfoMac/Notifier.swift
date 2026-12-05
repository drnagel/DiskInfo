import Foundation
import UserNotifications

/// Posts a macOS notification when a drive gets worse between two scans:
/// its health status drops (Good → Caution → Bad) or its temperature reaches the alarm.
/// Improvements and drives that stay the same are not announced.
final class Notifier: NSObject, UNUserNotificationCenterDelegate {
    static let shared = Notifier()

    private var center: UNUserNotificationCenter { UNUserNotificationCenter.current() }

    func requestAuthorization() {
        center.delegate = self
        center.requestAuthorization(options: [.alert, .sound]) { _, _ in }
    }

    /// Severity used to detect a drop in health; `nil` for Unknown, which is never announced.
    private static func rank(_ status: HealthStatus) -> Int? {
        switch status {
        case .good: return 0
        case .caution: return 1
        case .bad: return 2
        case .unknown: return nil
        }
    }

    func notifyChanges(from old: [Disk], to new: [Disk]) {
        let previous = Dictionary(old.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
        for disk in new {
            guard let before = previous[disk.id] else { continue }
            let name = disk.bsdName.map { "\(disk.model) (\($0))" } ?? disk.model

            if let was = Self.rank(before.health.status),
               let now = Self.rank(disk.health.status),
               now > was {
                let reason = disk.health.reasons.first.map(CoreText.sentence)
                post(
                    id: "health-\(disk.id)",
                    title: "\(name): \(disk.health.status.label)",
                    body: reason ?? String(localized: "Health changed from \(before.health.status.label) to \(disk.health.status.label).")
                )
            }

            if disk.health.temperatureStatus == .bad, before.health.temperatureStatus != .bad {
                post(
                    id: "temperature-\(disk.id)",
                    title: String(localized: "\(name) is hot"),
                    body: String(localized: "Temperature is \(Format.temperature(disk.health.temperatureCelsius)), at or above the alarm temperature.")
                )
            }
        }
    }

    private func post(id: String, title: String, body: String) {
        let content = UNMutableNotificationContent()
        content.title = title
        content.body = body
        content.sound = .default
        // Reusing the identifier replaces an older notice for the same drive and topic.
        center.add(UNNotificationRequest(identifier: id, content: content, trigger: nil))
    }

    // Show banners even while DiskInfoMac is the active app.
    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification,
        withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void
    ) {
        completionHandler([.banner, .sound])
    }
}
