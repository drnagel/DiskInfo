import Foundation

/// The app was called DiskInfoMac up to version 0.6.0 (bundle identifier
/// `io.github.drnagel.DiskInfoMac`). On the first launch under the new name, this copies
/// what the old version left behind, so nothing has to be set up again:
///
/// - its preferences (alarm temperatures, refresh interval, language, appearance…);
/// - its history file (`~/Library/Application Support/DiskInfoMac/history.json`).
///
/// Both are copied, not moved, so an old copy of the app keeps working until it is deleted.
/// "Open at login" is the one setting that cannot be carried over: macOS ties it to the old
/// app, so it has to be turned on again in Settings.
enum LegacyMigration {
    static let oldBundleIdentifier = "io.github.drnagel.DiskInfoMac"
    static let oldSupportFolder = "DiskInfoMac"
    private static let doneKey = "migratedFromDiskInfoMac"

    static func runOnce() {
        let defaults = UserDefaults.standard
        guard !defaults.bool(forKey: doneKey) else { return }
        copyPreferences(into: defaults)
        copyHistory()
        defaults.set(true, forKey: doneKey)
    }

    private static func copyPreferences(into defaults: UserDefaults) {
        guard let old = defaults.persistentDomain(forName: oldBundleIdentifier) else { return }
        for (key, value) in old where defaults.object(forKey: key) == nil {
            // Window frames and other AppKit state belong to the old app's windows.
            if key.hasPrefix("NS") { continue }
            defaults.set(value, forKey: key)
        }
    }

    private static func copyHistory() {
        let fm = FileManager.default
        let base = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let oldFile = base.appendingPathComponent(oldSupportFolder, isDirectory: true)
            .appendingPathComponent("history.json")
        let newFile = HistoryStore.defaultFileURL
        guard fm.fileExists(atPath: oldFile.path), !fm.fileExists(atPath: newFile.path) else { return }
        try? fm.createDirectory(at: newFile.deletingLastPathComponent(), withIntermediateDirectories: true)
        try? fm.copyItem(at: oldFile, to: newFile)
    }
}
