//! Checked macOS elapsed-clock adapter; no wall-clock fallback.
//! Requires existing rustix 1.1.6 feature "time" and serde_json.

pub fn normalized_ns(seconds: i64, nanos: i64) -> Result<u128, String> {
    if seconds < 0 || !(0..1_000_000_000).contains(&nanos) {
        return Err("The elapsed clock returned an invalid timespec.".into());
    }
    let seconds = u128::try_from(seconds).map_err(|_| "Invalid elapsed seconds.".to_string())?;
    let nanos = u128::try_from(nanos).map_err(|_| "Invalid elapsed nanoseconds.".to_string())?;
    seconds
        .checked_mul(1_000_000_000)
        .and_then(|s| s.checked_add(nanos))
        .ok_or_else(|| "Elapsed clock conversion overflow.".into())
}

#[cfg(target_os = "macos")]
pub fn continuous_ns() -> Result<u128, String> {
    use rustix::time::{ClockId, DynamicClockId, clock_gettime_dynamic};
    let t = clock_gettime_dynamic(DynamicClockId::Known(ClockId::Monotonic))
        .map_err(|e| format!("Unable to read the elapsed clock: {e}"))?;
    normalized_ns(t.tv_sec, t.tv_nsec)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checked_conversion_preserves_precision_and_rejects_invalid_fields() {
        assert_eq!(normalized_ns(0, 0), Ok(0));
        assert_eq!(normalized_ns(1, 999_999_999), Ok(1_999_999_999));
        assert_eq!(
            normalized_ns(i64::MAX, 999_999_999),
            Ok(i64::MAX as u128 * 1_000_000_000 + 999_999_999)
        );
        for (s, n) in [(-1, 0), (0, -1), (1, 1_000_000_000)] {
            assert!(normalized_ns(s, n).is_err());
        }
    }
}
