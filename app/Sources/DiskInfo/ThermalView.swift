import SwiftUI

/// Every temperature-related value the drive reports: all sensors, the manufacturer's own
/// temperature limits, time spent above them and thermal throttling.
struct ThermalView: View {
    let disk: Disk

    private var log: NvmeSmartLog? { disk.smart?.log }
    private var identify: NvmeIdentify? { disk.smart?.identify }

    var body: some View {
        Group {
            if let log {
                ScrollView {
                    Grid(alignment: .leading, horizontalSpacing: 18, verticalSpacing: 9) {
                        section("Sensors")
                        row("Composite", Format.temperature(disk.health.temperatureCelsius))
                        ForEach(log.sensorTemperatures, id: \.number) { sensor in
                            row("Sensor \(sensor.number)", "\(sensor.celsius) °C")
                        }
                        if log.sensorTemperatures.isEmpty {
                            row("Other sensors", String(localized: "Not reported"))
                        }

                        section("Drive temperature limits")
                        row("Warning", limit(identify?.warningTemperatureCelsius))
                        row("Critical", limit(identify?.criticalTemperatureCelsius))
                        row("Time above warning", minutes(log.warningTemperatureMinutes))
                        row("Time above critical", minutes(log.criticalTemperatureMinutes))

                        section("Thermal throttling")
                        row("Level 1 (light)", throttle(log.thermalThrottleLightCount, log.thermalThrottleLightSeconds))
                        row("Level 2 (heavy)", throttle(log.thermalThrottleHeavyCount, log.thermalThrottleHeavySeconds))
                    }
                    .padding(4)
                    .frame(maxWidth: .infinity, alignment: .leading)

                    Text("Limits are set by the manufacturer. Throttling means the drive slowed itself down to cool off.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.top, 6)
                }
            } else {
                Text("This drive does not report thermal data.")
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .padding(12)
        .frame(minHeight: 180)
        .background(RoundedRectangle(cornerRadius: 8).fill(Palette.field))
        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(Palette.border))
    }

    private func section(_ title: LocalizedStringKey) -> some View {
        GridRow {
            Text(title)
                .font(.headline)
                .padding(.top, 4)
                .gridCellColumns(2)
        }
    }

    private func row(_ label: LocalizedStringKey, _ value: String) -> some View {
        GridRow {
            Text(label)
                .foregroundStyle(.secondary)
                .frame(minWidth: 160, alignment: .leading)
            Text(value)
                .monospacedDigit()
                .textSelection(.enabled)
        }
    }

    private func limit(_ celsius: Int?) -> String {
        celsius.map { "\($0) °C" } ?? String(localized: "Not reported")
    }

    private func minutes(_ value: UInt64?) -> String {
        guard let value else { return "----" }
        return Format.duration(seconds: value * 60)
    }

    private func throttle(_ count: UInt64?, _ seconds: UInt64?) -> String {
        guard let count, let seconds else { return "----" }
        return String(localized: "\(Int(count)) times, \(Format.duration(seconds: seconds)) in total")
    }
}
