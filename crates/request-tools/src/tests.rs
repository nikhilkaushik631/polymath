use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
fn fixtures() -> Value {
    serde_json::from_str(include_str!("../tests/fixtures/research-contract.json")).unwrap()
}
fn expect_error<T>(result: Result<T, Error>, class: &str) {
    match result {
        Err(e) => assert_eq!(e.class, class),
        Ok(_) => panic!("Expected a bounded error of class {class}"),
    }
}
#[test]
fn frozen_independent_import_fields() {
    let cases = fixtures();
    assert_eq!(cases["parseCases"].as_array().unwrap().len(), 32);
    for case in cases["parseCases"].as_array().unwrap() {
        let result = parse_curl(case["command"].as_str().unwrap())
            .unwrap_or_else(|e| panic!("{}: {}", case["name"], e.class));
        let value = serde_json::to_value(result).unwrap();
        for (pointer, expected) in case["expectedFields"].as_object().unwrap() {
            assert_eq!(
                value.pointer(pointer),
                Some(expected),
                "{} {pointer}",
                case["name"]
            );
        }
    }
}
#[test]
fn frozen_independent_rejections() {
    let cases = fixtures();
    assert_eq!(cases["invalidCases"].as_array().unwrap().len(), 48);
    for case in cases["invalidCases"].as_array().unwrap() {
        match parse_curl(case["command"].as_str().unwrap()) {
            Err(e) => assert_eq!(
                e.class,
                case["errorClass"].as_str().unwrap(),
                "{}",
                case["name"]
            ),
            Ok(_) => panic!("Accepted rejected fixture {}", case["name"]),
        }
    }
}
#[test]
fn eight_targets_accept_exact_model_and_reject_lossy_duplicate_projection() {
    let cases = fixtures();
    assert_eq!(cases["codegenCases"].as_array().unwrap().len(), 12);
    for case in cases["codegenCases"].as_array().unwrap() {
        let request: Request = serde_json::from_value(case["request"].clone()).unwrap();
        let target: Target = serde_json::from_value(case["target"].clone()).unwrap();
        let generated = generate(&request, target);
        if let Some(class) = case["errorClass"].as_str() {
            expect_error(generated, class);
            continue;
        }
        let generated = generated.unwrap();
        assert!(!generated.text.is_empty());
        assert!(generated.text.len() <= model::MAX_CODE);
        // These are model assertions only. Actual target wire projections need the independent interceptors.
        assert_eq!(request.method, case["expectedWire"]["method"]);
        assert_eq!(request.url, case["expectedWire"]["url"]);
        assert_eq!(request.body.base64, case["expectedWire"]["bodyBase64"]);
        let headers: Vec<_> = model::effective_headers(&request)
            .unwrap()
            .iter()
            .map(|h| json!([h.name, h.value]))
            .collect();
        assert_eq!(json!(headers), case["expectedWire"]["headers"]);
    }
}
#[test]
fn parser_preserves_compressed_and_explicit_connect_constraints() {
    let request = parse_curl("curl --compressed --max-time 0.5 https://example.invalid").unwrap();
    assert!(request.compressed);
    assert_eq!(request.connect_timeout_ms, 500);
    expect_error(
        parse_curl("curl --connect-timeout 1 --max-time 0.5 https://example.invalid"),
        "invalid-timeout",
    );
    let headers = model::effective_headers(&request).unwrap();
    assert!(
        headers
            .iter()
            .any(|h| h.name == "Accept-Encoding" && h.value == "gzip, deflate")
    );
}
#[test]
fn command_and_header_boundaries_are_checked_before_work() {
    expect_error(
        parse_curl(&"x".repeat(model::MAX_INPUT + 1)),
        "resource-limit",
    );
    let mut request = parse_curl("curl https://example.invalid").unwrap();
    request.headers = (0..129)
        .map(|i| Header {
            name: format!("X-{i}"),
            value: "x".into(),
            enabled: true,
        })
        .collect();
    expect_error(validate(&request), "resource-limit");
    request.headers = vec![Header {
        name: "X-Long".into(),
        value: "x".repeat(65536),
        enabled: true,
    }];
    expect_error(validate(&request), "resource-limit");
    request.headers.clear();
    request.url = format!("https://example.invalid/{}", "x".repeat(16384));
    expect_error(validate(&request), "resource-limit");
}
#[test]
fn binary_and_nul_body_can_be_represented_without_embedding_source_nul() {
    let mut request = parse_curl("curl -X POST https://example.invalid").unwrap();
    request.body = Body {
        mode: "text".into(),
        base64: STANDARD.encode([0, 255, 13, 10, 39, 36]),
    };
    for target in [
        Target::Curl,
        Target::Fetch,
        Target::Axios,
        Target::Httpie,
        Target::Python,
        Target::Node,
        Target::Go,
        Target::Php,
    ] {
        let code = generate(&request, target).unwrap();
        assert!(!code.text.contains('\0'));
        if matches!(target, Target::Curl | Target::Httpie) {
            assert!(code.text.starts_with("printf '%b' "));
            assert!(code.text.contains("\\0000\\0377\\0015\\0012\\0047\\0044"));
        } else {
            assert!(code.text.contains(&request.body.base64));
        }
    }
}
#[test]
fn httpie_item_syntax_never_reads_a_header_value_as_a_file() {
    let mut request = parse_curl("curl https://example.invalid").unwrap();
    for value in ["@secret", "=value"] {
        request.headers = vec![Header {
            name: "X-Data".into(),
            value: value.into(),
            enabled: true,
        }];
        expect_error(
            generate(&request, Target::Httpie),
            "unsupported-target-projection",
        );
    }
}
#[test]
fn diagnostics_do_not_echo_credentials_or_unknown_options() {
    let secret = "unique-secret-credential";
    for command in [
        format!("curl -u '{secret}' https://example.invalid"),
        format!("curl --{secret} https://example.invalid"),
        format!("curl -H 'Content-Length: {secret}' https://example.invalid"),
    ] {
        match parse_curl(&command) {
            Err(e) => assert!(!serde_json::to_string(&e).unwrap().contains(secret)),
            Ok(_) => panic!("Invalid synthetic command accepted"),
        }
    }
}
#[test]
fn template_values_are_not_recursively_substituted() {
    let mut request = parse_curl("curl https://example.invalid").unwrap();
    request.headers.push(Header {
        name: "X-Text".into(),
        value: "${BODY}".into(),
        enabled: true,
    });
    assert!(
        generate(&request, Target::Python)
            .unwrap()
            .text
            .contains("${BODY}")
    );
}

