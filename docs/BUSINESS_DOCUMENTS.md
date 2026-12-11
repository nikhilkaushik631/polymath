# Business documents

Mac source candidate; not yet included in a delivered DMG. Find **Business
documents** in Utilities, use **Documents** in its navigation, or search for a
document name such as invoice or packing slip. This is an original Polymath
workspace using the existing native controls, fonts and theme.

## Choose a document

| Group | Documents |
| --- | --- |
| Sales | Invoice, Quote, Proforma invoice, Bill |
| Payments & corrections | Receipt, Credit note |
| Purchasing & delivery | Purchase order, Packing slip |
| Time & expenses | Time invoice, Expense report |

Each type keeps its own in-memory draft when you browse other tools. Enter
document references, dates and parties yourself; Polymath does not invent
customer details, document numbers or dates. Item rows can be added, reordered
and removed. **Undo last edit** restores the previous change, including removal.
The app's unsaved-work guard includes these drafts.

Wide windows show fields beside **Document review**. In narrower windows,
**Edit** and **Review** remain available in the action bar. **Generate preview**
renders the actual generated PDF locally, one A4 page at a time. Use **Fit page**
to inspect the whole sheet, **Fit width** and scrolling to read it, and Previous /
Next page for longer documents. Editing invalidates the preview; generate it again
to see the change. **Details** shows selectable content and exact totals.

Preview keeps only the current PDF and page image in memory, writes no temporary
document, and permits one background operation at a time. It supports 1–64 pages,
PDFs up to 32 MiB, and a page raster up to 8 MiB. These are output/cache limits,
not a guarantee of total process memory. The preview does not run PDF scripts.

## Save and export

- **Save draft** writes a bounded `.json` file, including unfinished fields.
- **Open draft** reads that format. Replacing an unsaved draft of the same type
  requires confirmation; other document types remain intact.
- **Open in Writer** creates a new, unsaved Writer document beside existing work.
  It is a copy: subsequent Writer edits do not update the structured draft.
- **Export PDF** validates the draft and uses Writer's strict PDF export with an
  original A4 layout. The destination is selected explicitly. Save cancellation
  or export failure preserves the draft. Saving a PDF does not mark the editable
  draft as saved.

## Calculation rules and limits

One explicit currency code is used per document. Amounts have two decimal
places; this is not a claim that every currency uses that precision. Quantities
accept up to three decimals; time entries use whole minutes and an hourly rate.
Each line rounds half up to cents, then the document discount and supplied tax
are rounded separately. Shipping taxability is explicit. No exchange rates or
tax rates are inferred.

Receipts distinguish amount received from the remaining balance. Credit notes
state their original invoice reference and reduction direction. An expense
advance above the claim produces an amount to return. Packing slips use a
separate model with no generated price, tax, currency or financial-total fields.

Limits: 200 rows, 256 KiB per draft, bounded text and checked integer arithmetic.
Strict export refuses missing glyphs. Native save/open panels, full-host Writer
handoff, PDF reopen/print and exhaustive pagination remain acceptance gates;
see [validation](testing/business-documents-validation.md). These ten candidate
workflows do not increase the accepted 202/548 baseline or the 242-tool registry.
