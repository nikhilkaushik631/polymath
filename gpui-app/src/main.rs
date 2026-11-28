#![forbid(unsafe_code)]

mod assets;
mod bootstrap;
mod components;
mod control;
mod documents;
mod editors;
#[path = "../../src/epub_document.rs"]
mod epub_document;
mod epub_view;
mod image_view;
mod library;
mod media;
mod office;
mod pdf;
mod pdf_password;
mod pdf_view;
mod print;
mod shell;
mod source_highlight;
mod source_view;
mod theme;
mod utilities;
mod whiteboard;

fn main() {
    bootstrap::run(shell::Shell::new);
}
