# Next Business batch: document workflows

Status: **source implementation underway; acceptance pending.** The original plan below now has a bounded typed model, independent Decimal fixtures, a native document workbench and a Writer/PDF adapter. See [Business documents](../BUSINESS_DOCUMENTS.md) and [current validation](business-documents-validation.md). No generic utility IDs were registered and acceptance counts remain unchanged. The full workflow gates below still apply; source presence does not establish reference feature parity or packaged delivery.

## Evidence and exact IDs

The local 548-tool inventory has 23 primary Business IDs: 13 already have source implementations; the ten below do not. The saved Business category page supplies the reference descriptions. It does **not** establish every input, template, option or output behavior; those require a focused public-tool walkthrough before a full-parity claim. No new network request or reference source-code copying was performed.

| Exact inventory ID | Reference contract from saved page | Required distinct workflow |
|---|---|---|
| `invoice-generator` | Professional invoices with line items, tax and discounts, saved as PDF | Seller/customer, number and dates, editable item rows, explicit tax/discount calculation, totals, PDF preview and export. |
| `receipt-generator` | Payment receipts as printable PDFs | Payment date/method/reference, payer/payee, paid amount and linked items; visibly identify it as a receipt, not an unpaid invoice. |
| `quote-generator` | Price quotes with validity dates | Customer, quote number, issue/valid-until dates, proposed items/prices and terms; distinguish estimate from payable invoice. |
| `bill-generator` | A quick bill for a customer | Compact seller/customer bill with items and total; short form sharing the same arithmetic and export engine. |
| `expense-report` | Itemized expenses for reimbursement | Claimant/report period, dated descriptions/categories, per-item amounts, total and explicit advance/reimbursement calculation. |
| `packing-slip` | Shipment contents without prices | Sender/recipient, shipment/order reference, item/SKU and shipped quantities. Omit price, tax, discount and monetary totals from the model passed to rendering, PDF text and metadata. |
| `invoice-hours` | Turn hours × rate into an invoice | Time entries, dates/descriptions, explicit hours/minutes, rates and calculated line amounts; feed the same invoice renderer without requiring re-entry. |
| `purchase-order` | Purchase orders to send to suppliers | Buyer/supplier, PO reference, delivery address/date, ordered items, quantities/prices and terms. |
| `proforma-invoice` | A preliminary invoice for quotes and customs | Separate proforma title/status, seller/customer and item valuations; clearly distinguish from a paid receipt or final invoice. Customs-specific fields remain discovery work. |
| `credit-note` | Credit notes for refunds and invoice corrections | Original invoice reference, credited items/amounts and reason, unambiguous reduction/credit total. Preserve the original invoice; do not silently mutate it. |

These are ten document types in one Business Documents workspace, not ten duplicate generic calculators. Suggested menu groups: **Sales** (invoice, quote, proforma, bill), **Payments & corrections** (receipt, credit note), **Purchasing & delivery** (purchase order, packing slip), **Time & expenses** (timesheet invoice, expense report).

## Minimal local integration boundary

1. Add a bounded typed draft/calculation model independent of rendering. It should contain document kind, party/reference/date fields, explicit currency/precision policy and typed rows. Store monetary values as scaled integers; accept decimal strings, never binary floats. Validate all draft changes before replacing accepted state. An unregistered arithmetic/model module would be a useful next implementation, but it must not count as ten finished tools.
2. Add native repeatable row editing, reorder/remove, keyboard navigation and a readable A4 preview. Existing generic Utilities fields are insufficient for item tables. Use one shared document editor with type-specific controls. Preserve each draft when browsing other tools; distinguish **Save draft**, **Open in Writer**, and **Export PDF**.
3. Construct an original `wordcraft_doc::Document` with paragraphs/tables, or a typed adapter into that model. Existing examples: `../writer/crates/engine/src/sample.rs` (`Document`, `Block::Table`, `Table::new`). Prefer native model construction over arbitrary HTML execution. Keep calculated totals separate from free-form editable text.
4. Reuse Writer's pagination/PDF path (`../writer/crates/engine/src/io.rs`, `ExportOptions::strict`, `save_bytes`/`save_path_with`) and command integration (`../writer/crates/engine/src/cmd/file.rs`, `file.new`, `file.saveAs`, `file.exportPdf`). The host already invokes the writer PDF engine in `src/office_preview.rs` and routes Writer commands in `src/automation.rs`. Opening a generated draft must create a new Writer document beside existing documents, never replace an unsaved session. Direct host handoff still needs a dedicated bounded API; changing the active workspace alone is not handoff.
5. Export only after a chosen destination; preserve source/draft on cancellation or error and fail without partial replacement. Reopen exported PDF in Reader, inspect page count and text, and retain editable draft separately. Normal use remains server-free. No invoice emailing, payment service or cloud endpoint is needed.

