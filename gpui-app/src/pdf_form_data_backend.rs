//! Bounded form/comment data interchange using the original Reader engine formats.
use super::*;
use pdfcraft_engine::DataFormat;
const MAX_DATA_BYTES: u64 = 16 * 1024 * 1024;

impl PdfDocument {
    pub fn import_data_path(&mut self, path: &Path) -> Result<(), String> {
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        if DataFormat::from_extension(extension).is_none() {
            return Err("Choose XFDF, FDF, XML, CSV or text form data".into());
        }
        let bytes = Arc::new(read_bounded(path, MAX_DATA_BYTES)?);
        self.apply(Edit::ImportData { name, bytes })
    }
    pub fn data_bytes(
        &self,
        format: DataFormat,
        comments: bool,
        fields: bool,
    ) -> Result<Vec<u8>, String> {
        let bytes = self
            .session
            .export_data(self.id, format, comments, fields)
            .map_err(|error| error.to_string())?;
        if bytes.len() as u64 > MAX_DATA_BYTES {
            return Err("The form data exceeds the 16 MB output limit".into());
        }
        Ok(bytes)
    }
    pub fn export_data_copy(&self, path: &Path, comments: bool) -> Result<(), String> {
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        let format = DataFormat::from_extension(extension)
            .ok_or("Use a .xfdf, .fdf, .xml, .csv or .txt extension")?;
        if comments && !matches!(format, DataFormat::Xfdf | DataFormat::Fdf) {
            return Err("Export comments as XFDF or FDF".into());
        }
        let bytes = self.data_bytes(format, comments, !comments)?;
        write_new_file(path, &bytes)
    }
    pub fn merge_form_data(paths: &[PathBuf]) -> Result<Vec<u8>, String> {
        if paths.is_empty() || paths.len() > 1000 {
            return Err("Choose between 1 and 1000 data files".into());
        }
        let mut files = Vec::new();
        let mut total = 0;
        for path in paths {
            let extension = path
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(extension.as_str(), "fdf" | "xfdf" | "pdf") {
                return Err("Merge FDF, XFDF or filled PDF forms".into());
            }
            let bytes = read_bounded(path, MAX_DATA_BYTES)?;
            total += bytes.len();
            if total > 128 * 1024 * 1024 {
                return Err("The selected data files exceed 128 MB".into());
            }
            files.push((
                path.file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .into_owned(),
                bytes,
            ));
        }
        let bytes = pdfcraft_engine::merge_data_files(&files)?.into_bytes();
        if bytes.len() as u64 > MAX_DATA_BYTES {
            return Err("The merged spreadsheet exceeds 16 MB".into());
        }
        Ok(bytes)
    }
    pub fn save_form_data(path: &Path, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() as u64 > MAX_DATA_BYTES {
            return Err("The form data exceeds the 16 MB output limit".into());
        }
        write_new_file(path, bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn form() -> PdfDocument {
        let bytes = Session::new()
            .convert_to_pdf("form.txt", &Arc::new(b"Data fixture".to_vec()))
            .unwrap()
            .1;
        let mut doc = PdfDocument::from_bytes("form.pdf", (*bytes).clone(), None).unwrap();
        doc.apply(Edit::AddField {
            page: 0,
            rect: [40., 500., 200., 524.],
            kind: pdfcraft_engine::NewField::Text { multiline: false },
            name: Some("Customer".into()),
        })
        .unwrap();
        doc
    }
    #[test]
    fn all_original_form_data_formats_round_trip_values_with_undo() {
        let mut original = form();
        original
            .apply(Edit::SetFieldValue {
                name: "Customer".into(),
                value: pdfcraft_engine::FieldValue::Text("Ada & Grace".into()),
            })
            .unwrap();
        let original_generation = original.generation();
        for extension in ["xfdf", "fdf", "xml", "csv", "txt"] {
            let format = DataFormat::from_extension(extension).unwrap();
            let bytes = original.data_bytes(format, false, true).unwrap();
            assert!(!bytes.is_empty());
            let mut destination = form();
            destination
                .apply(Edit::ImportData {
                    name: format!("data.{extension}"),
                    bytes: Arc::new(bytes),
                })
                .unwrap();
            assert_eq!(
                destination.form_fields()[0].value,
                vec!["Ada & Grace"],
                "{extension}"
            );
            destination.undo().unwrap();
            assert!(
                destination.form_fields()[0]
                    .value
                    .iter()
                    .all(String::is_empty),
                "{extension}"
            );
        }
        assert_eq!(original.generation(), original_generation);
    }
    #[test]
    fn advanced_form_rules_and_actions_are_retained_in_property_snapshots() {
        use pdfcraft_engine::{
            FieldAction, FieldProps, FieldTrigger,
            form_scripts::{Calculate, Format, Validate},
        };
        let mut doc = form();
        let props = FieldProps {
            format: Some(Format::Number {
                decimals: 2,
                sep: 0,
                neg: 0,
                currency: "$".into(),
                prepend: true,
            }),
            validate: Some(Validate::Range {
                min: Some(0.),
                max: Some(100.),
            }),
            calculate: Some(Calculate::Notation("1 + 2".into())),
            actions: Some(vec![(
                FieldTrigger::OnFocus,
                FieldAction::JavaScript("// Keep newline\nthis.getField('Customer').value;".into()),
            )]),
            ..Default::default()
        };
        doc.apply(Edit::SetFieldProps {
            name: "Customer".into(),
            props: Box::new(props),
        })
        .unwrap();
        let draft = doc.field_draft("Customer", 0).unwrap();
        assert!(draft.validated_props().unwrap().is_none());
        assert!(matches!(draft.format, Format::Number { decimals: 2, .. }));
        assert!(matches!(
            draft.validate,
            Validate::Range {
                min: Some(0.),
                max: Some(100.)
            }
        ));
        assert_eq!(draft.actions.len(), 1);
        assert!(
            matches!(&draft.actions[0].1,FieldAction::JavaScript(script)if script.contains('\n'))
        );
    }
}
