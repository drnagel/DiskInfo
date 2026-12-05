import CryptoKit
import Foundation

/// One reading of one drive.
struct HistorySample: Codable, Equatable {
    let date: Date
    let temperature: Int?
    /// Total host writes in bytes at that moment (for written-data history).
    let bytesWritten: UInt64?
}

/// Temperature and write history per drive, kept on this Mac only:
/// `~/Library/Application Support/DiskInfoMac/history.json`.
///
/// Drives are keyed by a SHA-256 of model + serial number, so the file never contains
/// serial numbers and a drive keeps its history when its BSD name changes.
@MainActor
final class HistoryStore: ObservableObject {
    /// Samples older than this are dropped.
    static let retention: TimeInterval = 30 * 24 * 3600
    /// Readings closer together than this are not stored twice.
    static let minimumInterval: TimeInterval = 60

    @Published private(set) var samples: [String: [HistorySample]] = [:]

    private let fileURL: URL
    private let writeQueue = DispatchQueue(label: "DiskInfoMac.history", qos: .utility)

    init(fileURL: URL? = nil) {
        if let fileURL {
            self.fileURL = fileURL
        } else {
            let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            self.fileURL = base.appendingPathComponent("DiskInfoMac", isDirectory: true)
                .appendingPathComponent("history.json")
        }
        load()
    }

    static func key(for disk: Disk) -> String {
        let identity = "\(disk.model)|\(disk.serial ?? disk.bsdName ?? "")"
        let digest = SHA256.hash(data: Data(identity.utf8))
        return digest.prefix(12).map { String(format: "%02x", $0) }.joined()
    }

    func samples(for disk: Disk, since: Date) -> [HistorySample] {
        (samples[Self.key(for: disk)] ?? []).filter { $0.date >= since }
    }

    /// Adds one sample per drive that reports a temperature or write counter.
    func record(_ disks: [Disk], at date: Date = Date()) {
        var changed = false
        for disk in disks {
            let temperature = disk.health.temperatureCelsius
            let written = disk.smart?.log?.bytesWritten
            guard temperature != nil || written != nil else { continue }
            let key = Self.key(for: disk)
            var list = samples[key] ?? []
            if let last = list.last, date.timeIntervalSince(last.date) < Self.minimumInterval {
                continue
            }
            list.append(HistorySample(date: date, temperature: temperature, bytesWritten: written))
            samples[key] = list
            changed = true
        }
        if changed {
            prune(now: date)
            save()
        }
    }

    func clear() {
        samples = [:]
        save()
    }

    private func prune(now: Date) {
        let cutoff = now.addingTimeInterval(-Self.retention)
        for (key, list) in samples {
            let kept = list.filter { $0.date >= cutoff }
            samples[key] = kept.isEmpty ? nil : kept
        }
    }

    private func load() {
        guard let data = try? Data(contentsOf: fileURL) else { return }
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        if let decoded = try? decoder.decode([String: [HistorySample]].self, from: data) {
            samples = decoded
            prune(now: Date())
        }
    }

    private func save() {
        let snapshot = samples
        let url = fileURL
        writeQueue.async {
            let encoder = JSONEncoder()
            encoder.dateEncodingStrategy = .iso8601
            guard let data = try? encoder.encode(snapshot) else { return }
            try? FileManager.default.createDirectory(
                at: url.deletingLastPathComponent(), withIntermediateDirectories: true
            )
            try? data.write(to: url, options: .atomic)
        }
    }
}
