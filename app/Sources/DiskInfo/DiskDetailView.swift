import SwiftUI

/// Everything about one drive: title, health and temperature tiles, the
/// information grid and the S.M.A.R.T. table.
struct DiskDetailView: View {
    let disk: Disk
    @AppStorage(Prefs.showSerial) private var showSerial = false
    @AppStorage(Prefs.detailPane) private var pane = DetailPane.smart.rawValue

    var body: some View {
        VStack(spacing: 14) {
            Text("\(disk.model)  \(Format.bytes(disk.sizeBytes))")
                .font(.title2.weight(.semibold))
                .textSelection(.enabled)
                .frame(maxWidth: .infinity)

            HStack(alignment: .top, spacing: 16) {
                VStack(spacing: 12) {
                    StatusTile(
                        title: "Health Status",
                        value: disk.health.status.label,
                        detail: disk.health.status == .unknown ? nil : disk.health.lifePercent.map { "\($0) %" },
                        status: disk.health.status
                    )
                    StatusTile(
                        title: "Temperature",
                        value: Format.temperature(disk.health.temperatureCelsius),
                        detail: DriveSettings.alarm(for: disk).map { String(localized: "Alarm \($0) °C") },
                        status: disk.health.temperatureStatus
                    )
                }
                .frame(width: 150)

                InfoGrid(disk: disk, showSerial: showSerial)
            }

            if !disk.health.reasons.isEmpty {
                ReasonsView(status: disk.health.status, reasons: disk.health.reasons)
            }

            Picker("View", selection: $pane) {
                ForEach(DetailPane.allCases) { Text($0.label).tag($0.rawValue) }
            }
            .pickerStyle(.segmented)
            .labelsHidden()
            .frame(maxWidth: 580)

            if pane == DetailPane.temperature.rawValue {
                TemperatureHistoryView(disk: disk)
            } else if pane == DetailPane.written.rawValue {
                WrittenHistoryView(disk: disk)
            } else if pane == DetailPane.thermal.rawValue {
                ThermalView(disk: disk)
            } else if pane == DetailPane.errors.rawValue, disk.smart != nil {
                ErrorLogView(disk: disk)
            } else if let smart = disk.smart, !smart.attributes.isEmpty {
                SmartTableView(attributes: smart.attributes)
            } else {
                UnavailableView(reason: disk.smartUnavailableReason)
            }
        }
        .padding(16)
    }
}

/// Bottom half of the detail view.
enum DetailPane: String, CaseIterable, Identifiable {
    case smart, temperature, written, thermal, errors
    var id: String { rawValue }
    var label: LocalizedStringKey {
        switch self {
        case .smart: return "S.M.A.R.T."
        case .temperature: return "Temperature"
        case .written: return "Data Written"
        case .thermal: return "Thermal"
        case .errors: return "Errors"
        }
    }
}

/// Large colored tile, like CrystalDiskInfo's "Health Status" and "Temperature" boxes.
struct StatusTile: View {
    let title: LocalizedStringKey
    let value: String
    let detail: String?
    let status: HealthStatus

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title)
                .font(.caption)
                .foregroundStyle(.secondary)
            VStack(spacing: 2) {
                Text(value)
                    .font(.title.weight(.semibold).monospacedDigit())
                if let detail {
                    Text(detail)
                        .font(.title3.monospacedDigit())
                }
            }
            .foregroundStyle(status.onFill)
            .frame(maxWidth: .infinity, minHeight: 74)
            .background(RoundedRectangle(cornerRadius: 8).fill(status.fill))
        }
        .accessibilityElement(children: .combine)
    }
}

private struct ReasonsView: View {
    let status: HealthStatus
    let reasons: [String]

    var body: some View {
        HStack(alignment: .top, spacing: 8) {
            Image(systemName: status.symbol)
                .foregroundStyle(status.fill)
            VStack(alignment: .leading, spacing: 2) {
                ForEach(reasons, id: \.self) { reason in
                    Text(CoreText.sentence(reason))
                }
            }
            .font(.callout)
            Spacer(minLength: 0)
        }
        .padding(10)
        .background(RoundedRectangle(cornerRadius: 8).fill(status.fill.opacity(0.12)))
    }
}

private struct UnavailableView: View {
    let reason: String?

    var body: some View {
        VStack(spacing: 8) {
            Image(systemName: "externaldrive.badge.questionmark")
                .font(.system(size: 34))
                .foregroundStyle(.secondary)
            Text("No S.M.A.R.T. data")
                .font(.headline)
            Text(reason.map(CoreText.sentence) ?? String(localized: "This drive does not report health data to macOS."))
                .font(.callout)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 460)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .padding()
        .background(RoundedRectangle(cornerRadius: 8).fill(Palette.field))
        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(Palette.border))
    }
}
