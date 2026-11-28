//! Original Lightcraft date precision/calendar arithmetic, adapted for GPUI.
//! Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
/// How much of a date a value names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Precision {
    Year,
    Month,
    Day,
}

impl Precision {
    pub const ALL: [Precision; 3] = [Precision::Year, Precision::Month, Precision::Day];

    fn id(self) -> &'static str {
        match self {
            Precision::Year => "year",
            Precision::Month => "month",
            Precision::Day => "day",
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Precision::Year => "Year",
            Precision::Month => "Month",
            Precision::Day => "Day",
        }
    }
}

/// A year, a month of it or a day of that: `2026`, `2026-08`, `2026-08-14`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickedDate {
    pub year: i32,
    pub month: Option<u8>,
    pub day: Option<u8>,
}

impl PickedDate {
    pub fn year(year: i32) -> Self {
        PickedDate {
            year,
            month: None,
            day: None,
        }
    }

    /// Reads `2026`, `2026-08` or `2026-08-14` (anything after a day's `T` or space, such as a
    /// time, is read past); `None` for anything else or a date that doesn't exist.
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        let num = |a: usize, b: usize| {
            s.get(a..b)
                .filter(|t| t.bytes().all(|c| c.is_ascii_digit()))
                .and_then(|t| t.parse::<u32>().ok())
        };
        let year = i32::try_from(num(0, 4)?).ok()?;
        if s.len() == 4 {
            return Some(PickedDate::year(year));
        }
        let month = u8::try_from(num(5, 7)?)
            .ok()
            .filter(|m| (1..=12).contains(m))?;
        if s.get(4..5) != Some("-") {
            return None;
        }
        if s.len() == 7 {
            return Some(PickedDate {
                year,
                month: Some(month),
                day: None,
            });
        }
        let day = u8::try_from(num(8, 10)?)
            .ok()
            .filter(|d| (1..=days_in_month(year, month)).contains(d))?;
        // a time after the day (read past) must be one: T10, T10:00 or T10:00:00 (or a space for the T)
        let time_ok = match s.len() {
            10 => true,
            13 | 16 | 19 => {
                matches!(s.get(10..11), Some("T" | " "))
                    && s.char_indices().skip(11).all(|(i, c)| {
                        if i == 13 || i == 16 {
                            c == ':'
                        } else {
                            c.is_ascii_digit()
                        }
                    })
            }
            _ => false,
        };
        (s.get(7..8) == Some("-") && time_ok).then_some(PickedDate {
            year,
            month: Some(month),
            day: Some(day),
        })
    }

    /// `2026`, `2026-08` or `2026-08-14`.
    pub fn iso(&self) -> String {
        match (self.month, self.day) {
            (Some(m), Some(d)) => format!("{:04}-{m:02}-{d:02}", self.year),
            (Some(m), None) => format!("{:04}-{m:02}", self.year),
            _ => format!("{:04}", self.year),
        }
    }

    pub fn precision(&self) -> Precision {
        match (self.month, self.day) {
            (Some(_), Some(_)) => Precision::Day,
            (Some(_), None) => Precision::Month,
            _ => Precision::Year,
        }
    }

    /// The first day the value covers: (year, month, day).
    pub fn first_day(&self) -> (i32, u8, u8) {
        (self.year, self.month.unwrap_or(1), self.day.unwrap_or(1))
    }

    /// The last day the value covers.
    pub fn last_day(&self) -> (i32, u8, u8) {
        let month = self.month.unwrap_or(12);
        (
            self.year,
            month,
            self.day.unwrap_or_else(|| days_in_month(self.year, month)),
        )
    }
}

/// Days in `month` (1–12) of `year` in the Gregorian calendar; 0 for a month that doesn't exist.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}

