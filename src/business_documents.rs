//! Original native document workbench. No file is written without a system picker.
use crate::{Workspace, business_document_render, ui_kit};
use egui::{RichText, vec2};
use polymath_local_tools::documents::*;
use std::{io::Read, sync::mpsc};

#[cfg(test)]
#[path = "business_documents_tests.rs"]
mod tests;

struct DraftSession {
    draft: Draft,
    dirty: bool,
    review: Option<Result<ValidatedDocument, String>>,
    undo: Option<Draft>,
    editor_generation: u64,
}

enum Event {
    Loaded(Draft),
    Saved,
    Exported,
}

struct Job {
    kind: DocumentKind,
    receiver: mpsc::Receiver<Result<Option<Event>, String>>,
}

#[derive(Default)]
pub(crate) struct BusinessDocuments {
    selected: Option<DocumentKind>,
    drafts: Vec<DraftSession>,
    job: Option<Job>,
    pending: Option<Draft>,
    note: Option<String>,
    error: Option<String>,
    writer_request: Option<wordcraft_doc::Document>,
    review_only: bool,
}

impl BusinessDocuments {
    pub fn search_matches(query: &str) -> Vec<DocumentKind> {
        let query = query.to_lowercase();
        DocumentKind::ALL
            .into_iter()
            .filter(|kind| {
                let haystack = format!(
                    "{} {} {} business documents",
                    kind.title(),
                    kind.id(),
                    purpose(*kind)
                )
                .to_lowercase();
                query.split_whitespace().all(|word| haystack.contains(word))
            })
            .collect()
    }
    pub fn has_unsaved_work(&self) -> bool {
        self.job.is_some() || self.pending.is_some() || self.drafts.iter().any(|s| s.dirty)
    }

    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn take_writer_request(&mut self) -> Option<wordcraft_doc::Document> {
        self.writer_request.take()
    }

    pub fn select(&mut self, kind: DocumentKind) {
        if !self.drafts.iter().any(|s| s.draft.kind() == kind) {
            self.drafts.push(DraftSession {
                draft: Draft::new(kind),
                dirty: false,
                review: None,
                undo: None,
                editor_generation: 0,
            });
        }
        self.selected = Some(kind);
        self.note = None;
        self.error = None;
    }

