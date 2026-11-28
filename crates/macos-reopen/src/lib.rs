//! Restore the main window when Finder reopens an already-running Mac app.
#![deny(unsafe_op_in_unsafe_fn)]
#![cfg(target_os = "macos")]

use objc2::rc::Retained;
use objc2::{DeclaredClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSWindowCollectionBehavior};
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSNotification, NSNotificationCenter, NSObject,
    NSObjectProtocol, ns_string,
};
use std::cell::RefCell;

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = RefCell<Option<Box<dyn Fn()>>>]
    struct ReopenHandler;
    unsafe impl NSObjectProtocol for ReopenHandler {}
    impl ReopenHandler {
        #[unsafe(method(installHandlers:))]
        fn will_finish(&self, _notification: &NSNotification) {
            self.register();
        }

        #[unsafe(method(reopenApplication:withReplyEvent:))]
        fn reopen(&self, _event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            if let Some(wake) = self.ivars().borrow().as_ref() {
                wake();
            }
            let app = NSApplication::sharedApplication(self.mtm());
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
);

impl ReopenHandler {
    fn register(&self) {
        let manager = NSAppleEventManager::sharedAppleEventManager();
        // SAFETY: this retained main-thread handler has the required two-descriptor selector.
        unsafe {
            let _: () = msg_send![&*manager, setEventHandler: self,
                andSelector: sel!(reopenApplication:withReplyEvent:),
                forEventClass: u32::from_be_bytes(*b"aevt"),
                andEventID: u32::from_be_bytes(*b"rapp")];
        }
    }
}

/// Retain for the lifetime of the native event loop.
pub struct Registration {
    _handler: Retained<ReopenHandler>,
}

impl Registration {
    pub fn install() -> Self {
        let mtm = objc2::MainThreadMarker::new().expect("Reopen handler requires the main thread");
        let handler: Retained<ReopenHandler> = unsafe {
            msg_send![
                super(ReopenHandler::alloc(mtm).set_ivars(RefCell::new(None))),
                init
            ]
        };
        // AppKit installs its own Apple-event handlers during startup. Restore
        // ours after setup, before Finder's launch event, without replacing winit's delegate.
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &handler,
                sel!(installHandlers:),
                Some(ns_string!("NSApplicationWillFinishLaunchingNotification")),
                None,
            );
        }
        handler.register();
        Self { _handler: handler }
    }

    pub fn set_wake(&self, wake: impl Fn() + 'static) {
        self._handler.ivars().replace(Some(Box::new(wake)));
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        let manager = NSAppleEventManager::sharedAppleEventManager();
        unsafe {
            NSNotificationCenter::defaultCenter().removeObserver(&self._handler);
            let _: () = msg_send![&*manager,
                removeEventHandlerForEventClass: u32::from_be_bytes(*b"aevt"),
                andEventID: u32::from_be_bytes(*b"rapp")];
        }
    }
}
