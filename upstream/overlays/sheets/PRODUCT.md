# Iris Sheets

## Register

product

## Users and purpose

A personal, local desktop workspace for sheets. Preserve the existing editing and file-format workflows.

## Design direction

The user requested black and white, light and dark themes, new Iris icons, and removal of promotional links. Keep document colors separate from interface colors. No accounts, cloud flows, or decorative animation.

## Accessibility

Preserve keyboard commands, named controls, scaling, and readable contrast.

Coding-agent authoring is documented in [Using Iris with coding agents](docs/USING_WITH_AGENTS.md). The owner-requested project connections use local stdio MCP; Writer, Sheets, and Slides offer a macOS helper for a persistent live app window, while Reader uses an independent PDF engine session. Ordinary app launches do not enable control servers.

The Iris interface defaults to 125% scale (25% larger text, icons, controls, and spacing). Document/scene data and exported file geometry are unchanged. Keep compact-window controls reachable at this size.

Navigation and task sidebars use narrower defaults to preserve document space at 125% interface scale. Native resizable panes remain adjustable.

Folders are chosen inside the native app. Automatically list supported files only from those saved choices, using normal macOS permission prompts. Removing a folder stops listing it without deleting its files.
