//! Data-only entry: bounded source/options in, memory-only result out.
//! This is distinct from native Update/Save authority and never selects a path,
//! opens a picker, reads a clipboard, publishes a file or mutates native drafts.
use crate::protocol::{Result, error};
use crate::{Cancellation, Completion, PreparedJob, Ticket, run_owned};
use serde::{Deserialize, Serialize};
use std::path::Path;
fn preview_edge() -> u32 {
    128
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ComputeRequest {
    pub route: String,
    pub source: String,
    #[serde(default)]
    pub options: svg_core::Options,
    #[serde(default = "preview_edge")]
    pub preview_edge: u32,
}
impl ComputeRequest {
    /// Optional strict parser for callers that own bounded inline JSON. The
    /// application's smaller generic-input limit may be applied before this.
    pub fn from_json(source: &str) -> Result<Self> {
        if source.len() > crate::protocol::MAX_REQUEST {
            return Err(error(
                "request-limit",
                "SVG computation request is too large.",
            ));
        }
        let request: Self = serde_json::from_str(source)
            .map_err(|_| error("request", "Malformed SVG computation request."))?;
        request.validate()?;
        Ok(request)
    }
    pub fn validate(&self) -> Result<()> {
        svg_core::initial_view(&self.route)?;
        self.options.validate()?;
        if self.source.len() > svg_core::MAX_SOURCE_BYTES {
            return Err(error("source-limit", "SVG source exceeds 1 MiB."));
        }
        if self.preview_edge == 0 || self.preview_edge > 1024 {
            return Err(error("preview-limit", "Preview edge must be 1 to 1,024."));
        }
        Ok(())
    }
}
/// Blocking; call from an owned API worker, never during paint. The executable
/// is a host-owned dispatch choice, not a field in the data request. Uses the
/// same process-wide child permit as native jobs and returns at most 4 MiB RGBA.
pub fn compute_owned(
    ticket: Ticket,
    request: ComputeRequest,
    owned_executable: &Path,
    cancel: Cancellation,
) -> Result<Completion<Vec<u8>>> {
    let job = PreparedJob::from_data_only_compute(ticket, request)?;
    run_owned(job, owned_executable, Vec::new(), cancel)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn data_only_request_is_strict_and_has_no_native_authority_fields() {
        let good = r#"{"route":"svg-tools","source":"<svg/>"}"#;
        let value = ComputeRequest::from_json(good).unwrap();
        assert_eq!(value.preview_edge, 128);
        for extra in [
            r#""nativePath":"/synthetic""#,
            r#""operation":"png""#,
            r#""route":"svg-tools""#,
        ] {
            let raw = format!("{},{} }}", &good[..good.len() - 1], extra);
            assert_eq!(
                ComputeRequest::from_json(&raw).err().unwrap().class,
                "request"
            );
        }
        let mut value = value;
        value.preview_edge = 1025;
        assert_eq!(value.validate().unwrap_err().class, "preview-limit");
        value.preview_edge = 128;
        value.source = "x".repeat(svg_core::MAX_SOURCE_BYTES + 1);
        assert_eq!(value.validate().unwrap_err().class, "source-limit");
    }
    #[test]
    fn cancelled_data_only_call_does_not_launch_or_return_partial_output() {
        let value =
            ComputeRequest::from_json(r#"{"route":"svg-tools","source":"<svg/>"}"#).unwrap();
        let result = compute_owned(
            Ticket {
                instance: 1,
                revision: 1,
                generation: 1,
            },
            value,
            Path::new("/synthetic/not-an-executable"),
            std::sync::Arc::new(|| true),
        );
        assert_eq!(result.err().unwrap().class, "cancelled");
    }
    #[test]
    fn native_and_api_jobs_share_the_process_permit_and_cancel_while_queued() {
        use std::{
            sync::Arc,
            thread,
            time::{Duration, Instant},
        };
        let held = crate::permit::acquire_process(&|| false).unwrap();
        let ticket = Ticket {
            instance: 5,
            revision: 6,
            generation: 7,
        };
        let mut workers = Vec::new();
        for api in [false, true] {
            workers.push(thread::spawn(move || {
                let began = Instant::now();
                let cancel: Cancellation =
                    Arc::new(move || began.elapsed() >= Duration::from_millis(25));
                let request =
                    ComputeRequest::from_json(r#"{"route":"svg-tools","source":"<svg/>"}"#)
                        .unwrap();
                let missing = Path::new("/synthetic/must-not-launch-while-queued");
                let result = if api {
                    compute_owned(ticket, request, missing, cancel)
                } else {
                    run_owned(
                        PreparedJob::from_explicit_update(
                            ticket,
                            &request.route,
                            request.source,
                            request.options,
                            request.preview_edge,
                        )
                        .unwrap(),
                        missing,
                        Vec::new(),
                        cancel,
                    )
                };
                assert_eq!(result.err().unwrap().class, "cancelled");
            }));
        }
        for worker in workers {
            worker.join().unwrap();
        }
        drop(held);
        let _available = crate::permit::acquire_process(&|| false).unwrap();
    }
    #[test]
    fn data_only_png_requires_the_exact_digest_shape_before_spawn() {
        let request =
            ComputeRequest::from_json(r#"{"route":"svg-to-png","source":"<svg/>"}"#).unwrap();
        assert_eq!(
            PreparedJob::from_data_only_png(
                Ticket {
                    instance: 1,
                    revision: 1,
                    generation: 1
                },
                request.clone(),
                "not-a-digest".into()
            )
            .err()
            .unwrap()
            .class,
            "request"
        );
        assert!(
            PreparedJob::from_data_only_png(
                Ticket {
                    instance: 1,
                    revision: 1,
                    generation: 1
                },
                request,
                "a".repeat(64)
            )
            .is_ok()
        );
    }
}
