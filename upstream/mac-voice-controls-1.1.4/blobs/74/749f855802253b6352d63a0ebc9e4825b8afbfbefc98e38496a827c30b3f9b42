# Iris Reader design system

## Product and scene

A native PDF workspace used for sustained reading at a desk, in daylight or evening light. Both light and dark themes are first-class; PDF pages retain their document colors. Interface theme and system-following mode are user-selectable.

## Visual direction

Restrained product UI. Black, white, and neutral grays, clear controls, and compact native typography. The document is the visual focus.

## Colors

Source of truth: `crates/ui-egui/src/theme.rs`, `Tokens::for_kind`.

| Role | Light | Dark |
| --- | --- | --- |
| Workspace | #F2F2F2 | #121212 |
| Panel | #FAFAFA | #1F1F1F |
| Surface | #FFFFFF | #262626 |
| Text | #1C1C1C | #F4F4F4 |
| Secondary text | #575757 | #BDBDBD |
| Primary action | #181818 | #F0F0F0 |
| Accent text | #2A2A2A | #D6D6D6 |
| Selection | #E0E0E0 | #414141 |

Use white text on black primary buttons in light mode and black text on white primary buttons in dark mode. Use neutral icons for inactive tools. Preserve semantic colors for actual document annotations and errors.

## Typography

Embedded Inter Regular, Medium, and SemiBold. JetBrains Mono for technical values. App heading 26 points, section heading 17–18 points, body and controls 12–14 points. Existing font scaling and accessibility labels remain supported.

## Layout and components

The home screen leads with an original iris-and-page mark, product name, and a document-opening action. New blank PDF and Combine files are secondary actions. Pinned folders and recent documents stay on the computer. The toolbar keeps document tabs, opening files, keyboard help, and theme selection.

Use 6-point control radii and 12-point large surface radii. Prefer spacing and dividers over nested cards. No promotional banners or decorative animation.

## Brand assets

`assets/app-icon/iris-reader.svg` is the original master. `cargo run --release -p xtask -- iris-icons` generates platform icons. The mark combines an opening page pair and a central iris petal; the palette is black, gray, and white.

## Local behavior

No update service, provider integrations, or external-browser launch. A document's external address can be inspected and explicitly copied. Internal page navigation and local document tools retain their behavior. About provides local upstream credits and license information.

The Iris interface defaults to 125% scale (25% larger text, icons, controls, and spacing). Document/scene data and exported file geometry are unchanged. Keep compact-window controls reachable at this size.

Navigation and task sidebars use narrower defaults to preserve document space at 125% interface scale. Native resizable panes remain adjustable.