    fn install(&mut self, draft: Draft) {
        let kind = draft.kind();
        if let Some(session) = self.drafts.iter_mut().find(|s| s.draft.kind() == kind) {
            let editor_generation = session.editor_generation.wrapping_add(1);
            *session = DraftSession {
                draft,
                dirty: false,
                review: None,
                undo: None,
                editor_generation,
            };
        } else {
            self.drafts.push(DraftSession {
                draft,
                dirty: false,
                review: None,
                undo: None,
                editor_generation: 0,
            });
        }
        self.selected = Some(kind);
        self.note = Some("Draft opened. Its source is unchanged.".into());
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };
        let event = match job.receiver.try_recv() {
            Ok(event) => event,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("The document operation stopped. Your draft is preserved.".into())
            }
        };
        let kind = job.kind;
        self.job = None;
        match event {
            Ok(Some(Event::Loaded(draft))) => {
                if self
                    .drafts
                    .iter()
                    .any(|s| s.draft.kind() == draft.kind() && s.dirty)
                {
                    self.pending = Some(draft);
                } else {
                    self.install(draft);
                }
            }
            Ok(Some(Event::Saved)) => {
                if let Some(s) = self.drafts.iter_mut().find(|s| s.draft.kind() == kind) {
                    s.dirty = false;
                }
                self.note = Some("Editable draft saved.".into());
            }
            Ok(Some(Event::Exported)) => {
                self.note = Some("PDF exported. Save the draft to keep editable fields.".into())
            }
            Ok(None) => {}
            Err(error) => self.error = Some(error),
        }
        ctx.request_repaint();
    }

    fn spawn(
        &mut self,
        ctx: &egui::Context,
        work: impl FnOnce() -> Result<Option<Event>, String> + Send + 'static,
    ) {
        if self.job.is_some() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        self.job = Some(Job {
            kind: self.selected.unwrap_or(DocumentKind::Invoice),
            receiver,
        });
        self.error = None;
        self.note = None;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(work());
            ctx.request_repaint();
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) -> bool {
        let mut leave = false;
        let colors = ui_kit::chrome(dark);
        ui.horizontal_wrapped(|ui| {
            if ui.button("All utilities").clicked() {
                leave = true;
            }
            if self.selected.is_some() && ui.button("Document types").clicked() {
                self.selected = None;
            }
            if ui
                .add_enabled(!self.is_busy(), egui::Button::new("Open draft"))
                .clicked()
            {
                self.open(ui.ctx(), frame);
            }
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                self.selected
                    .map_or("Business documents", |kind| kind.title()),
            )
            .size(22.0)
            .strong(),
        );
        ui.label(
            RichText::new("Create locally. Keep editable drafts and export separate copies.")
                .color(colors.muted),
        );
        ui.add_space(8.0);
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if let Some(note) = &self.note {
            ui.label(note);
        }
        if self.is_busy() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Working locally…");
            });
        }
        ui.separator();

        if let Some(kind) = self.selected {
            let generation = self
                .drafts
                .iter()
                .find(|s| s.draft.kind() == kind)
                .map_or(0, |s| s.editor_generation);
            // TextEdit keeps cursor and undo history by widget ID. Keep that
            // history with its own draft, and reset it after opening a file.
            ui.push_id(("business-document", kind.id(), generation), |ui| {
                self.editor(ui, frame, dark, kind);
            });
        } else {
            egui::ScrollArea::vertical()
                .id_salt("business-types")
                .show(ui, |ui| {
                    for group in [
                        "Sales",
                        "Payments & corrections",
                        "Purchasing & delivery",
                        "Time & expenses",
                    ] {
                        let kinds: Vec<_> = DocumentKind::ALL
                            .iter()
                            .copied()
                            .filter(|k| k.group() == group)
                            .collect();
                        if kinds.is_empty() {
                            continue;
                        }
                        ui.add_space(16.0);
                        ui.label(RichText::new(group).size(16.0).strong());
                        ui.add_space(4.0);
                        for kind in kinds {
                            let dirty = self
                                .drafts
                                .iter()
                                .any(|s| s.draft.kind() == kind && s.dirty);
                            let label = format!(
                                "{}{}\n{}",
                                kind.title(),
                                if dirty { "  • Unsaved draft" } else { "" },
                                purpose(kind)
                            );
                            if ui
                                .add(
                                    egui::Button::new(label)
                                        .wrap()
                                        .min_size(vec2(ui.available_width(), 66.0))
                                        .fill(colors.surface)
                                        .stroke(egui::Stroke::new(1.0, colors.line)),
                                )
                                .clicked()
                            {
                                self.select(kind);
                            }
                        }
                    }
                });
        }
        if let Some(draft) = &self.pending {
            let title = draft.kind().title();
            let mut replace = false;
            let mut cancel = false;
            egui::Modal::new(egui::Id::new("business-replace-draft")).show(ui.ctx(), |ui| {
                ui.set_max_width(380.0);
                ui.heading("Replace an unsaved draft?");
                ui.label(format!("Opening this {title} will replace the unsaved draft of the same type. Other document drafts stay open."));
                ui.horizontal(|ui| {
                    cancel = ui.button("Keep current draft").clicked();
                    replace = ui.button("Replace draft").clicked();
                });
            });
            if replace {
                if let Some(draft) = self.pending.take() {
                    self.install(draft);
                }
            } else if cancel {
                self.pending = None;
            }
        }
        leave
    }

    fn open(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Open a business document draft")
            .add_filter("Polymath document draft", &["json"]);
        self.spawn(ctx, move || {
            let Some(file) = pollster::block_on(dialog.pick_file()) else {
                return Ok(None);
            };
            let path = file.path();
            let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;
            if !metadata.is_file() || metadata.len() > 256 * 1024 {
                return Err("Choose a regular draft file up to 256 KiB.".into());
            }
            let source = std::fs::File::open(path).map_err(|e| e.to_string())?;
            if !source.metadata().map_err(|e| e.to_string())?.is_file() {
                return Err("Choose a regular draft file.".into());
            }
            let mut bytes = Vec::new();
            source
                .take(256 * 1024 + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            if bytes.len() > 256 * 1024 {
                return Err("Draft exceeds 256 KiB.".into());
            }
            let text = String::from_utf8(bytes).map_err(|_| "The draft must be UTF-8 JSON.")?;
            Draft::from_json(&text).map(Event::Loaded).map(Some)
        });
    }
}

