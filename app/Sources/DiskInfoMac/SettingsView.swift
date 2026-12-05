import SwiftUI

struct SettingsView: View {
    @EnvironmentObject private var store: DiskStore
    @AppStorage(Prefs.alarmTemperature) private var alarmTemperature = 60
    @AppStorage(Prefs.lifeCaution) private var lifeCaution = 10
    @AppStorage(Prefs.refreshMinutes) private var refreshMinutes = 10
    @AppStorage(Prefs.showSerial) private var showSerial = false
    @AppStorage(Prefs.includeVirtual) private var includeVirtual = false

    var body: some View {
        Form {
            Section("Health") {
                Stepper(value: $alarmTemperature, in: 30...100) {
                    LabeledContent("Alarm temperature", value: "\(alarmTemperature) °C")
                }
                Stepper(value: $lifeCaution, in: 1...50) {
                    LabeledContent("Caution when life is at or below", value: "\(lifeCaution) %")
                }
                Text("Defaults match CrystalDiskInfo: 60 °C for SSDs and 10 % remaining life.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Section("Updates") {
                Picker("Refresh automatically", selection: $refreshMinutes) {
                    Text("Never").tag(0)
                    Text("Every minute").tag(1)
                    Text("Every 5 minutes").tag(5)
                    Text("Every 10 minutes").tag(10)
                    Text("Every 30 minutes").tag(30)
                    Text("Every hour").tag(60)
                }
            }
            Section("Display") {
                Toggle("Show serial numbers", isOn: $showSerial)
                Toggle("Show disk images and empty card readers", isOn: $includeVirtual)
            }
        }
        .formStyle(.grouped)
        .frame(width: 440)
        .onChange(of: alarmTemperature) { _ in store.refresh() }
        .onChange(of: lifeCaution) { _ in store.refresh() }
        .onChange(of: includeVirtual) { _ in store.refresh() }
        .onChange(of: refreshMinutes) { _ in store.rescheduleTimer() }
    }
}
