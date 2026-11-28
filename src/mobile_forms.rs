//! Phone metrics for framework controls, whose sizes do not use egui spacing.
use std::sync::Arc;

use craft::theme::{AppSizes, SizeValue};
use craft::ui::runtime::frame::FrameInput;

const METRICS: &[(&str, f32)] = &[
    ("size.control.sm", 48.0),
    ("size.control.md", 48.0),
    ("size.button", 48.0),
    ("size.dialog.button_height", 48.0),
    ("size.row.menu", 48.0),
    ("size.row.text", 24.0),
    ("size.panel_header", 48.0),
    ("size.icon.sm", 20.0),
    ("size.icon.md", 22.0),
    ("size.icon.lg", 24.0),
    ("radius.button", 8.0),
    ("radius.control", 8.0),
    ("typography.body.size", 15.0),
    ("typography.body.line_height", 22.0),
    ("typography.body_strong.size", 15.0),
    ("typography.body_strong.line_height", 22.0),
    ("typography.label.size", 15.0),
    ("typography.label.line_height", 22.0),
    ("typography.caption.size", 13.0),
    ("typography.caption.line_height", 18.0),
];

#[derive(Clone)]
struct CachedSizes {
    original: Arc<AppSizes>,
    phone: Arc<AppSizes>,
}

fn sized(original: &AppSizes) -> AppSizes {
    let mut phone = original.clone();
    for values in [&mut phone.all, &mut phone.compact, &mut phone.comfortable] {
        for &(key, value) in METRICS {
            values.insert(key.to_owned(), SizeValue::Number(value));
        }
    }
    phone
}

/// Keep commands, host, language, theme and existing app overrides; replace only
/// phone control metrics and the workspace accent. A cache entry per workspace
/// keeps token resolution stable even for engines that recreate an empty Arc.
pub(crate) fn adapt(
    ctx: &egui::Context,
    workspace: crate::Workspace,
    dark: bool,
    mut input: FrameInput,
) -> FrameInput {
    if !crate::mobile::enabled(ctx) {
        return input;
    }
    let key = egui::Id::new(("polymath-phone-form-sizes", workspace.label()));
    let original = &input.root.sizes;
    input.root.sizes = ctx.data_mut(|data| {
        if let Some(cached) = data.get_temp::<CachedSizes>(key)
            && (Arc::ptr_eq(original, &cached.original) || **original == *cached.original)
        {
            return cached.phone;
        }
        let phone = Arc::new(sized(original));
        data.insert_temp(
            key,
            CachedSizes {
                original: Arc::clone(original),
                phone: Arc::clone(&phone),
            },
        );
        phone
    });
    input.root = input
        .root
        .accent(Some(craft::theme::Rgba(workspace.accent(dark).to_array())));
    input
}

