#![cfg(feature = "test-worker")]
//! Independent synthetic whole-wire expectations. All listeners are owned loopback.
use base64::{Engine, engine::general_purpose::STANDARD};
use polymath_request_host::{Event, Failure, PreparedSend, Response, Service, Ticket};
use request_core::{Header, Request};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::{Duration, Instant},
};
const LIMIT: usize = 1024 * 1024;
fn listener() -> TcpListener {
    let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    l.set_nonblocking(true).unwrap();
    l
}
fn accept(l: &TcpListener) -> TcpStream {
    let started = Instant::now();
    loop {
        match l.accept() {
            Ok((s, _)) => {
                // Darwin can inherit the listener's nonblocking flag. These
                // bounded fixture streams intentionally use blocking IO.
                s.set_nonblocking(false).unwrap();
                s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                s.set_write_timeout(Some(Duration::from_secs(3))).unwrap();
                return s;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => panic!("owned accept: {e}"),
        };
        assert!(started.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(5));
    }
}
struct Wire {
    method: String,
    fields: Vec<(String, String)>,
    body: Vec<u8>,
}
fn read_request(s: &mut TcpStream) -> Wire {
    let mut h = Vec::new();
    let mut b = [0];
    while !h.ends_with(b"\r\n\r\n") {
        assert!(h.len() < 65536);
        s.read_exact(&mut b).unwrap();
        h.push(b[0]);
    }
    let h = String::from_utf8(h).unwrap();
    let method = h
        .lines()
        .next()
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .to_owned();
    let fields: Vec<_> = h
        .lines()
        .skip(1)
        .filter_map(|x| x.split_once(':'))
        .map(|(n, v)| (n.to_ascii_lowercase(), v.trim().to_owned()))
        .collect();
    let n: usize = fields
        .iter()
        .find(|(n, _)| n == "content-length")
        .map(|(_, v)| v.parse().unwrap())
        .unwrap_or(0);
    assert!(n <= LIMIT);
    let mut body = vec![0; n];
    s.read_exact(&mut body).unwrap();
    Wire {
        method,
        fields,
        body,
    }
}
fn ticket() -> Ticket {
    Ticket {
        instance: 30,
        revision: 2,
        generation: 7,
    }
}
fn terminal(s: &mut Service) -> Result<Response, Failure> {
    let start = Instant::now();
    loop {
        assert!(start.elapsed() < Duration::from_secs(6));
        if let Some(e) = s.poll(ticket()) {
            assert!(!s.busy());
            return match e {
                Event::Complete { result, .. } => result,
                Event::Stale { .. } => panic!("stale"),
            };
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn start(s: &mut Service, r: Request, executable: &Path) {
    s.start(
        PreparedSend::from_explicit_send(r, LIMIT, ticket()).unwrap(),
        executable,
    )
    .unwrap();
}
fn run(r: Request) -> Result<Response, Failure> {
    let mut s = Service::default();
    start(
        &mut s,
        r,
        Path::new(env!("CARGO_BIN_EXE_polymath-request-host-test-worker")),
    );
    terminal(&mut s)
}
fn request(l: &TcpListener) -> Request {
    let mut r = Request::default();
    r.url = format!("http://{}/synthetic", l.local_addr().unwrap());
    r.timeout_ms = 4000;
    r.connect_timeout_ms = 1500;
    r
}
fn field(r: &mut Request, n: &str, v: &str) {
    r.headers.push(Header {
        name: n.into(),
        value: v.into(),
        enabled: true,
    });
}
fn respond(s: &mut TcpStream, status: &str, extra: &str, body: &[u8]) {
    write!(
        s,
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n{extra}\r\n",
        body.len()
    )
    .unwrap();
    let _ = s.write_all(body);
}
#[test]
fn same_origin_post302_drops_body_and_post307_replays_exact_bytes() {
    for status in [302, 307] {
        let l = listener();
        let mut r = request(&l);
        r.method = "POST".into();
        r.redirects.follow = true;
        r.body.mode = "text".into();
        r.body.base64 = STANDARD.encode(b"A\0\xff\r\nZ");
        field(&mut r, "X-Note", "keep");
        field(&mut r, "Authorization", "synthetic-token");
        let server = std::thread::spawn(move || {
            let mut s = accept(&l);
            let first = read_request(&mut s);
            respond(
                &mut s,
                &format!("{status} Redirect"),
                "Location: /next\r\n",
                b"x",
            );
            drop(s);
            let mut s = accept(&l);
            let second = read_request(&mut s);
            respond(&mut s, "200 OK", "", b"ok");
            (first, second)
        });
        let out = run(r).unwrap_or_else(|e| panic!("{}", e.class));
        let (a, b) = server.join().unwrap();
        assert_eq!(a.body, b"A\0\xff\r\nZ");
        assert_eq!(out.body, b"ok");
        assert_eq!(out.metadata.received_bytes_total, 3);
        assert_eq!(out.metadata.redirects_followed, 1);
        assert!(b.fields.contains(&("x-note".into(), "keep".into())));
        assert!(
            b.fields
                .contains(&("authorization".into(), "synthetic-token".into()))
        );
        if status == 302 {
            assert_eq!(b.method, "GET");
            assert!(b.body.is_empty());
            assert!(!b.fields.iter().any(|(n, _)| n == "content-type"));
        } else {
            assert_eq!(b.method, "POST");
            assert_eq!(b.body, a.body);
        }
    }
}
#[test]
fn cross_origin_strips_every_user_header_and_refuses307_body_replay() {
    for replay in [false, true] {
        let from = listener();
        let to = listener();
        let destination = format!("http://{}/next", to.local_addr().unwrap());
        let mut r = request(&from);
        r.redirects.follow = true;
        for (n, v) in [
            ("Authorization", "synthetic"),
            ("Cookie", "a=1"),
            ("X-Note", "private"),
            ("User-Agent", "custom"),
        ] {
            field(&mut r, n, v);
        }
        if replay {
            r.method = "POST".into();
            r.body.mode = "text".into();
            r.body.base64 = STANDARD.encode(b"do-not-replay");
        }
        let server = std::thread::spawn(move || {
            let mut s = accept(&from);
            let _ = read_request(&mut s);
            respond(
                &mut s,
                if replay { "307 Redirect" } else { "302 Found" },
                &format!("Location: {destination}\r\n"),
                b"",
            );
        });
        if replay {
            assert_eq!(run(r).err().unwrap().class, "redirect-policy");
            server.join().unwrap();
            assert!(matches!(to.accept(),Err(e) if e.kind()==std::io::ErrorKind::WouldBlock));
        } else {
            let target = std::thread::spawn(move || {
                let mut s = accept(&to);
                let w = read_request(&mut s);
                respond(&mut s, "200 OK", "", b"ok");
                w
            });
            let out = run(r).unwrap_or_else(|e| panic!("{}", e.class));
            server.join().unwrap();
            let w = target.join().unwrap();
            for n in ["authorization", "cookie", "x-note", "user-agent"] {
                assert!(!w.fields.iter().any(|(k, _)| k == n), "forwarded {n}");
            }
            assert_eq!(out.metadata.notes.len(), 1);
        }
    }
}
fn once(
    body: Vec<u8>,
    extra: String,
    declared: Option<usize>,
    compressed: bool,
) -> Result<Response, Failure> {
    let l = listener();
    let mut r = request(&l);
    r.compressed = compressed;
    let t = std::thread::spawn(move || {
        let mut s = accept(&l);
        let _ = read_request(&mut s);
        write!(
            s,
            "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n{extra}\r\n",
            declared.unwrap_or(body.len())
        )
        .unwrap();
        let _ = s.write_all(&body);
    });
    let result = run(r);
    t.join().unwrap();
    result
}
#[test]
fn exact_receive_budget_and_non_utf8_and_json_lexemes_survive_whole_wire() {
    let out = once(vec![b'x'; LIMIT], String::new(), None, false)
        .unwrap_or_else(|e| panic!("{}", e.class));
    assert_eq!(out.body.len(), LIMIT);
    assert!(out.body.iter().all(|b| *b == b'x'));
    for bytes in [b"\0\xff".to_vec(), b"{\"n\":9007199254740993}".to_vec()] {
        let out = once(bytes.clone(), String::new(), None, false)
            .unwrap_or_else(|e| panic!("{}", e.class));
        assert_eq!(out.body, bytes);
    }
}
#[test]
fn oversized_and_truncated_responses_publish_only_errors() {
    assert_eq!(
        once(vec![b'x'; 16], String::new(), Some(LIMIT + 1), false)
            .err()
            .unwrap()
            .class,
        "body-limit"
    );
    assert_eq!(
        once(b"short".to_vec(), String::new(), Some(100), false)
            .err()
            .unwrap()
            .class,
        "protocol"
    );
}
#[test]
fn gzip_decoding_checks_exact_bytes_crc_truncation_and_inflated_budget() {
    // Python stdlib gzip.compress(b'abc',mtime=0), independent literal.
    let gzip = vec![
        31, 139, 8, 0, 0, 0, 0, 0, 2, 3, 75, 76, 74, 6, 0, 194, 65, 36, 53, 3, 0, 0, 0,
    ];
    let out = once(
        gzip.clone(),
        "Content-Encoding: gzip\r\n".into(),
        None,
        true,
    )
    .unwrap_or_else(|e| panic!("{}", e.class));
    assert_eq!(out.body, b"abc");
    assert_eq!(out.metadata.encoded_bytes, 23);
    assert_eq!(out.metadata.decoded_bytes, 3);
    assert_eq!(
        once(
            gzip[..15].to_vec(),
            "Content-Encoding: gzip\r\n".into(),
            None,
            true
        )
        .err()
        .unwrap()
        .class,
        "encoding"
    );
    let mut wrong = gzip;
    wrong[15] ^= 1;
    assert_eq!(
        once(wrong, "Content-Encoding: gzip\r\n".into(), None, true)
            .err()
            .unwrap()
            .class,
        "encoding"
    );
    // Compress known repeated data only to construct an oversized decoded entity.
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(&vec![b'A'; LIMIT + 1]).unwrap();
    let compressed = encoder.finish().unwrap();
    assert!(compressed.len() < 2048);
    assert_eq!(
        once(compressed, "Content-Encoding: gzip\r\n".into(), None, true)
            .err()
            .unwrap()
            .class,
        "decoded-limit"
    );
}
#[test]
fn cancel_after_headers_prevents_late_body_publication_and_closes_owned_connection() {
    let l = listener();
    let r = request(&l);
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let server = std::thread::spawn(move || {
        let mut s = accept(&l);
        let _ = read_request(&mut s);
        s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n")
            .unwrap();
        tx.send(()).unwrap();
        let mut b = [0];
        assert_eq!(
            s.read(&mut b).unwrap(),
            0,
            "cancelled child retained connection"
        );
    });
    let mut s = Service::default();
    start(
        &mut s,
        r,
        Path::new(env!("CARGO_BIN_EXE_polymath-request-host-test-worker")),
    );
    rx.recv_timeout(Duration::from_secs(3)).unwrap();
    s.cancel();
    assert_eq!(terminal(&mut s).err().unwrap().class, "cancelled");
    server.join().unwrap();
}
#[cfg(unix)]
#[test]
fn transport_ignores_injected_proxy_environment() {
    use std::{
        fs::{self, OpenOptions},
        os::unix::fs::PermissionsExt,
    };
    let direct = listener();
    let proxy = listener();
    let proxy_url = format!("http://{}", proxy.local_addr().unwrap());
    let r = request(&direct);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "polymath-proxy-test-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(dir.clone());
    let wrapper = dir.join("owned-env-worker");
    let binary = env!("CARGO_BIN_EXE_polymath-request-host-test-worker");
    assert!(!binary.contains('\''));
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&wrapper)
        .unwrap();
    write!(f,"#!/bin/sh\nexport HTTP_PROXY='{proxy_url}' HTTPS_PROXY='{proxy_url}' ALL_PROXY='{proxy_url}' http_proxy='{proxy_url}' https_proxy='{proxy_url}' all_proxy='{proxy_url}'\nunset NO_PROXY no_proxy\nexec '{binary}' \"$@\"\n").unwrap();
    f.set_permissions(fs::Permissions::from_mode(0o700))
        .unwrap();
    drop(f);
    let server = std::thread::spawn(move || {
        let mut s = accept(&direct);
        let wire = read_request(&mut s);
        respond(&mut s, "200 OK", "", b"direct");
        wire
    });
    let mut s = Service::default();
    start(&mut s, r, &wrapper);
    assert_eq!(
        terminal(&mut s)
            .unwrap_or_else(|e| panic!("{}", e.class))
            .body,
        b"direct"
    );
    server.join().unwrap();
    assert!(matches!(proxy.accept(),Err(e) if e.kind()==std::io::ErrorKind::WouldBlock));
}
