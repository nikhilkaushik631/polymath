//! Native window policy and visibility for the macOS application.
use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSWindow, NSWindowCollectionBehavior};

/// Keep the audience and presenter as separate windows, regardless of the user's
/// automatic tab preference. Call before creating the first native window.
pub(crate) fn configure_window_policy() {
    if let Some(mtm) = MainThreadMarker::new() {
        NSWindow::setAllowsAutomaticWindowTabbing(false, mtm);
    }
}

pub(crate) fn hide_later() {
    DispatchQueue::main().exec_async(|| {
        if let Some(mtm) = MainThreadMarker::new() {
            let app = NSApplication::sharedApplication(mtm);
            // Keep one application identity in the Dock. Reclassifying the main
            // app as an accessory and back on each close/reopen leaves duplicate
            // Recent Apps entries on macOS. The separate helpers remain accessories.
            app.hide(None);
        }
    });
}

pub(crate) fn show_later() {
    DispatchQueue::main().exec_async(show_now);
}

fn show_now() {
    if let Some(mtm) = MainThreadMarker::new() {
        let app = NSApplication::sharedApplication(mtm);
        app.unhide(None);
        for window in app.windows().iter() {
            if window.title().to_string().starts_with("Polymath") {
                window.setCollectionBehavior(
                    window.collectionBehavior() | NSWindowCollectionBehavior::MoveToActiveSpace,
                );
                window.makeKeyAndOrderFront(None);
            }
        }
        app.activate();
    }
}
