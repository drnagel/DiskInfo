import SwiftUI

/// Two-column label/value grid with the drive's identity and usage counters,
/// laid out like CrystalDiskInfo's information panel.
struct InfoGrid: View {
    let disk: Disk
    let showSerial: Bool

    private var log: NvmeSmartLog? { disk.smart?.log }

    private var serialText: String {
        guard let serial = disk.serial, !serial.isEmpty else { return "----" }
        return showSerial ? serial : Format.maskSerial(serial)
    }

    private var connectionText: String {
        let location: String
        switch disk.internal {
        case .some(true): location = " " + String(localized: "(internal)")
        case .some(false): location = " " + String(localized: "(external)")
        case .none: location = ""
        }
        let link = Format.interconnect(disk.enclosure?.link ?? disk.interconnect) + location
        guard let model = disk.enclosure?.model else { return link }
        return "\(link) · \(model)"
    }

    private var rotationText: String {
        switch disk.solidState {
        case .some(true): return "---- (SSD)"
        case .some(false): return "HDD"
        case .none: return "----"
        }
    }

    var body: some View {
        Grid(alignment: .leading, horizontalSpacing: 10, verticalSpacing: 7) {
            GridRow {
                Field(label: "Firmware", value: disk.firmware ?? "----")
                Field(label: "Total Host Reads", value: Format.bytes(log?.bytesRead))
            }
            GridRow {
                Field(label: "Serial Number", value: serialText)
                Field(label: "Total Host Writes", value: Format.bytes(log?.bytesWritten))
            }
            GridRow {
                Field(label: "Interface", value: Format.interface(disk))
                Field(label: "Rotation Rate", value: rotationText)
            }
            GridRow {
                Field(label: "Connection", value: connectionText)
                Field(label: "Power On Count", value: log.map { String(localized: "\(Format.number($0.powerCycles)) count") } ?? "----")
            }
            GridRow {
                Field(label: "Drive", value: disk.bsdName.map { "/dev/\($0)" } ?? "----")
                Field(label: "Power On Hours", value: log.map { String(localized: "\(Format.number($0.powerOnHours)) hours") } ?? "----")
            }
            GridRow {
                Field(label: "Standard", value: disk.standard ?? "----")
                    .gridCellColumns(2)
            }
            GridRow {
                Field(label: "Features", value: disk.features.isEmpty ? "----" : disk.features.joined(separator: ", "))
                    .gridCellColumns(2)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct Field: View {
    let label: LocalizedStringKey
    let value: String

    var body: some View {
        HStack(spacing: 8) {
            Text(label)
                .foregroundStyle(.secondary)
                .frame(width: 118, alignment: .trailing)
            Text(value)
                .monospacedDigit()
                .lineLimit(1)
                .truncationMode(.middle)
                .textSelection(.enabled)
                .padding(.horizontal, 8)
                .padding(.vertical, 3)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(
                    RoundedRectangle(cornerRadius: 5)
                        .fill(Palette.field)
                )
                .overlay(
                    RoundedRectangle(cornerRadius: 5)
                        .strokeBorder(Palette.border)
                )
        }
        .font(.callout)
        .accessibilityElement(children: .combine)
    }
}
