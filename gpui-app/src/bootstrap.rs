//! Native GPUI application lifecycle, independent of the document engines.

use gpui::{
    App, AppContext, Application, Bounds, Context, Render, Size, TitlebarOptions, Window,
    WindowBounds, WindowOptions, px, size,
};
use std::{
    borrow::Cow,
    path::PathBuf,
    sync::{Arc, Mutex},
};
#[derive(Clone)]
pub struct NativeOpens(pub Arc<Mutex<Vec<PathBuf>>>);
impl gpui::Global for NativeOpens {}
fn local_url_path(url: &str) -> Option<PathBuf> {
    let raw = url
        .strip_prefix("file://localhost")
        .or_else(|| url.strip_prefix("file://"))?;
    if !raw.starts_with('/') {
        return None;
    }
    let mut decoded = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(decoded)
        .ok()
        .filter(|s| !s.contains('\0'))
        .map(PathBuf::from)
}

fn initial_window_size(value: Option<&str>) -> Size<gpui::Pixels> {
    let requested = value.and_then(|value| {
        let (width, height) = value.split_once('x')?;
        let width: f32 = width.parse().ok()?;
        let height: f32 = height.parse().ok()?;
        (width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0)
            .then_some((width, height))
    });
    match requested {
        Some((width, height)) => size(
            px(width.clamp(640.0, 2560.0)),
            px(height.clamp(480.0, 1600.0)),
        ),
        None => size(px(1280.0), px(850.0)),
    }
}

pub fn run<V: Render + 'static>(build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static) {
    let application = Application::new().with_assets(crate::assets::Assets);
    let pending = Arc::new(Mutex::new(Vec::new()));
    let events = pending.clone();
    application.on_open_urls(move |urls| {
        if let Ok(mut pending) = events.lock() {
            pending.extend(urls.into_iter().filter_map(|s| local_url_path(&s)).take(32));
        }
    });
    application.on_reopen(|cx| cx.activate(true));
    application.run(move |cx: &mut App| {
        cx.set_global(NativeOpens(pending));
        let fonts: Vec<Cow<'static, [u8]>> = vec![
            Cow::Borrowed(include_bytes!(
                "../../../reader/assets/fonts/Inter-Regular.ttf"
            )),
            Cow::Borrowed(include_bytes!(
                "../../../reader/assets/fonts/Inter-Medium.ttf"
            )),
            Cow::Borrowed(include_bytes!(
                "../../../reader/assets/fonts/Inter-SemiBold.ttf"
            )),
        ];
        if let Err(error) = cx.text_system().add_fonts(fonts) {
            eprintln!("Could not load Polymath's bundled interface fonts: {error:#}");
        }
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let requested_size = std::env::var("POLYMATH_GPUI_WINDOW_SIZE").ok();
        let bounds = Bounds::centered(None, initial_window_size(requested_size.as_deref()), cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(640.0), px(480.0))),
                app_id: Some("app.polymath.gpui-preview".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("Polymath — GPUI".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                window.set_rem_size(px(20.0));
                cx.new(|cx| build(window, cx))
            },
        );
        if let Err(error) = result {
            eprintln!("Could not open Polymath's GPUI window: {error:#}");
            cx.quit();
            return;
        }
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::initial_window_size;
    use gpui::{px, size};

    #[test]
    fn malformed_window_override_preserves_default() {
        for value in [
            None,
            Some(""),
            Some("NaNx600"),
            Some("640xinf"),
            Some("-1x600"),
            Some("640"),
        ] {
            assert_eq!(initial_window_size(value), size(px(1280.0), px(850.0)));
        }
    }

    #[test]
    fn window_override_supports_narrow_qa_and_bounds_extremes() {
        assert_eq!(
            initial_window_size(Some("640x600")),
            size(px(640.0), px(600.0))
        );
        assert_eq!(initial_window_size(Some("1x1")), size(px(640.0), px(480.0)));
        assert_eq!(
            initial_window_size(Some("99999x99999")),
            size(px(2560.0), px(1600.0))
        );
    }
}
