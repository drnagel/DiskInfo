import AppKit
import ServiceManagement

/// "Open at login" through macOS's own login items (System Settings > General > Login Items).
/// Off by default. When macOS opens DiskInfoMac at login, it starts in the background:
/// no window and no Dock icon, only the menu bar item.
enum LoginItem {
    static var isEnabled: Bool {
        SMAppService.mainApp.status == .enabled
    }

    /// Returns an error message if macOS refused the change.
    static func setEnabled(_ enabled: Bool) -> String? {
        do {
            if enabled {
                try SMAppService.mainApp.register()
            } else {
                try SMAppService.mainApp.unregister()
            }
            return nil
        } catch {
            return error.localizedDescription
        }
    }

    /// `true` when this launch was started by macOS as a login item.
    static func launchedAtLogin() -> Bool {
        guard let event = NSAppleEventManager.shared().currentAppleEvent,
              event.eventID == AEEventID(kAEOpenApplication) else { return false }
        return event.paramDescriptor(forKeyword: AEKeyword(keyAEPropData))?.enumCodeValue
            == OSType(keyAELaunchedAsLogInItem)
    }
}

/// Whether the main window should stay closed for this launch.
@MainActor
enum LaunchState {
    static var startHidden = false

    /// Called when the main window appears. Returns `true` if it was closed again because the
    /// app was opened at login; otherwise makes sure the app has a Dock icon.
    static func mainWindowAppeared() -> Bool {
        if startHidden {
            startHidden = false
            DispatchQueue.main.async {
                for window in NSApp.windows where window.canBecomeMain && window.isVisible {
                    window.close()
                }
            }
            return true
        }
        NSApp.setActivationPolicy(.regular)
        return false
    }
}