fn purpose(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Invoice => "Itemized charges, discounts and tax",
        DocumentKind::Receipt => "Record a payment and its reference",
        DocumentKind::Quote => "Propose prices with a validity date",
        DocumentKind::Bill => "A compact customer bill",
        DocumentKind::ExpenseReport => "Dated expenses and reimbursement",
        DocumentKind::PackingSlip => "Shipment contents without prices",
        DocumentKind::InvoiceHours => "Minutes worked at an hourly rate",
        DocumentKind::PurchaseOrder => "Order items from a supplier",
        DocumentKind::ProformaInvoice => "A preliminary statement of value",
        DocumentKind::CreditNote => "Credit items against an original invoice",
    }
}

#[derive(Clone, Copy)]
enum Action {
    Save,
    Pdf,
    Writer,
}

impl BusinessDocuments {
    fn editor(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool, kind: DocumentKind) {
        let busy = self.is_busy();
        let narrow = ui.available_width() < 820.0;
        let Some(session) = self.drafts.iter_mut().find(|s| s.draft.kind() == kind) else {
            return;
        };
        let mut action = None;
        let mut undo = false;
        egui::Panel::bottom("business-actions")
            .resizable(false)
            .show_inside(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if narrow {
                        ui.selectable_value(&mut self.review_only, false, "Edit");
                        ui.selectable_value(&mut self.review_only, true, "Review");
                    }
                    ui.label(if session.dirty {
                        "Unsaved draft"
                    } else {
                        "Draft"
                    });
                    undo = ui
                        .add_enabled(
                            !busy && session.undo.is_some(),
                            egui::Button::new("Undo last edit"),
                        )
                        .clicked();
                    if ui
                        .add_enabled(!busy, egui::Button::new("Save draft"))
                        .clicked()
                    {
                        action = Some(Action::Save);
                    }
                    if ui
                        .add_enabled(!busy, egui::Button::new("Open in Writer"))
                        .clicked()
                    {
                        action = Some(Action::Writer);
                    }
                    if egui_shadcn::Button::new("Export PDF")
                        .enabled(!busy)
                        .show(ui, &ui_kit::theme(dark, Workspace::Utilities))
                        .clicked()
                    {
                        action = Some(Action::Pdf);
                    }
                });
                ui.add_space(4.0);
            });
        if undo {
            if let Some(draft) = session.undo.take() {
                session.draft = draft;
                session.dirty = true;
                session.review = None;
            }
        }
        let before = session.draft.clone();
        let mut changed = false;
        // Columns inherit their parent max_rect, so give the body its own
        // panel after reserving the footer. This also clips painting and input.
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show_inside(ui, |ui| {
                if !narrow {
                    ui.columns(2, |columns| {
                        egui::ScrollArea::vertical()
                            .id_salt("business-fields")
                            .auto_shrink([false, false])
                            .show(&mut columns[0], |ui| {
                                ui.add_enabled_ui(!busy, |ui| {
                                    changed = draft_fields(ui, &mut session.draft);
                                });
                            });
                        if changed || session.review.is_none() {
                            session.review = Some(session.draft.validate());
                        }
                        egui::ScrollArea::vertical()
                            .id_salt("business-review")
                            .auto_shrink([false, false])
                            .show(&mut columns[1], |ui| {
                                review_ui(ui, session.review.as_ref(), dark);
                            });
                    });
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt("business-stacked")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if !self.review_only {
                                ui.add_enabled_ui(!busy, |ui| {
                                    changed = draft_fields(ui, &mut session.draft);
                                });
                            }
                            if changed || session.review.is_none() {
                                session.review = Some(session.draft.validate());
                            }
                            if self.review_only {
                                review_ui(ui, session.review.as_ref(), dark);
                            }
                        });
                }
            });
        // A widget may retain its changed response during a repeated layout
        // pass. Only a real model change can replace the undo snapshot.
        if changed && session.draft != before {
            session.undo = Some(before);
            session.dirty = true;
            self.error = None;
            self.note = None;
        }
        let draft = action.map(|_| session.draft.clone());
        if let (Some(action), Some(draft)) = (action, draft) {
            self.perform(ui.ctx(), frame, draft, action);
        }
    }

    fn perform(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        draft: Draft,
        action: Action,
    ) {
        self.error = None;
        if matches!(action, Action::Save) {
            let text = match draft.to_json() {
                Ok(text) => text,
                Err(error) => {
                    self.error = Some(error);
                    return;
                }
            };
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title("Save editable document draft")
                .set_file_name(format!("{}.polymath-document.json", draft.kind().id()))
                .add_filter("Polymath draft", &["json"]);
            self.spawn(ctx, move || {
                let Some(file) = pollster::block_on(dialog.save_file()) else {
                    return Ok(None);
                };
                if !file
                    .path()
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
                {
                    return Err("Choose a draft filename ending in .json.".into());
                }
                let path = file.path().to_str().ok_or("Choose a Unicode filename.")?;
                lightcraft_engine::export::write_file_durable(path, text.as_bytes())?;
                Ok(Some(Event::Saved))
            });
            return;
        }
        let document = match draft.validate() {
            Ok(document) => document,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        if matches!(action, Action::Writer) {
            match business_document_render::render(&document) {
                Ok(document) => self.writer_request = Some(document),
                Err(error) => self.error = Some(error),
            }
            return;
        }
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Export a document PDF")
            .set_file_name(format!("{}.pdf", draft.kind().id()))
            .add_filter("PDF", &["pdf"]);
        self.spawn(ctx, move || {
            let Some(file) = pollster::block_on(dialog.save_file()) else {
                return Ok(None);
            };
            if !file
                .path()
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
            {
                return Err("Choose a filename ending in .pdf.".into());
            }
            let bytes = business_document_render::pdf_bytes(&document)?;
            let path = file.path().to_str().ok_or("Choose a Unicode filename.")?;
            lightcraft_engine::export::write_file_durable(path, &bytes)?;
            Ok(Some(Event::Exported))
        });
    }
}

