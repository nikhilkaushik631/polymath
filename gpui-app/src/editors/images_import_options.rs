//! Original import-review options and candidate selection rules.
//! Prepared separately while the current native acceptance queue owns the running binary.
use lightcraft_engine::import::ImportCandidate;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ImportReview {
    /// The files / folders that were scanned (shown as the source).
    pub sources: Vec<String>,
    pub candidates: Vec<ImportCandidate>,
    pub checked: Vec<bool>,
    /// Copy into the library (else add in place).
    pub copy: bool,
    /// With `copy`: move instead — the originals are removed from the source once each copy is
    /// verified and catalogued (`library.import` mode `move`).
    pub move_files: bool,
    /// Existing album to add to.
    pub album: Option<u64>,
    /// …or a new album with this name.
    pub new_album: String,
    /// Preset id ("" = none).
    pub preset: String,
    /// Comma-separated keywords.
    pub keywords: String,
    /// Copy: destination folder ("" = the library's Originals/).
    pub destination: String,
    /// Copy: `date` (YYYY/YYYY-MM-DD), `month`, `flat` or `custom` ([`ImportReview::folder_template`]).
    pub organize: String,
    /// Copy, `custom`: the folder template, e.g. `{date:%Y}/{date:%Y%m%d}`.
    pub folder_template: String,
    /// Copy: file-name template for the copies ("" = keep the names).
    pub rename: String,
    /// Metadata preset name ("" = none).
    pub metadata_preset: String,
    /// Copy: raws are copied as DNG.
    pub dng: bool,
    /// Per candidate: the library already has it in Recently Deleted ([`ImportReview::set_trashed`]).
    pub trashed: Vec<bool>,
    /// What to do with those: `restore` (the default: the photo comes back with its edits), `fresh`
    /// (imported as a new photo, the old record deleted) or "" (leave them) — the `onDeleted` param.
    pub on_deleted: String,
    /// The candidate clicked last: where a Shift-click range starts ([`ImportReview::click`]).
    #[serde(skip)]
    pub last_clicked: Option<usize>,
}

/// A candidate's file type, as the review groups them: its format, or its extension when the
/// probe named none (`JPEG` and `JPG` are one type).
fn file_type(c: &ImportCandidate) -> String {
    let f = if c.format.trim().is_empty() {
        std::path::Path::new(&c.path)
            .extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default()
    } else {
        c.format.clone()
    };
    match f.trim().to_uppercase().as_str() {
        "JPEG" => "JPG".into(),
        "TIFF" => "TIF".into(),
        "" => "?".into(),
        other => other.to_string(),
    }
}

impl ImportReview {
    pub fn new(candidates: Vec<ImportCandidate>) -> Self {
        let checked = candidates
            .iter()
            .map(|c| c.duplicate.is_none() && c.error.is_none())
            .collect();
        ImportReview {
            candidates,
            checked,
            on_deleted: "restore".into(),
            ..Default::default()
        }
    }
    /// Mark the candidates whose photo is in Recently Deleted. They are checked when the choice
    /// for them (`on_deleted`) imports them — by default it restores them, so a photo deleted by
    /// mistake comes back by importing its file again (issue #706).
    pub fn set_trashed(&mut self, trashed: Vec<bool>) {
        self.trashed = trashed;
        for i in 0..self.candidates.len() {
            if !self.is_trashed(i) {
                continue;
            }
            let on = self.checked_by_default(i);
            if let Some(c) = self.checked.get_mut(i) {
                *c = on;
            }
        }
    }
    /// Candidate `i` can be checked: a readable file the library doesn't have, or one whose photo
    /// is in Recently Deleted — even with "Leave them", a click picks it (issue #1285).
    pub fn importable(&self, i: usize) -> bool {
        self.candidates
            .get(i)
            .is_some_and(|c| c.error.is_none() && (c.duplicate.is_none() || self.is_trashed(i)))
    }
    /// Candidate `i` is checked by Check All and the file type toggles: with "Leave them", a file in
    /// Recently Deleted is only checked by hand.
    pub fn checked_by_default(&self, i: usize) -> bool {
        self.importable(i) && !(self.is_trashed(i) && self.on_deleted.is_empty())
    }
    /// The file types among the candidates (`ARW`, `JPG`…, upper case, sorted) and how many of each.
    pub fn file_types(&self) -> Vec<(String, usize)> {
        let mut types: std::collections::BTreeMap<String, usize> = Default::default();
        for c in &self.candidates {
            *types.entry(file_type(c)).or_default() += 1;
        }
        types.into_iter().collect()
    }
    /// Any file of type `ty` is checked.
    pub fn type_checked(&self, ty: &str) -> bool {
        self.candidates
            .iter()
            .zip(&self.checked)
            .any(|(c, on)| *on && file_type(c) == ty)
    }
    /// Check (the importable ones) or uncheck every file of type `ty`: the raws only, say, and not
    /// the JPEGs kept beside them (issue #344).
    pub fn check_type(&mut self, ty: &str, on: bool) {
        for i in 0..self.candidates.len() {
            let same = self.candidates.get(i).is_some_and(|c| file_type(c) == ty);
            let importable = self.checked_by_default(i);
            if same && let Some(c) = self.checked.get_mut(i) {
                *c = on && importable;
            }
        }
    }
    /// Candidate `i` is a file whose photo is in Recently Deleted.
    pub fn is_trashed(&self, i: usize) -> bool {
        self.trashed.get(i).copied().unwrap_or(false)
    }
    /// Choose what happens to the files in Recently Deleted (`""`, `restore` or `fresh`); they are
    /// checked once there is a choice and unchecked again without one.
    pub fn set_on_deleted(&mut self, choice: &str) {
        // switching between restore and fresh keeps the user's per-cell choices
        let changed = self.on_deleted.is_empty() != choice.is_empty();
        self.on_deleted = choice.to_string();
        for i in (0..self.candidates.len()).filter(|_| changed) {
            if self.is_trashed(i)
                && let Some(c) = self.checked.get_mut(i)
            {
                *c = !choice.is_empty();
            }
        }
    }
    /// A click on candidate `i` toggles its checkbox. With `shift`, every importable candidate
    /// from the last clicked one to `i` takes `i`'s new state, as in a file manager: click the
    /// first, Shift-click the last, and the whole range is checked (or unchecked).
    pub fn click(&mut self, i: usize, shift: bool) {
        if !self.importable(i) {
            return;
        }
        let Some(on) = self.checked.get(i).map(|c| !c) else {
            return;
        };
        let from = if shift {
            self.last_clicked
                .filter(|a| *a < self.checked.len())
                .unwrap_or(i)
        } else {
            i
        };
        for k in from.min(i)..=from.max(i) {
            if self.importable(k)
                && let Some(c) = self.checked.get_mut(k)
            {
                *c = on;
            }
        }
        self.last_clicked = Some(i);
    }
    pub fn selected_paths(&self) -> Vec<String> {
        self.candidates
            .iter()
            .zip(&self.checked)
            .enumerate()
            .filter(|(i, (_, on))| **on && self.importable(*i))
            .map(|(_, (c, _))| c.path.clone())
            .collect()
    }
    /// The `organize` param of `library.import` (`None` = the default, by day); an unusable
    /// custom folder template is an error.
    pub fn organize_param(&self) -> Result<Option<String>, String> {
        match self.organize.as_str() {
            "" => Ok(None),
            "custom" => {
                let t = self.folder_template.trim();
                if let Some(e) = lightcraft_engine::rename::folder_template_error(t) {
                    return Err(e);
                }
                // a plain folder name ("Imports") is a one-level template too
                Ok(Some(if t.contains(['{', '/', '\\']) {
                    t.to_string()
                } else {
                    format!("{t}/")
                }))
            }
            o => Ok(Some(o.to_string())),
        }
    }
    fn keywords(&self) -> Vec<String> {
        self.keywords
            .split(',')
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .map(str::to_string)
            .collect()
    }
}

