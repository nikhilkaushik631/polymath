use crate::model::*;
use base64::{Engine, engine::general_purpose::STANDARD};

fn tokenize(input: &str) -> Result<Vec<String>> {
    if input.len() > MAX_INPUT {
        return Err(error("resource-limit", "Command exceeds 1 MiB."));
    }
    if let Some(at) = input.find('\0') {
        return Err(error("invalid-syntax", "NUL is not valid command text.").at(at, at + 1));
    }
    let chars: Vec<char> = input.chars().collect();
    let offsets: Vec<usize> = input
        .char_indices()
        .map(|(offset, _)| offset)
        .chain(std::iter::once(input.len()))
        .collect();
    let mut at = 0;
    let mut quote = None;
    let mut active = false;
    let mut text = String::new();
    let mut args = Vec::new();
    let result = (|| {
        while let Some(&c) = chars.get(at) {
            if quote == Some('\'') {
                if c == '\'' {
                    quote = None;
                } else {
                    text.push(c);
                }
                at += 1;
                continue;
            }
            if c == '\\' {
                let next = *chars
                    .get(at + 1)
                    .ok_or_else(|| error("invalid-syntax", "Command ends with an escape."))?;
                if next == '\n' {
                    at += 2;
                    continue;
                }
                if next == '\r' && chars.get(at + 2) == Some(&'\n') {
                    at += 3;
                    continue;
                }
                if quote == Some('"') && !['$', '`', '"', '\\'].contains(&next) {
                    text.push('\\');
                    at += 1;
                    continue;
                }
                text.push(next);
                active = true;
                at += 2;
                continue;
            }
            if c == '^' && quote.is_none() {
                return Err(error(
                    "unsupported-shell-dialect",
                    "Windows caret escaping is not supported.",
                ));
            }
            if c == '$' {
                if quote.is_none() && chars.get(at + 1) == Some(&'\'') {
                    return Err(error(
                        "unsupported-shell-dialect",
                        "ANSI-C shell quoting is not supported.",
                    ));
                }
                return Err(error(
                    "shell-expansion",
                    "Shell expansion is not evaluated; use literal single-quoted data.",
                ));
            }
            if c == '`' {
                return Err(error(
                    "shell-expansion",
                    "Backtick command expansion is not supported.",
                ));
            }
            if quote == Some('"') {
                if c == '"' {
                    quote = None;
                } else {
                    text.push(c);
                }
                at += 1;
                continue;
            }
            if matches!(c, '\'' | '"') {
                quote = Some(c);
                active = true;
                at += 1;
                continue;
            }
            if matches!(c, ';' | '|' | '&' | '<' | '>' | '(' | ')') || (c == '#' && !active) {
                return Err(error(
                    "shell-syntax",
                    "Only one literal cURL command is supported; shell operators are not executed.",
                ));
            }
            if (c == '\n' || (c == '\r' && chars.get(at + 1) == Some(&'\n')))
                && (active || !args.is_empty())
                && chars[at..].iter().any(|c| !c.is_whitespace())
            {
                return Err(error(
                    "shell-syntax",
                    "Separate shell commands are not supported; use a backslash line continuation.",
                ));
            }
            if matches!(c, ' ' | '\t' | '\r' | '\n') {
                if active {
                    args.push(std::mem::take(&mut text));
                    active = false;
                }
                if args.len() > 4096 {
                    return Err(error("resource-limit", "Command has too many arguments."));
                }
            } else {
                text.push(c);
                active = true;
            }
            at += 1;
        }
        if quote.is_some() {
            return Err(error(
                "invalid-syntax",
                "Command contains an unclosed quote.",
            ));
        }
        if active {
            args.push(text);
        }
        if args.len() > 4096 {
            return Err(error("resource-limit", "Command has too many arguments."));
        }
        Ok(args)
    })();
    result.map_err(|e: Error| {
        e.at(
            offsets[at],
            offsets.get(at + 1).copied().unwrap_or(input.len()),
        )
    })
}
fn millis(value: &str) -> Result<u32> {
    let mut fields = value.split('.');
    let whole = fields.next().unwrap_or("");
    let fraction = fields.next().unwrap_or("");
    if fields.next().is_some()
        || whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || fraction.len() > 3
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(error(
            "invalid-timeout",
            "Timeout must be positive decimal seconds with at most three fractional digits.",
        ));
    }
    let w = whole.parse::<u32>().ok().and_then(|n| n.checked_mul(1000));
    let f = if fraction.is_empty() {
        Some(0)
    } else {
        fraction
            .parse::<u32>()
            .ok()
            .map(|n| n * 10u32.pow(3 - fraction.len() as u32))
    };
    match w.zip(f).and_then(|(w, f)| w.checked_add(f)) {
        Some(n) if n > 0 && n <= 120000 => Ok(n),
        _ => Err(error(
            "invalid-timeout",
            "Timeout must be positive and no longer than 120 seconds.",
        )),
    }
}
fn percent(value: &str) -> String {
    let mut out = String::new();
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            use std::fmt::Write;
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}
fn encoded_data(value: &str) -> Result<String> {
    if let Some((name, contents)) = value.split_once('=') {
        return Ok(if name.is_empty() {
            percent(contents)
        } else {
            format!("{name}={}", percent(contents))
        });
    }
    if value.contains('@') {
        return Err(error(
            "file-reference",
            "File-valued URL encoding requires a separate explicit file workflow.",
        ));
    }
    Ok(percent(value))
}
fn note(request: &mut Request, text: &str) {
    if !request.notes.iter().any(|n| n == text) {
        request.notes.push(text.into());
    }
}
fn push_header(request: &mut Request, name: &str, value: &str) -> Result<()> {
    check_header(name, value)?;
    if request.headers.len() >= 128 {
        return Err(error("resource-limit", "Use at most 128 header rows."));
    }
    request.headers.push(Header {
        name: name.into(),
        value: value.into(),
        enabled: true,
    });
    Ok(())
}
fn header(request: &mut Request, value: &str) -> Result<()> {
    if value.starts_with('@') {
        return Err(error(
            "file-reference",
            "Header files are not read during import.",
        ));
    }
    if value.contains(['\r', '\n', '\0']) {
        return Err(error(
            "invalid-header",
            "Header values cannot contain line breaks or NUL.",
        ));
    }
    if let Some((name, value)) = value.split_once(':') {
        let name = name.trim();
        let value = value.trim_matches([' ', '\t']);
        check_header(name, value)?;
        if value.is_empty() {
            request.suppressed_headers.push(name.to_ascii_lowercase());
            Ok(())
        } else {
            push_header(request, name, value)
        }
    } else if let Some(name) = value.strip_suffix(';') {
        push_header(request, name.trim(), "")
    } else {
        Err(error(
            "invalid-header",
            "Use Name: value or Name; for an empty header.",
        ))
    }
}
fn set_url(request: &mut Request, value: String) -> Result<()> {
    if !request.url.is_empty() {
        return Err(error("multiple-transfers", "Import one URL per request."));
    }
    request.url = value;
    Ok(())
}