fn field(ui: &mut egui::Ui, label: &str, value: &mut String, multiline: bool) -> bool {
    let field_id = ui.make_persistent_id(("business-field", label));
    let label = ui.label(label);
    let widget = if multiline {
        egui::TextEdit::multiline(value).desired_rows(2)
    } else {
        egui::TextEdit::singleline(value)
    };
    ui.add(
        widget
            .id(field_id)
            .desired_width(f32::INFINITY)
            .char_limit(if multiline { 512 } else { 128 }),
    )
    .labelled_by(label.id)
    .changed()
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(12.0);
    ui.label(RichText::new(title).size(16.0).strong());
    ui.add_space(2.0);
}

fn pair(ui: &mut egui::Ui, left: (&str, &mut String), right: (&str, &mut String)) -> bool {
    let mut changed = false;
    ui.columns(2, |columns| {
        changed |= field(&mut columns[0], left.0, left.1, false);
        changed |= field(&mut columns[1], right.0, right.1, false);
    });
    changed
}

fn draft_fields(ui: &mut egui::Ui, draft: &mut Draft) -> bool {
    let mut changed = false;
    section(ui, "Document details");
    changed |= pair(
        ui,
        ("Number / reference", &mut draft.header.number),
        ("Issue date · YYYY-MM-DD", &mut draft.header.issued),
    );
    let (from, to) = match draft.kind() {
        DocumentKind::PurchaseOrder => ("Buyer", "Supplier"),
        DocumentKind::ExpenseReport => ("Claimant", "Approver / organization"),
        DocumentKind::PackingSlip => ("Sender", "Recipient"),
        DocumentKind::Receipt => ("Payee", "Payer"),
        _ => ("Seller / provider", "Customer"),
    };
    section(ui, "People & addresses");
    changed |= pair(
        ui,
        (from, &mut draft.header.from.name),
        (to, &mut draft.header.to.name),
    );
    changed |= field(
        ui,
        "From address (optional)",
        &mut draft.header.from.address,
        true,
    );
    changed |= field(
        ui,
        "To address (optional)",
        &mut draft.header.to.address,
        true,
    );
    match &mut draft.body {
        Body::Commercial(body) => {
            section(ui, "Terms");
            changed |= field(
                ui,
                "Currency · 3-letter code, amounts use 2 decimal places",
                &mut body.currency,
                false,
            );
            match body.kind {
                CommercialKind::Quote => {
                    changed |= field(ui, "Valid until · YYYY-MM-DD", &mut body.valid_until, false)
                }
                CommercialKind::Receipt => {
                    changed |= pair(
                        ui,
                        ("Payment date · YYYY-MM-DD", &mut body.payment_date),
                        ("Amount paid", &mut body.paid),
                    );
                    changed |= pair(
                        ui,
                        ("Payment method", &mut body.payment_method),
                        ("Payment reference", &mut body.payment_reference),
                    );
                }
                CommercialKind::CreditNote => {
                    changed |= field(
                        ui,
                        "Original invoice reference",
                        &mut body.original_reference,
                        false,
                    );
                    changed |= field(ui, "Reason for credit", &mut body.reason, true);
                }
                CommercialKind::PurchaseOrder => {
                    changed |= field(
                        ui,
                        "Delivery date · YYYY-MM-DD",
                        &mut body.delivery_date,
                        false,
                    );
                    changed |= field(ui, "Delivery address", &mut body.delivery_address, true);
                }
                _ => changed |= field(ui, "Due date · YYYY-MM-DD (optional)", &mut body.due, false),
            }
            section(ui, "Items");
            changed |= rows(
                ui,
                &mut body.items,
                |ui, item| {
                    field(ui, "Description", &mut item.description, true)
                        | pair(
                            ui,
                            ("Quantity · up to 3 decimals", &mut item.quantity),
                            ("Unit price", &mut item.unit_price),
                        )
                },
                |item| &item.id,
                |item, id| item.id = id,
            );
            changed |= adjustments(ui, &mut body.adjustments);
        }
        Body::Hours(body) => {
            section(ui, "Billing");
            changed |= pair(
                ui,
                ("Currency · 2-decimal amounts", &mut body.currency),
                ("Due date (optional)", &mut body.due),
            );
            section(ui, "Time entries");
            changed |= rows(
                ui,
                &mut body.items,
                |ui, item| {
                    field(ui, "Work date · YYYY-MM-DD", &mut item.date, false)
                        | field(ui, "Work description", &mut item.description, true)
                        | pair(
                            ui,
                            ("Minutes worked · whole number", &mut item.minutes),
                            ("Hourly rate", &mut item.rate),
                        )
                },
                |item| &item.id,
                |item, id| item.id = id,
            );
            changed |= adjustments(ui, &mut body.adjustments);
        }
        Body::Expenses(body) => {
            section(ui, "Claim period");
            changed |= pair(
                ui,
                ("Start · YYYY-MM-DD", &mut body.period_start),
                ("End · YYYY-MM-DD", &mut body.period_end),
            );
            changed |= pair(
                ui,
                ("Currency · 2-decimal amounts", &mut body.currency),
                ("Advance already received", &mut body.advance),
            );
            section(ui, "Expenses");
            changed |= rows(
                ui,
                &mut body.items,
                |ui, item| {
                    pair(
                        ui,
                        ("Date · YYYY-MM-DD", &mut item.date),
                        ("Category", &mut item.category),
                    ) | field(ui, "Description", &mut item.description, true)
                        | field(ui, "Amount", &mut item.amount, false)
                },
                |item| &item.id,
                |item, id| item.id = id,
            );
        }
        Body::PackingSlip(body) => {
            section(ui, "Shipment");
            changed |= pair(
                ui,
                ("Shipment reference", &mut body.shipment_reference),
                ("Order reference", &mut body.order_reference),
            );
            ui.label(
                "Packing slips contain quantities only. Prices and financial totals are excluded.",
            );
            section(ui, "Contents");
            changed |= rows(
                ui,
                &mut body.items,
                |ui, item| {
                    field(ui, "Description", &mut item.description, true)
                        | pair(
                            ui,
                            ("SKU (optional)", &mut item.sku),
                            ("Quantity · up to 3 decimals", &mut item.quantity),
                        )
                },
                |item| &item.id,
                |item, id| item.id = id,
            );
        }
    }
    section(ui, "Notes & terms");
    changed |= field(
        ui,
        "Included in the document (optional)",
        &mut draft.header.notes,
        true,
    );
    ui.add_space(16.0);
    changed
}

