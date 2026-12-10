//! Local HTTP request snippets and URL inspection.
//! Generated commands/code are text only: no network, shell, files or credentials lookup.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use serde::{
    Deserialize,
    de::{self, MapAccess, Visitor},
};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};
use url::Url;

const URL_LIMIT: usize = 16 * 1024;
const FIELD_LIMIT: usize = 64 * 1024;
const RESULT_LIMIT: usize = 512 * 1024;
const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
const fn field(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    kind: FieldKind,
) -> Field {
    Field {
        key,
        label,
        default,
        kind,
    }
}
const REQUEST_FIELDS: &[Field] = &[
    field("method", "Method", "GET", FieldKind::Choice(METHODS)),
    field(
        "headers",
        "Headers (JSON object of strings)",
        "{}",
        FieldKind::Multiline,
    ),
    field(
        "body",
        "Raw text body (POST, PUT, PATCH, DELETE or OPTIONS)",
        "",
        FieldKind::Multiline,
    ),
];
const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        description,
        category: "Developer",
        input_label: "HTTP(S) URL",
        input_hint: "https://example.com/api/items",
        fields,
    }
}
pub static TOOLS: &[Tool] = &[
    tool(
        "curl-generator",
        "cURL Generator",
        "Generate a POSIX-shell cURL command without executing it. Uses a shared portable header subset, explicit method and literal text body; never reads body files.",
        REQUEST_FIELDS,
    ),
    tool(
        "fetch-generator",
        "fetch() Code Generator",
        "Generate JavaScript fetch code with safely quoted URL, headers and raw text body. Run it separately in an async/module context; browser CORS and credential policies still apply.",
        REQUEST_FIELDS,
    ),
    tool(
        "axios-generator",
        "Axios Code Generator",
        "Generate JavaScript module code for Axios, preserving the supplied body as literal text. Axios must be installed where the generated code is run; nothing is downloaded here.",
        REQUEST_FIELDS,
    ),
    tool(
        "httpie-generator",
        "HTTPie Command Generator",
        "Generate a POSIX-shell HTTPie command without executing it. Uses literal --raw text and an explicit method; no shell substitutions or file references are generated.",
        REQUEST_FIELDS,
    ),
    tool(
        "github-url-parser",
        "GitHub URL Parser",
        "Inspect github.com repository/profile and raw.githubusercontent.com URLs locally. Reports issue/pull numbers and commit/tag references; tree/blob/raw branch-and-path tails stay unresolved because refs may contain slashes.",
        &[],
    ),
    tool(
        "url-cleaner",
        "URL Cleaner",
        "Remove tracking parameters, query data, fragments or credentials. URLs are canonicalized first, including literal Unicode/apostrophes in queries; retained components then keep order, duplicates and existing percent escapes. No redirects are resolved.",
        &[
            field(
                "query",
                "Query parameters",
                "Tracking only",
                FieldKind::Choice(&["Tracking only", "Keep all", "Remove all"]),
            ),
            field(
                "fragment",
                "Fragment",
                "Keep",
                FieldKind::Choice(&["Keep", "Remove"]),
            ),
            field(
                "credentials",
                "Credentials",
                "Reject",
                FieldKind::Choice(&["Reject", "Remove"]),
            ),
            field(
                "extra_keys",
                "Additional query keys to remove (comma-separated)",
                "",
                FieldKind::Text,
            ),
        ],
    ),
];

