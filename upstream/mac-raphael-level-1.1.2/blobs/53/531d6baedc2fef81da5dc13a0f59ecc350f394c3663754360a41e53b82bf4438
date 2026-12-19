//! Fixed date preset over the existing undoable header/footer edit.

use crate::Automation;
use crate::error::{Result, ToolError};
use crate::json::Args;
use pdfcraft_engine::{Edit, FontFamily, HeaderFooter, date_stamp::is_valid_iso_date};
use serde_json::{Value, json};

impl Automation {
    pub(crate) fn add_date(&mut self, a: &Args) -> Result<Value> {
        let count = self.doc(a)?.info.pages.len();
        let pages = match a.get("pages") {
            Some(value) => {
                let list = value
                    .as_array()
                    .filter(|list| !list.is_empty() && list.len() <= 10_000)
                    .ok_or_else(|| Args::wrong("pages", "an array of 1 to 10000 unique page numbers"))?;
                let pages = self.pages(a, "pages")?;
                if pages.iter().copied().collect::<std::collections::BTreeSet<_>>().len() != list.len() {
                    return Err(Args::wrong("pages", "unique page numbers"));
                }
                pages
            }
            None => (0..count).collect(),
        };
        let position = match a.opt_str("position")?.unwrap_or("footer_right") {
            "header_left" => 0,
            "header_center" => 1,
            "header_right" => 2,
            "footer_left" => 3,
            "footer_center" => 4,
            "footer_right" => 5,
            _ => return Err(Args::wrong("position", "header_left, header_center, header_right, footer_left, footer_center or footer_right")),
        };
        let mut settings = HeaderFooter::default();
        settings.font = match a.opt_str("font")? {
            None | Some("Helvetica") => FontFamily::Helvetica,
            Some("Times") => FontFamily::Times,
            Some("Courier") => FontFamily::Courier,
            _ => return Err(Args::wrong("font", "Helvetica, Times or Courier")),
        };
        if let Some(size) = a.opt_num("font_size")? {
            if !(4.0..=72.0).contains(&size) {
                return Err(Args::wrong("font_size", "between 4 and 72 points"));
            }
            settings.font_size = size;
        }
        if let Some(value) = a.get("margins") {
            let values = value
                .as_array()
                .filter(|values| values.len() == 4)
                .ok_or_else(|| Args::wrong("margins", "four numbers: top, bottom, left, right in points"))?;
            for (slot, value) in settings.margins.iter_mut().zip(values) {
                *slot = value
                    .as_f64()
                    .filter(|value| value.is_finite() && (0.0..=720.0).contains(value))
                    .ok_or_else(|| Args::wrong("margins", "four numbers between 0 and 720 points"))?;
            }
        }
        if let Some(color) = a.opt_str("color")? {
            if color.len() > 16 {
                return Err(Args::wrong("color", "a colour name or #RRGGBB, at most 16 bytes"));
            }
            settings.color = crate::comments::parse_color(color)?;
        }
        settings.underline = a.opt_bool("underline")?.unwrap_or(false);
        let (date, offset) = match a.opt_str("date")? {
            Some(date) => {
                if !is_valid_iso_date(date) {
                    return Err(Args::wrong("date", "a valid YYYY-MM-DD date in years 0001 through 9999"));
                }
                (date.to_owned(), None)
            }
            None => {
                let (date, offset) = self
                    .session
                    .date_snapshot()
                    .ok_or_else(|| ToolError::Failed("Device date unavailable. Supply a valid date in YYYY-MM-DD format.".into()))?;
                (date, Some(offset))
            }
        };
        if let Some(slot) = settings.text.get_mut(position) {
            slot.clone_from(&date);
        }
        let mut out = self.apply(a, Edit::AddHeaderFooter { pages, settings, replace: false })?;
        out["date"] = json!(date);
        out["utc_offset_seconds"] = json!(offset);
        Ok(out)
    }
}
