use crate::protocol::{Failure, Header, Input, Response, ResponseMetadata};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{
    StatusCode,
    header::{HeaderName, HeaderValue},
};
use reqwest_transport as reqwest;
use std::{
    io::Read,
    time::{Duration, Instant},
};

const HEADER_BYTES: usize = 64 * 1024;
const HEADER_ROWS: usize = 128;
const CHUNK: usize = 16 * 1024;

fn remaining(start: Instant, deadline: Duration) -> Result<Duration, Failure> {
    let duration = deadline.saturating_sub(start.elapsed());
    if duration.is_zero() {
        Err(Failure::new(
            "timeout",
            "Request exceeded its overall deadline.",
        ))
    } else {
        Ok(duration)
    }
}
fn transport_error(error: reqwest::Error) -> Failure {
    // Never stringify reqwest errors: they may contain the credential-bearing URL.
    if error.is_timeout() {
        Failure::new(
            "timeout",
            "The connection or response exceeded its deadline.",
        )
    } else if error.is_connect() {
        Failure::new(
            "connection",
            "Could not establish a verified connection. Check the hostname, connection and TLS certificate.",
        )
    } else {
        Failure::new(
            "protocol",
            "The server response could not be read completely.",
        )
    }
}
fn wire_headers(request: &request_core::Request) -> Result<Vec<request_core::Header>, Failure> {
    let mut headers = request_core::model::effective_headers(request)
        .map_err(|e| Failure::new(&e.class, &e.message))?;
    if !headers
        .iter()
        .any(|h| h.name.eq_ignore_ascii_case("accept"))
        && !request
            .suppressed_headers
            .iter()
            .any(|name| name.eq_ignore_ascii_case("accept"))
    {
        headers.push(request_core::Header {
            name: "Accept".into(),
            value: "*/*".into(),
            enabled: true,
        });
    }
    Ok(headers)
}
fn response_headers(headers: &reqwest::header::HeaderMap) -> Result<Vec<Header>, Failure> {
    let mut count = 0usize;
    let mut total = 0usize;
    let mut rows = Vec::new();
    for (name, value) in headers {
        count += 1;
        total = total
            .checked_add(name.as_str().len() + value.as_bytes().len() + 4)
            .ok_or_else(|| Failure::new("header-limit", "Response headers exceed their bound."))?;
        if count > HEADER_ROWS || total > HEADER_BYTES {
            return Err(Failure::new(
                "header-limit",
                "Response headers exceed 128 fields or 64 KiB.",
            ));
        }
        rows.push(Header {
            name: name.as_str().into(),
            value_base64: STANDARD.encode(value.as_bytes()),
        });
    }
    Ok(rows)
}
fn coding(headers: &reqwest::header::HeaderMap) -> Result<String, Failure> {
    let mut values = headers.get_all(reqwest::header::CONTENT_ENCODING).iter();
    let Some(value) = values.next() else {
        return Ok("identity".into());
    };
    if values.next().is_some() {
        return Err(Failure::new(
            "encoding",
            "Stacked content encodings are not supported.",
        ));
    }
    let value = value
        .to_str()
        .map_err(|_| Failure::new("encoding", "Content encoding is invalid."))?
        .trim()
        .to_ascii_lowercase();
    if !matches!(value.as_str(), "identity" | "gzip" | "deflate") {
        return Err(Failure::new(
            "encoding",
            "Only identity, gzip and zlib-wrapped deflate responses are supported.",
        ));
    }
    Ok(value)
}
fn response_coding(
    headers: &reqwest::header::HeaderMap,
    no_entity: bool,
) -> Result<String, Failure> {
    if no_entity {
        Ok("not-applied".into())
    } else {
        coding(headers)
    }
}
fn redirect_location(
    headers: &reqwest::header::HeaderMap,
    follow: bool,
) -> Result<Option<String>, Failure> {
    if !follow {
        return Ok(None);
    }
    let mut locations = headers.get_all(reqwest::header::LOCATION).iter();
    let Some(location) = locations.next() else {
        return Ok(None);
    };
    if locations.next().is_some() {
        return Err(Failure::new(
            "redirect",
            "Redirect response has multiple Location fields.",
        ));
    }
    Ok(Some(
        location
            .to_str()
            .map_err(|_| Failure::new("redirect", "Redirect Location is not supported text."))?
            .to_owned(),
    ))
}
fn parse_url(value: &str) -> Result<url::Url, Failure> {
    let mut request = request_core::Request::default();
    request.url = value.into();
    request_core::validate(&request).map_err(|_| {
        Failure::new(
            "redirect",
            "Redirect URL is not a supported HTTP or HTTPS URL.",
        )
    })?;
    url::Url::parse(value).map_err(|_| Failure::new("redirect", "Redirect URL is invalid."))
}
fn same_origin(a: &url::Url, b: &url::Url) -> bool {
    a.scheme() == b.scheme()
        && a.host() == b.host()
        && a.port_or_known_default() == b.port_or_known_default()
}
/// Original native policy: no downgrade, no cross-origin body replay, and no
/// user header survives an origin change (including a later return hop).
fn redirect(
    request: &request_core::Request,
    status: StatusCode,
    location: &str,
) -> Result<(request_core::Request, bool), Failure> {
    if location.len() > 16 * 1024
        || location
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return Err(Failure::new(
            "redirect",
            "Redirect location exceeds supported URL syntax.",
        ));
    }
    let current = parse_url(&request.url)?;
    let next = current
        .join(location)
        .map_err(|_| Failure::new("redirect", "Redirect location is invalid."))?;
    let next = parse_url(next.as_str())?;
    if current.scheme() == "https" && next.scheme() == "http" {
        return Err(Failure::new(
            "redirect-policy",
            "HTTPS to HTTP redirects are not allowed.",
        ));
    }
    let mut updated = request.clone();
    updated.url = next.to_string();
    let drop_body = matches!(status.as_u16(), 301 | 302) && request.method == "POST"
        || status == StatusCode::SEE_OTHER && request.method != "HEAD";
    if drop_body {
        updated.method = "GET".into();
        updated.body.mode = "none".into();
        updated.body.base64.clear();
        updated.headers.retain(|h| {
            !h.name.eq_ignore_ascii_case("content-type")
                && !h.name.eq_ignore_ascii_case("content-encoding")
        });
    }
    let cross = !same_origin(&current, &next);
    if cross {
        if updated.body.mode != "none" {
            return Err(Failure::new(
                "redirect-policy",
                "Cross-origin redirects cannot replay a request body.",
            ));
        }
        updated.headers.clear();
        updated.suppressed_headers.clear();
    }
    request_core::validate(&updated)
        .map_err(|_| Failure::new("redirect", "Redirect would create an unsupported request."))?;
    Ok((updated, cross))
}
async fn receive(
    mut response: reqwest::Response,
    budget: usize,
    total: &mut usize,
    start: Instant,
    deadline: Duration,
) -> Result<Vec<u8>, Failure> {
    if response
        .content_length()
        .is_some_and(|n| n > budget.saturating_sub(*total) as u64)
    {
        return Err(Failure::new(
            "body-limit",
            "Encoded response exceeds the receive limit.",
        ));
    }
    let mut encoded = Vec::new();
    while let Some(bytes) = response.chunk().await.map_err(transport_error)? {
        remaining(start, deadline)?;
        let next = total.checked_add(bytes.len()).ok_or_else(|| {
            Failure::new("body-limit", "Encoded response exceeds the receive limit.")
        })?;
        if next > budget {
            return Err(Failure::new(
                "body-limit",
                "Encoded response exceeds the receive limit.",
            ));
        }
        append_bounded(&mut encoded, &bytes, budget, "body-limit")?;
        *total = next;
    }
    Ok(encoded)
}
fn append_bounded(
    output: &mut Vec<u8>,
    bytes: &[u8],
    budget: usize,
    class: &str,
) -> Result<(), Failure> {
    let required = output
        .len()
        .checked_add(bytes.len())
        .filter(|n| *n <= budget)
        .ok_or_else(|| Failure::new(class, "Response exceeds its byte limit."))?;
    if required > output.capacity() {
        let target = output
            .capacity()
            .max(CHUNK)
            .saturating_mul(2)
            .max(required)
            .min(budget);
        output
            .try_reserve_exact(target - output.len())
            .map_err(|_| Failure::new("memory", "Could not retain the bounded response."))?;
    }
    output.extend_from_slice(bytes);
    Ok(())
}
fn decode(
    encoded: Vec<u8>,
    encoding: &str,
    budget: usize,
    start: Instant,
    deadline: Duration,
) -> Result<Vec<u8>, Failure> {
    if encoding == "identity" {
        return Ok(encoded);
    }
    let mut output = Vec::new();
    let mut block = [0u8; CHUNK];
    match encoding {
        "gzip" => {
            let mut reader =
                flate2::bufread::MultiGzDecoder::new(std::io::Cursor::new(encoded.as_slice()));
            loop {
                remaining(start, deadline)?;
                let count = reader.read(&mut block).map_err(|_| {
                    Failure::new("encoding", "Compressed response is incomplete or invalid.")
                })?;
                if count == 0 {
                    break;
                }
                append_bounded(&mut output, &block[..count], budget, "decoded-limit")?;
            }
        }
        "deflate" => {
            let mut decoder = flate2::Decompress::new(true);
            let mut offset = 0usize;
            loop {
                remaining(start, deadline)?;
                let before_in = decoder.total_in();
                let before_out = decoder.total_out();
                let status = decoder
                    .decompress(
                        &encoded[offset..],
                        &mut block,
                        flate2::FlushDecompress::Finish,
                    )
                    .map_err(|_| {
                        Failure::new("encoding", "Compressed response is incomplete or invalid.")
                    })?;
                offset = usize::try_from(decoder.total_in()).map_err(|_| {
                    Failure::new("encoding", "Compressed response counters overflowed.")
                })?;
                let produced = usize::try_from(decoder.total_out() - before_out).map_err(|_| {
                    Failure::new("encoding", "Compressed response counters overflowed.")
                })?;
                if produced > block.len() || offset > encoded.len() {
                    return Err(Failure::new(
                        "encoding",
                        "Compressed response counters exceeded their bounds.",
                    ));
                }
                append_bounded(&mut output, &block[..produced], budget, "decoded-limit")?;
                if status == flate2::Status::StreamEnd {
                    if offset != encoded.len() {
                        return Err(Failure::new(
                            "encoding",
                            "Compressed response has trailing data.",
                        ));
                    }
                    break;
                }
                if before_in == decoder.total_in() && before_out == decoder.total_out() {
                    return Err(Failure::new(
                        "encoding",
                        "Compressed response is incomplete or invalid.",
                    ));
                }
            }
        }
        _ => return Err(Failure::new("encoding", "Unsupported response encoding.")),
    }
    Ok(output)
}
pub(crate) async fn execute(input: Input) -> Result<Response, Failure> {
    input.validate()?;
    let start = Instant::now();
    let deadline = Duration::from_millis(input.request.timeout_ms as u64);
    let mut request = input.request;
    let mut redirects = 0u8;
    let mut notes = Vec::new();
    let mut received_total = 0usize;
    loop {
        let left = remaining(start, deadline)?;
        // Fresh client per hop: no pooled connection retry or cross-hop cookies.
        // Stock Hyper has a417,792-byte bounded parser envelope; accepted headers
        // below are capped64KiB/128rows. No64KiB preparse allocation claim.
        let client = reqwest::Client::builder()
            .clear_default_headers()
            .http1_only()
            .http1_max_headers(HEADER_ROWS)
            .pool_max_idle_per_host(0)
            .no_proxy()
            .referer(false)
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .no_gzip()
            .no_brotli()
            .no_deflate()
            .no_zstd()
            .timeout(left)
            .connect_timeout(Duration::from_millis(request.connect_timeout_ms as u64).min(left))
            .build()
            .map_err(|_| Failure::new("tls", "Could not initialize verified TLS transport."))?;
        let method = reqwest::Method::from_bytes(request.method.as_bytes())
            .map_err(|_| Failure::new("method", "Unsupported request method."))?;
        let mut builder = client.request(method, &request.url);
        let headers = wire_headers(&request)?;
        if headers.len() > HEADER_ROWS {
            return Err(Failure::new(
                "header-limit",
                "Effective request headers exceed 128 fields.",
            ));
        }
        let mut bytes = 0usize;
        for header in headers {
            bytes = bytes
                .checked_add(header.name.len() + header.value.len() + 4)
                .ok_or_else(|| Failure::new("header-limit", "Request headers exceed64KiB."))?;
            if bytes > HEADER_BYTES {
                return Err(Failure::new("header-limit", "Request headers exceed64KiB."));
            }
            let name = HeaderName::from_bytes(header.name.as_bytes())
                .map_err(|_| Failure::new("header", "Invalid request header name."))?;
            let value = HeaderValue::from_bytes(header.value.as_bytes())
                .map_err(|_| Failure::new("header", "Invalid request header value."))?;
            builder = builder.header(name, value);
        }
        if request.body.mode != "none" {
            builder = builder.body(
                request_core::model::body_bytes(&request)
                    .map_err(|e| Failure::new(&e.class, &e.message))?,
            );
        }
        let response = builder.send().await.map_err(transport_error)?;
        remaining(start, deadline)?;
        let status = response.status();
        let saved_headers = response_headers(response.headers())?;
        if status == StatusCode::SWITCHING_PROTOCOLS {
            return Err(Failure::new(
                "protocol",
                "Protocol upgrades are not supported.",
            ));
        }
        let follow =
            request.redirects.follow && matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308);
        if let Some(location) = redirect_location(response.headers(), follow)? {
            if redirects >= request.redirects.max {
                return Err(Failure::new(
                    "redirect-limit",
                    "Response exceeded the allowed redirect count.",
                ));
            }
            let (next, cross) = redirect(&request, status, &location)?;
            // Count consumed redirect entities toward the same coded-body budget.
            let _ = receive(
                response,
                input.receive_budget,
                &mut received_total,
                start,
                deadline,
            )
            .await?;
            if cross {
                notes.push("Cross-origin redirect removed all supplied request headers.".into());
            }
            request = next;
            redirects += 1;
            continue;
        }
        let no_entity = request.method == "HEAD" || matches!(status.as_u16(), 204 | 304);
        // HEAD/204/304 can describe an encoded representation without sending
        // an entity. Preserve those headers but do not require a decoder.
        let encoding = response_coding(response.headers(), no_entity)?;
        let encoded = receive(
            response,
            input.receive_budget,
            &mut received_total,
            start,
            deadline,
        )
        .await?;
        let encoded_bytes = encoded.len() as u64;
        let body = if no_entity {
            if !encoded.is_empty() {
                return Err(Failure::new(
                    "protocol",
                    "A bodyless response unexpectedly carried an entity.",
                ));
            }
            encoded
        } else {
            decode(encoded, &encoding, input.receive_budget, start, deadline)?
        };
        remaining(start, deadline)?;
        let metadata = ResponseMetadata {
            ticket: input.ticket,
            status: status.as_u16(),
            status_text: status.canonical_reason().unwrap_or("").into(),
            headers: saved_headers,
            encoded_bytes,
            received_bytes_total: received_total as u64,
            decoded_bytes: body.len() as u64,
            elapsed_ms: u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
            redirects_followed: redirects,
            content_encoding: encoding,
            notes,
        };
        return Ok(Response { metadata, body });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(url: &str) -> request_core::Request {
        let mut request = request_core::Request::default();
        request.url = url.into();
        request.headers = vec![
            request_core::Header {
                name: "Authorization".into(),
                value: "Bearer synthetic".into(),
                enabled: true,
            },
            request_core::Header {
                name: "X-Key".into(),
                value: "synthetic".into(),
                enabled: true,
            },
        ];
        request
    }
    #[test]
    fn cross_origin_strips_every_user_header_and_never_restores_on_return() {
        let original = request("https://one.test/start");
        let (next, cross) = redirect(&original, StatusCode::FOUND, "https://two.test/end").unwrap();
        assert!(cross && next.headers.is_empty());
        let (back, _) = redirect(&next, StatusCode::FOUND, "https://one.test/back").unwrap();
        assert!(back.headers.is_empty());
    }
    #[test]
    fn explicit_default_port_is_same_origin_and_preserves_repeated_headers() {
        let mut original = request("https://one.test:443/start");
        original.headers.push(original.headers[1].clone());
        let (next, cross) = redirect(
            &original,
            StatusCode::TEMPORARY_REDIRECT,
            "https://one.test/end",
        )
        .unwrap();
        assert!(!cross);
        assert_eq!(next.headers.len(), 3);
        assert_eq!(next.headers[1].value, "synthetic");
    }
    #[test]
    fn body_replay_cross_origin_and_https_downgrade_are_refused() {
        let mut original = request("https://one.test/start");
        original.method = "POST".into();
        original.body.mode = "text".into();
        original.body.base64 = STANDARD.encode(b"secret body");
        assert_eq!(
            redirect(
                &original,
                StatusCode::TEMPORARY_REDIRECT,
                "https://two.test/end"
            )
            .err()
            .unwrap()
            .class,
            "redirect-policy"
        );
        assert_eq!(
            redirect(&original, StatusCode::SEE_OTHER, "http://one.test/end")
                .err()
                .unwrap()
                .class,
            "redirect-policy"
        );
        // An explicit zero-length body is still a replay, not No body.
        original.body.base64.clear();
        assert!(
            redirect(
                &original,
                StatusCode::PERMANENT_REDIRECT,
                "https://two.test/"
            )
            .is_err()
        );
    }
    #[test]
    fn redirect_status_semantics_preserve_or_remove_exact_body() {
        let mut original = request("https://one.test/start");
        original.method = "POST".into();
        original.body.mode = "json".into();
        original.body.base64 = STANDARD.encode(b" {\r\n\"n\":9007199254740993} ");
        let (preserved, _) = redirect(&original, StatusCode::TEMPORARY_REDIRECT, "/next").unwrap();
        assert_eq!(preserved.body.base64, original.body.base64);
        assert_eq!(preserved.method, "POST");
        for status in [
            StatusCode::MOVED_PERMANENTLY,
            StatusCode::FOUND,
            StatusCode::SEE_OTHER,
        ] {
            let (next, _) = redirect(&original, status, "/next").unwrap();
            assert_eq!(next.method, "GET");
            assert_eq!(next.body.mode, "none");
            assert!(next.body.base64.is_empty());
        }
        original.method = "PUT".into();
        let (next, _) = redirect(&original, StatusCode::FOUND, "/next").unwrap();
        assert_eq!(next.method, "PUT");
        assert_eq!(next.body.base64, original.body.base64);
    }
    #[test]
    fn relative_location_is_validated_without_normalizing_unsafe_input() {
        let original = request("https://one.test/a/b");
        let (next, _) = redirect(&original, StatusCode::FOUND, "../c?x=1&x=2").unwrap();
        assert_eq!(next.url, "https://one.test/c?x=1&x=2");
        for location in [
            "https://user:secret@two.test/",
            "//two.test/#frag",
            "/bad%ZZ",
            "/bad path",
            "/back\\slash",
        ] {
            assert!(
                redirect(&original, StatusCode::FOUND, location).is_err(),
                "{location}"
            );
        }
    }
    #[test]
    fn headers_retain_duplicate_raw_values_and_reject_limits() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.append("set-cookie", HeaderValue::from_static("a=1"));
        headers.append("set-cookie", HeaderValue::from_static("b=2"));
        let rows = response_headers(&headers).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].value_base64, "YT0x");
        assert_eq!(rows[1].value_base64, "Yj0y");
        for _ in 0..127 {
            headers.append("x", HeaderValue::from_static(""));
        }
        assert!(response_headers(&headers).is_err());
    }
    #[test]
    fn geometric_append_is_bounded_and_failure_keeps_complete_previous_bytes() {
        let mut bytes = Vec::new();
        append_bounded(&mut bytes, b"abc", 4, "body-limit").unwrap();
        assert_eq!(bytes, b"abc");
        assert!(bytes.capacity() <= 4);
        assert!(append_bounded(&mut bytes, b"de", 4, "body-limit").is_err());
        assert_eq!(bytes, b"abc");
    }
    #[test]
    fn stacked_or_unknown_encoding_is_explicitly_rejected() {
        for text in ["br", "gzip, deflate"] {
            let mut headers = reqwest::header::HeaderMap::new();
            headers.insert("content-encoding", HeaderValue::from_str(text).unwrap());
            assert!(coding(&headers).is_err());
        }
        let mut headers = reqwest::header::HeaderMap::new();
        headers.append("content-encoding", HeaderValue::from_static("gzip"));
        headers.append("content-encoding", HeaderValue::from_static("gzip"));
        assert!(coding(&headers).is_err());
    }
}