fn adjustments(ui: &mut egui::Ui, values: &mut Adjustments) -> bool {
    section(ui, "Discount, tax & shipping");
    let mut changed = pair(
        ui,
        ("Discount %", &mut values.discount_percent),
        ("Tax %", &mut values.tax_percent),
    );
    changed |= field(ui, "Shipping amount", &mut values.shipping, false);
    changed |= ui
        .checkbox(&mut values.shipping_taxable, "Apply tax to shipping")
        .changed();
    ui.label(RichText::new("Round each item to cents, then discount, then tax. Half-cent ties round up. Tax rates are entered by you.").small());
    changed
}

fn rows<T: Default>(
    ui: &mut egui::Ui,
    items: &mut Vec<T>,
    mut edit: impl FnMut(&mut egui::Ui, &mut T) -> bool,
    get_id: impl Fn(&T) -> &str,
    set_id: impl Fn(&mut T, String),
) -> bool {
    let mut changed = false;
    let len = items.len();
    let mut remove = None;
    let mut movement = None;
    for (index, item) in items.iter_mut().enumerate() {
        ui.push_id(get_id(item).to_owned(), |ui| {
            egui::Frame::group(ui.style())
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("Item {}", index + 1)).strong());
                        if ui
                            .add_enabled(index > 0, egui::Button::new("Up"))
                            .on_hover_text("Move this item up")
                            .clicked()
                        {
                            movement = Some((index, index - 1));
                        }
                        if ui
                            .add_enabled(index + 1 < len, egui::Button::new("Down"))
                            .on_hover_text("Move this item down")
                            .clicked()
                        {
                            movement = Some((index, index + 1));
                        }
                        if ui
                            .button("Remove")
                            .on_hover_text("Remove this item from the draft")
                            .clicked()
                        {
                            remove = Some(index);
                        }
                    });
                    changed |= edit(ui, item);
                });
        });
    }
    if let Some(index) = remove {
        items.remove(index);
        changed = true;
    } else if let Some((a, b)) = movement {
        items.swap(a, b);
        changed = true;
    }
    if ui
        .add_enabled(items.len() < MAX_ROWS, egui::Button::new("Add item"))
        .clicked()
    {
        let id = (1..=MAX_ROWS + 1)
            .map(|n| n.to_string())
            .find(|id| !items.iter().any(|item| get_id(item) == id));
        if let Some(id) = id {
            let mut item = T::default();
            set_id(&mut item, id);
            items.push(item);
        }
        changed = true;
    }
    if items.len() == MAX_ROWS {
        ui.label("Maximum 200 items per document.");
    }
    changed
}

