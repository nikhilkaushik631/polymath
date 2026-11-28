//! Polymath's Android host imports selected documents into its private working library.
use super::*;
use crate::FileDialog;
use polymath_android_platform::request;

fn pick(dialog: FileDialog, kind: &str, multiple: bool) -> Option<Vec<PathBuf>> {
    let extensions: Vec<_> = dialog
        .filters
        .iter()
        .flat_map(|f| f.extensions.iter())
        .collect();
    let value = request(
        "pick",
        serde_json::json!({
            "kind": kind, "multiple": multiple, "title": dialog.title,
            "name": dialog.file_name, "extensions": extensions,
        }),
    )
    .ok()?;
    Some(
        value
            .as_array()?
            .iter()
            .filter_map(|p| p.as_str().map(PathBuf::from))
            .collect(),
    )
}
impl FilePickerDialogImpl for FileDialog {
    fn pick_file(self) -> Option<PathBuf> {
        pick(self, "open", false)?.into_iter().next()
    }
    fn pick_files(self) -> Option<Vec<PathBuf>> {
        pick(self, "open", true)
    }
}
impl FileSaveDialogImpl for FileDialog {
    fn save_file(self) -> Option<PathBuf> {
        pick(self, "save", false)?.into_iter().next()
    }
}
impl FolderPickerDialogImpl for FileDialog {
    fn pick_folder(self) -> Option<PathBuf> {
        pick(self, "folder", false)?.into_iter().next()
    }
    fn pick_folders(self) -> Option<Vec<PathBuf>> {
        pick(self, "folder", true)
    }
}
impl AsyncFilePickerDialogImpl for FileDialog {
    fn pick_file_async(self) -> DialogFutureType<Option<FileHandle>> {
        Box::pin(async move { FilePickerDialogImpl::pick_file(self).map(FileHandle::wrap) })
    }
    fn pick_files_async(self) -> DialogFutureType<Option<Vec<FileHandle>>> {
        Box::pin(async move {
            FilePickerDialogImpl::pick_files(self)
                .map(|paths| paths.into_iter().map(FileHandle::wrap).collect())
        })
    }
}
impl AsyncFileSaveDialogImpl for FileDialog {
    fn save_file_async(self) -> DialogFutureType<Option<FileHandle>> {
        Box::pin(async move { FileSaveDialogImpl::save_file(self).map(FileHandle::wrap) })
    }
}
impl AsyncFolderPickerDialogImpl for FileDialog {
    fn pick_folder_async(self) -> DialogFutureType<Option<FileHandle>> {
        Box::pin(async move { FolderPickerDialogImpl::pick_folder(self).map(FileHandle::wrap) })
    }
    fn pick_folders_async(self) -> DialogFutureType<Option<Vec<FileHandle>>> {
        Box::pin(async move {
            FolderPickerDialogImpl::pick_folders(self)
                .map(|paths| paths.into_iter().map(FileHandle::wrap).collect())
        })
    }
}
impl MessageDialogImpl for crate::MessageDialog {
    fn show(self) -> MessageDialogResult {
        use crate::MessageButtons as B;
        let buttons: Vec<(String, MessageDialogResult)> = match self.buttons {
            B::Ok => vec![("OK".into(), MessageDialogResult::Ok)],
            B::OkCancel => vec![
                ("OK".into(), MessageDialogResult::Ok),
                ("Cancel".into(), MessageDialogResult::Cancel),
            ],
            B::YesNo => vec![
                ("Yes".into(), MessageDialogResult::Yes),
                ("No".into(), MessageDialogResult::No),
            ],
            B::YesNoCancel => vec![
                ("Yes".into(), MessageDialogResult::Yes),
                ("No".into(), MessageDialogResult::No),
                ("Cancel".into(), MessageDialogResult::Cancel),
            ],
            B::OkCustom(a) => vec![(a.clone(), MessageDialogResult::Custom(a))],
            B::OkCancelCustom(a, b) => vec![
                (a.clone(), MessageDialogResult::Custom(a)),
                (b.clone(), MessageDialogResult::Custom(b)),
            ],
            B::YesNoCancelCustom(a, b, c) => vec![
                (a.clone(), MessageDialogResult::Custom(a)),
                (b.clone(), MessageDialogResult::Custom(b)),
                (c.clone(), MessageDialogResult::Custom(c)),
            ],
        };
        let labels: Vec<_> = buttons.iter().map(|(label, _)| label).collect();
        let result = request(
            "message",
            serde_json::json!({"title":self.title, "message":self.description, "buttons":labels}),
        );
        result
            .ok()
            .and_then(|v| v.as_u64())
            .and_then(|i| buttons.get(i as usize))
            .map(|(_, result)| result.clone())
            .unwrap_or(MessageDialogResult::Cancel)
    }
}
impl AsyncMessageDialogImpl for crate::MessageDialog {
    fn show_async(self) -> DialogFutureType<MessageDialogResult> {
        Box::pin(async move { MessageDialogImpl::show(self) })
    }
}
