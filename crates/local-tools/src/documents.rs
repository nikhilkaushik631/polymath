//! Bounded, local business-document drafts and exact decimal arithmetic.
//!
//! Draft persistence preserves unfinished text. `validate` is the separate boundary
//! for previews/exports. Currency amounts use an explicit two-decimal contract;
//! no tax, exchange rate, date, or document number is inferred.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MAX_DRAFT_BYTES: usize = 256 * 1024;
pub const MAX_ROWS: usize = 200;
pub const MAX_MONEY_CENTS: i64 = 1_000_000_000_000;
const MAX_QUANTITY_MILLI: i64 = 1_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    Invoice,
    Receipt,
    Quote,
    Bill,
    ExpenseReport,
    PackingSlip,
    InvoiceHours,
    PurchaseOrder,
    ProformaInvoice,
    CreditNote,
}

impl DocumentKind {
    pub const ALL: [Self; 10] = [
        Self::Invoice,
        Self::Quote,
        Self::ProformaInvoice,
        Self::Bill,
        Self::Receipt,
        Self::CreditNote,
        Self::PurchaseOrder,
        Self::PackingSlip,
        Self::InvoiceHours,
        Self::ExpenseReport,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Invoice => "invoice-generator",
            Self::Receipt => "receipt-generator",
            Self::Quote => "quote-generator",
            Self::Bill => "bill-generator",
            Self::ExpenseReport => "expense-report",
            Self::PackingSlip => "packing-slip",
            Self::InvoiceHours => "invoice-hours",
            Self::PurchaseOrder => "purchase-order",
            Self::ProformaInvoice => "proforma-invoice",
            Self::CreditNote => "credit-note",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Invoice => "Invoice",
            Self::Receipt => "Receipt",
            Self::Quote => "Quote",
            Self::Bill => "Bill",
            Self::ExpenseReport => "Expense report",
            Self::PackingSlip => "Packing slip",
            Self::InvoiceHours => "Time invoice",
            Self::PurchaseOrder => "Purchase order",
            Self::ProformaInvoice => "Proforma invoice",
            Self::CreditNote => "Credit note",
        }
    }

    pub fn group(self) -> &'static str {
        match self {
            Self::Invoice | Self::Quote | Self::ProformaInvoice | Self::Bill => "Sales",
            Self::Receipt | Self::CreditNote => "Payments & corrections",
            Self::PurchaseOrder | Self::PackingSlip => "Purchasing & delivery",
            Self::InvoiceHours | Self::ExpenseReport => "Time & expenses",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Party {
    pub name: String,
    pub address: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub number: String,
    pub issued: String,
    pub from: Party,
    pub to: Party,
    pub notes: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommercialKind {
    Invoice,
    Receipt,
    Quote,
    Bill,
    PurchaseOrder,
    Proforma,
    CreditNote,
}

impl CommercialKind {
    pub fn kind(self) -> DocumentKind {
        match self {
            Self::Invoice => DocumentKind::Invoice,
            Self::Receipt => DocumentKind::Receipt,
            Self::Quote => DocumentKind::Quote,
            Self::Bill => DocumentKind::Bill,
            Self::PurchaseOrder => DocumentKind::PurchaseOrder,
            Self::Proforma => DocumentKind::ProformaInvoice,
            Self::CreditNote => DocumentKind::CreditNote,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub description: String,
    pub quantity: String,
    pub unit_price: String,
}

impl Default for Item {
    fn default() -> Self {
        Self {
            id: "1".into(),
            description: String::new(),
            quantity: "1".into(),
            unit_price: "0.00".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adjustments {
    pub discount_percent: String,
    pub tax_percent: String,
    pub shipping: String,
    pub shipping_taxable: bool,
}

impl Default for Adjustments {
    fn default() -> Self {
        Self {
            discount_percent: "0".into(),
            tax_percent: "0".into(),
            shipping: "0.00".into(),
            shipping_taxable: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommercialDraft {
    pub kind: CommercialKind,
    pub currency: String,
    pub items: Vec<Item>,
    pub adjustments: Adjustments,
    pub due: String,
    pub valid_until: String,
    pub delivery_date: String,
    pub delivery_address: String,
    pub payment_date: String,
    pub payment_method: String,
    pub payment_reference: String,
    pub paid: String,
    pub original_reference: String,
    pub reason: String,
}

impl CommercialDraft {
    pub fn new(kind: CommercialKind) -> Self {
        Self {
            kind,
            currency: "USD".into(),
            items: vec![Item::default()],
            adjustments: Adjustments::default(),
            due: String::new(),
            valid_until: String::new(),
            delivery_date: String::new(),
            delivery_address: String::new(),
            payment_date: String::new(),
            payment_method: String::new(),
            payment_reference: String::new(),
            paid: "0.00".into(),
            original_reference: String::new(),
            reason: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeItem {
    pub id: String,
    pub date: String,
    pub description: String,
    pub minutes: String,
    pub rate: String,
}

impl Default for TimeItem {
    fn default() -> Self {
        Self {
            id: "1".into(),
            date: String::new(),
            description: String::new(),
            minutes: "60".into(),
            rate: "0.00".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoursDraft {
    pub currency: String,
    pub items: Vec<TimeItem>,
    pub adjustments: Adjustments,
    pub due: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpenseItem {
    pub id: String,
    pub date: String,
    pub description: String,
    pub category: String,
    pub amount: String,
}

impl Default for ExpenseItem {
    fn default() -> Self {
        Self {
            id: "1".into(),
            date: String::new(),
            description: String::new(),
            category: String::new(),
            amount: "0.00".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpenseDraft {
    pub currency: String,
    pub items: Vec<ExpenseItem>,
    pub period_start: String,
    pub period_end: String,
    pub advance: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackingItem {
    pub id: String,
    pub sku: String,
    pub description: String,
    pub quantity: String,
}

impl Default for PackingItem {
    fn default() -> Self {
        Self {
            id: "1".into(),
            sku: String::new(),
            description: String::new(),
            quantity: "1".into(),
        }
    }
}

/// Deliberately contains no prices, currency, taxes, discounts, or money totals.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackingSlipDraft {
    pub shipment_reference: String,
    pub order_reference: String,
    pub items: Vec<PackingItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Body {
    Commercial(CommercialDraft),
    Hours(HoursDraft),
    Expenses(ExpenseDraft),
    PackingSlip(PackingSlipDraft),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub header: Header,
    pub body: Body,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentHeader {
    pub kind: DocumentKind,
    pub number: String,
    pub issued: String,
    pub from_label: String,
    pub to_label: String,
    pub from: Party,
    pub to: Party,
    pub details: Vec<(String, String)>,
    pub notes: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmountLine {
    pub label: String,
    pub cents: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonetaryDocument {
    pub header: DocumentHeader,
    pub currency: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub totals: Vec<AmountLine>,
}

/// Render payload does not retain a priced draft or any financial fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackingDocument {
    pub header: DocumentHeader,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValidatedDocument {
    Monetary(MonetaryDocument),
    PackingSlip(PackingDocument),
}

impl Draft {
    pub fn new(kind: DocumentKind) -> Self {
        let body = match kind {
            DocumentKind::ExpenseReport => Body::Expenses(ExpenseDraft {
                currency: "USD".into(),
                items: vec![ExpenseItem::default()],
                period_start: String::new(),
                period_end: String::new(),
                advance: "0.00".into(),
            }),
            DocumentKind::PackingSlip => Body::PackingSlip(PackingSlipDraft {
                shipment_reference: String::new(),
                order_reference: String::new(),
                items: vec![PackingItem::default()],
            }),
            DocumentKind::InvoiceHours => Body::Hours(HoursDraft {
                currency: "USD".into(),
                items: vec![TimeItem::default()],
                adjustments: Adjustments::default(),
                due: String::new(),
            }),
            other => Body::Commercial(CommercialDraft::new(match other {
                DocumentKind::Receipt => CommercialKind::Receipt,
                DocumentKind::Quote => CommercialKind::Quote,
                DocumentKind::Bill => CommercialKind::Bill,
                DocumentKind::PurchaseOrder => CommercialKind::PurchaseOrder,
                DocumentKind::ProformaInvoice => CommercialKind::Proforma,
                DocumentKind::CreditNote => CommercialKind::CreditNote,
                _ => CommercialKind::Invoice,
            })),
        };
        Self {
            header: Header::default(),
            body,
        }
    }

    pub fn kind(&self) -> DocumentKind {
        match &self.body {
            Body::Commercial(d) => d.kind.kind(),
            Body::Hours(_) => DocumentKind::InvoiceHours,
            Body::Expenses(_) => DocumentKind::ExpenseReport,
            Body::PackingSlip(_) => DocumentKind::PackingSlip,
        }
    }

    /// Saves bounded unfinished drafts, including incomplete numeric/date edits.
    pub fn to_json(&self) -> Result<String, String> {
        self.check_shape()?;
        let bytes = serde_json::to_vec(self).map_err(|e| format!("Could not encode draft: {e}"))?;
        if bytes.len() > MAX_DRAFT_BYTES {
            return Err("Draft exceeds 256 KiB.".into());
        }
        String::from_utf8(bytes).map_err(|e| format!("Could not encode draft text: {e}"))
    }

    pub fn from_json(json: &str) -> Result<Self, String> {
        if json.len() > MAX_DRAFT_BYTES {
            return Err("Draft exceeds 256 KiB.".into());
        }
        let draft: Self =
            serde_json::from_str(json).map_err(|e| format!("Invalid document draft: {e}"))?;
        draft.check_shape()?;
        Ok(draft)
    }

    pub fn replace_from_json(&mut self, json: &str) -> Result<(), String> {
        let candidate = Self::from_json(json)?;
        *self = candidate;
        Ok(())
    }

    pub fn validate(&self) -> Result<ValidatedDocument, String> {
        self.to_json()?;
        required(&self.header.number, "Document number")?;
        date(&self.header.issued, "Issue date")?;
        required(&self.header.from.name, "Sender name")?;
        required(&self.header.to.name, "Recipient name")?;
        match &self.body {
            Body::Commercial(d) => self.commercial(d).map(ValidatedDocument::Monetary),
            Body::Hours(d) => self.hours(d).map(ValidatedDocument::Monetary),
            Body::Expenses(d) => self.expenses(d).map(ValidatedDocument::Monetary),
            Body::PackingSlip(d) => self.packing(d).map(ValidatedDocument::PackingSlip),
        }
    }

    fn render_header(&self, from: &str, to: &str) -> DocumentHeader {
        DocumentHeader {
            kind: self.kind(),
            number: self.header.number.clone(),
            issued: self.header.issued.clone(),
            from_label: from.into(),
            to_label: to.into(),
            from: self.header.from.clone(),
            to: self.header.to.clone(),
            details: Vec::new(),
            notes: self.header.notes.clone(),
        }
    }
}

/// Exact cents; negative balances are supported for expense advances to return.
pub fn format_money(cents: i64) -> String {
    let absolute = i128::from(cents).abs();
    format!(
        "{}{}.{:02}",
        if cents < 0 { "-" } else { "" },
        absolute / 100,
        absolute % 100
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calculation {
    pub line_cents: Vec<i64>,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub taxable_cents: i64,
    pub tax_cents: i64,
    pub shipping_cents: i64,
    pub total_cents: i64,
}

/// Quantities have at most three decimal places; prices have at most two.
/// Round each line half up, then the document discount, then document tax.
pub fn calculate_items(items: &[Item], adjustments: &Adjustments) -> Result<Calculation, String> {
    row_count(items.len())?;
    let mut amounts = Vec::with_capacity(items.len());
    for item in items {
        let quantity = decimal(&item.quantity, 3, MAX_QUANTITY_MILLI, "Quantity")?;
        if quantity == 0 {
            return Err("Quantity must be greater than zero.".into());
        }
        let price = money(&item.unit_price, "Unit price")?;
        amounts.push(round_product(quantity, price, 1000)?);
    }
    calculate_adjustments(amounts, adjustments)
}

pub fn calculate_hours(
    items: &[TimeItem],
    adjustments: &Adjustments,
) -> Result<Calculation, String> {
    row_count(items.len())?;
    let mut amounts = Vec::with_capacity(items.len());
    for item in items {
        let minutes = decimal(&item.minutes, 0, 1_000_000_000, "Minutes")?;
        if minutes == 0 {
            return Err("Minutes must be greater than zero.".into());
        }
        let rate = money(&item.rate, "Hourly rate")?;
        amounts.push(round_product(minutes, rate, 60)?);
    }
    calculate_adjustments(amounts, adjustments)
}

fn calculate_adjustments(line_cents: Vec<i64>, a: &Adjustments) -> Result<Calculation, String> {
    let subtotal_cents = sum_money(&line_cents)?;
    let discount_basis_points = decimal(&a.discount_percent, 2, 10_000, "Discount percentage")?;
    let tax_basis_points = decimal(&a.tax_percent, 2, 10_000, "Tax percentage")?;
    let shipping_cents = money(&a.shipping, "Shipping")?;
    let discount_cents = round_product(subtotal_cents, discount_basis_points, 10_000)?;
    let discounted = subtotal_cents
        .checked_sub(discount_cents)
        .ok_or("Discount exceeds subtotal.")?;
    let taxable_cents = bounded_money(
        i128::from(discounted)
            + if a.shipping_taxable {
                i128::from(shipping_cents)
            } else {
                0
            },
    )?;
    let tax_cents = round_product(taxable_cents, tax_basis_points, 10_000)?;
    let total_cents =
        bounded_money(i128::from(discounted) + i128::from(shipping_cents) + i128::from(tax_cents))?;
    Ok(Calculation {
        line_cents,
        subtotal_cents,
        discount_cents,
        taxable_cents,
        tax_cents,
        shipping_cents,
        total_cents,
    })
}

fn total_lines(c: &Calculation, total_label: &str) -> Vec<AmountLine> {
    vec![
        amount("Subtotal", c.subtotal_cents),
        amount("Discount", -c.discount_cents),
        amount("Tax", c.tax_cents),
        amount("Shipping", c.shipping_cents),
        amount(total_label, c.total_cents),
    ]
}

fn amount(label: &str, cents: i64) -> AmountLine {
    AmountLine {
        label: label.into(),
        cents,
    }
}

impl Draft {
    fn check_shape(&self) -> Result<(), String> {
        bounded_text(&self.header.number, 64, "Document number")?;
        bounded_text(&self.header.issued, 32, "Issue date")?;
        for party in [&self.header.from, &self.header.to] {
            bounded_text(&party.name, 256, "Party name")?;
            bounded_text(&party.address, 2048, "Address")?;
        }
        bounded_text(&self.header.notes, 4096, "Notes")?;
        match &self.body {
            Body::Commercial(d) => {
                bounded_text(&d.currency, 16, "Currency")?;
                check_adjustment_shape(&d.adjustments)?;
                for (value, cap, label) in [
                    (&d.due, 32, "Due date"),
                    (&d.valid_until, 32, "Valid until"),
                    (&d.delivery_date, 32, "Delivery date"),
                    (&d.delivery_address, 2048, "Delivery address"),
                    (&d.payment_date, 32, "Payment date"),
                    (&d.payment_method, 256, "Payment method"),
                    (&d.payment_reference, 64, "Payment reference"),
                    (&d.paid, 32, "Amount paid"),
                    (&d.original_reference, 64, "Original reference"),
                    (&d.reason, 2048, "Reason"),
                ] {
                    bounded_text(value, cap, label)?;
                }
                check_ids(d.items.iter().map(|r| r.id.as_str()), d.items.len())?;
                for row in &d.items {
                    bounded_text(&row.description, 2048, "Description")?;
                    bounded_text(&row.quantity, 32, "Quantity")?;
                    bounded_text(&row.unit_price, 32, "Unit price")?;
                }
            }
            Body::Hours(d) => {
                bounded_text(&d.currency, 16, "Currency")?;
                bounded_text(&d.due, 32, "Due date")?;
                check_adjustment_shape(&d.adjustments)?;
                check_ids(d.items.iter().map(|r| r.id.as_str()), d.items.len())?;
                for row in &d.items {
                    bounded_text(&row.date, 32, "Entry date")?;
                    bounded_text(&row.description, 2048, "Description")?;
                    bounded_text(&row.minutes, 32, "Minutes")?;
                    bounded_text(&row.rate, 32, "Hourly rate")?;
                }
            }
            Body::Expenses(d) => {
                bounded_text(&d.currency, 16, "Currency")?;
                bounded_text(&d.period_start, 32, "Period start")?;
                bounded_text(&d.period_end, 32, "Period end")?;
                bounded_text(&d.advance, 32, "Advance")?;
                check_ids(d.items.iter().map(|r| r.id.as_str()), d.items.len())?;
                for row in &d.items {
                    bounded_text(&row.date, 32, "Expense date")?;
                    bounded_text(&row.description, 2048, "Description")?;
                    bounded_text(&row.category, 256, "Expense category")?;
                    bounded_text(&row.amount, 32, "Expense amount")?;
                }
            }
            Body::PackingSlip(d) => {
                bounded_text(&d.shipment_reference, 64, "Shipment reference")?;
                bounded_text(&d.order_reference, 64, "Order reference")?;
                check_ids(d.items.iter().map(|r| r.id.as_str()), d.items.len())?;
                for row in &d.items {
                    bounded_text(&row.sku, 64, "SKU")?;
                    bounded_text(&row.description, 2048, "Description")?;
                    bounded_text(&row.quantity, 32, "Quantity")?;
                }
            }
        }
        Ok(())
    }

    fn commercial(&self, d: &CommercialDraft) -> Result<MonetaryDocument, String> {
        currency(&d.currency)?;
        for item in &d.items {
            required(&item.description, "Item description")?;
        }
        let calculation = calculate_items(&d.items, &d.adjustments)?;
        let (from, to) = match d.kind {
            CommercialKind::Receipt => ("Payee", "Payer"),
            CommercialKind::PurchaseOrder => ("Buyer", "Supplier"),
            _ => ("Seller", "Customer"),
        };
        let mut header = self.render_header(from, to);
        let mut totals = total_lines(
            &calculation,
            if d.kind == CommercialKind::CreditNote {
                "Credit total"
            } else {
                "Total"
            },
        );
        match d.kind {
            CommercialKind::Invoice | CommercialKind::Bill => {
                optional_later_date(&self.header.issued, &d.due, "Due date")?;
                detail(&mut header, "Due date", &d.due);
            }
            CommercialKind::Quote => {
                later_date(&self.header.issued, &d.valid_until, "Valid until")?;
                detail(&mut header, "Valid until", &d.valid_until);
                detail(&mut header, "Status", "Quotation — not an invoice");
            }
            CommercialKind::Proforma => {
                detail(
                    &mut header,
                    "Status",
                    "Preliminary proforma — not a final invoice or payment receipt",
                );
            }
            CommercialKind::PurchaseOrder => {
                later_date(&self.header.issued, &d.delivery_date, "Delivery date")?;
                required(&d.delivery_address, "Delivery address")?;
                detail(&mut header, "Delivery date", &d.delivery_date);
                detail(&mut header, "Deliver to", &d.delivery_address);
            }
            CommercialKind::Receipt => {
                date(&d.payment_date, "Payment date")?;
                if d.payment_date > self.header.issued {
                    return Err("Payment date cannot be after the receipt issue date.".into());
                }
                required(&d.payment_method, "Payment method")?;
                required(&d.payment_reference, "Payment reference")?;
                let paid = money(&d.paid, "Amount received")?;
                if paid == 0 || paid > calculation.total_cents {
                    return Err(
                        "Amount received must be greater than zero and no more than the total."
                            .into(),
                    );
                }
                detail(&mut header, "Payment date", &d.payment_date);
                detail(&mut header, "Payment method", &d.payment_method);
                detail(&mut header, "Payment reference", &d.payment_reference);
                totals.push(amount("Balance remaining", calculation.total_cents - paid));
                totals.push(amount("Amount received", paid));
            }
            CommercialKind::CreditNote => {
                required(&d.original_reference, "Original invoice reference")?;
                required(&d.reason, "Credit reason")?;
                if calculation.total_cents == 0 {
                    return Err("Credit total must be greater than zero.".into());
                }
                detail(&mut header, "Original invoice", &d.original_reference);
                detail(&mut header, "Credit reason", &d.reason);
                detail(
                    &mut header,
                    "Direction",
                    "Reduces the original invoice balance; does not modify that invoice",
                );
            }
        }
        adjustment_details(&mut header, &d.adjustments);
        let rows = d
            .items
            .iter()
            .zip(&calculation.line_cents)
            .map(|(r, cents)| {
                Ok(vec![
                    r.description.clone(),
                    r.quantity.trim().into(),
                    format_money(money(&r.unit_price, "Unit price")?),
                    format_money(*cents),
                ])
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(MonetaryDocument {
            header,
            currency: d.currency.clone(),
            columns: strings(&["Description", "Quantity", "Unit price", "Amount"]),
            rows,
            totals,
        })
    }

    fn hours(&self, d: &HoursDraft) -> Result<MonetaryDocument, String> {
        currency(&d.currency)?;
        optional_later_date(&self.header.issued, &d.due, "Due date")?;
        let calculation = calculate_hours(&d.items, &d.adjustments)?;
        let mut rows = Vec::with_capacity(d.items.len());
        for (r, cents) in d.items.iter().zip(&calculation.line_cents) {
            date(&r.date, "Entry date")?;
            if r.date > self.header.issued {
                return Err("Time entry date cannot be after the issue date.".into());
            }
            required(&r.description, "Entry description")?;
            rows.push(vec![
                r.date.clone(),
                r.description.clone(),
                r.minutes.trim().into(),
                format_money(money(&r.rate, "Hourly rate")?),
                format_money(*cents),
            ]);
        }
        let mut header = self.render_header("Service provider", "Customer");
        adjustment_details(&mut header, &d.adjustments);
        detail(&mut header, "Due date", &d.due);
        detail(
            &mut header,
            "Time basis",
            "Minutes × hourly rate ÷ 60; each line rounded to cents",
        );
        Ok(MonetaryDocument {
            header,
            currency: d.currency.clone(),
            columns: strings(&["Date", "Description", "Minutes", "Hourly rate", "Amount"]),
            rows,
            totals: total_lines(&calculation, "Total"),
        })
    }

    fn expenses(&self, d: &ExpenseDraft) -> Result<MonetaryDocument, String> {
        currency(&d.currency)?;
        row_count(d.items.len())?;
        date(&d.period_start, "Period start")?;
        later_date(&d.period_start, &d.period_end, "Period end")?;
        let mut rows = Vec::with_capacity(d.items.len());
        let mut amounts = Vec::with_capacity(d.items.len());
        for r in &d.items {
            date(&r.date, "Expense date")?;
            if r.date < d.period_start || r.date > d.period_end {
                return Err("Every expense date must fall within the report period.".into());
            }
            required(&r.description, "Expense description")?;
            required(&r.category, "Expense category")?;
            let cents = money(&r.amount, "Expense amount")?;
            amounts.push(cents);
            rows.push(vec![
                r.date.clone(),
                r.description.clone(),
                r.category.clone(),
                format_money(cents),
            ]);
        }
        let subtotal = sum_money(&amounts)?;
        let advance = money(&d.advance, "Advance")?;
        let balance = subtotal - advance;
        let mut header = self.render_header("Claimant", "Reimbursing party");
        detail(&mut header, "Period start", &d.period_start);
        detail(&mut header, "Period end", &d.period_end);
        Ok(MonetaryDocument {
            header,
            currency: d.currency.clone(),
            columns: strings(&["Date", "Description", "Category", "Amount"]),
            rows,
            totals: vec![
                amount("Expenses", subtotal),
                amount("Advance", -advance),
                amount(
                    if balance >= 0 {
                        "Reimbursement"
                    } else {
                        "Amount to return"
                    },
                    balance.abs(),
                ),
            ],
        })
    }

    fn packing(&self, d: &PackingSlipDraft) -> Result<PackingDocument, String> {
        row_count(d.items.len())?;
        required(&d.shipment_reference, "Shipment reference")?;
        required(&d.order_reference, "Order reference")?;
        let mut rows = Vec::with_capacity(d.items.len());
        for r in &d.items {
            required(&r.description, "Item description")?;
            if decimal(&r.quantity, 3, MAX_QUANTITY_MILLI, "Quantity")? == 0 {
                return Err("Quantity must be greater than zero.".into());
            }
            rows.push(vec![
                r.description.clone(),
                r.sku.clone(),
                r.quantity.trim().into(),
            ]);
        }
        let mut header = self.render_header("Sender", "Recipient");
        detail(&mut header, "Shipment reference", &d.shipment_reference);
        detail(&mut header, "Order reference", &d.order_reference);
        Ok(PackingDocument {
            header,
            columns: strings(&["Description", "SKU", "Quantity"]),
            rows,
        })
    }
}

fn adjustment_details(header: &mut DocumentHeader, adjustments: &Adjustments) {
    detail(
        header,
        "Discount rate",
        &format!("{}% of item subtotal", adjustments.discount_percent.trim()),
    );
    detail(
        header,
        "Tax rate",
        &format!(
            "{}% after discount; shipping {}",
            adjustments.tax_percent.trim(),
            if adjustments.shipping_taxable {
                "taxable"
            } else {
                "not taxable"
            }
        ),
    );
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).into()).collect()
}
fn detail(header: &mut DocumentHeader, label: &str, value: &str) {
    if !value.trim().is_empty() {
        header.details.push((label.into(), value.into()));
    }
}

fn check_adjustment_shape(a: &Adjustments) -> Result<(), String> {
    bounded_text(&a.discount_percent, 32, "Discount percentage")?;
    bounded_text(&a.tax_percent, 32, "Tax percentage")?;
    bounded_text(&a.shipping, 32, "Shipping")
}

fn check_ids<'a>(ids: impl Iterator<Item = &'a str>, count: usize) -> Result<(), String> {
    if count > MAX_ROWS {
        return Err("A document may contain at most 200 rows.".into());
    }
    let mut seen = BTreeSet::new();
    for id in ids {
        bounded_text(id, 64, "Row ID")?;
        required(id, "Row ID")?;
        if !seen.insert(id) {
            return Err("Each row needs a unique ID.".into());
        }
    }
    Ok(())
}

fn row_count(count: usize) -> Result<(), String> {
    if count == 0 || count > MAX_ROWS {
        Err("Add between 1 and 200 rows.".into())
    } else {
        Ok(())
    }
}

fn bounded_text(value: &str, cap: usize, label: &str) -> Result<(), String> {
    if value.len() > cap {
        return Err(format!("{label} exceeds {cap} UTF-8 bytes."));
    }
    if value
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(format!("{label} contains unsupported control characters."));
    }
    Ok(())
}

fn required(value: &str, label: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!("Enter {label}."))
    } else {
        Ok(())
    }
}

fn currency(value: &str) -> Result<(), String> {
    if value.len() == 3 && value.bytes().all(|b| b.is_ascii_uppercase()) {
        Ok(())
    } else {
        Err(
            "Use a three-letter uppercase currency label. All amounts use two decimal places."
                .into(),
        )
    }
}

fn date(value: &str, label: &str) -> Result<(), String> {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || bytes
            .iter()
            .enumerate()
            .any(|(i, b)| i != 4 && i != 7 && !b.is_ascii_digit())
    {
        return Err(format!("Use YYYY-MM-DD for {label}."));
    }
    let year = value[..4]
        .parse::<u32>()
        .map_err(|_| format!("Invalid {label}."))?;
    let month = value[5..7]
        .parse::<u32>()
        .map_err(|_| format!("Invalid {label}."))?;
    let day = value[8..]
        .parse::<u32>()
        .map_err(|_| format!("Invalid {label}."))?;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    };
    if !(1900..=9999).contains(&year) || day == 0 || day > days {
        return Err(format!(
            "Enter a valid Gregorian {label} between 1900 and 9999."
        ));
    }
    Ok(())
}

fn later_date(start: &str, end: &str, label: &str) -> Result<(), String> {
    date(end, label)?;
    if end < start {
        Err(format!("{label} cannot be before {start}."))
    } else {
        Ok(())
    }
}

fn optional_later_date(start: &str, end: &str, label: &str) -> Result<(), String> {
    if end.is_empty() {
        Ok(())
    } else {
        later_date(start, end, label)
    }
}

fn money(value: &str, label: &str) -> Result<i64, String> {
    decimal(value, 2, MAX_MONEY_CENTS, label)
}

fn decimal(value: &str, places: u32, max: i64, label: &str) -> Result<i64, String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 32 {
        return Err(format!("Enter {label} as a nonnegative decimal."));
    }
    let mut parts = value.split('.');
    let whole = parts.next().ok_or_else(|| format!("Enter {label}."))?;
    let fraction = parts.next();
    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || parts.next().is_some()
        || fraction.is_some_and(|f| {
            f.is_empty()
                || places == 0
                || f.len() > places as usize
                || !f.bytes().all(|b| b.is_ascii_digit())
        })
    {
        return Err(format!(
            "{label} needs a nonnegative decimal with at most {places} decimal places; no signs or exponents."
        ));
    }
    let whole = whole
        .parse::<i128>()
        .map_err(|_| format!("{label} is too large."))?;
    let scale = 10_i128.pow(places);
    let fractional = match fraction {
        Some(f) => f
            .parse::<i128>()
            .map_err(|_| format!("Invalid {label}."))?
            .checked_mul(10_i128.pow(places - f.len() as u32))
            .ok_or_else(|| format!("{label} is too large."))?,
        None => 0,
    };
    let scaled = whole
        .checked_mul(scale)
        .and_then(|v| v.checked_add(fractional))
        .ok_or_else(|| format!("{label} is too large."))?;
    if scaled > i128::from(max) {
        return Err(format!("{label} exceeds the supported limit."));
    }
    i64::try_from(scaled).map_err(|_| format!("{label} exceeds the supported limit."))
}

fn bounded_money(value: i128) -> Result<i64, String> {
    if !(0..=i128::from(MAX_MONEY_CENTS)).contains(&value) {
        return Err("Calculated amount exceeds the supported limit of 10,000,000,000.00.".into());
    }
    i64::try_from(value).map_err(|_| "Calculated amount is too large.".into())
}

fn round_product(a: i64, b: i64, denominator: i128) -> Result<i64, String> {
    let product = i128::from(a)
        .checked_mul(i128::from(b))
        .ok_or("Calculated amount is too large.")?;
    let rounded = product
        .checked_add(denominator / 2)
        .ok_or("Calculated amount is too large.")?
        / denominator;
    bounded_money(rounded)
}

fn sum_money(values: &[i64]) -> Result<i64, String> {
    let total = values.iter().try_fold(0_i128, |sum, v| {
        sum.checked_add(i128::from(*v))
            .ok_or("Calculated amount is too large.")
    })?;
    bounded_money(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn ready(kind: DocumentKind) -> Draft {
        let mut draft = Draft::new(kind);
        draft.header = Header {
            number: "TEST-1".into(),
            issued: "2026-12-01".into(),
            from: Party {
                name: "Sender".into(),
                address: "Address".into(),
            },
            to: Party {
                name: "Recipient".into(),
                address: "Address".into(),
            },
            notes: String::new(),
        };
        if let Body::Commercial(d) = &mut draft.body {
            d.items[0].description = "Service".into();
            d.items[0].unit_price = "100.00".into();
        }
        draft
    }

    #[test]
    fn decimal_oracle_checks_complete_drafts_and_exact_results() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/business_documents.json"
        ))
        .unwrap();
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 49);
        for case in cases {
            let id = case["id"].as_str().unwrap();
            let parsed = Draft::from_json(&case["draft"].to_string());
            if case["expected_error"] == true {
                assert!(
                    parsed.and_then(|d| d.validate()).is_err(),
                    "{id}: must reject"
                );
                continue;
            }
            let draft = parsed.unwrap_or_else(|error| panic!("{id}: {error}"));
            let rendered = draft
                .validate()
                .unwrap_or_else(|error| panic!("{id}: {error}"));
            let expected = &case["expected"];
            let calculation = match &draft.body {
                Body::Commercial(d) => Some(calculate_items(&d.items, &d.adjustments).unwrap()),
                Body::Hours(d) => Some(calculate_hours(&d.items, &d.adjustments).unwrap()),
                _ => None,
            };
            if let Some(c) = calculation {
                let actual = json!({"line_cents":c.line_cents,"subtotal_cents":c.subtotal_cents,
                    "discount_cents":c.discount_cents,"taxable_cents":c.taxable_cents,
                    "tax_cents":c.tax_cents,"shipping_cents":c.shipping_cents,"total_cents":c.total_cents});
                assert_eq!(&actual, expected, "{id}");
                let ValidatedDocument::Monetary(doc) = rendered else {
                    panic!("{id}: expected monetary output")
                };
                assert_eq!(doc.rows.len(), c.line_cents.len(), "{id}");
                for (row, cents) in doc.rows.iter().zip(&c.line_cents) {
                    assert_eq!(row.last(), Some(&format_money(*cents)), "{id}");
                }
                assert_eq!(doc.totals[0].cents, c.subtotal_cents, "{id}");
                assert_eq!(doc.totals[1].cents, -c.discount_cents, "{id}");
                assert_eq!(doc.totals[2].cents, c.tax_cents, "{id}");
                assert_eq!(doc.totals[3].cents, c.shipping_cents, "{id}");
                assert_eq!(doc.totals[4].cents, c.total_cents, "{id}");
            } else {
                match rendered {
                    ValidatedDocument::Monetary(doc) => {
                        let subtotal = expected["subtotal_cents"].as_i64().unwrap();
                        let advance = expected["advance_cents"].as_i64().unwrap();
                        let balance = expected["balance_cents"].as_i64().unwrap();
                        assert_eq!(doc.totals[0], amount("Expenses", subtotal), "{id}");
                        assert_eq!(doc.totals[1], amount("Advance", -advance), "{id}");
                        assert_eq!(
                            doc.totals[2],
                            amount(
                                if balance < 0 {
                                    "Amount to return"
                                } else {
                                    "Reimbursement"
                                },
                                balance.abs()
                            ),
                            "{id}"
                        );
                        for (row, cents) in doc
                            .rows
                            .iter()
                            .zip(expected["line_cents"].as_array().unwrap())
                        {
                            assert_eq!(
                                row.last(),
                                Some(&format_money(cents.as_i64().unwrap())),
                                "{id}"
                            );
                        }
                    }
                    ValidatedDocument::PackingSlip(doc) => {
                        assert_eq!(
                            doc.rows.len() as u64,
                            expected["line_count"].as_u64().unwrap(),
                            "{id}"
                        );
                        assert_eq!(doc.columns, strings(&["Description", "SKU", "Quantity"]));
                    }
                }
            }
        }
    }

    #[test]
    fn incomplete_draft_round_trips_without_becoming_exportable() {
        for kind in DocumentKind::ALL {
            let draft = Draft::new(kind);
            assert_eq!(Draft::from_json(&draft.to_json().unwrap()).unwrap(), draft);
            assert!(draft.validate().is_err());
            assert!(draft.header.number.is_empty());
            assert!(draft.header.issued.is_empty());
        }
        let mut draft = ready(DocumentKind::Invoice);
        if let Body::Commercial(d) = &mut draft.body {
            d.items[0].unit_price = "12.".into();
        }
        assert!(draft.validate().is_err());
        assert_eq!(Draft::from_json(&draft.to_json().unwrap()).unwrap(), draft);
    }

    #[test]
    fn replacement_is_atomic_for_malformed_and_overlong_input() {
        let mut draft = ready(DocumentKind::Invoice);
        let saved = draft.clone();
        assert!(draft.replace_from_json("{broken").is_err());
        assert_eq!(draft, saved);
        assert!(
            draft
                .replace_from_json(&" ".repeat(MAX_DRAFT_BYTES + 1))
                .is_err()
        );
        assert_eq!(draft, saved);
        let mut candidate = saved.clone();
        candidate.header.notes = "x".repeat(4097);
        assert!(
            draft
                .replace_from_json(&serde_json::to_string(&candidate).unwrap())
                .is_err()
        );
        assert_eq!(draft, saved);
    }

    #[test]
    fn byte_budget_rejects_many_individually_bounded_descriptions() {
        let mut draft = ready(DocumentKind::Invoice);
        if let Body::Commercial(d) = &mut draft.body {
            d.items = (0..MAX_ROWS)
                .map(|n| Item {
                    id: n.to_string(),
                    description: "x".repeat(2048),
                    ..Item::default()
                })
                .collect();
        }
        assert!(draft.to_json().unwrap_err().contains("256 KiB"));
        assert!(draft.validate().is_err());
        draft.header.from.name = "é".repeat(129);
        assert!(draft.to_json().unwrap_err().contains("UTF-8 bytes"));
    }

    #[test]
    fn canonical_dates_handle_leap_centuries_and_reject_unicode() {
        assert!(date("2000-02-29", "Date").is_ok());
        assert!(date("2024-02-29", "Date").is_ok());
        for value in [
            "1900-02-29",
            "2100-02-29",
            "2026-02-29",
            "2026-04-31",
            "2026-00-01",
            "2026-12-00",
            "2026-1-01",
            "２０２６-１２-０１",
            "ééééé",
            "1899-12-31",
        ] {
            assert!(date(value, "Date").is_err(), "{value}");
        }
    }

    #[test]
    fn decimal_parser_rejects_ambiguous_or_unbounded_values() {
        for value in [
            "",
            "-0",
            "+1",
            "1e2",
            "NaN",
            "1,000",
            ".5",
            "1.",
            "1.001",
            "١",
            "1..0",
            "999999999999999999999999999999999999",
        ] {
            assert!(money(value, "Amount").is_err(), "{value}");
        }
        assert_eq!(money(" 1.2 ", "Amount").unwrap(), 120);
        assert_eq!(money("10000000000.00", "Amount").unwrap(), MAX_MONEY_CENTS);
        assert!(money("10000000000.01", "Amount").is_err());
        assert_eq!(format_money(i64::MIN), "-92233720368547758.08");
    }

    #[test]
    fn packing_slip_rejects_financial_fields_at_every_model_boundary() {
        let mut draft = ready(DocumentKind::PackingSlip);
        if let Body::PackingSlip(d) = &mut draft.body {
            d.shipment_reference = "SHIP-1".into();
            d.order_reference = "ORDER-1".into();
            d.items[0].description = "Unpriced item".into();
        }
        assert!(matches!(
            draft.validate(),
            Ok(ValidatedDocument::PackingSlip(_))
        ));
        for path in ["header", "body", "row"] {
            let mut value = serde_json::to_value(&draft).unwrap();
            match path {
                "header" => value["header"]["currency"] = json!("USD"),
                "body" => value["body"]["data"]["unit_price"] = json!("10.00"),
                _ => value["body"]["data"]["items"][0]["price"] = json!("10.00"),
            }
            assert!(Draft::from_json(&value.to_string()).is_err(), "{path}");
        }
    }

    #[test]
    fn receipt_partial_payment_and_credit_direction_are_explicit() {
        let mut draft = ready(DocumentKind::Receipt);
        if let Body::Commercial(d) = &mut draft.body {
            d.payment_date = "2026-12-01".into();
            d.payment_method = "Cash".into();
            d.payment_reference = "PAY-1".into();
            d.paid = "25.00".into();
        }
        let ValidatedDocument::Monetary(doc) = draft.validate().unwrap() else {
            panic!()
        };
        assert_eq!(doc.totals[5], amount("Balance remaining", 7500));
        assert_eq!(doc.totals[6], amount("Amount received", 2500));
        assert_eq!(doc.header.from_label, "Payee");
        if let Body::Commercial(d) = &mut draft.body {
            d.payment_date = "2026-12-02".into();
        }
        assert!(draft.validate().is_err());
        if let Body::Commercial(d) = &mut draft.body {
            d.payment_date = "2026-12-01".into();
            d.paid = "100.01".into();
        }
        assert!(draft.validate().is_err());
        let mut credit = ready(DocumentKind::CreditNote);
        if let Body::Commercial(d) = &mut credit.body {
            d.original_reference = "ORIGINAL-1".into();
            d.reason = "Partial refund".into();
        }
        let ValidatedDocument::Monetary(doc) = credit.validate().unwrap() else {
            panic!()
        };
        assert_eq!(doc.totals.last(), Some(&amount("Credit total", 10000)));
        assert!(
            doc.header
                .details
                .iter()
                .any(|(label, value)| label == "Direction" && value.contains("Reduces"))
        );
    }

    #[test]
    fn optional_dates_and_type_specific_fields_are_checked() {
        let mut invoice = ready(DocumentKind::Invoice);
        if let Body::Commercial(d) = &mut invoice.body {
            d.due = "2026-11-30".into();
        }
        assert!(invoice.validate().is_err());
        for kind in [
            DocumentKind::Quote,
            DocumentKind::Receipt,
            DocumentKind::PurchaseOrder,
            DocumentKind::CreditNote,
        ] {
            assert!(ready(kind).validate().is_err(), "{kind:?}");
        }
    }

    #[test]
    fn standalone_calculations_bound_rows_and_arithmetic() {
        assert!(calculate_items(&[], &Adjustments::default()).is_err());
        assert!(
            calculate_items(
                &vec![Item::default(); MAX_ROWS + 1],
                &Adjustments::default()
            )
            .is_err()
        );
        let item = Item {
            quantity: "1000000".into(),
            unit_price: "10000000000.00".into(),
            ..Item::default()
        };
        assert!(calculate_items(&[item], &Adjustments::default()).is_err());
        for value in ["0", "0.000"] {
            let item = Item {
                quantity: value.into(),
                ..Item::default()
            };
            assert!(calculate_items(&[item], &Adjustments::default()).is_err());
        }
    }
}
