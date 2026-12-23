import AppKit
import SwiftUI

/// Status colors in the spirit of CrystalDiskInfo: one strong color per state.
extension HealthStatus {
    var fill: Color {
        switch self {
        case .good: return Color(red: 0.18, green: 0.62, blue: 0.36)
        case .caution: return Color(red: 0.93, green: 0.70, blue: 0.05)
        case .bad: return Color(red: 0.85, green: 0.23, blue: 0.23)
        case .unknown: return Color(nsColor: .systemGray)
        }
    }

    /// Text color with enough contrast on `fill`.
    var onFill: Color {
        switch self {
        case .caution: return Color(red: 0.25, green: 0.18, blue: 0.0)
        default: return .white
        }
    }

    var symbol: String {
        switch self {
        case .good: return "checkmark.circle.fill"
        case .caution: return "exclamationmark.triangle.fill"
        case .bad: return "xmark.octagon.fill"
        case .unknown: return "questionmark.circle.fill"
        }
    }
}

enum Format {
    private static let byteFormatter: ByteCountFormatter = {
        let f = ByteCountFormatter()
        f.countStyle = .decimal
        f.allowedUnits = [.useGB, .useTB, .usePB]
        f.includesActualByteCount = false
        return f
    }()

    private static let numberFormatter: NumberFormatter = {
        let f = NumberFormatter()
        f.numberStyle = .decimal
        return f
    }()

    static func bytes(_ value: UInt64?) -> String {
        guard let value else { return "----" }
        return byteFormatter.string(fromByteCount: Int64(clamping: value))
    }

    static func number(_ value: UInt64) -> String {
        numberFormatter.string(from: NSNumber(value: value)) ?? String(value)
    }

    /// Short duration such as "0 s", "1 min 35 s" or "2 h 05 min".
    static func duration(seconds: UInt64) -> String {
        let h = seconds / 3600, m = (seconds % 3600) / 60, s = seconds % 60
        if h > 0 { return "\(h) h " + String(format: "%02d", m) + " min" }
        if m > 0 { return "\(m) min \(s) s" }
        return "\(s) s"
    }

    static func temperature(_ celsius: Int?) -> String {
        celsius.map { "\($0) °C" } ?? "-- °C"
    }

    static func maskSerial(_ serial: String) -> String {
        guard serial.count > 2 else { return String(repeating: "*", count: serial.count) }
        return String(serial.prefix(2)) + String(repeating: "*", count: serial.count - 2)
    }

    static func interconnect(_ raw: String) -> String {
        switch raw {
        case "apple_fabric": return "Apple Fabric"
        case "pci_express": return "PCI Express"
        case "sata": return "SATA"
        case "usb": return "USB"
        case "usb4": return "USB4"
        case "thunderbolt": return "Thunderbolt"
        case "virtual": return String(localized: "Virtual")
        default: return String(localized: "Other")
        }
    }

    static func interface(_ disk: Disk) -> String {
        switch disk.protocol {
        case "nvme": return "NVM Express"
        case "ata": return "ATA"
        default: return "----"
        }
    }

    static func healthText(_ report: HealthReport) -> String {
        if report.status != .unknown, let life = report.lifePercent {
            return "\(report.status.label) (\(life) %)"
        }
        return report.status.label
    }
}

/// Window and field colors. Light mode uses a soft gray window with white, clearly outlined
/// fields, like CrystalDiskInfo's default theme, instead of macOS's near-white background.
/// Dark mode keeps the standard macOS colors.
enum Palette {
    static let window = dynamic(light: 0xE4E6EA, dark: nil, darkFallback: .windowBackgroundColor)
    static let field = dynamic(light: 0xFFFFFF, dark: nil, darkFallback: .controlBackgroundColor)
    static let border = dynamic(light: 0xA9B0BA, dark: nil, darkFallback: .separatorColor)

    private static func dynamic(light: UInt32, dark: UInt32?, darkFallback: NSColor) -> Color {
        Color(nsColor: NSColor(name: nil) { appearance in
            let isDark = appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
            if isDark {
                return dark.map(rgb) ?? darkFallback
            }
            return rgb(light)
        })
    }

    private static func rgb(_ hex: UInt32) -> NSColor {
        NSColor(
            srgbRed: CGFloat((hex >> 16) & 0xFF) / 255,
            green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255,
            alpha: 1
        )
    }
}
