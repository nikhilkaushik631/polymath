//! Original, editable A4 documents built from validated local business drafts.
//!
//! This adapter does not write files or touch a live Writer session. The caller
//! owns destination selection, cancellation, and creation of a new Writer tab.
use polymath_local_tools::documents::{DocumentHeader, ValidatedDocument, format_money};
use wordcraft_doc::para::InlineObject;
use wordcraft_doc::props::{
    Align, Border, BorderStyle, Borders, CharProps, LineSpacing, Rgb, TextColor,
};
use wordcraft_doc::{Block, Document, Paragraph, PartKind, Table, para_block};

const PAGE_WIDTH: f32 = 595.28;
const PAGE_HEIGHT: f32 = 841.89;
const MARGIN: f32 = 42.0;
const CONTENT_WIDTH: f32 = PAGE_WIDTH - 2.0 * MARGIN;
const INK: Rgb = Rgb(25, 25, 25);
const MUTED: Rgb = Rgb(88, 88, 88);
const ACCENT: Rgb = Rgb(17, 94, 89);
const RULE: Rgb = Rgb(218, 218, 218);
const MAX_RENDER_BYTES: usize = 512 * 1024;

/// Build a fresh editable document. Packing slips take a dedicated branch whose
/// input has no currency, prices, tax or totals to leak into hidden document data.
pub(crate) fn render(source: &ValidatedDocument) -> Result<Document, String> {
    let (header, columns, rows) = match source {
        ValidatedDocument::Monetary(value) => (&value.header, &value.columns, &value.rows),
        ValidatedDocument::PackingSlip(value) => (&value.header, &value.columns, &value.rows),
    };
    check_shape(header, columns, rows)?;
    let mut document = Document::new();
    document.core.title = format!("{} {}", header.kind.title(), header.number);
    document.core.creator = "Polymath".into();
    document.last_section.page_w = PAGE_WIDTH;
    document.last_section.page_h = PAGE_HEIGHT;
    document.last_section.margin_top = MARGIN;
    document.last_section.margin_bottom = MARGIN;
    document.last_section.margin_left = MARGIN;
    document.last_section.margin_right = MARGIN;
    document.last_section.header = 20.0;
    document.last_section.footer = 20.0;

    let mut blocks = Vec::new();
    let mut title = paragraph(header.kind.title(), 25.0, true, ACCENT);
    title.props.keep_next = Some(true);
    title.props.space_after = Some(8.0);
    title.props.borders = Some(Borders {
        bottom: Some(border(1.25, ACCENT)),
        ..Default::default()
    });
    blocks.push(Block::Para(title));
    blocks.push(Block::Para(paragraph(
        &format!("{}  |  Issued {}", header.number, header.issued),
        10.0,
        false,
        MUTED,
    )));
    blocks.push(Block::Table(parties(header)));

    for (label, value) in &header.details {
        if !value.is_empty() {
            let mut detail = paragraph(&format!("{label}: {value}"), 10.0, false, INK);
            detail.props.space_after = Some(4.0);
            blocks.push(Block::Para(detail));
        }
    }
    blocks.push(Block::Table(items(columns, rows)));

    if let ValidatedDocument::Monetary(value) = source {
        if value.totals.is_empty() || value.totals.len() > 16 || value.currency.len() > 8 {
            return Err("The document has an invalid totals summary".into());
        }
        for (index, total) in value.totals.iter().enumerate() {
            if total.label.len() > 256 {
                return Err("A total label is too long".into());
            }
            let last = index + 1 == value.totals.len();
            let mut line = paragraph(
                &format!(
                    "{}    {} {}",
                    total.label,
                    value.currency,
                    format_money(total.cents)
                ),
                if last { 15.0 } else { 10.0 },
                last,
                if last { ACCENT } else { INK },
            );
            line.props.align = Some(Align::Right);
            line.props.keep_next = Some(!last);
            line.props.space_before = Some(if last { 5.0 } else { 0.0 });
            line.props.space_after = Some(if last { 14.0 } else { 4.0 });
            blocks.push(Block::Para(line));
        }
        blocks.push(Block::Para(paragraph(
            &format!(
                "Amounts in {}. Two decimal places; calculated amounts rounded half up.",
                value.currency
            ),
            8.5,
            false,
            MUTED,
        )));
    }

    if !header.notes.is_empty() {
        let mut label = paragraph("Notes & terms", 10.0, true, INK);
        label.props.space_before = Some(10.0);
        label.props.keep_next = Some(true);
        blocks.push(Block::Para(label));
        // One paragraph per explicit line keeps pasted addresses/terms readable
        // and permits a long note to paginate rather than clipping a fixed box.
        for line in header.notes.lines() {
            blocks.push(Block::Para(paragraph(line, 10.0, false, INK)));
        }
    }
    document.body = blocks.into_iter().map(std::sync::Arc::new).collect();
    add_footer(&mut document, header)?;
    Ok(document)
}

