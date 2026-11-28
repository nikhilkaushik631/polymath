# Iris Writer design

Use neutral grays, black, and white for application chrome. Primary controls invert in dark mode. Documents retain their own colors. The original Iris icon combines a petal with a writer symbol. Theme tokens in `crates/ui-egui/src/theme.rs` are the source of truth. Keep readable native controls and existing keyboard access.

The Iris interface defaults to 125% scale (25% larger text, icons, controls, and spacing). Document/scene data and exported file geometry are unchanged. Keep compact-window controls reachable at this size.

Navigation and task sidebars use narrower defaults to preserve document space at 125% interface scale. Native resizable panes remain adjustable.
