import AppKit
import Foundation

/// App language. "System" follows macOS (System Settings > General > Language & Region).
/// The choice is stored as this app's `AppleLanguages` preference, which macOS reads at launch,
/// so a change takes effect after a restart.
enum AppLanguage: String, CaseIterable, Identifiable {
    case system, en, es

    var id: String { rawValue }

    /// Language names are shown in their own language, as in macOS.
    var label: String {
        switch self {
        case .system: return String(localized: "System")
        case .en: return "English"
        case .es: return "Español"
        }
    }

    static var current: AppLanguage {
        guard let list = UserDefaults.standard.persistentDomain(forName: Bundle.main.bundleIdentifier ?? "")?["AppleLanguages"] as? [String],
              let first = list.first else { return .system }
        return first.hasPrefix("es") ? .es : .en
    }

    func store() {
        if self == .system {
            UserDefaults.standard.removeObject(forKey: "AppleLanguages")
        } else {
            UserDefaults.standard.set([rawValue], forKey: "AppleLanguages")
        }
    }

    /// Starts a new copy of the app and quits this one.
    @MainActor
    static func relaunch() {
        let path = Bundle.main.bundlePath
        let task = Process()
        task.executableURL = URL(fileURLWithPath: "/bin/sh")
        task.arguments = ["-c", "sleep 0.7; /usr/bin/open \"$0\"", path]
        try? task.run()
        NSApp.terminate(nil)
    }
}

/// Translates the English texts that come from the Rust core (health reasons, attribute names,
/// "no data" explanations). The core and the `diskinfo` command stay in English.
enum CoreText {
    private static func tr(_ key: String) -> String {
        Bundle.main.localizedString(forKey: key, value: key, table: nil)
    }

    private static let patterns: [(NSRegularExpression, String)] = [
        ("^available spare (\\d+) % is below the threshold of (\\d+) %$", "available spare %@ %% is below the threshold of %@ %%"),
        ("^available spare has reached the threshold of (\\d+) %$", "available spare has reached the threshold of %@ %%"),
        ("^remaining life (\\d+) % is at or below (\\d+) %$", "remaining life %@ %% is at or below %@ %%"),
        ("^critical warning: (.+)$", "critical warning: %@"),
        ("^NVMe health data could not be read: (.+)$", "NVMe health data could not be read: %@"),
    ].compactMap { pattern, key in
        (try? NSRegularExpression(pattern: pattern)).map { ($0, key) }
    }

    static func translate(_ text: String) -> String {
        let direct = tr(text)
        if direct != text { return direct }
        let range = NSRange(text.startIndex..., in: text)
        for (regex, key) in patterns {
            guard let match = regex.firstMatch(in: text, range: range) else { continue }
            let args: [CVarArg] = (1..<match.numberOfRanges).compactMap { index in
                Range(match.range(at: index), in: text).map { tr(String(text[$0])) }
            }
            return String(format: tr(key), arguments: args)
        }
        return text
    }

    /// Translated and starting with a capital letter, for sentences shown on their own.
    static func sentence(_ text: String) -> String {
        let t = translate(text)
        return t.prefix(1).uppercased() + t.dropFirst()
    }
}