/// The days of a month laid out in weeks from Monday: `None` before the 1st and after the last
/// day, so the length is a multiple of 7.
pub fn month_grid(year: i32, month: u8) -> Vec<Option<u8>> {
    let first = format!("{year:04}-{month:02}-01");
    // 1970-01-01 was a Thursday: three days after a Monday
    let lead = lightcraft_engine::catalog::stacks::iso_seconds(&first)
        .map_or(0, |s| (s.div_euclid(86_400) + 3).rem_euclid(7) as usize);
    let mut cells: Vec<Option<u8>> = std::iter::repeat_n(None, lead)
        .chain((1..=days_in_month(year, month)).map(Some))
        .collect();
    while !cells.len().is_multiple_of(7) {
        cells.push(None);
    }
    cells
}

/// Whether any day of `date` lies between `min` and `max` (each optional, inclusive).
pub fn in_bounds(date: &PickedDate, min: Option<&PickedDate>, max: Option<&PickedDate>) -> bool {
    min.is_none_or(|m| date.last_day() >= m.first_day())
        && max.is_none_or(|m| date.first_day() <= m.last_day())
}

/// Weekday column headers, Monday first (messages for translation catalogs).
pub const WEEKDAY_SHORT: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// Where the open popup is: what it picks and which page it shows.
#[derive(Clone, Copy, Debug)]
pub(super) struct View {
    pub(super) precision: Precision,
    pub(super) year: i32,
    pub(super) month: u8,
}

impl View {
    /// The view opened on `at`: years kept to 0000–9999 and months to 1–12, whatever a caller's
    /// value holds.
    pub(super) fn open(at: PickedDate, precision: Precision) -> View {
        View {
            precision,
            year: at.year.clamp(0, 9999),
            month: at.month.unwrap_or(1).clamp(1, 12),
        }
    }
}

/// The page before (`forward` false) or after `v`: a month, a year or twelve years. Paging stops at
/// years 0000 and 9999 rather than wrapping or leaving four-digit years.
pub(super) fn step(v: View, forward: bool) -> View {
    let (year, month) = match v.precision {
        Precision::Day => {
            let m = i32::from(v.month) - 1 + if forward { 1 } else { -1 };
            (
                v.year.saturating_add(m.div_euclid(12)),
                u8::try_from(m.rem_euclid(12) + 1).unwrap_or(1),
            )
        }
        Precision::Month => (v.year.saturating_add(if forward { 1 } else { -1 }), v.month),
        Precision::Year => {
            // pages of twelve years (2016–2027); the first and last pages hold the ends
            let page = v
                .year
                .div_euclid(12)
                .saturating_add(if forward { 1 } else { -1 });
            (page.saturating_mul(12), v.month)
        }
    };
    let years = 0..=9999;
    let fits = match v.precision {
        Precision::Year => years.contains(&year) || years.contains(&year.saturating_add(11)),
        _ => years.contains(&year),
    };
    if fits { View { year, month, ..v } } else { v }
}

#[cfg(test)]
mod tests {
    use super::{PickedDate, Precision, View, in_bounds, month_grid, step};
    #[test]
    fn calendar_retains_date_precision_leap_days_and_range_boundaries() {
        assert_eq!(PickedDate::parse("2026").unwrap().iso(), "2026");
        assert_eq!(PickedDate::parse("2026-08").unwrap().iso(), "2026-08");
        assert_eq!(
            PickedDate::parse("2024-02-29T10:30").unwrap().iso(),
            "2024-02-29"
        );
        assert!(PickedDate::parse("2025-02-29").is_none());
        assert_eq!(month_grid(2024, 2).iter().flatten().count(), 29);
        let min = PickedDate::parse("2026-06").unwrap();
        assert!(in_bounds(&PickedDate::year(2026), Some(&min), None));
        assert!(!in_bounds(
            &PickedDate::parse("2026-05").unwrap(),
            Some(&min),
            None
        ));
        let first = View::open(PickedDate::parse("0000-01-01").unwrap(), Precision::Day);
        assert_eq!(step(first, false).year, 0);
        let last = View::open(PickedDate::parse("9999-12-31").unwrap(), Precision::Day);
        assert_eq!(step(last, true).month, 12);
    }
}
