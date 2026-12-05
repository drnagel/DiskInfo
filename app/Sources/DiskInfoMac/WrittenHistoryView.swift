import Charts
import SwiftUI

/// Data written to one drive per hour (24-hour range) or per day (7 and 30 days),
/// computed from the drive's total host writes counter recorded on each refresh.
struct WrittenHistoryView: View {
    let disk: Disk
    @EnvironmentObject private var history: HistoryStore
    @AppStorage("historyRange") private var range: HistoryRange = .day

    private struct Bucket: Identifiable {
        let start: Date
        let bytes: UInt64
        var id: Date { start }
    }

    private var unit: Calendar.Component { range == .day ? .hour : .day }

    /// Start of the first bucket shown (so no bar is cut at the left edge).
    private var since: Date {
        let raw = Date().addingTimeInterval(-range.seconds)
        let start = Calendar.current.dateInterval(of: unit, for: raw)?.start ?? raw
        return Calendar.current.date(byAdding: unit, value: 1, to: start) ?? raw
    }

    private var domainEnd: Date {
        let start = Calendar.current.dateInterval(of: unit, for: Date())?.start ?? Date()
        return Calendar.current.date(byAdding: unit, value: 1, to: start) ?? Date()
    }

    /// Each increase of the counter between two samples is credited to the bucket of the
    /// later sample. Decreases (a counter reset or another drive) are ignored.
    private var buckets: [Bucket] {
        let since = self.since
        let samples = history.samples(for: disk, since: since.addingTimeInterval(-3600))
            .filter { $0.bytesWritten != nil }
        let calendar = Calendar.current
        var totals: [Date: UInt64] = [:]
        for (previous, current) in zip(samples, samples.dropFirst()) {
            guard current.date >= since,
                  let before = previous.bytesWritten, let after = current.bytesWritten,
                  after >= before else { continue }
            let start = calendar.dateInterval(of: unit, for: current.date)?.start ?? current.date
            totals[start, default: 0] += after - before
        }
        return totals.map { Bucket(start: $0.key, bytes: $0.value) }.sorted { $0.start < $1.start }
    }

    var body: some View {
        let buckets = self.buckets
        let total = buckets.reduce(UInt64(0)) { $0 + $1.bytes }
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Picker("Range", selection: $range) {
                    ForEach(HistoryRange.allCases) { Text($0.rawValue).tag($0) }
                }
                .pickerStyle(.segmented)
                .labelsHidden()
                .frame(maxWidth: 300)
                Spacer()
                if !buckets.isEmpty {
                    Text("Written in \(range.rawValue): \(Format.bytes(total))")
                        .font(.callout.monospacedDigit())
                        .foregroundStyle(.secondary)
                }
            }

            if buckets.isEmpty {
                VStack(spacing: 6) {
                    Image(systemName: "chart.bar.xaxis")
                        .font(.system(size: 30))
                        .foregroundStyle(.secondary)
                    Text("Collecting write history")
                        .font(.headline)
                    Text("DiskInfoMac compares the drive's total writes between refreshes. Bars appear after the second reading.")
                        .font(.callout)
                        .foregroundStyle(.secondary)
                        .multilineTextAlignment(.center)
                        .frame(maxWidth: 420)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                Chart(buckets) { bucket in
                    BarMark(
                        x: .value("Time", bucket.start, unit: unit),
                        y: .value("GB", Double(bucket.bytes) / 1e9)
                    )
                    .foregroundStyle(Color.accentColor.gradient)
                }
                .chartYAxisLabel("GB")
                .chartXScale(domain: since...domainEnd)
                .chartPlotStyle { $0.clipped() }
            }
        }
        .padding(12)
        .frame(minHeight: 180)
        .background(RoundedRectangle(cornerRadius: 8).fill(Palette.field))
        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(Palette.border))
    }
}
