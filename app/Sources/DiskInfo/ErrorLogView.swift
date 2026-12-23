import SwiftUI

/// The drive's own list of recent errors (NVMe Error Information log), newest first.
/// Informational: it does not change the health status.
struct ErrorLogView: View {
    let disk: Disk

    var body: some View {
        Group {
            if let errorLog = disk.smart?.errorLog {
                if errorLog.entries.isEmpty {
                    message(
                        symbol: "checkmark.circle",
                        title: "No errors in the log",
                        detail: emptyDetail(total: disk.smart?.log?.errorLogEntries ?? 0)
                    )
                } else {
                    table(errorLog.entries)
                }
            } else {
                message(
                    symbol: "list.bullet.rectangle",
                    title: "No error log",
                    detail: String(localized: "This drive does not give its error log to macOS. This is normal for Apple's internal SSDs.")
                )
            }
        }
        .frame(minHeight: 180)
    }

    private func table(_ entries: [NvmeErrorEntry]) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Table(entries) {
                TableColumn("") { entry in
                    Circle()
                        .fill(entry.isMediaError ? HealthStatus.caution.fill : HealthStatus.unknown.fill)
                        .frame(width: 10, height: 10)
                        .help(kind(of: entry))
                        .accessibilityLabel(kind(of: entry))
                }
                .width(22)
                TableColumn("No.") { entry in
                    Text(verbatim: "\(entry.errorCount)").monospacedDigit()
                }
                .width(min: 40, ideal: 60)
                TableColumn("Error") { entry in
                    Text(CoreText.translate(entry.description))
                        .textSelection(.enabled)
                }
                .width(min: 200, ideal: 290)
                TableColumn("Command") { entry in
                    Text(entry.queueId == 0 ? "Management" : "Read / write")
                }
                .width(min: 90, ideal: 110)
                TableColumn("Status") { entry in
                    Text(entry.statusText).monospacedDigit()
                }
                .width(56)
                TableColumn("Block (LBA)") { entry in
                    Text(verbatim: entry.lba.map { String($0) } ?? "")
                        .monospacedDigit()
                        .textSelection(.enabled)
                }
                .width(min: 80, ideal: 110)
            }
            .clipShape(RoundedRectangle(cornerRadius: 8))
            .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(Palette.border))

            Text("Newest first; drives do not record dates. Gray entries are commands the drive refused, usually harmless. Yellow ones mean it could not store or return data correctly.")
                .font(.caption)
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    private func kind(of entry: NvmeErrorEntry) -> String {
        entry.isMediaError
            ? String(localized: "Data error")
            : String(localized: "Command refused or interrupted")
    }

    private func emptyDetail(total: UInt64) -> String {
        total == 0
            ? String(localized: "The drive has not logged any errors.")
            : String(localized: "The drive counted \(Int(clamping: total)) errors over its life, but no longer keeps their details.")
    }

    private func message(symbol: String, title: LocalizedStringKey, detail: String) -> some View {
        VStack(spacing: 8) {
            Image(systemName: symbol)
                .font(.system(size: 34))
                .foregroundStyle(.secondary)
            Text(title)
                .font(.headline)
            Text(detail)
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
