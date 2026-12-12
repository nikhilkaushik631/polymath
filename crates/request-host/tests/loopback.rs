#![cfg(feature = "test-worker")]
//! Owned synthetic loopback only. Not executed by source preparation.
use polymath_request_host::{Event, PreparedSend, Service, Ticket};
use request_core::{Header, Request};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::{Duration, Instant},
};

fn bounded_headers(stream: &mut TcpStream) -> Vec<u8> {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let mut bytes = Vec::new();
    let mut byte = [0];
    while !bytes.ends_with(b"\r\n\r\n") {
        assert!(bytes.len() < 65536);
        stream.read_exact(&mut byte).unwrap();
        bytes.push(byte[0]);
    }
    bytes
}
fn send(request: Request) -> polymath_request_host::Response {
    let ticket = Ticket {
        instance: 1,
        revision: 2,
        generation: 3,
    };
    let mut service = Service::default();
    let prepared = PreparedSend::from_explicit_send(request, 1024 * 1024, ticket).unwrap();
    service
        .start(
            prepared,
            Path::new(env!("CARGO_BIN_EXE_polymath-request-host-test-worker")),
        )
        .unwrap();
    let started = Instant::now();
    loop {
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "bounded synthetic request deadline"
        );
        if let Some(event) = service.poll(ticket) {
            match event {
                Event::Complete { result, .. } => return result.unwrap(),
                Event::Stale { .. } => panic!("unexpected stale request"),
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn suppressed_accept_is_absent_empty_accept_is_present_and_duplicates_keep_order() {
    for case in ["suppressed", "empty", "repeated"] {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let started = Instant::now();
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(e) => panic!("owned listener: {e}"),
                }
                assert!(started.elapsed() < Duration::from_secs(4));
                std::thread::sleep(Duration::from_millis(5));
            };
            let headers = bounded_headers(&mut stream);
            stream
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc")
                .unwrap();
            headers
        });
        let mut request = Request::default();
        request.url = format!("http://{address}/synthetic");
        request.timeout_ms = 3000;
        request.connect_timeout_ms = 1000;
        match case {
            "suppressed" => request.suppressed_headers.push("Accept".into()),
            "empty" => request.headers.push(Header {
                name: "Accept".into(),
                value: String::new(),
                enabled: true,
            }),
            _ => {
                for value in ["first", "second"] {
                    request.headers.push(Header {
                        name: "X-Repeat".into(),
                        value: value.into(),
                        enabled: true,
                    });
                }
            }
        }
        let response = send(request);
        assert_eq!(response.body, b"abc");
        let headers = String::from_utf8(server.join().unwrap()).unwrap();
        let fields: Vec<_> = headers
            .lines()
            .skip(1)
            .filter_map(|line| line.split_once(':'))
            .map(|(n, v)| (n.to_ascii_lowercase(), v.trim().to_owned()))
            .collect();
        match case {
            "suppressed" => assert!(
                !fields.iter().any(|(n, _)| n == "accept"),
                "suppressed field must not be sent"
            ),
            "empty" => assert_eq!(
                fields
                    .iter()
                    .filter(|(n, _)| n == "accept")
                    .map(|(_, v)| v.as_str())
                    .collect::<Vec<_>>(),
                [""]
            ),
            _ => assert_eq!(
                fields
                    .iter()
                    .filter(|(n, _)| n == "x-repeat")
                    .map(|(_, v)| v.as_str())
                    .collect::<Vec<_>>(),
                ["first", "second"]
            ),
        }
    }
}

#[test]
fn redirect_without_location_retains_status_headers_and_exact_body_at_zero_hop_limit() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let started = Instant::now();
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => panic!("owned listener: {e}"),
            }
            assert!(started.elapsed() < Duration::from_secs(4));
            std::thread::sleep(Duration::from_millis(5));
        };
        let _ = bounded_headers(&mut stream);
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream.write_all(b"HTTP/1.1 302 Found\r\nContent-Type: text/plain\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc").unwrap();
    });
    let mut request = Request::default();
    request.url = format!("http://{address}/synthetic");
    request.timeout_ms = 3000;
    request.connect_timeout_ms = 1000;
    request.redirects.follow = true;
    request.redirects.max = 0;
    let response = send(request);
    server.join().unwrap();
    assert_eq!(response.metadata.status, 302);
    assert_eq!(response.body, b"abc");
    assert_eq!(response.metadata.redirects_followed, 0);
    assert!(
        response
            .metadata
            .headers
            .iter()
            .any(|h| h.name == "content-type" && h.value_base64 == "dGV4dC9wbGFpbg==")
    );
}
