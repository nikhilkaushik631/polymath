//! Development worker dispatch; the production app performs the same early dispatch.
fn main() {
    let flag = std::env::args().nth(1);
    let ok = if std::env::args().count() != 2 {
        false
    } else if flag.as_deref() == Some(polymath_icon_host::WORKER_FLAG) {
        polymath_icon_host::serve(std::io::stdin().lock(), std::io::stdout().lock()).is_ok()
    } else if flag.as_deref() == Some(svg_host::WORKER_FLAG) {
        svg_host::serve(std::io::stdin().lock(), std::io::stdout().lock()).is_ok()
    } else {
        false
    };
    if !ok {
        std::process::exit(1);
    }
}
