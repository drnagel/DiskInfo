import Foundation

/// Looks for a newer release on GitHub, in the background, at most once a day.
/// It never delays the app: it starts a few seconds after launch, has a short timeout, and
/// only reads the public "latest release" record. Nothing is downloaded or installed.
enum UpdateChecker {
    static let releasesPage = URL(string: "https://github.com/drnagel/DiskInfoMac/releases/latest")!
    private static let api = URL(string: "https://api.github.com/repos/drnagel/DiskInfoMac/releases/latest")!
    private static let lastCheckKey = "lastUpdateCheck"
    private static let latestKey = "latestKnownVersion"

    static var currentVersion: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0"
    }

    /// The newer version already known from an earlier check, if any.
    static var knownNewerVersion: String? {
        guard let latest = UserDefaults.standard.string(forKey: latestKey),
              isNewer(latest, than: currentVersion) else { return nil }
        return latest
    }

    /// Returns a newer version number, or `nil` when up to date, offline or checked recently.
    static func check() async -> String? {
        let defaults = UserDefaults.standard
        if let last = defaults.object(forKey: lastCheckKey) as? Date, Date().timeIntervalSince(last) < 24 * 3600 {
            return knownNewerVersion
        }
        var request = URLRequest(url: api, timeoutInterval: 10)
        request.setValue("application/vnd.github+json", forHTTPHeaderField: "Accept")
        request.setValue("DiskInfoMac", forHTTPHeaderField: "User-Agent")
        guard let (data, response) = try? await URLSession.shared.data(for: request),
              (response as? HTTPURLResponse)?.statusCode == 200,
              let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let tag = json["tag_name"] as? String else { return knownNewerVersion }
        let latest = tag.hasPrefix("v") ? String(tag.dropFirst()) : tag
        defaults.set(Date(), forKey: lastCheckKey)
        defaults.set(latest, forKey: latestKey)
        return isNewer(latest, than: currentVersion) ? latest : nil
    }

    /// Compares dotted version numbers: "0.10.0" is newer than "0.9.2".
    static func isNewer(_ a: String, than b: String) -> Bool {
        let pa = a.split(separator: ".").map { Int($0) ?? 0 }
        let pb = b.split(separator: ".").map { Int($0) ?? 0 }
        for i in 0..<max(pa.count, pb.count) {
            let x = i < pa.count ? pa[i] : 0, y = i < pb.count ? pb[i] : 0
            if x != y { return x > y }
        }
        return false
    }
}
