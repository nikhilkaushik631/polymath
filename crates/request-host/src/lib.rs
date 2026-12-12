//! Native request transport and owned child supervisor. Explicit Send authority only.
#![forbid(unsafe_code)]
mod protocol;
mod supervisor;
mod transport;
pub use protocol::{Failure, Header, MAX_RECEIVE_BYTES, Response, ResponseMetadata, Ticket};
pub use supervisor::{Event, PreparedSend, Service};
pub const WORKER_FLAG: &str = "--polymath-request-worker";
/// Invoke before app startup/logger/settings/bridge creation in an owned child.
pub fn serve_child() -> Result<(), Failure> {
    let input = protocol::read_request(std::io::stdin().lock())?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Failure::new("worker", "Could not initialize the network worker."))?;
    let result = runtime.block_on(transport::execute(input));
    // An OS resolver already running in spawn_blocking cannot be aborted.
    // The parent owns the kill/reap deadline; never wait for it on shutdown.
    runtime.shutdown_timeout(std::time::Duration::ZERO);
    protocol::write_response(std::io::stdout().lock(), result)
}
