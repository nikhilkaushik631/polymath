#![cfg(feature = "test-worker")]
//! Owned synthetic workers and loopback TLS only; no public endpoints.
use polymath_request_host::{Event, Failure, PreparedSend, Response, Service, Ticket};
use request_core::Request;
use std::{
    io::Read,
    net::TcpListener,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
fn ticket() -> Ticket {
    Ticket {
        instance: 9,
        revision: 2,
        generation: 8,
    }
}
fn start(service: &mut Service, request: Request, executable: &Path) {
    service
        .start(
            PreparedSend::from_explicit_send(request, 1024 * 1024, ticket()).unwrap(),
            executable,
        )
        .unwrap();
}
fn terminal(service: &mut Service) -> Result<Response, Failure> {
    let begin = Instant::now();
    loop {
        assert!(
            begin.elapsed() < Duration::from_secs(5),
            "owned service did not finish"
        );
        if let Some(event) = service.poll(ticket()) {
            assert!(!service.busy());
            return match event {
                Event::Complete { result, .. } => result,
                Event::Stale { .. } => panic!("unexpected stale result"),
            };
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[cfg(unix)]
#[test]
fn parent_kills_and_reaps_stuck_child_on_deadline_cancel_and_drop_then_reuses_service() {
    use std::{
        fs::{self, OpenOptions},
        io::Write,
        os::unix::fs::PermissionsExt,
    };
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "polymath-request-owned-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(dir.clone());
    let executable = dir.join("stuck-worker");
    let pid_file = dir.join("owned.pid");
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&executable)
        .unwrap();
    write!(
        f,
        "#!/bin/sh\necho $$ > '{}'\nexec /bin/sleep 30\n",
        pid_file.display()
    )
    .unwrap();
    f.set_permissions(fs::Permissions::from_mode(0o700))
        .unwrap();
    drop(f);
    let mut service = Service::default();
    for cancel in [false, true] {
        let _ = fs::remove_file(&pid_file);
        let mut request = Request::default();
        request.url = "http://127.0.0.1:1/never-contacted".into();
        request.timeout_ms = if cancel { 5000 } else { 1500 };
        request.connect_timeout_ms = 100;
        let begin = Instant::now();
        start(&mut service, request, &executable);
        while !pid_file.exists() {
            if let Some(Event::Complete { result, .. }) = service.poll(ticket()) {
                panic!(
                    "owned worker exited before recording PID: {:?}",
                    result.err()
                );
            }
            assert!(begin.elapsed() < Duration::from_secs(4));
            std::thread::sleep(Duration::from_millis(5));
        }
        if cancel {
            service.cancel();
        }
        let error = terminal(&mut service)
            .err()
            .expect("stuck child cannot succeed");
        assert_eq!(error.class, if cancel { "cancelled" } else { "timeout" });
        assert!(begin.elapsed() < Duration::from_secs(4));
        let pid = fs::read_to_string(&pid_file).unwrap();
        assert!(pid.trim().parse::<u32>().unwrap() > 1);
        let observed = std::process::Command::new("/bin/ps")
            .args(["-p", pid.trim(), "-o", "pid="])
            .output()
            .unwrap();
        assert!(
            observed.stdout.is_empty(),
            "owned child remains alive or unreaped"
        );
    }
    // Drop requests asynchronous cleanup while the application process stays alive.
    fs::remove_file(&pid_file).unwrap();
    let mut request = Request::default();
    request.url = "http://127.0.0.1:1/never-contacted".into();
    request.timeout_ms = 5000;
    request.connect_timeout_ms = 100;
    start(&mut service, request, &executable);
    let begin = Instant::now();
    while !pid_file.exists() {
        assert!(begin.elapsed() < Duration::from_secs(3));
        std::thread::sleep(Duration::from_millis(5));
    }
    let pid = fs::read_to_string(&pid_file).unwrap();
    assert!(pid.trim().parse::<u32>().unwrap() > 1);
    drop(service);
    loop {
        let observed = std::process::Command::new("/bin/ps")
            .args(["-p", pid.trim(), "-o", "pid="])
            .output()
            .unwrap();
        if observed.stdout.is_empty() {
            break;
        }
        assert!(
            begin.elapsed() < Duration::from_secs(3),
            "dropped service did not reap owned child"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn untrusted_self_signed_loopback_certificate_never_publishes_a_response() {
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
    let cert = CertificateDer::from(include_bytes!("fixtures/loopback-cert.der").to_vec());
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        include_bytes!("fixtures/loopback-key.der").to_vec(),
    ));
    let config = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let begin = Instant::now();
        let socket = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => panic!("owned listener: {e}"),
            }
            assert!(begin.elapsed() < Duration::from_secs(4));
            std::thread::sleep(Duration::from_millis(5));
        };
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        socket
            .set_write_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let connection = rustls::ServerConnection::new(Arc::new(config)).unwrap();
        let mut stream = rustls::StreamOwned::new(connection, socket);
        let mut byte = [0];
        assert!(
            stream.read(&mut byte).is_err(),
            "untrusted server must not receive HTTP application bytes"
        );
    });
    let mut request = Request::default();
    request.url = format!("https://{address}/synthetic");
    request.timeout_ms = 3000;
    request.connect_timeout_ms = 2000;
    let mut service = Service::default();
    start(
        &mut service,
        request,
        Path::new(env!("CARGO_BIN_EXE_polymath-request-host-test-worker")),
    );
    let result = terminal(&mut service);
    server.join().unwrap();
    assert_eq!(
        result.err().expect("untrusted certificate accepted").class,
        "connection"
    );
}
