use gpui::{AssetSource, SharedString};
use std::borrow::Cow;
pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let data: &'static [u8] = match path {
            "icons/home.svg" => include_bytes!("../../assets/icons/home.svg"),
            "icons/reader.svg" => include_bytes!("../../assets/icons/reader.svg"),
            "icons/writer.svg" => include_bytes!("../../assets/icons/writer.svg"),
            "icons/sheets.svg" => include_bytes!("../../assets/icons/sheets.svg"),
            "icons/slides.svg" => include_bytes!("../../assets/icons/slides.svg"),
            "icons/images.svg" => include_bytes!("../../assets/icons/images.svg"),
            "icons/video.svg" => include_bytes!("../../assets/icons/video.svg"),
            "icons/tools.svg" => include_bytes!("../../assets/icons/tools.svg"),
            "icons/compress.svg" => include_bytes!("../../assets/icons/compress.svg"),
            "icons/whiteboard.svg" => include_bytes!("../../assets/icons/whiteboard.svg"),
            "icons/music.svg" => include_bytes!("../../assets/icons/music.svg"),
            "icons/archive.svg" => include_bytes!("../../assets/icons/archive.svg"),
            "icons/accessibility.svg" => {
                include_bytes!("../../../reader/assets/icons/accessibility.svg")
            }
            "icons/align-center.svg" => {
                include_bytes!("../../../reader/assets/icons/align-center.svg")
            }
            "icons/align-justify.svg" => {
                include_bytes!("../../../reader/assets/icons/align-justify.svg")
            }
            "icons/align-left.svg" => include_bytes!("../../../reader/assets/icons/align-left.svg"),
            "icons/align-right.svg" => {
                include_bytes!("../../../reader/assets/icons/align-right.svg")
            }
            "icons/app-window.svg" => include_bytes!("../../../reader/assets/icons/app-window.svg"),
            "icons/arrow-left-right.svg" => {
                include_bytes!("../../../reader/assets/icons/arrow-left-right.svg")
            }
            "icons/arrow-up-down.svg" => {
                include_bytes!("../../../reader/assets/icons/arrow-up-down.svg")
            }
            "icons/arrow-up-right.svg" => {
                include_bytes!("../../../reader/assets/icons/arrow-up-right.svg")
            }
            "icons/badge-check.svg" => {
                include_bytes!("../../../reader/assets/icons/badge-check.svg")
            }
            "icons/bandage.svg" => include_bytes!("../../../reader/assets/icons/bandage.svg"),
            "icons/bell.svg" => include_bytes!("../../../reader/assets/icons/bell.svg"),
            "icons/blend.svg" => include_bytes!("../../../reader/assets/icons/blend.svg"),
            "icons/bold.svg" => include_bytes!("../../../reader/assets/icons/bold.svg"),
            "icons/book-open.svg" => include_bytes!("../../../reader/assets/icons/book-open.svg"),
            "icons/bookmark-plus.svg" => {
                include_bytes!("../../../reader/assets/icons/bookmark-plus.svg")
            }
            "icons/bookmark.svg" => include_bytes!("../../../reader/assets/icons/bookmark.svg"),
            "icons/braces.svg" => include_bytes!("../../../reader/assets/icons/braces.svg"),
            "icons/brush-cleaning.svg" => {
                include_bytes!("../../../reader/assets/icons/brush-cleaning.svg")
            }
            "icons/brush.svg" => include_bytes!("../../../reader/assets/icons/brush.svg"),
            "icons/camera.svg" => include_bytes!("../../../reader/assets/icons/camera.svg"),
            "icons/check-circle-2.svg" => {
                include_bytes!("../../../reader/assets/icons/check-circle-2.svg")
            }
            "icons/check.svg" => include_bytes!("../../../reader/assets/icons/check.svg"),
            "icons/chevron-down.svg" => {
                include_bytes!("../../../reader/assets/icons/chevron-down.svg")
            }
            "icons/chevron-left.svg" => {
                include_bytes!("../../../reader/assets/icons/chevron-left.svg")
            }
            "icons/chevron-right.svg" => {
                include_bytes!("../../../reader/assets/icons/chevron-right.svg")
            }
            "icons/chevron-up.svg" => include_bytes!("../../../reader/assets/icons/chevron-up.svg"),
            "icons/chevrons-left.svg" => {
                include_bytes!("../../../reader/assets/icons/chevrons-left.svg")
            }
            "icons/chevrons-right.svg" => {
                include_bytes!("../../../reader/assets/icons/chevrons-right.svg")
            }
            "icons/circle-check.svg" => {
                include_bytes!("../../../reader/assets/icons/circle-check.svg")
            }
            "icons/circle-dashed.svg" => {
                include_bytes!("../../../reader/assets/icons/circle-dashed.svg")
            }
            "icons/circle-dot.svg" => include_bytes!("../../../reader/assets/icons/circle-dot.svg"),
            "icons/circle-help.svg" => {
                include_bytes!("../../../reader/assets/icons/circle-help.svg")
            }
            "icons/circle-x.svg" => include_bytes!("../../../reader/assets/icons/circle-x.svg"),
            "icons/circle.svg" => include_bytes!("../../../reader/assets/icons/circle.svg"),
            "icons/clipboard-paste.svg" => {
                include_bytes!("../../../reader/assets/icons/clipboard-paste.svg")
            }
            "icons/clock-3.svg" => include_bytes!("../../../reader/assets/icons/clock-3.svg"),
            "icons/clock.svg" => include_bytes!("../../../reader/assets/icons/clock.svg"),
            "icons/cloud-upload.svg" => {
                include_bytes!("../../../reader/assets/icons/cloud-upload.svg")
            }
            "icons/cloud.svg" => include_bytes!("../../../reader/assets/icons/cloud.svg"),
            "icons/code-xml.svg" => include_bytes!("../../../reader/assets/icons/code-xml.svg"),
            "icons/columns-2.svg" => include_bytes!("../../../reader/assets/icons/columns-2.svg"),
            "icons/columns-3.svg" => include_bytes!("../../../reader/assets/icons/columns-3.svg"),
            "icons/compass.svg" => include_bytes!("../../../reader/assets/icons/compass.svg"),
            "icons/contrast.svg" => include_bytes!("../../../reader/assets/icons/contrast.svg"),
            "icons/copy-plus.svg" => include_bytes!("../../../reader/assets/icons/copy-plus.svg"),
            "icons/copy.svg" => include_bytes!("../../../reader/assets/icons/copy.svg"),
            "icons/crop.svg" => include_bytes!("../../../reader/assets/icons/crop.svg"),
            "icons/droplet.svg" => include_bytes!("../../../reader/assets/icons/droplet.svg"),
            "icons/ellipsis-vertical.svg" => {
                include_bytes!("../../../reader/assets/icons/ellipsis-vertical.svg")
            }
            "icons/ellipsis.svg" => include_bytes!("../../../reader/assets/icons/ellipsis.svg"),
            "icons/eraser.svg" => include_bytes!("../../../reader/assets/icons/eraser.svg"),
            "icons/external-link.svg" => {
                include_bytes!("../../../reader/assets/icons/external-link.svg")
            }
            "icons/eye-off.svg" => include_bytes!("../../../reader/assets/icons/eye-off.svg"),
            "icons/eye.svg" => include_bytes!("../../../reader/assets/icons/eye.svg"),
            "icons/file-check.svg" => include_bytes!("../../../reader/assets/icons/file-check.svg"),
            "icons/file-code.svg" => include_bytes!("../../../reader/assets/icons/file-code.svg"),
            "icons/file-down.svg" => include_bytes!("../../../reader/assets/icons/file-down.svg"),
            "icons/file-input.svg" => include_bytes!("../../../reader/assets/icons/file-input.svg"),
            "icons/file-lock-2.svg" => {
                include_bytes!("../../../reader/assets/icons/file-lock-2.svg")
            }
            "icons/file-minus.svg" => include_bytes!("../../../reader/assets/icons/file-minus.svg"),
            "icons/file-output.svg" => {
                include_bytes!("../../../reader/assets/icons/file-output.svg")
            }
            "icons/file-pen-line.svg" => {
                include_bytes!("../../../reader/assets/icons/file-pen-line.svg")
            }
            "icons/file-plus-2.svg" => {
                include_bytes!("../../../reader/assets/icons/file-plus-2.svg")
            }
            "icons/file-plus.svg" => include_bytes!("../../../reader/assets/icons/file-plus.svg"),
            "icons/file-scan.svg" => include_bytes!("../../../reader/assets/icons/file-scan.svg"),
            "icons/file-search.svg" => {
                include_bytes!("../../../reader/assets/icons/file-search.svg")
            }
            "icons/file-spreadsheet.svg" => {
                include_bytes!("../../../reader/assets/icons/file-spreadsheet.svg")
            }
            "icons/file-symlink.svg" => {
                include_bytes!("../../../reader/assets/icons/file-symlink.svg")
            }
            "icons/file-text.svg" => include_bytes!("../../../reader/assets/icons/file-text.svg"),
            "icons/file-x.svg" => include_bytes!("../../../reader/assets/icons/file-x.svg"),
            "icons/files.svg" => include_bytes!("../../../reader/assets/icons/files.svg"),
            "icons/film.svg" => include_bytes!("../../../reader/assets/icons/film.svg"),
            "icons/filter.svg" => include_bytes!("../../../reader/assets/icons/filter.svg"),
            "icons/flip-horizontal-2.svg" => {
                include_bytes!("../../../reader/assets/icons/flip-horizontal-2.svg")
            }
            "icons/flip-vertical-2.svg" => {
                include_bytes!("../../../reader/assets/icons/flip-vertical-2.svg")
            }
            "icons/folder-open.svg" => {
                include_bytes!("../../../reader/assets/icons/folder-open.svg")
            }
            "icons/folder-plus.svg" => {
                include_bytes!("../../../reader/assets/icons/folder-plus.svg")
            }
            "icons/folder.svg" => include_bytes!("../../../reader/assets/icons/folder.svg"),
            "icons/gauge.svg" => include_bytes!("../../../reader/assets/icons/gauge.svg"),
            "icons/git-compare.svg" => {
                include_bytes!("../../../reader/assets/icons/git-compare.svg")
            }
            "icons/globe.svg" => include_bytes!("../../../reader/assets/icons/globe.svg"),
            "icons/grid-3x3.svg" => include_bytes!("../../../reader/assets/icons/grid-3x3.svg"),
            "icons/hand.svg" => include_bytes!("../../../reader/assets/icons/hand.svg"),
            "icons/hash.svg" => include_bytes!("../../../reader/assets/icons/hash.svg"),
            "icons/heading.svg" => include_bytes!("../../../reader/assets/icons/heading.svg"),
            "icons/highlighter.svg" => {
                include_bytes!("../../../reader/assets/icons/highlighter.svg")
            }
            "icons/house.svg" => include_bytes!("../../../reader/assets/icons/house.svg"),
            "icons/image-plus.svg" => include_bytes!("../../../reader/assets/icons/image-plus.svg"),
            "icons/image.svg" => include_bytes!("../../../reader/assets/icons/image.svg"),
            "icons/info.svg" => include_bytes!("../../../reader/assets/icons/info.svg"),
            "icons/italic.svg" => include_bytes!("../../../reader/assets/icons/italic.svg"),
            "icons/languages.svg" => include_bytes!("../../../reader/assets/icons/languages.svg"),
            "icons/lasso.svg" => include_bytes!("../../../reader/assets/icons/lasso.svg"),
            "icons/layers.svg" => include_bytes!("../../../reader/assets/icons/layers.svg"),
            "icons/layout-grid.svg" => {
                include_bytes!("../../../reader/assets/icons/layout-grid.svg")
            }
            "icons/link-2.svg" => include_bytes!("../../../reader/assets/icons/link-2.svg"),
            "icons/link.svg" => include_bytes!("../../../reader/assets/icons/link.svg"),
            "icons/list-checks.svg" => {
                include_bytes!("../../../reader/assets/icons/list-checks.svg")
            }
            "icons/list-ordered.svg" => {
                include_bytes!("../../../reader/assets/icons/list-ordered.svg")
            }
            "icons/list.svg" => include_bytes!("../../../reader/assets/icons/list.svg"),
            "icons/lock-open.svg" => include_bytes!("../../../reader/assets/icons/lock-open.svg"),
            "icons/lock.svg" => include_bytes!("../../../reader/assets/icons/lock.svg"),
            "icons/maximize-2.svg" => include_bytes!("../../../reader/assets/icons/maximize-2.svg"),
            "icons/maximize.svg" => include_bytes!("../../../reader/assets/icons/maximize.svg"),
            "icons/message-circle-reply.svg" => {
                include_bytes!("../../../reader/assets/icons/message-circle-reply.svg")
            }
            "icons/message-square-plus.svg" => {
                include_bytes!("../../../reader/assets/icons/message-square-plus.svg")
            }
            "icons/message-square-quote.svg" => {
                include_bytes!("../../../reader/assets/icons/message-square-quote.svg")
            }
            "icons/message-square-text.svg" => {
                include_bytes!("../../../reader/assets/icons/message-square-text.svg")
            }
            "icons/message-square.svg" => {
                include_bytes!("../../../reader/assets/icons/message-square.svg")
            }
            "icons/messages-square.svg" => {
                include_bytes!("../../../reader/assets/icons/messages-square.svg")
            }
            "icons/mic.svg" => include_bytes!("../../../reader/assets/icons/mic.svg"),
            "icons/minimize.svg" => include_bytes!("../../../reader/assets/icons/minimize.svg"),
            "icons/minus.svg" => include_bytes!("../../../reader/assets/icons/minus.svg"),
            "icons/moon.svg" => include_bytes!("../../../reader/assets/icons/moon.svg"),
            "icons/mouse-pointer-2.svg" => {
                include_bytes!("../../../reader/assets/icons/mouse-pointer-2.svg")
            }
            "icons/move-right.svg" => include_bytes!("../../../reader/assets/icons/move-right.svg"),
            "icons/move.svg" => include_bytes!("../../../reader/assets/icons/move.svg"),
            "icons/navigation.svg" => include_bytes!("../../../reader/assets/icons/navigation.svg"),
            "icons/paint-bucket.svg" => {
                include_bytes!("../../../reader/assets/icons/paint-bucket.svg")
            }
            "icons/palette.svg" => include_bytes!("../../../reader/assets/icons/palette.svg"),
            "icons/panel-left.svg" => include_bytes!("../../../reader/assets/icons/panel-left.svg"),
            "icons/panel-right.svg" => {
                include_bytes!("../../../reader/assets/icons/panel-right.svg")
            }
            "icons/panels-top-left.svg" => {
                include_bytes!("../../../reader/assets/icons/panels-top-left.svg")
            }
            "icons/paperclip.svg" => include_bytes!("../../../reader/assets/icons/paperclip.svg"),
            "icons/pen-line.svg" => include_bytes!("../../../reader/assets/icons/pen-line.svg"),
            "icons/pen-tool.svg" => include_bytes!("../../../reader/assets/icons/pen-tool.svg"),
            "icons/pencil.svg" => include_bytes!("../../../reader/assets/icons/pencil.svg"),
            "icons/pentagon.svg" => include_bytes!("../../../reader/assets/icons/pentagon.svg"),
            "icons/pin.svg" => include_bytes!("../../../reader/assets/icons/pin.svg"),
            "icons/pipette.svg" => include_bytes!("../../../reader/assets/icons/pipette.svg"),
            "icons/plus.svg" => include_bytes!("../../../reader/assets/icons/plus.svg"),
            "icons/presentation.svg" => {
                include_bytes!("../../../reader/assets/icons/presentation.svg")
            }
            "icons/printer.svg" => include_bytes!("../../../reader/assets/icons/printer.svg"),
            "icons/rectangle-horizontal.svg" => {
                include_bytes!("../../../reader/assets/icons/rectangle-horizontal.svg")
            }
            "icons/redo-2.svg" => include_bytes!("../../../reader/assets/icons/redo-2.svg"),
            "icons/replace.svg" => include_bytes!("../../../reader/assets/icons/replace.svg"),
            "icons/reply.svg" => include_bytes!("../../../reader/assets/icons/reply.svg"),
            "icons/rotate-ccw.svg" => include_bytes!("../../../reader/assets/icons/rotate-ccw.svg"),
            "icons/rotate-cw.svg" => include_bytes!("../../../reader/assets/icons/rotate-cw.svg"),
            "icons/rows-3.svg" => include_bytes!("../../../reader/assets/icons/rows-3.svg"),
            "icons/ruler.svg" => include_bytes!("../../../reader/assets/icons/ruler.svg"),
            "icons/save.svg" => include_bytes!("../../../reader/assets/icons/save.svg"),
            "icons/scan-text.svg" => include_bytes!("../../../reader/assets/icons/scan-text.svg"),
            "icons/scan.svg" => include_bytes!("../../../reader/assets/icons/scan.svg"),
            "icons/scissors.svg" => include_bytes!("../../../reader/assets/icons/scissors.svg"),
            "icons/search.svg" => include_bytes!("../../../reader/assets/icons/search.svg"),
            "icons/send.svg" => include_bytes!("../../../reader/assets/icons/send.svg"),
            "icons/settings-2.svg" => include_bytes!("../../../reader/assets/icons/settings-2.svg"),
            "icons/settings.svg" => include_bytes!("../../../reader/assets/icons/settings.svg"),
            "icons/share-2.svg" => include_bytes!("../../../reader/assets/icons/share-2.svg"),
            "icons/shield-check.svg" => {
                include_bytes!("../../../reader/assets/icons/shield-check.svg")
            }
            "icons/signature.svg" => include_bytes!("../../../reader/assets/icons/signature.svg"),
            "icons/sliders-horizontal.svg" => {
                include_bytes!("../../../reader/assets/icons/sliders-horizontal.svg")
            }
            "icons/sparkles.svg" => include_bytes!("../../../reader/assets/icons/sparkles.svg"),
            "icons/spline.svg" => include_bytes!("../../../reader/assets/icons/spline.svg"),
            "icons/square-dashed-mouse-pointer.svg" => {
                include_bytes!("../../../reader/assets/icons/square-dashed-mouse-pointer.svg")
            }
            "icons/square-dashed.svg" => {
                include_bytes!("../../../reader/assets/icons/square-dashed.svg")
            }
            "icons/square-terminal.svg" => {
                include_bytes!("../../../reader/assets/icons/square-terminal.svg")
            }
            "icons/square.svg" => include_bytes!("../../../reader/assets/icons/square.svg"),
            "icons/squares-subtract.svg" => {
                include_bytes!("../../../reader/assets/icons/squares-subtract.svg")
            }
            "icons/stamp.svg" => include_bytes!("../../../reader/assets/icons/stamp.svg"),
            "icons/star.svg" => include_bytes!("../../../reader/assets/icons/star.svg"),
            "icons/sticky-note.svg" => {
                include_bytes!("../../../reader/assets/icons/sticky-note.svg")
            }
            "icons/strikethrough.svg" => {
                include_bytes!("../../../reader/assets/icons/strikethrough.svg")
            }
            "icons/sun.svg" => include_bytes!("../../../reader/assets/icons/sun.svg"),
            "icons/swatch-book.svg" => {
                include_bytes!("../../../reader/assets/icons/swatch-book.svg")
            }
            "icons/tag.svg" => include_bytes!("../../../reader/assets/icons/tag.svg"),
            "icons/text-cursor-input.svg" => {
                include_bytes!("../../../reader/assets/icons/text-cursor-input.svg")
            }
            "icons/text-select.svg" => {
                include_bytes!("../../../reader/assets/icons/text-select.svg")
            }
            "icons/thumbs-down.svg" => {
                include_bytes!("../../../reader/assets/icons/thumbs-down.svg")
            }
            "icons/thumbs-up.svg" => include_bytes!("../../../reader/assets/icons/thumbs-up.svg"),
            "icons/trash-2.svg" => include_bytes!("../../../reader/assets/icons/trash-2.svg"),
            "icons/trash.svg" => include_bytes!("../../../reader/assets/icons/trash.svg"),
            "icons/triangle-alert.svg" => {
                include_bytes!("../../../reader/assets/icons/triangle-alert.svg")
            }
            "icons/type.svg" => include_bytes!("../../../reader/assets/icons/type.svg"),
            "icons/underline.svg" => include_bytes!("../../../reader/assets/icons/underline.svg"),
            "icons/undo-2.svg" => include_bytes!("../../../reader/assets/icons/undo-2.svg"),
            "icons/user-round.svg" => include_bytes!("../../../reader/assets/icons/user-round.svg"),
            "icons/wand-sparkles.svg" => {
                include_bytes!("../../../reader/assets/icons/wand-sparkles.svg")
            }
            "icons/wrench.svg" => include_bytes!("../../../reader/assets/icons/wrench.svg"),
            "icons/x.svg" => include_bytes!("../../../reader/assets/icons/x.svg"),
            "icons/zoom-in.svg" => include_bytes!("../../../reader/assets/icons/zoom-in.svg"),
            "icons/zoom-out.svg" => include_bytes!("../../../reader/assets/icons/zoom-out.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(data)))
    }
    fn list(&self, _: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