## Proposed arithmetic and bounds (to confirm against individual tool pages)

Use one explicit currency per document. Start with a stated two-decimal currency contract; do not imply support for every ISO currency precision. Quantity/hour precision, tax basis and rounding must be shown in the form. Suggested bounds: 200 rows, 256 KiB complete draft, 2 KiB description per row, 64-byte IDs, bounded Gregorian dates and capped page count. Money/quantity caps must be derived so every checked integer multiplication stays within `i128`; reject overflow atomically. No live tax rates, implied jurisdiction rules or exchange rates.

Proposed policy: round each quantity × unit-price line to cents, sum rounded lines, apply one explicit document discount, round it once, then apply supplied tax to the discounted subtotal and round once. Shipping is a separate explicitly taxable/non-taxable line. Credit/reimbursement sign conventions must be explicit. This is a proposed contract, not a claim about undocumented reference defaults.

Independent Python `Decimal` / `ROUND_HALF_UP` arithmetic checked during planning:

| Scenario | Exact expected values |
|---|---|
| Invoice: 2.5 × 19.99 and 3 × 7.50 | Lines 49.98 and 22.50; subtotal 72.48 |
| Same invoice: 10% discount, then 18% tax, then 5.00 non-taxable shipping | Discount 7.25; taxable subtotal 65.23; tax 11.74; final 81.97 |
| Timesheet: 90 minutes at 80.00/hour; 45 minutes at 125.00/hour | Lines 120.00 and 93.75; subtotal 213.75 |
| Expenses: 12.34 + 9.99 + 0.01; advance 5.00 | Expenses 22.34; reimbursement 17.34 |

These vectors are planning evidence, not executed Rust fixtures. When implementing, retain an independent Decimal fixture generator and golden expected JSON plus PDF structural/text checks; do not generate expected results from the Rust implementation itself.

## Acceptance gates

- Each exact ID: positive complete draft, document-specific required fields, invalid/empty/date/decimal input, maximum-row and one-over-limit cases; no state loss on failed edits.
- Half-cent ties, zero amounts, discounts equal to/substantially above subtotal, mixed tax settings, partial credits and expense advances above expenses. Reject ambiguous negatives; explicitly model credit direction.
- Unicode party names, long wrapped descriptions, escaping characters, repeated table headers and multi-page totals; no missing glyphs under strict PDF export. No blank continuation pages or clipped footer totals.
- Packing-slip PDF extraction must contain no monetary fields or hidden original priced draft; its own dedicated render model is required.
- Native light/dark form checks, row add/remove/reorder, keyboard editing, tab/draft preservation, cancellation and close-unsaved guards. PDF export/reopen and print preview are required before marking any ID complete.
- Every export must preserve the source/draft; repeat export must respect destination replacement confirmation. No automatic numbering side effects or date changes without a clear user action.

## License, storage and remaining fidelity

Use original layouts and existing licensed Writer/PDF components. Retain upstream notices; copy no reference branding, template code, client data or fonts. No new runtime download or embedded browser is needed. Bound synthetic receipts/PDFs and reuse the existing build cache; no duplicate release builds for this plan.

The same saved reference page advertises monthly-growth projections for `revenue-calculator`, annualized ROI and tax/day-rate handling for `freelance-rate-calculator`. Current `business_metrics.rs` explicitly implements narrower arithmetic contracts. Those distinctions need later parity work; source presence alone must not imply full reference coverage.

## Local evidence identities

- `.firecrawl/jellykit-business.json`: `3d35390a095a045c68a433b3a00bc1ca0ef873b531af077a1fa8d38050017955`
- `docs/research/jellykit/catalogue.json`: `3ec7d18356c2f0e101a0c69eee7970ba1e107e7262c840c61b462744a50a7756`
