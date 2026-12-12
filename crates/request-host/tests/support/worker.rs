fn main() {
    // Do not enter application startup or initialize logging in private mode.
    let mut arguments = std::env::args_os().skip(1);
    let worker = arguments
        .next()
        .is_some_and(|arg| arg == polymath_request_host::WORKER_FLAG)
        && arguments.next().is_none();
    if !worker {
        std::process::exit(2);
    }
    if polymath_request_host::serve_child().is_err() {
        std::process::exit(1);
    }
}