#[test]
fn lexical_error_spans_are_utf8_byte_offsets_without_source_echo() {
    let input = "curl -d 'é密' https://example.invalid ; echo secret";
    let error = match parse_curl(input) {
        Err(e) => e,
        Ok(_) => panic!("shell operator accepted"),
    };
    let at = input.find(';').unwrap();
    assert_eq!(
        error.span,
        Some(model::SourceSpan {
            start: at,
            end: at + 1
        })
    );
    assert!(!serde_json::to_string(&error).unwrap().contains("secret"));
    let error = match parse_curl("curl '") {
        Err(e) => e,
        Ok(_) => panic!("quote accepted"),
    };
    assert_eq!(error.span, Some(model::SourceSpan { start: 6, end: 6 }));
}

#[test]
fn supported_short_bundles_include_head_get_and_presentation_flags() {
    let r = parse_curl("curl -IL https://example.invalid").unwrap();
    assert_eq!(r.method, "HEAD");
    assert!(r.redirects.follow);
    let r = parse_curl("curl -Gs --data-urlencode 'x=two words' https://example.invalid").unwrap();
    assert_eq!(r.method, "GET");
    assert_eq!(r.url, "https://example.invalid?x=two%20words");
    assert_eq!(r.body.mode, "none");
}
#[test]
fn unescaped_command_newlines_reject_but_literal_or_continued_lines_survive() {
    for newline in ["\n", "\r\n"] {
        expect_error(
            parse_curl(&format!("curl https://example.invalid{newline}--data x")),
            "shell-syntax",
        );
    }
    let r = parse_curl("\n curl https://example.invalid \n").unwrap();
    assert_eq!(r.method, "GET");
    let r = parse_curl("curl --data-raw 'a\nb' \\\n https://example.invalid").unwrap();
    assert_eq!(model::body_bytes(&r).unwrap(), b"a\nb");
}
#[test]
fn unicode_headers_use_explicit_utf8_python_bytes_or_reject_lossy_targets() {
    let r = parse_curl("curl -H 'X-Name: café 密' https://example.invalid").unwrap();
    let python = generate(&r, Target::Python).unwrap();
    assert!(
        python
            .text
            .contains("connection.putheader(name, value.encode('utf-8'))")
    );
    for target in [Target::Fetch, Target::Node, Target::Axios, Target::Httpie] {
        expect_error(generate(&r, target), "unsupported-target-projection");
    }
    for target in [Target::Curl, Target::Go, Target::Php] {
        assert!(generate(&r, target).is_ok());
    }
}
#[test]
fn python_non_ascii_url_is_an_explicit_projection_error() {
    let r = parse_curl("curl 'https://example.invalid/é?x=密'").unwrap();
    expect_error(
        generate(&r, Target::Python),
        "unsupported-target-projection",
    );
    assert!(
        generate(
            &parse_curl("curl https://example.invalid/%C3%A9?x=%E5%AF%86").unwrap(),
            Target::Python
        )
        .is_ok()
    );
}
#[test]
fn go_user_agent_suppression_is_explicit_and_unrepresentable_fields_reject() {
    let r = parse_curl("curl -H 'User-Agent:' https://example.invalid").unwrap();
    assert!(
        generate(&r, Target::Go)
            .unwrap()
            .text
            .contains("req.Header[\"User-Agent\"] = []string{}")
    );
    for command in [
        "curl -H 'User-Agent;' https://example.invalid",
        "curl -H 'User-Agent: one' -H 'user-agent: two' https://example.invalid",
    ] {
        expect_error(
            generate(&parse_curl(command).unwrap(), Target::Go),
            "unsupported-target-projection",
        );
    }
}
