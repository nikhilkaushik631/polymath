# Iris Reader

## Register

product

## Users

People reading and working with PDF files on their own computer, including this application's owner. The primary workflow is opening a local document, reading it, and using the existing annotation, editing, organization, signing, and OCR tools when needed.

## Product Purpose

A native, local PDF workspace based on the open-source PdfCraft engine. Documents and processing stay on the computer. No account, remote update service, promotional links, or cloud provider is part of Iris Reader.

## Brand Personality

Quiet, clear, personal. The user selected a native interface with light and dark themes and black-and-white controls.

## Anti-references

No upstream promotional banners, community buttons, sales surfaces, cloud upsells, or implied affiliation with the original project's brand. Keep the reading surface free of decoration.

## Design Principles

- Give opening and reading a document priority over discovering features.
- Keep existing PDF capabilities and familiar native interactions accessible.
- Make local processing a property of the application, not a marketing claim.
- Preserve provenance and license notices in local credits.
- Use one consistent visual vocabulary across both themes.

## Accessibility & Inclusion

Preserve keyboard shortcuts, accessibility labels, interface scaling, and system theme support. Maintain readable text contrast in both themes. Keep PDF page colors independent of application chrome. Do not add decorative motion.

Coding-agent authoring is documented in [Using Iris with coding agents](docs/USING_WITH_AGENTS.md). The owner-requested project connections use local stdio MCP; Writer, Sheets, and Slides offer a macOS helper for a persistent live app window, while Reader uses an independent PDF engine session. Ordinary app launches do not enable control servers.

The Iris interface defaults to 125% scale (25% larger text, icons, controls, and spacing). Document/scene data and exported file geometry are unchanged. Keep compact-window controls reachable at this size.

Navigation and task sidebars use narrower defaults to preserve document space at 125% interface scale. Native resizable panes remain adjustable.

Folders are chosen inside the native app. Automatically list supported files only from those saved choices, using normal macOS permission prompts. Removing a folder stops listing it without deleting its files.