impl ImportReview {
    /// The engine creates a requested new album in the same undo transaction as the
    /// first successfully committed batch.
    pub(super) fn params(&self) -> Result<Value, String> {
        if self.selected_paths().is_empty() {
            return Err("No photos selected".into());
        }
        let mode = match (self.copy, self.move_files) {
            (false, _) => "add",
            (true, false) => "copy",
            (true, true) => "move",
        };
        let mut params = json!({"mode":mode,"keywords":self.keywords()});
        if !self.on_deleted.is_empty() {
            params["onDeleted"] = json!(self.on_deleted);
        }
        if let Some(album) = self.album {
            params["album"] = json!(album);
        } else if !self.new_album.trim().is_empty() {
            params["albumName"] = json!(self.new_album.trim());
        }
        if !self.preset.is_empty() {
            params["preset"] = json!(self.preset);
        }
        if !self.metadata_preset.is_empty() {
            params["metadataPreset"] = json!(self.metadata_preset);
        }
        if self.copy {
            if !self.destination.trim().is_empty() {
                params["destination"] = json!(self.destination.trim());
            }
            if let Some(organize) = self.organize_param()? {
                params["organize"] = json!(organize);
            }
            if !self.rename.trim().is_empty() {
                params["rename"] = json!(self.rename.trim());
                params["renameStart"] = json!(1);
            }
            if self.dng && !self.move_files {
                params["dng"] = json!(true);
            }
        }
        Ok(params)
    }
}
#[cfg(test)]
mod tests {
    use super::{ImportCandidate, ImportReview};
    #[test]
    fn import_review_does_not_reselect_live_duplicates_but_can_restore_deleted_photos() {
        let candidates = vec![
            ImportCandidate {
                path: "new.jpg".into(),
                format: "JPEG".into(),
                ..Default::default()
            },
            ImportCandidate {
                path: "live.jpg".into(),
                format: "JPEG".into(),
                duplicate: Some("path".into()),
                existing: Some(1),
                ..Default::default()
            },
            ImportCandidate {
                path: "deleted.jpg".into(),
                format: "JPEG".into(),
                duplicate: Some("path".into()),
                existing: Some(2),
                ..Default::default()
            },
            ImportCandidate {
                path: "bad.jpg".into(),
                format: "JPEG".into(),
                error: Some("Unreadable".into()),
                ..Default::default()
            },
        ];
        let mut review = ImportReview::new(candidates);
        review.set_trashed(vec![false, false, true, false]);
        assert_eq!(review.selected_paths(), ["new.jpg", "deleted.jpg"]);
        review.set_on_deleted("");
        review.check_type("JPG", true);
        assert_eq!(review.selected_paths(), ["new.jpg"]);
        review.click(2, true);
        assert_eq!(review.selected_paths(), ["new.jpg", "deleted.jpg"]);
        review.set_on_deleted("restore");
        assert_eq!(review.params().unwrap()["mode"], "add");
        assert_eq!(review.params().unwrap()["onDeleted"], "restore");
    }
}
