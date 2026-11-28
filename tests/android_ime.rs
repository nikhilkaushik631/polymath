//! Small standalone check: rustc --edition 2021 --test tests/android_ime.rs -o /tmp/polymath-ime-tests
#[path = "../../reader/vendor/winit/src/platform_impl/android/ime.rs"]
mod ime;
