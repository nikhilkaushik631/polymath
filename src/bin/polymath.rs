//! Desktop entry; Android calls the same application library from its Activity host.
#![forbid(unsafe_code)]
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
fn main() -> eframe::Result {
    polymath_app::run_desktop()
}
