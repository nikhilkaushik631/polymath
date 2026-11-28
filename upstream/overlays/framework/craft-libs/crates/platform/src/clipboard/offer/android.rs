//! Android offers text/HTML through the foreground Activity; no desktop clipboard service.
use super::{ClipboardError, Plan, arboard_write};

pub(super) struct State;
impl State {
    pub(super) fn new() -> Self {
        Self
    }
    pub(super) fn forget(&mut self) {}
}
pub(super) fn write(handle: &mut arboard::Clipboard, _: &mut State, plan: &Plan<'_>, _: &[u8]) -> Result<usize, ClipboardError> {
    arboard_write(handle, plan).map(|(index, _)| index)
}
pub(super) fn rtf(_: &mut State, _: u64) -> Result<Option<Vec<u8>>, ClipboardError> {
    Ok(None)
}
pub(super) fn formats(_: &mut State) -> Vec<String> {
    polymath_android_platform::request("clipboard.formats", serde_json::json!({}))
        .ok()
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default()
}
pub(super) fn owns(_: &mut State, _: &[u8]) -> Option<bool> {
    None
}
