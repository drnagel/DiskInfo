import SwiftUI

/// Row of drive buttons along the top, like CrystalDiskInfo's disk tabs:
/// status color, status word, temperature and BSD name for every drive.
struct DriveTabBar: View {
    let disks: [Disk]
    @Binding var selection: Disk.ID?

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(disks) { disk in
                    DriveTab(disk: disk, isSelected: disk.id == (selection ?? disks.first?.id)) {
                        selection = disk.id
                    }
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 10)
        }
    }
}

private struct DriveTab: View {
    let disk: Disk
    let isSelected: Bool
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            VStack(alignment: .leading, spacing: 2) {
                HStack(spacing: 6) {
                    Circle()
                        .fill(disk.health.status.fill)
                        .frame(width: 10, height: 10)
                    Text(disk.health.status.label)
                        .font(.callout.weight(.medium))
                }
                Text(Format.temperature(disk.health.temperatureCelsius))
                    .font(.title3.weight(.semibold).monospacedDigit())
                    .foregroundStyle(disk.health.temperatureStatus == .bad ? HealthStatus.bad.fill : .primary)
                Text(disk.bsdName ?? "—")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            .frame(minWidth: 96, alignment: .leading)
            .padding(.horizontal, 10)
            .padding(.vertical, 7)
            .background(
                RoundedRectangle(cornerRadius: 8)
                    .fill(isSelected ? disk.health.status.fill.opacity(0.16) : Color.clear)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 8)
                    .strokeBorder(
                        isSelected ? disk.health.status.fill : Color(nsColor: .separatorColor),
                        lineWidth: isSelected ? 1.5 : 1
                    )
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(disk.model)
        .accessibilityLabel("\(disk.model), \(disk.health.status.label), \(Format.temperature(disk.health.temperatureCelsius))")
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}
