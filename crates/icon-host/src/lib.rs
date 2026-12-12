//! Local icon workspaces. Parent-owned phases; no native paths in data requests.
mod api;
mod operations;
mod process;
mod protocol;
mod types;
mod worker;
pub use api::{ComputeRequest, ComputeResult, compute_owned};
pub use operations::{
    NormalizedResult, export_owned, normalize_owned, prepare_owned, preview_owned,
};
pub use types::*;
pub use worker::{AvifDecoder, serve, serve_with_decoder};
pub const WORKER_FLAG: &str = "--polymath-icon-worker-v2";
#[cfg(test)]
mod tests;
