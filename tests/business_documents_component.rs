//! Standalone test crate for the actual native Business Documents components.
//! No copied implementation, installed app, WindowServer input, or file pickers.
#![allow(dead_code)]
#[path = "../src/business_document_chrome.rs"]
mod business_document_chrome;
#[path = "../src/business_document_preview.rs"]
mod business_document_preview;
#[path = "../src/business_document_render.rs"]
mod business_document_render;
#[path = "../src/business_documents.rs"]
mod business_documents;
#[path = "business_documents_writer.rs"]
mod business_documents_writer;
#[path = "../src/home_fonts.rs"]
mod home_fonts;
#[path = "../src/icon_data.rs"]
mod icon_data;
#[path = "../src/icons.rs"]
mod icons;
#[path = "../src/ui_kit.rs"]
mod ui_kit;
#[path = "../src/workspace.rs"]
mod workspace;
pub use workspace::Workspace;
