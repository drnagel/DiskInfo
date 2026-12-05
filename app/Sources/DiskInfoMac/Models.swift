import Foundation

// Swift mirror of the JSON produced by the Rust core (diskinfo_core::Disk).
// Decoded with `.convertFromSnakeCase`; unknown fields are ignored, so the core can
// add data without breaking the app.

struct ScanEnvelope: Decodable {
    let schemaVersion: Int
    let coreVersion: String?
    let disks: [Disk]?
    let error: String?
}

enum HealthStatus: String, Decodable {
    case good, caution, bad, unknown

    var label: String {
        switch self {
        case .good: return "Good"
        case .caution: return "Caution"
        case .bad: return "Bad"
        case .unknown: return "Unknown"
        }
    }
}

struct Disk: Decodable, Identifiable, Equatable {
    let bsdName: String?
    let model: String
    let firmware: String?
    let serial: String?
    let vendor: String?
    let sizeBytes: UInt64?
    let interconnect: String
    let `internal`: Bool?
    let solidState: Bool?
    let `protocol`: String
    let features: [String]
    let standard: String?
    let smart: SmartData?
    let health: HealthReport
    let smartUnavailableReason: String?

    var id: String { bsdName ?? "\(model)-\(serial ?? "")" }

    static func == (lhs: Disk, rhs: Disk) -> Bool {
        lhs.id == rhs.id && lhs.health == rhs.health && lhs.smart?.log == rhs.smart?.log
    }
}

struct HealthReport: Decodable, Equatable {
    let status: HealthStatus
    let lifePercent: Int?
    let temperatureCelsius: Int?
    let temperatureStatus: HealthStatus
    let reasons: [String]
}

struct SmartData: Decodable {
    let kind: String
    let identify: NvmeIdentify?
    let log: NvmeSmartLog?
    let attributes: [SmartAttribute]
}

struct NvmeIdentify: Decodable {
    let pciVendorId: Int
    let serial: String
    let model: String
    let firmware: String
}

struct NvmeSmartLog: Decodable, Equatable {
    let criticalWarning: Int
    let compositeTemperatureKelvin: Int
    let availableSpare: Int
    let availableSpareThreshold: Int
    let percentageUsed: Int
    let dataUnitsRead: UInt64
    let dataUnitsWritten: UInt64
    let hostReadCommands: UInt64
    let hostWriteCommands: UInt64
    let powerCycles: UInt64
    let powerOnHours: UInt64
    let unsafeShutdowns: UInt64
    let mediaErrors: UInt64
    let errorLogEntries: UInt64
    let temperatureSensorsKelvin: [Int]

    /// One NVMe data unit is 1000 blocks of 512 bytes.
    var bytesRead: UInt64 { dataUnitsRead.multipliedReportingOverflow(by: 512_000).partialValue }
    var bytesWritten: UInt64 { dataUnitsWritten.multipliedReportingOverflow(by: 512_000).partialValue }
}

struct SmartAttribute: Decodable, Identifiable {
    let id: Int
    let name: String
    let raw: UInt64
    let display: String
    let status: HealthStatus

    var hexID: String { String(format: "%02X", id) }
}
