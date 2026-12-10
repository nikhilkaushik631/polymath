//! Bounded front/back scan assembly. Source documents and their histories stay untouched.

use crate::{CombineSource, Combined, EditError, FieldConflicts, Session, guard, open_source_with};

/// Maximum size of either source before parsing (128 MiB).
pub const MAX_INTERLEAVE_SOURCE_BYTES: usize = 128 * 1024 * 1024;
/// Maximum combined selected pages, and maximum pages in either source.
pub const MAX_INTERLEAVE_PAGES: usize = 10_000;
/// Bound the page range before its parser expands it.
pub const MAX_INTERLEAVE_RANGE_BYTES: usize = 4096;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InterleaveOptions {
    /// Reverse the selected back pages before alternating them with the fronts.
    pub reverse_back: bool,
    /// Explicitly retain unmatched pages at the end. Otherwise unequal counts are refused.
    pub append_remainder: bool,
}

/// Alternating `(source, page)` pairs: source 0 is fronts, source 1 backs; pages are zero-based.
/// The same plan drives UI previews and execution. Selections retain their supplied order.
pub fn interleave_plan(fronts: &[usize], backs: &[usize], options: InterleaveOptions) -> Result<Vec<(usize, usize)>, EditError> {
    if fronts.is_empty() || backs.is_empty() {
        return Err(EditError::Invalid("Choose at least one front page and one back page".into()));
    }
    let total = fronts
        .len()
        .checked_add(backs.len())
        .filter(|n| *n <= MAX_INTERLEAVE_PAGES)
        .ok_or_else(|| EditError::Invalid("Interleaving is limited to 10000 selected pages".into()))?;
    if fronts.iter().chain(backs).any(|p| *p >= MAX_INTERLEAVE_PAGES) {
        return Err(EditError::Invalid("Interleave page indices must be below 10000".into()));
    }
    if !options.append_remainder && fronts.len() != backs.len() {
        return Err(EditError::Invalid(format!(
            "Fronts have {} pages and backs have {}; choose matching ranges or enable Append remaining pages",
            fronts.len(),
            backs.len()
        )));
    }
    let mut plan = Vec::with_capacity(total);
    for i in 0..fronts.len().max(backs.len()) {
        if let Some(page) = fronts.get(i) {
            plan.push((0, *page));
        }
        let back = if options.reverse_back { backs.len().checked_sub(i.saturating_add(1)).and_then(|at| backs.get(at)) } else { backs.get(i) };
        if let Some(page) = back {
            plan.push((1, *page));
        }
    }
    Ok(plan)
}

/// Expand numeric ranges in bounded spans, shared by preview and execution.
/// Missing/blank ranges select every page; a separator-only or empty source is refused.
pub fn interleave_selection(count: usize, range: Option<&str>) -> Result<Vec<usize>, EditError> {
    if count == 0 || count > MAX_INTERLEAVE_PAGES {
        return Err(EditError::Invalid("Interleave sources must have between 1 and 10000 pages".into()));
    }
    if range.is_some_and(|r| r.len() > MAX_INTERLEAVE_RANGE_BYTES) {
        return Err(EditError::Invalid("Page range must not exceed 4096 bytes".into()));
    }
    let Some(range) = range.map(str::trim).filter(|r| !r.is_empty()) else { return Ok((0..count).collect()) };
    let mut selected = Vec::new();
    for part in range.split([',', ';']).map(str::trim).filter(|p| !p.is_empty()) {
        let span =
            crate::print::select_pages(count, Some(part), &[], crate::print::Subset::All, false).map_err(|e| EditError::Invalid(e.to_string()))?;
        if selected.len().saturating_add(span.len()) > MAX_INTERLEAVE_PAGES {
            return Err(EditError::Invalid("Interleaving is limited to 10000 selected pages".into()));
        }
        selected.extend(span);
    }
    if selected.is_empty() {
        return Err(EditError::Invalid("Choose at least one page from each source".into()));
    }
    Ok(selected)
}

impl Session {
    /// Interleave two PDF sources into a new unencrypted PDF. Each source is parsed and copied
    /// once; borrowed grouped page runs preserve fields, links and one bookmark per source.
    /// Passwords follow Combine's extraction-permission checks and are never placed in output.
    /// No source document, source bytes, session state or history is mutated.
    pub fn interleave_reporting(
        &self,
        sources: &[CombineSource; 2],
        passwords: &[Option<&str>; 2],
        options: InterleaveOptions,
        field_conflicts: FieldConflicts,
    ) -> Result<Combined, EditError> {
        self.interleave_reporting_while(sources, passwords, options, field_conflicts, || true)
    }

    /// Cooperative cancellation between stages; parsing, combining and encoding cannot be
    /// interrupted mid-stage. A cancelled operation returns no completed output.
    pub fn interleave_reporting_while(
        &self,
        sources: &[CombineSource; 2],
        passwords: &[Option<&str>; 2],
        options: InterleaveOptions,
        field_conflicts: FieldConflicts,
        mut continue_work: impl FnMut() -> bool,
    ) -> Result<Combined, EditError> {
        let mut check = || if continue_work() { Ok(()) } else { Err(EditError::Cancelled) };
        check()?;
        for (name, bytes, range) in sources {
            if bytes.len() > MAX_INTERLEAVE_SOURCE_BYTES {
                return Err(EditError::Invalid(format!("{name}: interleave sources must not exceed 128 MiB")));
            }
            if range.as_ref().is_some_and(|r| r.len() > MAX_INTERLEAVE_RANGE_BYTES) {
                return Err(EditError::Invalid(format!("{name}: page range must not exceed 4096 bytes")));
            }
        }
        guard(|| {
            let fronts = open_source_with(&sources[0].0, &sources[0].1, passwords[0])?;
            check()?;
            let backs = open_source_with(&sources[1].0, &sources[1].1, passwords[1])?;
            check()?;
            let docs = [fronts, backs];
            let mut selections = [Vec::new(), Vec::new()];
            for ((source, doc), selected) in sources.iter().zip(&docs).zip(&mut selections) {
                let count = pdfcraft_organize::page_count(doc)?;
                *selected = interleave_selection(count, source.2.as_deref()).map_err(|e| EditError::Invalid(format!("{}: {e}", source.0)))?;
                check()?;
            }
            let plan = interleave_plan(&selections[0], &selections[1], options)?;
            let single_pages: Vec<[usize; 1]> = plan.iter().map(|(_, page)| [*page]).collect();
            let mut runs = Vec::with_capacity(plan.len());
            for ((source, _), page) in plan.iter().zip(&single_pages) {
                check()?;
                let doc = docs.get(*source).ok_or_else(|| EditError::Invalid("Invalid interleave source".into()))?;
                let name = sources.get(*source).ok_or_else(|| EditError::Invalid("Invalid interleave source".into()))?;
                runs.push((*source, name.0.as_str(), doc, Some(page.as_slice())));
            }
            check()?;
            let out = pdfcraft_organize::combine_grouped_with(&runs, field_conflicts)?;
            check()?;
            let bytes = self.write_new(&out.doc)?;
            check()?;
            Ok(Combined { bytes, renamed_fields: out.renamed_fields })
        })
        .map_err(EditError::Write)?
    }
}

#[cfg(test)]
mod tests;
