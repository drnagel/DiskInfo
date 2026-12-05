import SwiftUI

struct ContentView: View {
    @EnvironmentObject private var store: DiskStore

    var body: some View {
        VStack(spacing: 0) {
            if !store.disks.isEmpty {
                DriveTabBar(disks: store.disks, selection: $store.selectedID)
                Divider()
            }

            if let disk = store.selectedDisk {
                DiskDetailView(disk: disk)
            } else if store.isScanning {
                ProgressView("Reading drives…")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                EmptyStateView(message: store.errorMessage)
            }
        }
        .frame(minWidth: 760, minHeight: 640)
        .onAppear { _ = LaunchState.mainWindowAppeared() }
        .background(Palette.window)
        .toolbarBackground(Palette.window, for: .windowToolbar)
        .toolbar {
            ToolbarItem(placement: .status) {
                StatusText()
            }
            if let version = store.availableUpdate {
                ToolbarItem(placement: .primaryAction) {
                    Link(destination: UpdateChecker.releasesPage) {
                        Label("Version \(version) available", systemImage: "arrow.down.circle")
                            .labelStyle(.titleAndIcon)
                    }
                    .help("Open the download page on GitHub")
                }
            }
            ToolbarItem(placement: .primaryAction) {
                Button {
                    store.copyReport()
                } label: {
                    Label("Copy Report", systemImage: "doc.on.doc")
                }
                .help("Copy a text report of all drives (⇧⌘C)")
                .disabled(store.disks.isEmpty)
            }
            ToolbarItem(placement: .primaryAction) {
                Button {
                    store.refresh()
                } label: {
                    Label("Refresh", systemImage: "arrow.clockwise")
                }
                .help("Read all drives again (⌘R)")
                .disabled(store.isScanning)
            }
        }
    }
}

private struct StatusText: View {
    @EnvironmentObject private var store: DiskStore

    var body: some View {
        Group {
            if let notice = store.notice {
                Label(notice, systemImage: "checkmark.circle")
            } else if store.isScanning {
                Text("Reading drives…")
            } else if let error = store.errorMessage {
                Label(error, systemImage: "exclamationmark.triangle")
            } else if let date = store.lastUpdated {
                Text("Updated \(date.formatted(date: .omitted, time: .shortened))")
            }
        }
        .font(.callout)
        .foregroundStyle(.secondary)
    }
}

private struct EmptyStateView: View {
    let message: String?
    @EnvironmentObject private var store: DiskStore

    var body: some View {
        VStack(spacing: 10) {
            Image(systemName: "internaldrive")
                .font(.system(size: 40))
                .foregroundStyle(.secondary)
            Text(message == nil ? LocalizedStringKey("No physical drives found") : LocalizedStringKey("Drives could not be read"))
                .font(.headline)
            if let message {
                Text(message).foregroundStyle(.secondary)
            }
            Button("Try again") { store.refresh() }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
