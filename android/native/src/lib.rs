//! Minimal platform entry, separate from the application's `forbid(unsafe_code)` crate.
#![cfg(target_os = "android")]
#![deny(
    unsafe_op_in_unsafe_fn,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

// SAFETY: android-activity requires this exact, unique startup symbol with the Rust ABI.
// It owns the Activity and calls us on its application thread. There are no unsafe blocks.
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    if let Err(error) = polymath_app::run_android(app) {
        log::error!("Polymath could not start: {error}");
    }
}