fn validate_escape(text: &str) -> Result<(), String> {
    let bytes = text.as_bytes();
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'%'
            && !(bytes.get(index + 1).is_some_and(u8::is_ascii_hexdigit)
                && bytes.get(index + 2).is_some_and(u8::is_ascii_hexdigit))
        {
            return Err("URL contains an incomplete or invalid percent escape.".into());
        }
    }
    Ok(())
}
fn http_url(input: &str, remove_credentials: bool) -> Result<Url, String> {
    if input.len() > URL_LIMIT {
        return Err("Use a URL no larger than 16 KiB.".into());
    }
    let text = input.trim();
    if text.is_empty()
        || text
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err(
            "Enter one absolute HTTP(S) URL without internal whitespace, controls or backslashes."
                .into(),
        );
    }
    if !text.contains("://") {
        return Err("Include http:// or https:// before the host.".into());
    }
    validate_escape(text)?;
    let mut url =
        Url::parse(text).map_err(|_| "Enter a valid absolute HTTP(S) URL.".to_string())?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err("Only absolute HTTP and HTTPS URLs are supported.".into());
    }
    // Detect even empty userinfo, which URL normalization can otherwise erase.
    let credentials = text
        .split_once("://")
        .map(|(_, tail)| {
            tail.trim_start_matches('/')
                .split(['/', '?', '#'])
                .next()
                .unwrap_or("")
                .contains('@')
        })
        .unwrap_or(false);
    if (credentials || !url.username().is_empty() || url.password().is_some())
        && !remove_credentials
    {
        return Err("Credentials in URLs are not accepted. Use explicit headers, or choose Remove credentials in URL Cleaner.".into());
    }
    if remove_credentials {
        url.set_username("")
            .map_err(|_| "Could not remove URL username.".to_string())?;
        url.set_password(None)
            .map_err(|_| "Could not remove URL password.".to_string())?;
    }
    Ok(url)
}
fn decode_component(text: &str) -> Result<String, String> {
    validate_escape(text)?;
    let mut bytes = Vec::with_capacity(text.len());
    let source = text.as_bytes();
    let mut index = 0;
    while index < source.len() {
        if source[index] == b'%' {
            let hex = &text[index + 1..index + 3];
            bytes.push(u8::from_str_radix(hex, 16).map_err(|_| "Invalid URL escape.".to_string())?);
            index += 3;
        } else {
            bytes.push(source[index]);
            index += 1;
        }
    }
    String::from_utf8(bytes).map_err(|_| "URL component is not valid UTF-8.".into())
}

