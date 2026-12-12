//! Data-only icon automation. Native file, clipboard and publication authority stays separate.
use polymath_icon_host as host;
use polymath_local_tools::{Output, Parameters};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_API: AtomicU64 = AtomicU64::new(1);

pub(super) fn executables() -> Result<host::Executables, String> {
    let icon = std::env::current_exe()
        .map_err(|_| "Could not locate the owned icon worker.".to_owned())?;
    let directory = icon
        .parent()
        .ok_or_else(|| "Could not locate the local icon text helper.".to_owned())?;
    let text = directory.join("PolymathIconText");
    Ok(host::Executables { icon, text })
}

pub(crate) fn compute_api(
    id: &str,
    input: &str,
    parameters: &Parameters,
    cancel: host::Cancellation,
) -> Result<Output, String> {
    compute_api_with_executables(id, input, parameters, cancel, &executables()?)
}

/// Executables are resolved by the host/test, never accepted from JSON or tool parameters.
pub(crate) fn compute_api_with_executables(
    id: &str,
    input: &str,
    parameters: &Parameters,
    cancel: host::Cancellation,
    executables: &host::Executables,
) -> Result<Output, String> {
    if !parameters.is_empty() {
        return Err(
            "Icon options belong in the JSON request; separate parameters are not supported."
                .into(),
        );
    }
    let request = host::ComputeRequest::parse(id, input).map_err(|e| e.message)?;
    let generation = NEXT_API
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .map_err(|_| "Icon operation identifiers exhausted; restart Polymath.".to_owned())?;
    let ticket = host::Ticket {
        instance: u64::MAX,
        revision: 0,
        generation,
    };
    let result =
        host::compute_owned(ticket, request, executables, cancel).map_err(|e| e.message)?;
    let value =
        serde_json::to_value(result).map_err(|_| "Could not encode the icon result.".to_owned())?;
    Output::json(&value).map_err(|_| {
        "Icon API result exceeds 4 MiB. Reduce the preview size or use native Save.".into()
    })
}
