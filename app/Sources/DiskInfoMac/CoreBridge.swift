import CDiskInfo
import Foundation

/// Thin wrapper around the Rust core's C interface.
enum CoreBridge {
    enum BridgeError: LocalizedError {
        case core(String)
        case decoding(Error)

        var errorDescription: String? {
            switch self {
            case .core(let message): return message
            case .decoding(let error): return "Could not read the core's response: \(error.localizedDescription)"
            }
        }
    }

    /// Scans all drives. Blocking (IOKit calls), so call it off the main thread.
    static func scan(includeVirtual: Bool, alarmTemperature: Int, lifeCaution: Int) throws -> [Disk] {
        guard let pointer = diskinfo_scan_json(
            includeVirtual,
            Int32(clamping: alarmTemperature),
            UInt8(clamping: lifeCaution)
        ) else {
            throw BridgeError.core("The disk scanner returned no data.")
        }
        defer { diskinfo_string_free(pointer) }

        let data = Data(bytes: pointer, count: strlen(pointer))
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        let envelope: ScanEnvelope
        do {
            envelope = try decoder.decode(ScanEnvelope.self, from: data)
        } catch {
            throw BridgeError.decoding(error)
        }
        if let message = envelope.error {
            throw BridgeError.core(message)
        }
        return envelope.disks ?? []
    }

    /// Scans all drives and returns the plain-text report (same as `diskinfo --no-color`).
    static func report(includeVirtual: Bool, alarmTemperature: Int, lifeCaution: Int, showSerial: Bool) -> String {
        guard let pointer = diskinfo_scan_report(
            includeVirtual,
            Int32(clamping: alarmTemperature),
            UInt8(clamping: lifeCaution),
            showSerial
        ) else {
            return "DiskInfoMac: the disk scanner returned no data.\n"
        }
        defer { diskinfo_string_free(pointer) }
        return String(cString: pointer)
    }

    static var coreVersion: String {
        String(cString: diskinfo_core_version())
    }
}