#[cfg(test)]
mod compression_tests {
    use super::*;
    const GZIP: &str = "H4sIAAAAAAAC/0tMSgYAwkEkNQMAAAA=";
    const ZLIB: &str = "eJxLTEoGAAJNASc=";
    fn decoded(input: Vec<u8>, coding: &str, budget: usize) -> Result<Vec<u8>, Failure> {
        decode(
            input,
            coding,
            budget,
            Instant::now(),
            Duration::from_secs(1),
        )
    }
    #[test]
    fn python_literal_streams_preserve_exact_body_and_limits() {
        for (literal, coding) in [(GZIP, "gzip"), (ZLIB, "deflate")] {
            let input = STANDARD.decode(literal).unwrap();
            assert_eq!(decoded(input.clone(), coding, 3).unwrap(), b"abc");
            assert_eq!(
                decoded(input.clone(), coding, 2).err().unwrap().class,
                "decoded-limit"
            );
            assert!(decoded(input[..input.len() - 2].to_vec(), coding, 100).is_err());
            let mut trailing = input.clone();
            trailing.extend_from_slice(b"junk");
            assert!(decoded(trailing, coding, 100).is_err());
        }
    }
    #[test]
    fn gzip_concatenated_members_all_count_against_decoded_budget() {
        let mut input = STANDARD.decode(GZIP).unwrap();
        input.extend_from_slice(&STANDARD.decode(GZIP).unwrap());
        assert_eq!(decoded(input.clone(), "gzip", 6).unwrap(), b"abcabc");
        assert!(decoded(input, "gzip", 5).is_err());
    }
}