/// Reader supplies this callback after it has assembled its command/host input.
pub(crate) fn adapt_reader(ctx: &egui::Context, input: FrameInput) -> FrameInput {
    let dark = input.root.resolved(ctx).mode == craft::theme::Mode::Dark;
    adapt(ctx, crate::Workspace::Reader, dark, input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_metrics_validate_and_preserve_unrelated_density_overrides() {
        let mut original = AppSizes::default();
        original
            .all
            .insert("typography.display.size".into(), SizeValue::Number(26.0));
        original
            .compact
            .insert("space.gap.stack".into(), SizeValue::Number(7.0));
        let phone = sized(&original);
        AppSizes::parse(phone.to_json().as_bytes())
            .expect("phone metrics must use supported paths and ranges");
        assert_eq!(
            phone.all["typography.display.size"],
            SizeValue::Number(26.0)
        );
        assert_eq!(phone.compact["space.gap.stack"], SizeValue::Number(7.0));
        for values in [&phone.all, &phone.compact, &phone.comfortable] {
            assert_eq!(values["size.control.sm"], SizeValue::Number(48.0));
            assert_eq!(values["size.dialog.button_height"], SizeValue::Number(48.0));
        }
    }

    #[test]
    fn current_builtin_themes_resolve_phone_controls_and_close_targets_at_48_points() {
        let phone = sized(&AppSizes::default());
        for id in ["craft.artcraft", "craft.graphite"] {
            let theme = craft::theme::builtins()
                .iter()
                .find(|theme| theme.id.as_str() == id)
                .expect("host theme");
            for mode in [craft::theme::Mode::Light, craft::theme::Mode::Dark] {
                for size in [craft::theme::Size::Compact, craft::theme::Size::Comfortable] {
                    let appearance = craft::theme::Appearance {
                        mode,
                        size,
                        contrast: craft::theme::Contrast::Standard,
                        text_size: craft::theme::TextSize::default(),
                        reduced_motion: true,
                    };
                    let tokens =
                        craft::theme::resolve_sized(theme, appearance, None, &phone).tokens;
                    assert_eq!(tokens.size.icon.lg, 24.0);
                    assert!(tokens.size.icon.sm <= tokens.size.icon.md);
                    assert!(tokens.size.icon.md <= tokens.size.icon.lg);
                    assert!(tokens.size.row.text >= tokens.typography.body.line_height);
                    assert!(tokens.size.row.text <= tokens.size.control.sm);
                    assert_eq!(tokens.size.control.sm, 48.0);
                    assert_eq!(tokens.size.control.md, 48.0);
                    assert_eq!(tokens.size.panel_header, 48.0);
                    assert_eq!(tokens.size.dialog.button_height, 48.0);
                    assert_eq!(tokens.shape.radius.button, 8.0);
                    assert_eq!(tokens.shape.radius.control, 8.0);
                }
            }
        }
    }

    #[test]
    fn desktop_keeps_original_metrics_and_phone_reuses_equal_input_cache() {
        let ctx = egui::Context::default();
        let root = craft::ui::runtime::env::RootEnv::new();
        let original = Arc::clone(&root.sizes);
        let desktop = adapt(&ctx, crate::Workspace::Writer, false, FrameInput::new(root));
        assert!(Arc::ptr_eq(&original, &desktop.root.sizes));
        ctx.data_mut(|data| data.insert_temp(egui::Id::new("polymath.mobile"), true));
        let first = adapt(
            &ctx,
            crate::Workspace::Writer,
            false,
            FrameInput::new(craft::ui::runtime::env::RootEnv::new()),
        );
        let second = adapt(
            &ctx,
            crate::Workspace::Writer,
            true,
            FrameInput::new(craft::ui::runtime::env::RootEnv::new()),
        );
        assert!(Arc::ptr_eq(&first.root.sizes, &second.root.sizes));
    }

    fn phone_writer(ctx: &egui::Context) -> crate::Polymath {
        crate::services::install_runtime(ctx).expect("install test UI runtime");
        let mut app = crate::Polymath::new(
            ctx,
            #[cfg(target_os = "macos")]
            Default::default(),
        );
        app.enable_mobile(ctx);
        app.activate(crate::Workspace::Writer, ctx);
        app.writer
            .run(
                "text.insert",
                serde_json::json!({"text": "Keep this paragraph"}),
            )
            .unwrap();
        app
    }

    #[test]
    fn phone_paragraph_footer_and_tabs_preserve_document() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;

        for size in [
            egui::vec2(320.0, 520.0),
            egui::vec2(360.0, 520.0),
            egui::vec2(700.0, 360.0),
        ] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(size)
                .build_eframe(|cc| phone_writer(&cc.egui_ctx));
            harness.run_steps(5);
            let document_id = harness.state().writer.session.document_id();
            let before = harness
                .state_mut()
                .writer
                .run("document.inspect", serde_json::json!({}))
                .unwrap();
            for dismiss in ["Cancel", "Escape"] {
                harness
                    .state_mut()
                    .writer
                    .run("para.dialog", serde_json::json!({}))
                    .unwrap();
                harness.run_steps(6);
                let tabs = harness.get_by_role_and_label(Role::Button, "Tabs…").rect();
                let cancel = harness.get_by_role_and_label(Role::Button, "Cancel").rect();
                let ok = harness.get_by_role_and_label(Role::Button, "OK").rect();
                let viewport = harness.ctx.content_rect();
                for (label, rect) in [("Cancel", cancel), ("OK", ok)] {
                    assert!(
                        viewport.contains_rect(rect),
                        "{label} escaped the phone: requested={size:?}, viewport={viewport:?}, rect={rect:?}, dismiss={dismiss}; Tabs={tabs:?}, Cancel={cancel:?}, OK={ok:?}"
                    );
                    assert!(
                        rect.height() >= 48.0,
                        "{label} lost its touch target: requested={size:?}, viewport={viewport:?}, rect={rect:?}, dismiss={dismiss}"
                    );
                }
                // Initial field focus may legitimately scroll the body past Tabs.
                // Reveal it through the supported accessibility scroll action.
                harness
                    .get_by_role_and_label(Role::Button, "Tabs…")
                    .scroll_to_me();
                harness.run_steps(3);
                let tabs = harness.get_by_role_and_label(Role::Button, "Tabs…").rect();
                assert!(
                    viewport.contains_rect(tabs),
                    "revealed Tabs escaped: size={size:?}, viewport={viewport:?}, Tabs={tabs:?}"
                );
                assert!(
                    tabs.height() >= 48.0,
                    "revealed Tabs lost its touch target: {tabs:?}"
                );
                assert!(
                    tabs.width() > cancel.width() * 2.0,
                    "Tabs should use the body width: requested={size:?}, viewport={viewport:?}, Tabs={tabs:?}, Cancel={cancel:?}, dismiss={dismiss}"
                );
                assert!(
                    cancel.top() > tabs.bottom(),
                    "Cancel should be below the scrolling body: requested={size:?}, viewport={viewport:?}, Tabs={tabs:?}, Cancel={cancel:?}, dismiss={dismiss}"
                );
                if dismiss == "Cancel" {
                    harness
                        .get_by_role_and_label(Role::Button, "Cancel")
                        .click();
                } else {
                    harness.key_press(egui::Key::Escape);
                }
                harness.run_steps(5);
                assert!(
                    harness
                        .query_by_role_and_label(Role::Button, "Cancel")
                        .is_none()
                );
                assert_eq!(harness.state().active, crate::Workspace::Writer);
                assert_eq!(harness.state().writer.session.document_id(), document_id);
                assert_eq!(
                    harness
                        .state_mut()
                        .writer
                        .run("document.inspect", serde_json::json!({}))
                        .unwrap(),
                    before
                );
            }
            let formatting = harness
                .state_mut()
                .writer
                .run("format.state", serde_json::json!({}))
                .unwrap();
            harness
                .state_mut()
                .writer
                .run("para.dialog", serde_json::json!({}))
                .unwrap();
            harness.run_steps(5);
            harness
                .get_by_role_and_label(Role::Button, "Tabs…")
                .scroll_to_me();
            harness.run_steps(3);
            let tabs = harness.get_by_role_and_label(Role::Button, "Tabs…").rect();
            assert!(
                harness.ctx.content_rect().contains_rect(tabs),
                "Tabs must be revealed before clicking: size={size:?}, rect={tabs:?}"
            );
            harness.get_by_role_and_label(Role::Button, "Tabs…").click();
            harness.run_steps(6);
            let ctx = harness.ctx.clone();
            let ui = wordcraft_ui_egui::control::inspect(&mut harness.state_mut().writer, &ctx);
            assert!(
                ui["dialogs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|dialog| dialog["key"] == "tabs"),
                "Tabs action opens the real tab-stop editor"
            );
            harness
                .get_by_role_and_label(Role::Button, "Cancel")
                .click();
            harness.run_steps(5);
            assert_eq!(harness.state().writer.session.document_id(), document_id);
            assert_eq!(harness.state().writer.session.word_count(), 3);
            assert_eq!(
                harness
                    .state_mut()
                    .writer
                    .run("format.state", serde_json::json!({}))
                    .unwrap(),
                formatting
            );
        }
    }

    #[test]
    fn phone_paragraph_long_checkbox_uses_body_width() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;

        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(320.0, 1400.0))
            .build_eframe(|cc| phone_writer(&cc.egui_ctx));
        harness.run_steps(5);
        harness
            .state_mut()
            .writer
            .run("para.dialog", serde_json::json!({}))
            .unwrap();
        harness.run_steps(6);
        let tabs = harness.get_by_role_and_label(Role::Button, "Tabs…").rect();
        let checkbox = harness
            .get_by_role_and_label(
                Role::CheckBox,
                "Don't add space between paragraphs of the same style",
            )
            .rect();
        assert!(
            harness.ctx.content_rect().contains_rect(checkbox),
            "the complete long checkbox remains in the phone"
        );
        assert!(
            checkbox.left() < tabs.left() + tabs.height(),
            "checkbox starts near the body edge rather than after an empty label column"
        );
        harness
            .get_by_role_and_label(Role::Button, "Cancel")
            .click();
        harness.run_steps(5);
        assert_eq!(harness.state().writer.session.word_count(), 3);
    }
    #[test]
    fn phone_slide_theme_color_fields_use_readable_width_and_cancel_preserves_deck() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;
        for size in [egui::vec2(320.0, 640.0), egui::vec2(700.0, 360.0)] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(size)
                .build_eframe(|cc| {
                    let mut app = phone_writer(&cc.egui_ctx);
                    app.slides.run("file.new", serde_json::json!({})).unwrap();
                    app.slides.run("slide.new", serde_json::json!({})).unwrap();
                    app.activate(crate::Workspace::Slides, &cc.egui_ctx);
                    app
                });
            harness.run_steps(4);
            harness.set_size(size);
            harness.run_steps(4);
            assert_eq!(harness.ctx.content_rect().size(), size);
            let before =
                serde_json::to_value(&harness.state().slides.session.active().unwrap().doc)
                    .unwrap();
            harness
                .state_mut()
                .slides
                .run("design.colors", serde_json::json!({}))
                .unwrap();
            harness.run_steps(5);
            for label in ["Text/Background - Dark 1 hex", "Accent 6 hex"] {
                harness
                    .get_by_role_and_label(Role::TextInput, label)
                    .scroll_to_me();
                harness.run_steps(4);
                let field = harness.get_by_role_and_label(Role::TextInput, label);
                let rect = field.rect();
                assert!(
                    rect.width() >= 140.0,
                    "{label} must show the complete hex value: {rect:?}"
                );
                assert!(rect.height() >= 48.0, "{label} must be touch sized");
                assert!(
                    harness.ctx.content_rect().contains_rect(rect),
                    "{label} must scroll fully into view: {rect:?}"
                );
            }
            harness.key_press(egui::Key::Escape);
            harness.run_steps(4);
            assert!(
                harness.state().slides.dialog.is_none(),
                "Escape dismisses color editing"
            );
            assert_eq!(
                serde_json::to_value(&harness.state().slides.session.active().unwrap().doc)
                    .unwrap(),
                before
            );
        }
    }
}