pub fn parse_curl(input: &str) -> Result<Request> {
    let args = tokenize(input)?;
    if args.first().map(String::as_str) != Some("curl") {
        return Err(error(
            "invalid-command",
            "The command must begin with curl.",
        ));
    }
    let mut result = Request::default();
    let mut index = 1;
    let mut ended = false;
    let mut explicit_method = false;
    let mut explicit_connect = false;
    let mut get = false;
    let mut data = Vec::<u8>::new();
    let mut has_data = false;
    let mut json = false;
    let mut ordinary = false;
    let mut basic: Option<String> = None;
    while index < args.len() {
        let raw = &args[index];
        index += 1;
        if ended || !raw.starts_with('-') || raw == "-" {
            set_url(&mut result, raw.clone())?;
            continue;
        }
        if raw == "--" {
            ended = true;
            continue;
        }
        let (flag, attached) = if raw.starts_with("--") {
            match raw.split_once('=') {
                Some((f, v)) => (f, Some(v.to_string())),
                None => (raw.as_str(), None),
            }
        } else if raw.len() > 2 && raw.as_bytes()[1].is_ascii() {
            let short = &raw[..2];
            if ["-X", "-H", "-d", "-u", "-A", "-b", "-e", "-m", "-o", "-w"].contains(&short) {
                (short, Some(raw[2..].into()))
            } else {
                for c in raw[1..].chars() {
                    match c {
                        's' | 'S' | 'v' | 'i' => note(
                            &mut result,
                            "Presentation flags do not alter the request and do not enable logging.",
                        ),
                        'L' => result.redirects.follow = true,
                        'I' => {
                            result.method = "HEAD".into();
                            explicit_method = true;
                        }
                        'G' => get = true,
                        'g' | 'q' => note(
                            &mut result,
                            "URL globbing and configuration-file loading are disabled.",
                        ),
                        _ => {
                            return Err(error(
                                "unsupported-option",
                                "An unsupported combined option was found.",
                            ));
                        }
                    }
                }
                continue;
            }
        } else {
            (raw.as_str(), None)
        };
        let value = |index: &mut usize| -> Result<String> {
            if let Some(v) = &attached {
                return Ok(v.clone());
            }
            let v = args
                .get(*index)
                .cloned()
                .ok_or_else(|| error("missing-option-value", "An option is missing its value."))?;
            *index += 1;
            Ok(v)
        };
        match flag {
            "-X" | "--request" => {
                result.method = value(&mut index)?.to_ascii_uppercase();
                explicit_method = true;
            }
            "--url" => set_url(&mut result, value(&mut index)?)?,
            "-H" | "--header" => header(&mut result, &value(&mut index)?)?,
            "-d" | "--data" | "--data-ascii" | "--data-raw" | "--data-binary"
            | "--data-urlencode" => {
                if json {
                    return Err(error(
                        "conflicting-body-options",
                        "Do not combine JSON and other data options.",
                    ));
                }
                ordinary = true;
                let mut v = value(&mut index)?;
                if flag == "--data-urlencode" {
                    v = encoded_data(&v)?;
                } else if flag != "--data-raw" && v.starts_with('@') {
                    return Err(error(
                        "file-reference",
                        "Import does not read files or stdin.",
                    ));
                }
                if has_data {
                    data.push(b'&');
                }
                data.extend_from_slice(v.as_bytes());
                has_data = true;
            }
            "--json" => {
                if ordinary {
                    return Err(error(
                        "conflicting-body-options",
                        "Do not combine JSON and other data options.",
                    ));
                }
                json = true;
                let v = value(&mut index)?;
                if v.starts_with('@') {
                    return Err(error(
                        "file-reference",
                        "JSON files are not read during import.",
                    ));
                }
                data.extend_from_slice(v.as_bytes());
                has_data = true;
            }
            "-u" | "--user" => {
                let v = value(&mut index)?;
                if !v.contains(':') {
                    return Err(error(
                        "interactive-auth",
                        "Include an explicit username and password separator.",
                    ));
                }
                basic = Some(v);
            }
            "--basic" => {}
            "-A" | "--user-agent" => push_header(&mut result, "User-Agent", &value(&mut index)?)?,
            "-b" | "--cookie" => {
                let v = value(&mut index)?;
                if !v.contains('=') {
                    return Err(error(
                        "file-reference",
                        "Cookie files are not read during import.",
                    ));
                }
                push_header(&mut result, "Cookie", &v)?;
            }
            "-e" | "--referer" => {
                let v = value(&mut index)?;
                if v.ends_with(";auto") {
                    return Err(error(
                        "unsupported-option",
                        "Automatic referer mode is not supported.",
                    ));
                }
                push_header(&mut result, "Referer", &v)?;
            }
            "-I" | "--head" => {
                result.method = "HEAD".into();
                explicit_method = true;
            }
            "-G" | "--get" => get = true,
            "-L" | "--location" => result.redirects.follow = true,
            "--max-redirs" => {
                result.redirects.max = value(&mut index)?
                    .parse()
                    .ok()
                    .filter(|v: &u8| *v <= 10)
                    .ok_or_else(|| {
                        error(
                            "invalid-redirect-limit",
                            "Use a redirect count from zero to ten.",
                        )
                    })?;
            }
            "-m" | "--max-time" => result.timeout_ms = millis(&value(&mut index)?)?,
            "--connect-timeout" => {
                result.connect_timeout_ms = millis(&value(&mut index)?)?;
                explicit_connect = true;
            }
            "--compressed" => result.compressed = true,
            "-g" | "--globoff" | "-q" | "--disable" => note(
                &mut result,
                "URL globbing and configuration-file loading are disabled.",
            ),
            "-s" | "--silent" | "-S" | "--show-error" | "-v" | "--verbose" | "-i" | "--include"
            | "--show-headers" => note(
                &mut result,
                "Presentation flags do not alter the request and do not enable logging.",
            ),
            "-o" | "--output" | "-w" | "--write-out" => {
                let _ = value(&mut index)?;
                note(
                    &mut result,
                    "Output/presentation options are not executed. Choose a native Save destination explicitly.",
                );
            }
            _ => {
                return Err(error(
                    "unsupported-option",
                    "This cURL option is not supported; no part of the request was applied.",
                ));
            }
        }
        if attached.is_some()
            && matches!(
                flag,
                "--basic"
                    | "--head"
                    | "--get"
                    | "--location"
                    | "--compressed"
                    | "--globoff"
                    | "--disable"
                    | "--silent"
                    | "--show-error"
                    | "--verbose"
                    | "--include"
                    | "--show-headers"
            )
        {
            return Err(error(
                "unsupported-option",
                "A valueless option cannot have an attached value.",
            ));
        }
        if data.len() > MAX_INPUT {
            return Err(error("resource-limit", "Decoded body exceeds 1 MiB."));
        }
    }
    if result.url.is_empty() {
        return Err(error("invalid-url", "No URL was found."));
    }
    check_url(&result.url)?;
    if let Some(credentials) = basic {
        if result
            .headers
            .iter()
            .any(|h| h.name.eq_ignore_ascii_case("authorization"))
            || result
                .suppressed_headers
                .iter()
                .any(|h| h == "authorization")
        {
            return Err(error(
                "conflicting-auth",
                "Choose Basic credentials or an explicit Authorization header, not both.",
            ));
        }
        push_header(
            &mut result,
            "Authorization",
            &format!("Basic {}", STANDARD.encode(credentials)),
        )?;
    }
    if get {
        if explicit_method && result.method != "GET" && result.method != "HEAD" {
            return Err(error(
                "method-body-conflict",
                "--get cannot be combined with another explicit method.",
            ));
        }
        if result.method != "HEAD" {
            result.method = "GET".into();
        }
        if has_data {
            let query = String::from_utf8(data)
                .map_err(|_| error("invalid-query-data", "Query data must be UTF-8."))?;
            if query
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || c == '#')
            {
                return Err(error(
                    "invalid-query-data",
                    "Encode query values with --data-urlencode.",
                ));
            }
            result
                .url
                .push(if result.url.contains('?') { '&' } else { '?' });
            result.url.push_str(&query);
            check_url(&result.url).map_err(|_| {
                error(
                    "invalid-query-data",
                    "Query data has an invalid URL escape.",
                )
            })?;
        }
    } else if has_data {
        if !explicit_method {
            result.method = "POST".into();
        }
        result.body = Body {
            mode: if json { "json" } else { "form" }.into(),
            base64: STANDARD.encode(data),
        };
        if json {
            for (name, value) in [
                ("Content-Type", "application/json"),
                ("Accept", "application/json"),
            ] {
                if !result
                    .headers
                    .iter()
                    .any(|h| h.name.eq_ignore_ascii_case(name))
                    && !result
                        .suppressed_headers
                        .iter()
                        .any(|h| h.eq_ignore_ascii_case(name))
                {
                    push_header(&mut result, name, value)?;
                }
            }
        }
    }
    // Default connect timeout follows a shorter explicit overall deadline.
    if !explicit_connect && result.connect_timeout_ms > result.timeout_ms {
        result.connect_timeout_ms = result.timeout_ms;
    }
    validate(&result)?;
    Ok(result)
}