/// Generate PDF bytes using Writer's missing-glyph/image refusal. This does not
/// replace structural, pagination, reopen or visual acceptance checks.
pub(crate) fn pdf_bytes(source: &ValidatedDocument) -> Result<Vec<u8>, String> {
    let document = render(source)?;
    let bytes = wordcraft_engine::io::save_bytes_opts(
        "business-document.pdf",
        &document,
        &wordcraft_engine::io::ExportOptions {
            strict: true,
            ..Default::default()
        },
    )?;
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("The generated PDF exceeds the 32 MiB document limit".into());
    }
    Ok(bytes)
}

fn check_shape(
    header: &DocumentHeader,
    columns: &[String],
    rows: &[Vec<String>],
) -> Result<(), String> {
    if columns.is_empty() || columns.len() > 8 || rows.is_empty() || rows.len() > 200 {
        return Err("The document must contain 1–200 rows and 1–8 columns".into());
    }
    if rows.iter().any(|row| row.len() != columns.len()) {
        return Err("The document's item rows do not match its columns".into());
    }
    if header.details.len() > 20 {
        return Err("The document contains too many reference fields".into());
    }
    let text = [
        header.number.as_str(),
        header.issued.as_str(),
        header.from_label.as_str(),
        header.to_label.as_str(),
        header.from.name.as_str(),
        header.from.address.as_str(),
        header.to.name.as_str(),
        header.to.address.as_str(),
        header.notes.as_str(),
    ]
    .into_iter()
    .chain(
        header
            .details
            .iter()
            .flat_map(|(key, value)| [key.as_str(), value.as_str()]),
    )
    .chain(columns.iter().map(String::as_str))
    .chain(rows.iter().flatten().map(String::as_str));
    let mut bytes = 0usize;
    for value in text {
        bytes = bytes
            .checked_add(value.len())
            .ok_or("Document text is too large")?;
        if bytes > MAX_RENDER_BYTES || value.len() > 8192 {
            return Err("The document text exceeds the rendering limit".into());
        }
    }
    Ok(())
}

fn paragraph(text: &str, size: f32, bold: bool, color: Rgb) -> Paragraph {
    let mut value = Paragraph::with_text(
        text,
        CharProps {
            font: Some("Inter".into()),
            size: Some(size),
            bold: Some(bold),
            color: Some(TextColor::Rgb(color)),
            ..Default::default()
        },
    );
    value.props.space_after = Some(8.0);
    value.props.line_spacing = Some(LineSpacing::Multiple(1.15));
    value.props.widow_control = Some(true);
    value
}

fn border(width: f32, color: Rgb) -> Border {
    Border {
        style: BorderStyle::Single,
        width,
        color: Some(color),
        space: 5.0,
    }
}

fn parties(header: &DocumentHeader) -> Table {
    let mut table = Table::new(1, 2, CONTENT_WIDTH);
    table.props.style = None;
    table.props.width = Some(CONTENT_WIDTH);
    table.props.fixed = true;
    table.props.cell_margins = Some([12.0, 0.0, 14.0, 16.0]);
    if let Some(row) = table.rows.first_mut() {
        for (cell, (label, party)) in row.cells.iter_mut().zip([
            (&header.from_label, &header.from),
            (&header.to_label, &header.to),
        ]) {
            let mut label = paragraph(label, 9.0, true, MUTED);
            label.props.keep_next = Some(true);
            let mut name = paragraph(&party.name, 11.0, true, INK);
            name.props.keep_next = Some(!party.address.is_empty());
            cell.blocks = vec![para_block(label), para_block(name)];
            for line in party.address.lines() {
                cell.blocks
                    .push(para_block(paragraph(line, 10.0, false, INK)));
            }
        }
    }
    table
}

