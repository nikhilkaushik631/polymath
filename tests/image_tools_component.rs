//! Actual image tool UI, processing, and export tests without a full-app link.
//! No installed app, OS input, native file pickers, or private input files.
#![allow(dead_code)]
#[path = "../src/home_fonts.rs"]
mod home_fonts;
#[path = "../src/icon_data.rs"]
mod icon_data;
#[path = "../src/icons.rs"]
mod icons;
#[path = "../src/image_tools.rs"]
mod image_tools;
#[path = "../src/image_tools_core.rs"]
mod image_tools_core;
#[path = "../src/ui_kit.rs"]
mod ui_kit;
#[path = "../src/workspace.rs"]
mod workspace;
pub use workspace::Workspace;
