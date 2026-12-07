//! macOS only: which desktop (Space) the launcher's window appears on when it's shown.
//!
//! By default macOS switches to the desktop the window was last on, which is jarring when the
//! launcher is opened from the menu bar on another desktop. With "move to active space" set, the
//! window comes to the desktop you're on instead (and leaves the one it was on). Other platforms
//! show a hidden window on the current desktop anyway, so this module only exists on macOS.

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSWindowCollectionBehavior};
use objc2_foundation::NSProcessInfo;

/// Selects whether the launcher has a Dock icon for the current visibility and tray preferences.
pub(super) fn activation_policy(
    window_visible: bool,
    hide_when_hidden: bool,
    tray_visible: bool,
    keep_in_tray: bool,
) -> NSApplicationActivationPolicy {
    if !window_visible && hide_when_hidden && tray_visible && keep_in_tray {
        NSApplicationActivationPolicy::Accessory
    } else {
        NSApplicationActivationPolicy::Regular
    }
}

/// Whether macOS may terminate this process cleanly at logout/shutdown without sending
/// `applicationShouldTerminate:`. Only allowed when the app is hidden in the menu bar (no Dock
/// icon) and idle: while in the Dock, Quit must go through `CloseRequested` to hide the window,
/// and while an install or update is running, macOS must not kill the process mid-flight.
pub(super) fn allow_sudden_termination(policy: NSApplicationActivationPolicy, busy: bool) -> bool {
    policy == NSApplicationActivationPolicy::Accessory && !busy
}

/// Toggles macOS sudden termination. Callers must only invoke this on state transitions so
/// `enableSuddenTermination` and `disableSuddenTermination` remain strictly balanced.
pub fn set_sudden_termination(enabled: bool) {
    let info = NSProcessInfo::processInfo();
    if enabled {
        info.enableSuddenTermination();
    } else {
        info.disableSuddenTermination();
    }
}

/// Applies the Dock visibility preference. Must run on the main thread.
pub fn set_dock_visibility(window_visible: bool, hide_when_hidden: bool, tray_visible: bool, keep_in_tray: bool) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(activation_policy(window_visible, hide_when_hidden, tray_visible, keep_in_tray));
}

/// Makes the launcher's windows follow the current desktop when shown (`true`), or stay on their
/// own desktop and switch to it (`false`, macOS's default). Must run on the main thread, as the
/// UI does; elsewhere it does nothing.
pub fn follow_current_desktop(on: bool) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    for window in app.windows().iter() {
        let mut behavior = window.collectionBehavior();
        behavior.set(NSWindowCollectionBehavior::MoveToActiveSpace, on);
        window.setCollectionBehavior(behavior);
    }
}
