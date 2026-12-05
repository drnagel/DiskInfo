import SwiftUI

struct SettingsView: View {
    @EnvironmentObject private var store: DiskStore
    @EnvironmentObject private var history: HistoryStore
    @AppStorage(Prefs.alarmTemperature) private var alarmTemperature = 60
    @AppStorage(Prefs.lifeCaution) private var lifeCaution = 10
    @AppStorage(Prefs.refreshMinutes) private var refreshMinutes = 10
    @AppStorage(Prefs.showSerial) private var showSerial = false
    @AppStorage(Prefs.includeVirtual) private var includeVirtual = false
    @AppStorage(Prefs.showMenuBar) private var showMenuBar = true
    @AppStorage(Prefs.notifications) private var notifications = true
    @AppStorage(Prefs.appearance) private var appearance = Appearance.system.rawValue

    @State private var confirmClear = false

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
            Section("Monitoring") {
                Picker("Refresh automatically", selection: $refreshMinutes) {
                    Text("Never").tag(0)
                    Text("Every minute").tag(1)
                    Text("Every 5 minutes").tag(5)
                    Text("Every 10 minutes").tag(10)
                    Text("Every 30 minutes").tag(30)
                    Text("Every hour").tag(60)
                }
                Toggle("Show in menu bar", isOn: $showMenuBar)
                Toggle("Notify when a drive gets worse", isOn: $notifications)
                Text("With the menu bar item on, DiskInfoMac keeps checking your drives after you close its window.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Section("Display") {
                Picker("Appearance", selection: $appearance) {
                    ForEach(Appearance.allCases) { Text($0.label).tag($0.rawValue) }
                }
                .pickerStyle(.segmented)
                Toggle("Show serial numbers", isOn: $showSerial)
                Toggle("Show disk images and empty card readers", isOn: $includeVirtual)
            }
            Section("History") {
                LabeledContent("Temperature history") {
                    Button("Clear…") { confirmClear = true }
                }
                Text("Readings stay on this Mac for 30 days. Drives are identified by a hash, never by serial number.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
        .frame(width: 440)
        .onChange(of: alarmTemperature) { _ in store.refresh() }
        .onChange(of: lifeCaution) { _ in store.refresh() }
        .onChange(of: includeVirtual) { _ in store.refresh() }
        .onChange(of: refreshMinutes) { _ in store.rescheduleTimer() }
        .onChange(of: appearance) { _ in Appearance.applyStored() }
        .confirmationDialog("Clear temperature history for all drives?", isPresented: $confirmClear) {
            Button("Clear History", role: .destructive) { history.clear() }
        }
        .onChange(of: notifications) { enabled in
            if enabled { Notifier.shared.requestAuthorization() }
        }
    }
}
