//! Original Lightcraft 20×20 sidebar icons, transcribed from its vector paths.
use super::*;
pub(super) fn library_icon(name: &str, color: Hsla) -> AnyElement {
    if name != "flag" && name != "calendar" {
        return components::icon(name.to_owned(), color, 14.).into_any_element();
    }
    let flag = name == "flag";
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let at = |x: f32, y: f32| {
                point(
                    bounds.left() + bounds.size.width * (x / 20.),
                    bounds.top() + bounds.size.height * (y / 20.),
                )
            };
            let mut path = PathBuilder::stroke(scaled(1.05));
            if flag {
                path.move_to(at(5., 17.));
                path.line_to(at(5., 3.5));
                for (x, y) in [(15., 3.5), (12.5, 7.), (15., 10.5), (5., 10.5)] {
                    path.line_to(at(x, y));
                }
            } else {
                path.move_to(at(3., 4.5));
                for (x, y) in [(17., 4.5), (17., 17.), (3., 17.), (3., 4.5)] {
                    path.line_to(at(x, y));
                }
                for (a, b) in [
                    ([3., 8.5], [17., 8.5]),
                    ([7., 2.5], [7., 6.]),
                    ([13., 2.5], [13., 6.]),
                ] {
                    path.move_to(at(a[0], a[1]));
                    path.line_to(at(b[0], b[1]));
                }
                path.move_to(at(11., 11.5));
                for (x, y) in [(14., 11.5), (14., 14.5), (11., 14.5), (11., 11.5)] {
                    path.line_to(at(x, y));
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(scaled(14.))
    .flex_shrink_0()
    .into_any_element()
}
