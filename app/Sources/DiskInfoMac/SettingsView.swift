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
    @AppStorage(Prefs.checkUpdates) private var checkUpdates = true

    @State private var confirmClear = false
    @State private var language = AppLanguage.current
    @State private var launchLanguage = AppLanguage.current
    @State private var openAtLogin = LoginItem.isEnabled
    @State private var loginError: String?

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
                    .fixedSize(horizontal: false, vertical: true)
            }
            if store.disks.contains(where: { $0.health.temperatureCelsius != nil }) {
                Section("Alarm temperature per drive") {
                    ForEach(store.disks.filter { $0.health.temperatureCelsius != nil }) { disk in
                        DriveAlarmRow(disk: disk, globalAlarm: alarmTemperature)
                    }
                    Text("Turn on a custom value for a drive that runs hotter or cooler than the rest, for example an external enclosure.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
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
                Toggle("Open at login, in the menu bar only", isOn: $openAtLogin)
                    .disabled(!showMenuBar)
                if let loginError {
                    Text(loginError).font(.caption).foregroundStyle(.red)
                }
                Toggle("Show in menu bar", isOn: $showMenuBar)
                Toggle("Notify when a drive gets worse", isOn: $notifications)
                Toggle("Check for new versions", isOn: $checkUpdates)
                Text("With the menu bar item on, DiskInfoMac keeps checking your drives after you close its window. Open at login starts it quietly in the menu bar, with no window or Dock icon.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Section("Display") {
                Picker("Language", selection: $language) {
                    ForEach(AppLanguage.allCases) { Text($0.label).tag($0) }
                }
                if language != launchLanguage {
                    HStack {
                        Text("Restart DiskInfoMac to change the language.")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        Spacer()
                        Button("Restart Now") { AppLanguage.relaunch() }
                    }
                }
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
                    .fixedSize(horizontal: false, vertical: true)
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
        .onChange(of: language) { $0.store() }
        .onChange(of: checkUpdates) { _ in store.checkForUpdates() }
        .onChange(of: openAtLogin) { enabled in
            guard enabled != LoginItem.isEnabled else { return }
            loginError = LoginItem.setEnabled(enabled)
            openAtLogin = LoginItem.isEnabled
        }
        .onChange(of: showMenuBar) { visible in
            // Without the menu bar item, a background start would leave the app invisible.
            if !visible, LoginItem.isEnabled {
                loginError = LoginItem.setEnabled(false)
                openAtLogin = false
            }
        }
        .onChange(of: notifications) { enabled in
            if enabled { Notifier.shared.requestAuthorization() }
        }
    }
}

/// One drive in Settings: use the global alarm temperature or a custom one.
private struct DriveAlarmRow: View {
    let disk: Disk
    let globalAlarm: Int
    @EnvironmentObject private var store: DiskStore
    @State private var custom = false
    @State private var value = 60

    var body: some View {
        HStack {
            Toggle(isOn: $custom) {
                VStack(alignment: .leading, spacing: 1) {
                    Text(disk.model)
                    Text(disk.bsdName ?? "")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .toggleStyle(.checkbox)
            Spacer()
            if custom {
                Stepper(value: $value, in: 30...100) {
                    Text("\(value) °C").monospacedDigit()
                }
            } else {
                Text("\(globalAlarm) °C (global)")
                    .foregroundStyle(.secondary)
                    .monospacedDigit()
            }
        }
        .onAppear {
            let stored = DriveSettings.alarm(for: disk)
            custom = stored != nil
            value = stored ?? globalAlarm
        }
        .onChange(of: custom) { _ in save() }
        .onChange(of: value) { _ in save() }
    }

    private func save() {
        let newValue = custom ? value : nil
        guard newValue != DriveSettings.alarm(for: disk) else { return }
        DriveSettings.setAlarm(newValue, for: disk)
        store.refresh()
    }
}