#[cfg(test)]
mod suppression_tests {
    use super::*;
    #[test]
    fn suppression_and_empty_fields_remain_different_in_wire_projection() {
        let mut request = request_core::Request::default();
        request.url = "https://example.test/".into();
        request.suppressed_headers.push("Accept".into());
        assert!(
            !wire_headers(&request)
                .unwrap()
                .iter()
                .any(|h| h.name.eq_ignore_ascii_case("accept"))
        );
        request.headers.push(request_core::Header {
            name: "Accept".into(),
            value: String::new(),
            enabled: true,
        });
        let headers = wire_headers(&request).unwrap();
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].value, "");
    }
}

#[cfg(test)]
mod bodyless_tests {
    use super::*;
    #[test]
    fn head_and_not_modified_describe_unknown_coding_without_decoding_an_entity() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("content-encoding", HeaderValue::from_static("br"));
        headers.insert(
            "content-length",
            HeaderValue::from_static("9007199254740993"),
        );
        for (method, status) in [("HEAD", 200), ("GET", 304), ("GET", 204)] {
            let no_entity = method == "HEAD" || matches!(status, 204 | 304);
            assert_eq!(response_coding(&headers, no_entity).unwrap(), "not-applied");
            let saved = response_headers(&headers).unwrap();
            assert!(
                saved
                    .iter()
                    .any(|h| h.name == "content-encoding" && h.value_base64 == "YnI=")
            );
            assert!(saved.iter().any(
                |h| h.name == "content-length" && h.value_base64 == "OTAwNzE5OTI1NDc0MDk5Mw=="
            ));
        }
        assert!(response_coding(&headers, false).is_err());
    }
}

#[cfg(test)]
mod redirect_without_location_tests {
    use super::*;
    #[test]
    fn absent_location_is_a_final_response_without_consuming_redirect_limit() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("content-type", HeaderValue::from_static("text/plain"));
        assert_eq!(redirect_location(&headers, true).unwrap(), None);
        assert_eq!(redirect_location(&headers, false).unwrap(), None);
        assert_eq!(response_headers(&headers).unwrap().len(), 1);
        headers.insert("location", HeaderValue::from_static("/next"));
        assert_eq!(
            redirect_location(&headers, true).unwrap(),
            Some("/next".into())
        );
    }
}
