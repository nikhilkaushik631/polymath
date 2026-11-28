//! Keep the background shortcut service alive while hiding the native app cleanly.
use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSWindowCollectionBehavior};

pub(crate) fn hide_later() {
    DispatchQueue::main().exec_async(|| {
        if let Some(mtm) = MainThreadMarker::new() {
            let app = NSApplication::sharedApplication(mtm);
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            for window in app.windows().iter() {
                window.orderOut(None);
            }
        }
    });
}

pub(crate) fn show_later() {
    DispatchQueue::main().exec_async(show_now);
}

fn show_now() {
    if let Some(mtm) = MainThreadMarker::new() {
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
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
