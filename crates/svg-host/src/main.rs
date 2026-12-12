fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 2 || args[1] != polymath_svg_host::WORKER_FLAG {
        std::process::exit(2);
    }
    if polymath_svg_host::serve(std::io::stdin().lock(), std::io::stdout().lock()).is_err() {
        std::process::exit(1);
    }
}
