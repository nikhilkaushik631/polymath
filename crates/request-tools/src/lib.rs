//! Offline request parsing and code generation. No network, filesystem or process I/O.
#![forbid(unsafe_code)]
mod codegen;
mod import;
pub mod inline;
pub mod model;
pub use codegen::{GeneratedCode, Target, generate};
pub use import::parse_curl;
pub use inline::run_inline;
pub use model::{Body, Error, Header, Redirects, Request, validate};
#[cfg(test)]
mod tests;