#[derive(Default)]
struct Headers(BTreeMap<String, String>);
impl<'de> Deserialize<'de> for Headers {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct HeaderVisitor;
        impl<'de> Visitor<'de> for HeaderVisitor {
            type Value = Headers;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object of unique HTTP header names and string values")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut result = BTreeMap::new();
                let mut seen = BTreeSet::new();
                while let Some((name, value)) = map.next_entry::<String, String>()? {
                    if result.len() >= 100 {
                        return Err(de::Error::custom("At most 100 headers are supported."));
                    }
                    if name.is_empty()
                        || name.len() > 256
                        || !name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
                    {
                        return Err(de::Error::custom(
                            "Header names must be ASCII HTTP tokens of at most 256 bytes.",
                        ));
                    }
                    let lower = name.to_ascii_lowercase();
                    if !seen.insert(lower.clone()) {
                        return Err(de::Error::custom(
                            "Duplicate header names are not supported (case-insensitive).",
                        ));
                    }
                    // Conservative common subset: avoid headers controlled by browser transports.
                    if lower.starts_with("proxy-")
                        || lower.starts_with("sec-")
                        || [
                            "__proto__",
                            "constructor",
                            "prototype",
                            "accept-charset",
                            "accept-encoding",
                            "access-control-request-headers",
                            "access-control-request-method",
                            "connection",
                            "content-length",
                            "cookie",
                            "cookie2",
                            "date",
                            "dnt",
                            "expect",
                            "host",
                            "keep-alive",
                            "origin",
                            "referer",
                            "set-cookie",
                            "te",
                            "trailer",
                            "transfer-encoding",
                            "upgrade",
                            "via",
                        ]
                        .contains(&lower.as_str())
                    {
                        return Err(de::Error::custom(
                            "This header is outside the shared portable request-header subset.",
                        ));
                    }
                    if value.len() > 8192
                        || !value.bytes().all(|b| b == b'\t' || (32..=126).contains(&b))
                    {
                        return Err(de::Error::custom(
                            "Header values must be ASCII text without line breaks or controls, up to 8 KiB.",
                        ));
                    }
                    result.insert(name, value);
                }
                Ok(Headers(result))
            }
        }
        deserializer.deserialize_map(HeaderVisitor)
    }
}
fn shell(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}
fn javascript(value: &serde_json::Value) -> Result<String, String> {
    serde_json::to_string_pretty(value)
        .map(|s| {
            s.replace('<', "\\u003c")
                .replace('>', "\\u003e")
                .replace('&', "\\u0026")
                .replace('\u{2028}', "\\u2028")
                .replace('\u{2029}', "\\u2029")
        })
        .map_err(|e| e.to_string())
}
fn request(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let url = http_url(input, false)?;
    if url.fragment().is_some() {
        return Err("Remove the URL fragment; HTTP requests do not send fragments.".into());
    }
    let method = parameter(params, "method", "GET");
    let body = parameter(params, "body", "");
    if body.contains('\0') {
        return Err("Raw text bodies cannot contain NUL characters.".into());
    }
    if matches!(method, "GET" | "HEAD") && !body.is_empty() {
        return Err("GET and HEAD cannot have a body in this shared request format.".into());
    }
    let Headers(headers) = serde_json::from_str(parameter(params, "headers", "{}"))
        .map_err(|e| format!("Headers: {e}"))?;
    let text = match id {
        "curl-generator" => {
            let mut args = vec![
                "curl --globoff".into(),
                if method == "HEAD" {
                    "--head".into()
                } else {
                    format!("--request {}", shell(method))
                },
                format!("--url {}", shell(url.as_str())),
            ];
            for (name, value) in &headers {
                args.push(format!(
                    "--header {}",
                    shell(&if value.is_empty() {
                        format!("{name};")
                    } else {
                        format!("{name}: {value}")
                    })
                ));
            }
            if !body.is_empty() {
                args.push(format!("--data-raw {}", shell(body)));
            }
            format!("{}\n", args.join(" \\\n  "))
        }
        "httpie-generator" => {
            let mut args = vec!["http --ignore-stdin".into()];
            if !body.is_empty() {
                args.push(format!("--raw={}", shell(body)));
            }
            // End option parsing before user-supplied positional header items.
            args.push("--".into());
            args.push(shell(method));
            args.push(shell(url.as_str()));
            for (name, value) in &headers {
                if value.starts_with(['@', '=']) {
                    return Err("HTTPie header values beginning with @ or = are unsupported because its item syntax can interpret them as files or body fields.".into());
                }
                args.push(shell(&if value.is_empty() {
                    format!("{name};")
                } else {
                    format!("{name}:{value}")
                }));
            }
            format!("{}\n", args.join(" \\\n  "))
        }
        "fetch-generator" => {
            let mut config = json!({"method":method,"headers":headers});
            if !body.is_empty() {
                config["body"] = json!(body);
            }
            format!(
                "const response = await fetch({}, {});\nconsole.log(await response.text());\n",
                javascript(&json!(url.as_str()))?,
                javascript(&config)?
            )
        }
        "axios-generator" => {
            let mut config =
                json!({"method":method,"url":url.as_str(),"headers":headers,"responseType":"text"});
            if !body.is_empty() {
                config["data"] = json!(body);
            }
            format!(
                "import axios from \"axios\";\n\nconst request = {};\n// Preserve the supplied raw text instead of Axios request serialization.\nrequest.transformRequest = [(data) => data];\nconst response = await axios.request(request);\nconsole.log(response.data);\n",
                javascript(&config)?
            )
        }
        _ => return Err("Unknown request generator.".into()),
    };
    Ok(Output {
        text,
        extension: if matches!(id, "fetch-generator" | "axios-generator") {
            "js"
        } else {
            "sh"
        },
    })
}

