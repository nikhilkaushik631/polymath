//! Read-only page geometry. Coordinate conventions are explicit because the raw boxes
//! deliberately differ from the automation API's usual top-left display coordinates.

use crate::Automation;
use crate::error::{Result, ToolError};
use crate::json::Args;
use serde_json::{Value, json};

const DEFAULT_LIMIT: usize = 100;
const MAX_LIMIT: usize = 1000;

impl Automation {
    pub(crate) fn doc_page_geometry(&self, args: &Args) -> Result<Value> {
        let offset = usize::try_from(args.opt_int("offset")?.unwrap_or(0)).map_err(|_| ToolError::InvalidArgs("offset must be 0 or more".into()))?;
        let limit = usize::try_from(args.opt_int("limit")?.unwrap_or(DEFAULT_LIMIT as i64))
            .ok()
            .filter(|limit| (1..=MAX_LIMIT).contains(limit))
            .ok_or_else(|| ToolError::InvalidArgs(format!("limit must be from 1 to {MAX_LIMIT}")))?;
        let doc = self.doc(args)?;
        let total = doc.info.pages.len();
        // Bound the JSON response. The engine inspects the working page tree as a whole;
        // an exhausted offset needs no inspection and never wraps the next offset.
        let end = offset.saturating_add(limit).min(total);
        let rows: Vec<Value> = if offset < total {
            doc.page_geometry()
                .into_iter()
                .skip(offset)
                .take(limit)
                .map(|row| {
                    json!({
                        "physical_page": row.physical_page,
                        "label": row.label,
                        "rotation": row.rotation,
                        "user_unit": row.user_unit,
                        "raw_media_box": row.raw_media_box,
                        "raw_crop_box": row.raw_crop_box,
                        "media_box": row.media_box,
                        "crop_box": row.crop_box,
                        "paper_points": row.paper_points,
                        "visible_points": row.visible_points,
                        "crop_defaulted": row.crop_defaulted,
                        "unavailable_reason": row.unavailable_reason,
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        Ok(json!({
            "doc": doc.id.0,
            "page_count": total,
            "offset": offset,
            "limit": limit,
            "next": (end < total).then_some(end),
            "units": {
                "paper_points": "physical points (1/72 inch), including UserUnit and rotation",
                "visible_points": "physical points (1/72 inch), including UserUnit and rotation",
                "boxes": "unrotated PDF user-space coordinates [x_min, y_min, x_max, y_max]; raw boxes retain declared order",
                "rotation": "clockwise degrees",
                "user_unit": "physical points per user-space unit"
            },
            "pages": rows,
        }))
    }
}
