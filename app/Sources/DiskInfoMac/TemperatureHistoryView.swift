import Charts
import SwiftUI

/// Time span shown by the history graphs.
enum HistoryRange: String, CaseIterable, Identifiable {
    case day = "24 hours", week = "7 days", month = "30 days"
    var id: String { rawValue }
    var label: String { Bundle.main.localizedString(forKey: rawValue, value: rawValue, table: nil) }
    var seconds: TimeInterval {
        switch self {
        case .day: return 24 * 3600
        case .week: return 7 * 24 * 3600
        case .month: return 30 * 24 * 3600
        }
    }
}

/// Temperature over time for one drive, with the alarm temperature as a dashed line.
struct TemperatureHistoryView: View {
    let disk: Disk
    @EnvironmentObject private var history: HistoryStore
    @AppStorage(Prefs.alarmTemperature) private var globalAlarm = 60

    /// Per-drive alarm if set in Settings, otherwise the global one.
    private var alarmTemperature: Int { DriveSettings.alarm(for: disk) ?? globalAlarm }
    @AppStorage("historyRange") private var range: HistoryRange = .day

    private var points: [(date: Date, celsius: Int)] {
        history.samples(for: disk, since: Date().addingTimeInterval(-range.seconds))
            .compactMap { sample in sample.temperature.map { (sample.date, $0) } }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Picker("Range", selection: $range) {
                    ForEach(HistoryRange.allCases) { Text($0.label).tag($0) }
                }
                .pickerStyle(.segmented)
                .labelsHidden()
                .frame(maxWidth: 300)
                Spacer()
                if let stats = statistics {
                    Text("Min \(stats.min) °C   Avg \(stats.avg) °C   Max \(stats.max) °C")
                        .font(.callout.monospacedDigit())
                        .foregroundStyle(.secondary)
                }
            }

            if points.count < 2 {
                VStack(spacing: 6) {
                    Image(systemName: "chart.xyaxis.line")
                        .font(.system(size: 30))
                        .foregroundStyle(.secondary)
                    Text("Collecting temperature history")
                        .font(.headline)
                    Text("DiskInfoMac records a reading every time it refreshes. Keep it running (the menu bar item does this) to build up the graph.")
                        .font(.callout)
                        .foregroundStyle(.secondary)
                        .multilineTextAlignment(.center)
                        .frame(maxWidth: 420)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                Chart {
                    ForEach(points, id: \.date) { point in
                        LineMark(x: .value("Time", point.date), y: .value("°C", point.celsius))
                            .foregroundStyle(HealthStatus.good.fill)
                            .interpolationMethod(.monotone)
                        AreaMark(
                            x: .value("Time", point.date),
                            yStart: .value("Base", yDomain.lowerBound),
                            yEnd: .value("°C", point.celsius)
                        )
                            .foregroundStyle(HealthStatus.good.fill.opacity(0.12))
                            .interpolationMethod(.monotone)
                    }
                    RuleMark(y: .value("Alarm", alarmTemperature))
                        .foregroundStyle(HealthStatus.bad.fill)
                        .lineStyle(StrokeStyle(lineWidth: 1.5, dash: [5, 4]))
                        .annotation(position: .top, alignment: .leading) {
                            Text("Alarm \(alarmTemperature) °C")
                                .font(.caption)
                                .foregroundStyle(HealthStatus.bad.fill)
                        }
                }
                .chartYScale(domain: yDomain)
                .chartYAxisLabel("°C")
                .chartPlotStyle { $0.clipped() }
            }
        }
        .padding(12)
        .frame(minHeight: 180)
        .background(RoundedRectangle(cornerRadius: 8).fill(Palette.field))
        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(Palette.border))
    }

    private var statistics: (min: Int, avg: Int, max: Int)? {
        let values = points.map(\.celsius)
        guard let lo = values.min(), let hi = values.max() else { return nil }
        let avg = Int((Double(values.reduce(0, +)) / Double(values.count)).rounded())
        return (lo, avg, hi)
    }

    private var yDomain: ClosedRange<Int> {
        let values = points.map(\.celsius) + [alarmTemperature]
        let lo = (values.min() ?? 20) - 5
        let hi = (values.max() ?? 70) + 5
        return max(0, lo)...hi
    }
}