fn review_ui(ui: &mut egui::Ui, review: Option<&Result<ValidatedDocument, String>>, dark: bool) {
    ui.label(RichText::new("Document review").size(16.0).strong());
    ui.label(
        RichText::new("Content and totals · PDF pagination is applied on export")
            .small()
            .color(ui_kit::chrome(dark).muted),
    );
    let Some(Ok(document)) = review else {
        ui.add_space(24.0);
        ui.label("Complete the document details to review its contents.");
        if let Some(Err(error)) = review {
            ui.label(error);
        }
        return;
    };
    let (header, columns, rows) = match document {
        ValidatedDocument::Monetary(d) => (&d.header, &d.columns, &d.rows),
        ValidatedDocument::PackingSlip(d) => (&d.header, &d.columns, &d.rows),
    };
    ui.add_space(12.0);
    egui::Frame::new()
        .fill(egui::Color32::WHITE)
        .inner_margin(20)
        .stroke(egui::Stroke::new(1.0, ui_kit::chrome(dark).line))
        .show(ui, |ui| {
            *ui.visuals_mut() = egui::Visuals::light();
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(header.kind.title())
                    .size(24.0)
                    .strong()
                    .color(egui::Color32::from_gray(25)),
            );
            ui.label(format!("{}  ·  {}", header.number, header.issued));
            ui.add_space(16.0);
            for (label, party) in [
                (&header.from_label, &header.from),
                (&header.to_label, &header.to),
            ] {
                ui.label(RichText::new(label).small());
                ui.label(RichText::new(&party.name).strong());
                if !party.address.is_empty() {
                    ui.label(&party.address);
                }
                ui.add_space(8.0);
            }
            for (label, value) in &header.details {
                ui.label(format!("{label}: {value}"));
            }
            ui.separator();
            for row in rows {
                for (label, value) in columns.iter().zip(row) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("{label}:")).small());
                        ui.label(value);
                    });
                }
                ui.separator();
            }
            if let ValidatedDocument::Monetary(d) = document {
                for (index, amount) in d.totals.iter().enumerate() {
                    let text = format!(
                        "{}  {} {}",
                        amount.label,
                        d.currency,
                        format_money(amount.cents)
                    );
                    ui.label(if index + 1 == d.totals.len() {
                        RichText::new(text).size(20.0).strong()
                    } else {
                        RichText::new(text)
                    });
                }
            }
            if !header.notes.is_empty() {
                ui.add_space(16.0);
                ui.label(&header.notes);
            }
        });
}
