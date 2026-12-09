//! Physical odd/even extraction, preserving the source and the generic extractor's file policy.

use crate::error::{Result, ToolError};
use crate::{Args, Automation};
use serde_json::{Value, json};

const MAX_SELECTED_PAGES: usize = 100_000;

impl Automation {
    pub(crate) fn page_extract_subset(&mut self, args: &Args) -> Result<Value> {
        let count = self.doc(args)?.info.pages.len();
        let subset = args.opt_str("subset")?.unwrap_or("odd");
        if !matches!(subset, "all" | "odd" | "even") {
            return Err(ToolError::InvalidArgs("subset must be all, odd or even".into()));
        }
        // Bound caller-supplied selection before the integer helper allocates a copy.
        if args.get("pages").and_then(Value::as_array).is_some_and(|pages| pages.len() > MAX_SELECTED_PAGES) {
            return Err(ToolError::InvalidArgs("pages may contain at most 100000 entries".into()));
        }
        let matches = |index: usize| match subset {
            "odd" => index % 2 == 0,
            "even" => index % 2 == 1,
            _ => true,
        };
        let mut selected = match args.get("pages") {
            Some(_) => self.pages(args, "pages")?.into_iter().filter(|index| matches(*index)).collect::<Vec<_>>(),
            None => (0..count).filter(|index| matches(*index)).take(MAX_SELECTED_PAGES + 1).collect(),
        };
        selected.sort_unstable();
        selected.dedup();
        if selected.is_empty() {
            return Err(ToolError::InvalidArgs("the selected physical page subset is empty".into()));
        }
        if selected.len() > MAX_SELECTED_PAGES {
            return Err(ToolError::InvalidArgs("the selected subset exceeds 100000 pages; narrow pages".into()));
        }
        let mut forwarded = args.0.as_object().cloned().ok_or_else(|| ToolError::InvalidArgs("arguments must be an object".into()))?;
        forwarded.remove("subset");
        forwarded.insert("pages".into(), json!(selected.iter().map(|index| index + 1).collect::<Vec<_>>()));
        // This preset never deletes, including an extract delivered as an unsaved document.
        forwarded.insert("delete".into(), Value::Bool(false));
        self.page_extract(&Args(&Value::Object(forwarded)))
    }
}