const TRACKING_KEYS: &[&str] = &[
    "gclid", "dclid", "fbclid", "msclkid", "mc_cid", "mc_eid", "igshid", "_ga", "_gl", "gbraid",
    "wbraid", "ttclid", "twclid", "yclid",
];
fn clean_url(input: &str, params: &Parameters) -> Result<Output, String> {
    let mut url = http_url(
        input,
        parameter(params, "credentials", "Reject") == "Remove",
    )?;
    let mode = parameter(params, "query", "Tracking only");
    let extras = parameter(params, "extra_keys", "");
    if extras.len() > 4096 {
        return Err("Additional query keys must fit within 4 KiB.".into());
    }
    let mut custom = BTreeSet::new();
    for key in extras
        .split(',')
        .map(str::trim)
        .filter(|key| !key.is_empty())
    {
        if custom.len() >= 100 || key.len() > 256 || key.chars().any(char::is_control) {
            return Err("Use at most 100 additional query keys, each at most 256 bytes and without controls.".into());
        }
        custom.insert(key.to_lowercase());
    }
    if mode == "Remove all" {
        url.set_query(None);
    } else if mode == "Tracking only" || !custom.is_empty() {
        if let Some(query) = url.query() {
            let mut kept = Vec::new();
            for part in query.split('&') {
                let key = decode_component(
                    &part
                        .split_once('=')
                        .map_or(part, |(key, _)| key)
                        .replace('+', " "),
                )?
                .to_lowercase();
                let tracking = mode == "Tracking only"
                    && (key.starts_with("utm_") || TRACKING_KEYS.contains(&key.as_str()));
                if !tracking && !custom.contains(&key) {
                    kept.push(part);
                }
            }
            let query = kept.join("&");
            url.set_query((!kept.is_empty()).then_some(query.as_str()));
        }
    }
    if parameter(params, "fragment", "Keep") == "Remove" {
        url.set_fragment(None);
    }
    Ok(Output::text(url.to_string()))
}
fn identifier(value: &str, owner: bool) -> bool {
    !value.is_empty()
        && value.len() <= if owner { 39 } else { 100 }
        && value != "."
        && value != ".."
        && value.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || if owner {
                    b == b'-'
                } else {
                    b"-_.".contains(&b)
                }
        })
}
fn github(input: &str) -> Result<Output, String> {
    let url = http_url(input, false)?;
    let raw = match url.host_str() { Some("github.com" | "www.github.com") => false, Some("raw.githubusercontent.com") => true, _ => return Err("Use github.com or raw.githubusercontent.com; enterprise and gist URLs are not supported.".into()) };
    if url.port().is_some() {
        return Err("GitHub URLs with a non-default port are not supported.".into());
    }
    let segments: Vec<_> = url
        .path()
        .trim_end_matches('/')
        .split('/')
        .skip(1)
        .map(decode_component)
        .collect::<Result<_, _>>()?;
    let owner = segments
        .first()
        .ok_or("Enter a GitHub profile or repository URL.")?;
    if !identifier(owner, true)
        || [
            "settings",
            "features",
            "marketplace",
            "login",
            "join",
            "signup",
            "about",
            "sponsors",
            "topics",
            "collections",
            "events",
            "notifications",
            "organizations",
            "orgs",
            "users",
            "search",
            "explore",
            "enterprise",
            "pricing",
            "security",
            "site",
            "apps",
            "codespaces",
            "new",
            "dashboard",
            "readme",
            "contact",
        ]
        .contains(&owner.to_ascii_lowercase().as_str())
    {
        return Err("This URL is not a supported GitHub profile/repository route.".into());
    }
    let repository = segments
        .get(1)
        .map(|repo| repo.strip_suffix(".git").unwrap_or(repo));
    if repository.is_some_and(|repo| !identifier(repo, false)) || (raw && segments.len() < 4) {
        return Err("Invalid repository name or incomplete raw-file URL.".into());
    }
    let tail = segments.get(2..).unwrap_or_default();
    if tail
        .iter()
        .any(|segment| segment.is_empty() || segment.chars().any(char::is_control))
    {
        return Err("Empty/control-containing route segments are not supported.".into());
    }
    let mut kind = if repository.is_none() {
        "profile"
    } else {
        "repository"
    };
    let mut number = None;
    let mut revision = None;
    let mut ref_and_path = None;
    if raw {
        kind = "raw";
        ref_and_path = Some(tail.join("/"));
    } else if let Some(route) = tail.first() {
        kind = match route.as_str() {
            "issues" | "pull" if tail.len() >= 2 => {
                let text = &tail[1];
                let n = if text.bytes().all(|b| b.is_ascii_digit()) {
                    text.parse::<u64>().ok().filter(|n| *n > 0)
                } else {
                    None
                };
                number =
                    Some(n.ok_or("Issue and pull-request numbers must be positive u64 integers.")?);
                if route == "issues" {
                    "issue"
                } else {
                    "pull_request"
                }
            }
            "commit" if tail.len() == 2 => {
                let commit = &tail[1];
                if !(7..=64).contains(&commit.len())
                    || !commit.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err("Commit references must be 7–64 hexadecimal characters.".into());
                }
                revision = Some(commit.clone());
                "commit"
            }
            "releases" if tail.len() >= 3 && tail[1] == "tag" => {
                revision = Some(tail[2..].join("/"));
                "release_tag"
            }
            "tree" | "blob" if tail.len() >= 2 => {
                ref_and_path = Some(tail[1..].join("/"));
                if route == "tree" { "tree" } else { "blob" }
            }
            _ => "other_repository_route",
        };
    }
    Output::json(
        &json!({"kind":kind,"owner":owner,"repository":repository,"repository_url":repository.map(|repo|format!("https://github.com/{owner}/{repo}")),"number":number,"revision":revision,"ref_and_path":ref_and_path,"tail":tail,"query":url.query(),"fragment":url.fragment()}),
    )
}
pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("Unknown local request/URL tool.")?;
    if input.len() > URL_LIMIT
        || params.values().any(|value| value.len() > FIELD_LIMIT)
        || params
            .keys()
            .any(|key| !tool.fields.iter().any(|field| field.key == key))
    {
        return Err("Use a URL up to 16 KiB and declared options up to 64 KiB each.".into());
    }
    for field in tool.fields {
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&parameter(params, field.key, field.default))
        {
            return Err(format!("Choose a valid value for {}.", field.label));
        }
    }
    let result = match id {
        "url-cleaner" => clean_url(input, params),
        "github-url-parser" => github(input),
        _ => request(id, input, params),
    }?;
    if result.text.len() > RESULT_LIMIT {
        return Err("Generated result exceeds 512 KiB.".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn options(entries: &[(&str, &str)]) -> Parameters {
        entries
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }
    #[test]
    fn request_tools_shared_goldens_cover_all_six_ids() {
        let data: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-request-tools.json"
        ))
        .unwrap();
        let cases = data["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 27);
        let mut ids = BTreeSet::new();
        for case in cases {
            let id = case["id"].as_str().unwrap();
            ids.insert(id);
            let params: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
            let output = run(id, case["input"].as_str().unwrap(), &params).unwrap();
            assert_eq!(
                output.extension,
                case["expectedExtension"].as_str().unwrap()
            );
            if let Some(value) = case.get("expectedJson") {
                assert_eq!(
                    &serde_json::from_str::<serde_json::Value>(&output.text).unwrap(),
                    value,
                    "{id}"
                );
            } else {
                assert_eq!(
                    output.text,
                    case["expectedEquals"].as_str().unwrap(),
                    "{id}"
                );
            }
        }
        assert_eq!(ids, TOOLS.iter().map(|tool| tool.id).collect());
    }
    #[test]
    fn urls_reject_local_schemes_credentials_controls_and_bad_escapes() {
        for url in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https:example.com",
            "https://user@example.com",
            "https://@example.com",
            "https://example.com/\\x",
            "https://example.com/%",
            "https://example.com/%Q0",
            "https://example.com/a\nb",
            "https://example.com/\0",
        ] {
            assert!(
                run("curl-generator", url, &Parameters::new()).is_err(),
                "{url:?}"
            );
        }
        assert!(
            run(
                "fetch-generator",
                "https://example.com/#section",
                &Parameters::new()
            )
            .is_err()
        );
    }
    #[test]
    fn normalized_userinfo_is_rejected_across_generators_parsers_and_cleaner() {
        for id in TOOLS.iter().map(|tool| tool.id) {
            for url in [
                "https:///user:pass@github.com/owner/repo",
                "https:////@github.com/owner/repo",
            ] {
                assert!(run(id, url, &Parameters::new()).is_err(), "{id}: {url}");
            }
        }
        for url in [
            "https:///user:pass@example.com/path",
            "https:////@example.com/path",
        ] {
            assert_eq!(
                run("url-cleaner", url, &options(&[("credentials", "Remove")]))
                    .unwrap()
                    .text,
                "https://example.com/path"
            );
        }
    }
    #[test]
    fn httpie_literal_body_and_headers_cannot_be_options() {
        let output = run(
            "httpie-generator",
            "https://example.com/",
            &options(&[
                ("method", "POST"),
                ("body", "--offline"),
                ("headers", r#"{"-h":"value"}"#),
            ]),
        )
        .unwrap()
        .text;
        assert!(output.contains("--raw='--offline'"));
        let end_options = output.find("\n  -- ").unwrap();
        assert!(end_options < output.find("'POST'").unwrap());
        assert!(output.contains("'-h:value'"));
    }
    #[test]
    fn headers_reject_duplicates_injections_forbidden_names_and_non_strings() {
        for headers in [
            r#"{"X-Test":"a","x-test":"b"}"#,
            r#"{"__proto__":"x"}"#,
            r#"{"X":"a","X":"b"}"#,
            r#"{"X":"a\r\nInjected: b"}"#,
            r#"{"Host":"attacker.invalid"}"#,
            r#"{"sec-fetch-site":"none"}"#,
            r#"{"Proxy-Authorization":"x"}"#,
            r#"{"Content-Length":"4"}"#,
            r#"{"Bad Header":"x"}"#,
            r#"{"X":12}"#,
            r#"{"X":"café"}"#,
            r#"{"X":{"a":1}}"#,
            "[]",
            "{} trailing",
        ] {
            assert!(
                run(
                    "curl-generator",
                    "https://example.com/",
                    &options(&[("headers", headers)])
                )
                .is_err(),
                "{headers}"
            );
        }
        for value in ["@secret.txt", "={}"] {
            let headers = json!({"X-Test":value}).to_string();
            assert!(
                run(
                    "httpie-generator",
                    "https://example.com/",
                    &options(&[("headers", &headers)])
                )
                .is_err()
            );
        }
    }
    #[test]
    fn request_options_and_bodies_fail_closed() {
        let head = run(
            "curl-generator",
            "https://example.com/",
            &options(&[("method", "HEAD")]),
        )
        .unwrap();
        assert!(head.text.contains("--head") && !head.text.contains("--request"));
        for method in ["GET", "HEAD"] {
            assert!(
                run(
                    "fetch-generator",
                    "https://example.com/",
                    &options(&[("method", method), ("body", "not allowed")])
                )
                .is_err()
            );
        }
        for params in [
            options(&[("method", "TRACE")]),
            options(&[("method", "POST"), ("body", "a\0b")]),
            options(&[("unknown", "yes")]),
        ] {
            assert!(run("curl-generator", "https://example.com/", &params).is_err());
        }
        assert!(run("not-a-tool", "https://example.com/", &Parameters::new()).is_err());
        assert!(
            run(
                "url-cleaner",
                "https://example.com/",
                &options(&[("fragment", "Maybe")])
            )
            .is_err()
        );
    }
    #[test]
    fn output_escapes_js_script_delimiters_and_shell_substitution_literally() {
        let body = "</script>\u{2028}$(no) `no` '";
        let params = options(&[("method", "POST"), ("body", body)]);
        let js = run("fetch-generator", "https://example.com/", &params)
            .unwrap()
            .text;
        assert!(!js.contains("</script>") && !js.contains('\u{2028}'));
        assert!(js.contains("\\u003c/script\\u003e\\u2028"));
        let script = run("curl-generator", "https://example.com/", &params)
            .unwrap()
            .text;
        assert!(script.contains("--data-raw '") && script.contains("'\\''"));
        assert_eq!(shell("a'b$(c)"), "'a'\\''b$(c)'");
    }
    #[test]
    fn cleaning_retains_query_order_duplicates_and_raw_encoding() {
        let output = run(
            "url-cleaner",
            "https://EXAMPLE.com:443/a?x=a%20b&%75tm_source=mail&x=%2f&empty=&flag#part",
            &Parameters::new(),
        )
        .unwrap();
        assert_eq!(
            output.text,
            "https://example.com/a?x=a%20b&x=%2f&empty=&flag#part"
        );
        let output = run(
            "url-cleaner",
            "https://example.com/?x=%FF",
            &Parameters::new(),
        )
        .unwrap();
        assert_eq!(
            output.text, "https://example.com/?x=%FF",
            "non-UTF8 values are preserved; only keys are decoded"
        );
        assert!(
            run(
                "url-cleaner",
                "https://example.com/?%FF=x",
                &Parameters::new()
            )
            .is_err()
        );
    }
    #[test]
    fn cleaning_canonicalizes_literal_query_text_before_preserving_components() {
        for mode in ["Tracking only", "Keep all"] {
            let output = run(
                "url-cleaner",
                "https://example.com/?q='&q=café&x=%2f&x=%20",
                &options(&[("query", mode)]),
            )
            .unwrap();
            assert_eq!(
                output.text, "https://example.com/?q=%27&q=caf%C3%A9&x=%2f&x=%20",
                "URL canonicalization encodes literal query text while retaining existing escapes, order and duplicates"
            );
        }
    }
    #[test]
    fn github_parser_never_guesses_a_branch_and_rejects_lookalike_hosts() {
        let output = run(
            "github-url-parser",
            "https://github.com/octocat/project/blob/feature/name/src/lib.rs",
            &Parameters::new(),
        )
        .unwrap();
        let value: serde_json::Value = serde_json::from_str(&output.text).unwrap();
        assert_eq!(value["ref_and_path"], "feature/name/src/lib.rs");
        assert!(value.get("branch").is_none());
        for url in [
            "https://github.com.attacker.invalid/a/b",
            "https://github.com:8443/a/b",
            "https://gist.github.com/a/b",
            "https://github.com/settings/profile",
            "https://github.com/a/b/issues/0",
            "https://github.com/a/b/pull/not-number",
            "https://github.com/a/b/commit/nothexadecimal",
            "https://raw.githubusercontent.com/a/b/main",
            "https://github.com/a%2Fb/c",
            "https://github.com/a/b/tree/a%00b",
        ] {
            assert!(
                run("github-url-parser", url, &Parameters::new()).is_err(),
                "{url}"
            );
        }
    }
    #[test]
    fn request_tools_enforce_independent_source_header_and_output_bounds() {
        assert!(
            run(
                "curl-generator",
                &format!("https://example.com/{}", "a".repeat(URL_LIMIT)),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(
            run(
                "curl-generator",
                "https://example.com/",
                &options(&[("method", "POST"), ("body", &"a".repeat(FIELD_LIMIT + 1))])
            )
            .is_err()
        );
        let headers: BTreeMap<_, _> = (0..101).map(|n| (format!("X-{n}"), "a")).collect();
        assert!(
            run(
                "curl-generator",
                "https://example.com/",
                &options(&[("headers", &json!(headers).to_string())])
            )
            .is_err()
        );
        assert!(
            run(
                "curl-generator",
                "https://example.com/",
                &options(&[("headers", &json!({"X":"a".repeat(8193)}).to_string())])
            )
            .is_err()
        );
        let body = "a".repeat(FIELD_LIMIT);
        let output = run(
            "curl-generator",
            "https://example.com/",
            &options(&[("method", "POST"), ("body", &body)]),
        )
        .unwrap();
        assert!(output.text.len() <= RESULT_LIMIT);
        assert!(
            run(
                "url-cleaner",
                "https://example.com/",
                &options(&[("extra_keys", &"a".repeat(4097))])
            )
            .is_err()
        );
    }
}
