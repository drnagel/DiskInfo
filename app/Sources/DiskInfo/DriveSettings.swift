import CryptoKit
import Foundation

extension Disk {
    /// Stable, anonymous identifier: SHA-256 of model + serial number (first 12 bytes, hex).
    /// Survives BSD name changes and never stores the serial number itself.
    var stableKey: String {
        let identity = "\(model)|\(serial ?? bsdName ?? "")"
        let digest = SHA256.hash(data: Data(identity.utf8))
        return digest.prefix(12).map { String(format: "%02x", $0) }.joined()
    }

    /// The same drive with its temperature verdict recomputed for another alarm temperature
    /// (overall health is not affected, as in CrystalDiskInfo).
    func applyingAlarm(_ alarm: Int) -> Disk {
        let temperatureStatus: HealthStatus
        if let celsius = health.temperatureCelsius {
            temperatureStatus = celsius >= alarm ? .bad : .good
        } else {
            temperatureStatus = .unknown
        }
        let newHealth = HealthReport(
            status: health.status,
            lifePercent: health.lifePercent,
            temperatureCelsius: health.temperatureCelsius,
            temperatureStatus: temperatureStatus,
            reasons: health.reasons
        )
        let newSmart = smart.map { smart in
            SmartData(
                kind: smart.kind,
                identify: smart.identify,
                log: smart.log,
                errorLog: smart.errorLog,
                attributes: smart.attributes.map { attribute in
                    // Row 02 is the composite temperature.
                    guard attribute.id == 0x02, health.temperatureCelsius != nil else { return attribute }
                    return SmartAttribute(
                        id: attribute.id,
                        name: attribute.name,
                        raw: attribute.raw,
                        display: attribute.display,
                        status: temperatureStatus
                    )
                }
            )
        }
        return Disk(
            bsdName: bsdName, model: model, firmware: firmware, serial: serial, vendor: vendor,
            sizeBytes: sizeBytes, interconnect: interconnect, enclosure: enclosure,
            internal: `internal`,
            solidState: solidState, protocol: `protocol`, features: features, standard: standard,
            smart: newSmart, health: newHealth, smartUnavailableReason: smartUnavailableReason
        )
    }
}

/// Per-drive settings, stored in UserDefaults under anonymous drive keys.
enum DriveSettings {
    private static let alarmKey = "driveAlarmTemperatures"

    /// Custom alarm temperature for this drive, or `nil` to use the global setting.
    static func alarm(for disk: Disk) -> Int? {
        let map = UserDefaults.standard.dictionary(forKey: alarmKey) as? [String: Int]
        return map?[disk.stableKey]
    }

    static func setAlarm(_ value: Int?, for disk: Disk) {
        var map = (UserDefaults.standard.dictionary(forKey: alarmKey) as? [String: Int]) ?? [:]
        map[disk.stableKey] = value
        UserDefaults.standard.set(map, forKey: alarmKey)
    }

    /// Alarm temperature that applies to this drive.
    static func effectiveAlarm(for disk: Disk) -> Int {
        alarm(for: disk) ?? UserDefaults.standard.integer(forKey: Prefs.alarmTemperature)
    }

    /// Applies custom alarm temperatures to freshly scanned drives.
    static func apply(to disks: [Disk]) -> [Disk] {
        disks.map { disk in
            if let alarm = alarm(for: disk) { return disk.applyingAlarm(alarm) }
            return disk
        }
    }
}