fn items(columns: &[String], rows: &[Vec<String>]) -> Table {
    let mut table = Table::new(rows.len() + 1, columns.len(), CONTENT_WIDTH);
    table.props.style = None;
    table.props.fixed = true;
    table.props.width = Some(CONTENT_WIDTH);
    table.props.cell_margins = Some([7.0, 8.0, 7.0, 8.0]);
    table.props.space_before = Some(12.0);
    table.props.space_after = Some(12.0);
    table.props.borders = Some(Borders {
        top: Some(border(0.5, RULE)),
        bottom: Some(border(0.5, RULE)),
        between: Some(border(0.5, RULE)),
        ..Default::default()
    });
    let weights: Vec<f32> = columns
        .iter()
        .map(|column| match column.as_str() {
            "Description" | "Item" => 3.4,
            "Quantity" | "Qty" | "Minutes" | "Hours" => 0.8,
            _ => 1.4,
        })
        .collect();
    let weight: f32 = weights.iter().sum();
    table.grid = weights
        .iter()
        .map(|part| CONTENT_WIDTH * part / weight)
        .collect();
    for (index, (row, values)) in table
        .rows
        .iter_mut()
        .zip(std::iter::once(columns).chain(rows.iter().map(Vec::as_slice)))
        .enumerate()
    {
        let heading = index == 0;
        row.props.header = heading;
        row.props.cant_split = heading;
        for (col, (cell, text)) in row.cells.iter_mut().zip(values).enumerate() {
            cell.props.width = table.grid.get(col).copied();
            cell.props.shading = heading.then_some(Rgb(241, 245, 244));
            let mut value = paragraph(text, 9.5, heading, INK);
            value.props.space_after = Some(0.0);
            value.props.align = Some(
                if columns.get(col).is_some_and(|label| numeric_column(label)) {
                    Align::Right
                } else {
                    Align::Left
                },
            );
            cell.blocks = vec![para_block(value)];
        }
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    use polymath_local_tools::documents::{
        AmountLine, DocumentKind, MonetaryDocument, PackingDocument, Party,
    };
    use wordcraft_doc::StoryRef;

    fn header(kind: DocumentKind) -> DocumentHeader {
        DocumentHeader {
            kind,
            number: "TEST-001".into(),
            issued: "2026-12-11".into(),
            from_label: "From".into(),
            to_label: "To".into(),
            from: Party {
                name: "Sender & Co".into(),
                address: "First line\nSecond line".into(),
            },
            to: Party {
                name: "Recipient".into(),
                address: "Delivery address".into(),
            },
            details: vec![("Reference".into(), "REF-001".into())],
            notes: "Keep this first note.\nAnd this second note.".into(),
        }
    }

    fn invoice() -> ValidatedDocument {
        ValidatedDocument::Monetary(MonetaryDocument {
            header: header(DocumentKind::Invoice),
            currency: "USD".into(),
            columns: vec![
                "Description".into(),
                "Quantity".into(),
                "Unit price".into(),
                "Amount".into(),
            ],
            rows: vec![vec![
                "Service <A>".into(),
                "2.5".into(),
                "19.99".into(),
                "49.98".into(),
            ]],
            totals: vec![
                AmountLine {
                    label: "Subtotal".into(),
                    cents: 4998,
                },
                AmountLine {
                    label: "Discount".into(),
                    cents: -500,
                },
                AmountLine {
                    label: "Total".into(),
                    cents: 4498,
                },
            ],
        })
    }

    #[test]
    fn business_render_a4_preserves_exact_values_and_original_source() {
        let source = invoice();
        let before = source.clone();
        let rendered = render(&source).expect("render");
        assert_eq!(source, before);
        assert_eq!(rendered.last_section.page_w, PAGE_WIDTH);
        assert_eq!(rendered.last_section.page_h, PAGE_HEIGHT);
        let text = rendered.final_text(StoryRef::Body);
        for expected in [
            "Invoice",
            "TEST-001",
            "Service <A>",
            "49.98",
            "USD -5.00",
            "USD 44.98",
            "Keep this first note.",
            "And this second note.",
        ] {
            assert!(text.contains(expected), "missing {expected}: {text}");
        }
        assert!(rendered.last_section.footers.default.is_some());
    }

    #[test]
    fn business_render_item_header_repeats_and_long_rows_can_paginate() {
        let rendered = render(&invoice()).expect("render");
        let table = rendered
            .body
            .iter()
            .filter_map(|block| match block.as_ref() {
                Block::Table(table) if table.rows.len() > 1 => Some(table),
                _ => None,
            })
            .next()
            .expect("item table");
        assert!(table.rows[0].props.header);
        assert!(table.rows[0].props.cant_split);
        assert!(!table.rows[1].props.cant_split);
        assert!(table.grid[0] > table.grid[1]);
        let quantity = table.rows[1].cells[1].blocks[0]
            .as_para()
            .expect("quantity");
        assert_eq!(quantity.props.align, Some(Align::Right));
    }

    #[test]
    fn business_render_packing_slip_has_no_generated_monetary_content_or_metadata() {
        let source = ValidatedDocument::PackingSlip(PackingDocument {
            header: header(DocumentKind::PackingSlip),
            columns: vec!["Description".into(), "SKU".into(), "Quantity".into()],
            rows: vec![vec!["Blue binder".into(), "BB-123".into(), "4".into()]],
        });
        let rendered = render(&source).expect("packing slip");
        let serialized = serde_json::to_string(&rendered).expect("serialize");
        for forbidden in [
            "USD",
            "Unit price",
            "Subtotal",
            "Discount",
            "Shipping",
            "Total",
            "Tax",
            "two decimal",
        ] {
            assert!(!serialized.contains(forbidden), "unexpected {forbidden}");
        }
        let text = rendered.final_text(StoryRef::Body);
        assert!(text.contains("Packing slip"));
        assert!(text.contains("BB-123"));
        assert!(text.contains("Quantity"));
    }

    #[test]
    fn business_render_rejects_mismatched_or_oversized_public_models() {
        let ValidatedDocument::Monetary(mut document) = invoice() else {
            panic!("fixture")
        };
        document.rows[0].pop();
        assert!(render(&ValidatedDocument::Monetary(document.clone())).is_err());
        document.rows[0].push("0.00".into());
        document.rows = vec![document.rows[0].clone(); 201];
        assert!(render(&ValidatedDocument::Monetary(document.clone())).is_err());
        document.rows.truncate(1);
        document.header.notes = "x".repeat(8193);
        assert!(render(&ValidatedDocument::Monetary(document)).is_err());
    }

    #[test]
    fn business_render_strict_pdf_exports_and_rejects_missing_glyphs() {
        let source = invoice();
        let bytes = pdf_bytes(&source).expect("strict PDF");
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(bytes.len() > 500);
        let ValidatedDocument::Monetary(mut document) = source else {
            panic!("fixture")
        };
        document.header.notes = "Missing character: \u{10ffff}".into();
        let error =
            pdf_bytes(&ValidatedDocument::Monetary(document)).expect_err("missing glyph must fail");
        assert!(error.contains("strict:"), "{error}");
    }
}

fn numeric_column(label: &str) -> bool {
    matches!(
        label,
        "Quantity"
            | "Qty"
            | "Minutes"
            | "Hours"
            | "Rate"
            | "Unit price"
            | "Amount"
            | "Total"
            | "Hourly rate"
    )
}

fn add_footer(document: &mut Document, header: &DocumentHeader) -> Result<(), String> {
    let mut footer = paragraph(
        &format!("{} {}  ·  Page ", header.kind.title(), header.number),
        8.0,
        false,
        MUTED,
    );
    footer.props.align = Some(Align::Center);
    footer.props.borders = Some(Borders {
        top: Some(border(0.5, RULE)),
        ..Default::default()
    });
    footer
        .insert_object(
            footer.len(),
            InlineObject::Field {
                instr: "PAGE".into(),
                result: "1".into(),
                locked: false,
                dirty: false,
                code: false,
                form: String::new(),
            },
            &CharProps {
                font: Some("Inter".into()),
                size: Some(8.0),
                color: Some(TextColor::Rgb(MUTED)),
                ..Default::default()
            },
        )
        .map_err(|error| format!("Could not create the page footer: {error}"))?;
    let id = document.add_part(PartKind::Footer, vec![para_block(footer)]);
    document.last_section.footers.default = Some(id);
    Ok(())
}
