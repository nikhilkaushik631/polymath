//! Validation for fixed, literal PDF date stamps, shared by the UI and automation.

/// Accept exactly an ASCII Gregorian date, `YYYY-MM-DD`, in years 0001–9999.
/// No date tokens, whitespace, time zones, or clock-dependent substitutions are accepted.
pub fn is_valid_iso_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10
        || bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || !bytes.iter().enumerate().all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return false;
    }
    // These fixed spans contain only the ASCII digits checked above, at most four each.
    let number =
        |range: std::ops::Range<usize>| bytes.get(range).unwrap_or_default().iter().fold(0_u32, |value, b| value * 10 + u32::from(*b - b'0'));
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    year != 0 && (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::is_valid_iso_date;

    #[test]
    fn strict_iso_dates_respect_gregorian_centuries_and_bounds() {
        for date in ["0001-01-01", "9999-12-31", "2000-02-29", "2028-02-29"] {
            assert!(is_valid_iso_date(date), "{date}");
        }
        for date in [
            "0000-01-01",
            "1900-02-29",
            "2100-02-29",
            "2027-02-29",
            "2028-04-31",
            "2028-00-01",
            "2028-13-01",
            "2028-01-00",
            "2028-2-29",
            "2028-02-29 ",
            "+2028-02-29",
            "２０２８-02-29",
            "<<yyyy-mm-dd>>",
            "",
        ] {
            assert!(!is_valid_iso_date(date), "{date}");
        }
    }
}
