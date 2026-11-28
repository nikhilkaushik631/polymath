# GPUI design contract

The migration preserves the visual identity in [DESIGN.md](../DESIGN.md). Its purpose is to make complex layouts easier to compose and maintain. The current phase copies the original egui elements, layout, and behavior. Design improvements are deferred until that base is complete. A different renderer does not replace the existing product decisions or guarantee feature parity.

## Shared tokens

`gpui-app/src/theme.rs` owns the chrome palette and dimensions. `Palette::new(dark, workspace)` maps the existing neutral surfaces and workspace accents into GPUI colors. Content colors are independent: a photograph, document page or whiteboard keeps its original colors in either app theme.

All chrome measurements pass through `scaled()`, which applies the existing 1.25 interface scale exactly once. The macOS backing scale is separate. Text uses the existing 13.5-point body, 11.5-point supporting label, 19-point section and 30-point Home title sizes before scaling. Home retains the bundled Inter family and real font weights. No new font downloads or artwork are needed.

## Compose screens from native elements

`components.rs` returns concrete GPUI `Div` and `Stateful<Div>` elements. A caller supplies real document content and application actions through `.child(...)`, `.children(...)` and `.on_click(...)`. Shared components own appearance; workspace code owns behavior.

- `workspace` provides a flex column that can shrink inside the window.
- `toolbar` keeps common actions visible above a growing document pane.
- `row` and `column` establish consistent gaps without fixing content width.
- `surface` separates a settings group or document list with one border.
- `button` supports primary, secondary and ghost treatments.
- `title`, `section_header`, `caption` and `badge` establish text hierarchy.
- `empty_state` takes a specific explanation and a caller-supplied action.

Use one primary action in each task region. Avoid nested cards, decorative indicators, or invented recent files. Retain originally disabled controls and their original explanations; do not use disabled placeholders to claim newly ported workflows. Unported workflows must be explicit and must not discard current documents.

## Responsive layout and interaction

Keep Home free of a permanent sidebar. Let workspace launchers wrap; keep each label readable instead of shrinking text. Put `min_w_0()` on shrinking content and `min_h_0()` on document panes; attach scrolling to the pane that actually contains long content. Auxiliary rails start closed and remain narrow. Settings content is bounded by `SETTINGS_WIDTH`.

Buttons reserve a stable border and hit rectangle, with distinct hover, pressed and focus colors. `tab_index(0)` registers keyboard stops. GPUI 0.2.2 generates button click events for Enter and Space; the root view must also bind Tab and Shift-Tab to forward/backward focus traversal. Group related stops with `.tab_group()` and keep document shortcuts scoped away from editable fields.

The initial primitives use immediate state changes, so they introduce no motion that conflicts with Reduce Motion. Later transitions must respect the stored/system preference and must not move hit targets. Native accessibility semantics and VoiceOver behavior need explicit validation before claiming accessibility parity.

## Acceptance

Review Home, Settings and a real Reader file in light/dark modes at ordinary and narrow window sizes. Verify labels fit, action rows remain reachable, content scrolls, keyboard focus is visible, Enter/Space activate controls, and returning Home retains open tabs. New document editing routes additionally require undo, save, cancellation and unsaved-close tests before they replace their existing counterparts.

`gpui-app/tests/native_smoke.py` launches only its own native processes with synthetic fixtures, captures each window by process ID, and checks visible application labels with local macOS Vision OCR. It also checks keyboard navigation when existing macOS event-posting permission permits it. Window existence alone is insufficient: a missing GPUI font backend can produce correctly laid-out surfaces with no visible application text. Failed and successful capture reports remain separate.

The frontend skills were reviewed in the native product context. Their useful guidance is semantic colors, clear hierarchy, reusable controls, contrast, focus states, bounded layouts and honest empty/loading states. Marketing-specific typography bans, web package installation and perpetual decorative motion do not apply to this established desktop app.
