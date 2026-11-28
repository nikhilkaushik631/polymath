//! Native Writer file panels backed by the upstream host service.
use std::sync::Arc;

pub type Hook = Arc<craft::host::Host>;

pub struct Launcher {
    panels: craft::dialogs::service::FilePanels,
}

pub fn hook(ctx: &egui::Context) -> (Hook, Launcher) {
    let wake = ctx.clone();
    let (files, panels) =
        craft::dialogs::service::FileService::new(craft::host::Wake::new(move || {
            wake.request_repaint()
        }));
    let host = craft::host::Host::builder(craft::host::AppInfo {
        id: "polymath",
        name: "Polymath",
        version: env!("CARGO_PKG_VERSION"),
    })
    .i18n(wordcraft_ui_egui::i18n::catalogs())
    .files(Arc::new(files))
    .build();
    (Arc::new(host), Launcher { panels })
}

impl Launcher {
    pub fn show(&mut self, frame: &eframe::Frame, dialogs: &mut craft::ui::dialog::DialogHost) {
        self.panels.pump_with(dialogs, Some(frame));
    }
}
