use crate::model::{MAX_CODE, Request, Result, body_bytes, effective_headers, error, validate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Curl,
    Fetch,
    Axios,
    Httpie,
    Python,
    Node,
    Go,
    Php,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct GeneratedCode {
    pub target: Target,
    pub language: String,
    pub text: String,
    pub notes: Vec<String>,
}
fn json<T: Serialize + ?Sized>(value: &T) -> Result<String> {
    serde_json::to_string(value)
        .map_err(|_| error("generation-error", "Unable to encode a source literal."))
}
fn shell(value: &str) -> Result<String> {
    if value.contains('\0') {
        return Err(error(
            "unsupported-target-projection",
            "Shell arguments cannot represent a NUL byte.",
        ));
    }
    Ok(format!("'{}'", value.replace('\'', "'\\''")))
}
fn decimal_ms(ms: u32) -> String {
    if ms % 1000 == 0 {
        (ms / 1000).to_string()
    } else {
        format!("{}.{:03}", ms / 1000, ms % 1000)
    }
}
fn render(template: &str, values: &[(&str, String)]) -> Result<String> {
    let mut rest = template;
    let mut output = String::new();
    while let Some(at) = rest.find("${") {
        output.push_str(&rest[..at]);
        let tail = &rest[at + 2..];
        let end = tail
            .find('}')
            .ok_or_else(|| error("generation-error", "Invalid source template."))?;
        let value = values
            .iter()
            .find(|(key, _)| *key == &tail[..end])
            .ok_or_else(|| error("generation-error", "Missing source template value."))?;
        output.push_str(&value.1);
        rest = &tail[end + 1..];
    }
    output.push_str(rest);
    Ok(output)
}
fn php_string(value: &str) -> String {
    format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'"))
}
fn octal_pipe(bytes: &[u8]) -> Result<String> {
    if bytes.len() > MAX_CODE / 5 {
        return Err(error(
            "resource-limit",
            "Binary shell source exceeds its output bound.",
        ));
    }
    let mut encoded = String::with_capacity(bytes.len() * 5);
    for byte in bytes {
        use std::fmt::Write;
        let _ = write!(&mut encoded, "\\0{byte:03o}");
    }
    Ok(format!("printf '%b' {} | ", shell(&encoded)?))
}
pub fn generate(request: &Request, target: Target) -> Result<GeneratedCode> {
    validate(request)?;
    let headers = effective_headers(request)?;
    let pairs: Vec<_> = headers.iter().map(|h| (&h.name, &h.value)).collect();
    let mut names = BTreeSet::new();
    let duplicates = headers
        .iter()
        .any(|h| !names.insert(h.name.to_ascii_lowercase()));
    if duplicates
        && matches!(
            target,
            Target::Fetch | Target::Axios | Target::Httpie | Target::Node
        )
    {
        return Err(error(
            "unsupported-target-projection",
            "This target cannot preserve separate duplicate header fields; choose cURL, Python, Go or PHP.",
        ));
    }
    if matches!(
        target,
        Target::Fetch | Target::Node | Target::Axios | Target::Httpie
    ) && headers.iter().any(|h| !h.value.is_ascii())
    {
        return Err(error(
            "unsupported-target-projection",
            "This target cannot guarantee UTF-8 bytes for non-ASCII header values; choose cURL, Python, Go or PHP.",
        ));
    }
    let bytes = body_bytes(request)?;
    let has_body = request.body.mode != "none";
    let mut notes = vec![
        "Generated source is never executed by Polymath. Review it before running it elsewhere."
            .into(),
    ];
    let url = json(&request.url)?;
    let method = json(&request.method)?;
    let body = json(&request.body.base64)?;
    let header_json = json(&pairs)?;
    let (language, text) = match target {
        Target::Curl => {
            let mut args = vec![
                "curl".into(),
                "--disable".into(),
                "--globoff".into(),
                "--proxy".into(),
                shell("")?,
                "--proto".into(),
                shell("=http,https")?,
                "--proto-redir".into(),
                shell("=http,https")?,
                "--request".into(),
                shell(&request.method)?,
                "--url".into(),
                shell(&request.url)?,
                "--max-time".into(),
                decimal_ms(request.timeout_ms),
                "--connect-timeout".into(),
                decimal_ms(request.connect_timeout_ms),
            ];
            if request.method == "HEAD" {
                args.push("--head".into());
            }
            if request.redirects.follow {
                args.extend([
                    "--location".into(),
                    "--max-redirs".into(),
                    request.redirects.max.to_string(),
                ]);
            }
            if request.compressed {
                args.push("--compressed".into());
            }
            for h in &headers {
                args.extend([
                    "--header".into(),
                    shell(&if h.value.is_empty() {
                        format!("{};", h.name)
                    } else {
                        format!("{}: {}", h.name, h.value)
                    })?,
                ]);
            }
            for h in &request.suppressed_headers {
                args.extend(["--header".into(), shell(&format!("{h}:"))?]);
            }
            let mut prefix = String::new();
            if has_body {
                match std::str::from_utf8(&bytes) {
                    Ok(text) if !text.contains('\0') => {
                        args.extend(["--data-raw".into(), shell(text)?])
                    }
                    _ => {
                        prefix = octal_pipe(&bytes)?;
                        args.extend(["--data-binary".into(), "@-".into()]);
                    }
                }
            }
            notes.push("cURL may add its standard User-Agent and Accept headers. The output does not read configuration files.".into());
            ("shell", format!("{prefix}{}\n", args.join(" \\\n  ")))
        }
        Target::Httpie => {
            if !request.suppressed_headers.is_empty() {
                return Err(error(
                    "unsupported-target-projection",
                    "HTTPie suppression of generated defaults is not represented by this target.",
                ));
            }
            let mut args = vec![
                "http".into(),
                "--ignore-netrc".into(),
                "--timeout".into(),
                decimal_ms(request.timeout_ms),
            ];
            if request.redirects.follow {
                args.extend([
                    "--follow".into(),
                    "--max-redirects".into(),
                    request.redirects.max.to_string(),
                ]);
            }
            let mut prefix = String::new();
            if has_body {
                match std::str::from_utf8(&bytes) {
                    Ok(raw) if !raw.contains('\0') => {
                        args.push("--ignore-stdin".into());
                        args.push(shell(&format!("--raw={raw}"))?);
                    }
                    _ => prefix = octal_pipe(&bytes)?,
                }
            } else {
                args.push("--ignore-stdin".into());
            }
            args.extend(["--".into(), shell(&request.method)?, shell(&request.url)?]);
            for h in &headers {
                if h.name.contains([':', '=', '@']) || h.value.starts_with(['@', '=']) {
                    return Err(error(
                        "unsupported-target-projection",
                        "HTTPie cannot represent this header name without interpreting request-item syntax.",
                    ));
                }
                args.push(shell(&format!("{}:{}", h.name, h.value))?);
            }
            notes.push("HTTPie timeout is a socket inactivity timeout; its CLI does not expose this workspace's separate overall/connect deadlines. HTTPie may load its own local configuration when run externally.".into());
            ("shell", format!("{prefix}{}\n", args.join(" \\\n  ")))
        }
        Target::Fetch | Target::Node | Target::Axios => {
            if !request.suppressed_headers.is_empty() {
                return Err(error(
                    "unsupported-target-projection",
                    "This JavaScript target cannot guarantee suppression of transport-managed default headers.",
                ));
            }
            let payload = if has_body {
                format!("Uint8Array.from(atob({body}), c => c.charCodeAt(0))")
            } else {
                "undefined".into()
            };
            let redirect = if request.redirects.follow {
                "follow"
            } else {
                "manual"
            };
            let text = if target == Target::Axios {
                notes.push("Axios source targets Node.js: browser adapters cannot enforce maxRedirects, and proxies are explicitly disabled. Timeout behavior is adapter-dependent; no separate connect timeout is promised.".into());
                format!(
                    "import axios from 'axios';\n\nconst response = await axios({{\n  method: {method},\n  url: {url},\n  headers: Object.fromEntries({header_json}),\n  data: {payload},\n  transformRequest: [data => data],\n  responseType: 'arraybuffer',\n  timeout: {},\n  maxRedirects: {},\n  proxy: false,\n  validateStatus: () => true\n}});\nconsole.log(response.status, response.headers);\nconsole.log(new Uint8Array(response.data));\n",
                    request.timeout_ms,
                    if request.redirects.follow {
                        request.redirects.max
                    } else {
                        0
                    }
                )
            } else {
                notes.push("Fetch controls some header names and may combine fields. Browsers apply CORS. Fetch has no separate connect timeout or configurable redirect-count ceiling; the requested overall deadline covers response-body reading.".into());
                format!(
                    "const response = await fetch({url}, {{\n  method: {method},\n  headers: {header_json},\n  body: {payload},\n  redirect: '{redirect}',\n  credentials: 'omit',\n  signal: AbortSignal.timeout({})\n}});\nconst responseBytes = new Uint8Array(await response.arrayBuffer());\nconsole.log(response.status, [...response.headers]);\nconsole.log(responseBytes);\n",
                    request.timeout_ms
                )
            };
            ("javascript", text)
        }
        Target::Python => {
            if !request.url.is_ascii() {
                return Err(error(
                    "unsupported-target-projection",
                    "Python http.client requires an ASCII URL; percent-encode path/query Unicode and use an ASCII host explicitly.",
                ));
            }
            let payload = if has_body {
                format!("base64.b64decode({body}, validate=True)")
            } else {
                "None".into()
            };
            let values = [
                ("URL", url),
                ("METHOD", method),
                ("HEADERS", header_json),
                ("BODY", payload),
                (
                    "FOLLOW",
                    if request.redirects.follow {
                        "True"
                    } else {
                        "False"
                    }
                    .into(),
                ),
                ("MAX_REDIRECTS", request.redirects.max.to_string()),
                ("TIMEOUT_MS", request.timeout_ms.to_string()),
                ("CONNECT_MS", request.connect_timeout_ms.to_string()),
            ];
            let code = render(include_str!("python.template"), &values)?;
            notes.push("Python http.client preserves repeated header lines. A monotonic deadline is checked between blocking operations; DNS and an individual socket operation cannot be interrupted at an exact overall deadline by this synchronous example. Response collection is unbounded outside Polymath.".into());
            ("python", code)
        }
        Target::Go => {
            let user_agents: Vec<_> = headers
                .iter()
                .filter(|h| h.name.eq_ignore_ascii_case("user-agent"))
                .collect();
            if user_agents.len() > 1 || user_agents.iter().any(|h| h.value.is_empty()) {
                return Err(error(
                    "unsupported-target-projection",
                    "Go net/http cannot preserve repeated or intentionally empty User-Agent fields.",
                ));
            }
            let mut code = format!(
                "package main\n\nimport (\n  \"bytes\"\n  \"encoding/base64\"\n  \"fmt\"\n  \"io\"\n  \"net\"\n  \"net/http\"\n  \"time\"\n)\n\nfunc main() {{\n  body, err := base64.StdEncoding.DecodeString({body})\n  if err != nil {{ panic(err) }}\n  req, err := http.NewRequest({method}, {url}, bytes.NewReader(body))\n  if err != nil {{ panic(err) }}\n"
            );
            for h in &headers {
                code.push_str(&format!(
                    "  req.Header.Add({}, {})\n",
                    json(&h.name)?,
                    json(&h.value)?
                ));
            }
            if request
                .suppressed_headers
                .iter()
                .any(|h| h.eq_ignore_ascii_case("user-agent"))
                && user_agents.is_empty()
            {
                code.push_str("  req.Header[\"User-Agent\"] = []string{}\n");
            }
            code.push_str(&format!("  client := &http.Client{{\n    Timeout: {} * time.Millisecond,\n    Transport: &http.Transport{{Proxy: nil, DisableCompression: true, DialContext: (&net.Dialer{{Timeout: {} * time.Millisecond}}).DialContext}},\n    CheckRedirect: func(req *http.Request, via []*http.Request) error {{\n",request.timeout_ms,request.connect_timeout_ms));
            if request.redirects.follow {
                code.push_str(&format!("      if len(via) > {} {{ return fmt.Errorf(\"redirect limit reached\") }}\n      if req.URL.Scheme != via[0].URL.Scheme || req.URL.Host != via[0].URL.Host {{\n        req.Header.Del(\"Authorization\")\n        req.Header.Del(\"Cookie\")\n      }}\n      return nil\n",request.redirects.max));
            } else {
                code.push_str("      return http.ErrUseLastResponse\n");
            }
            code.push_str("    },\n  }\n  response, err := client.Do(req)\n  if err != nil { panic(err) }\n  defer response.Body.Close()\n  data, err := io.ReadAll(response.Body)\n  if err != nil { panic(err) }\n  fmt.Println(response.Status, response.Header)\n  fmt.Printf(\"%s\", data)\n}\n");
            notes.push("Go preserves repeated values per header name but may canonicalize names/order. Compression is not automatically decoded in this snippet. Response output is unbounded outside Polymath.".into());
            ("go", code)
        }
        Target::Php => {
            let mut header_values: Vec<String> = headers
                .iter()
                .map(|h| {
                    php_string(&if h.value.is_empty() {
                        format!("{};", h.name)
                    } else {
                        format!("{}: {}", h.name, h.value)
                    })
                })
                .collect();
            header_values.extend(
                request
                    .suppressed_headers
                    .iter()
                    .map(|h| php_string(&format!("{h}:"))),
            );
            let mut code = format!(
                "<?php\n$handle = curl_init({});\ncurl_setopt_array($handle, [\n    CURLOPT_CUSTOMREQUEST => {},\n    CURLOPT_HTTPHEADER => [{}],\n    CURLOPT_RETURNTRANSFER => true,\n    CURLOPT_TIMEOUT_MS => {},\n    CURLOPT_CONNECTTIMEOUT_MS => {},\n    CURLOPT_FOLLOWLOCATION => {},\n    CURLOPT_MAXREDIRS => {},\n    CURLOPT_PROXY => '',\n",
                php_string(&request.url),
                php_string(&request.method),
                header_values.join(", "),
                request.timeout_ms,
                request.connect_timeout_ms,
                if request.redirects.follow {
                    "true"
                } else {
                    "false"
                },
                request.redirects.max
            );
            if request.method == "HEAD" {
                code.push_str("    CURLOPT_NOBODY => true,\n");
            }
            if has_body {
                code.push_str(&format!(
                    "    CURLOPT_POSTFIELDS => base64_decode({}, true),\n",
                    php_string(&request.body.base64)
                ));
            }
            if request.compressed {
                code.push_str("    CURLOPT_ENCODING => 'gzip, deflate',\n");
            }
            code.push_str("]);\n$response = curl_exec($handle);\nif ($response === false) { throw new RuntimeException('HTTP transfer failed'); }\necho curl_getinfo($handle, CURLINFO_HTTP_CODE), \"\\n\", $response;\ncurl_close($handle);\n");
            ("php", code)
        }
    };
    if text.len() > MAX_CODE {
        return Err(error("resource-limit", "Generated source exceeds 4 MiB."));
    }
    Ok(GeneratedCode {
        target,
        language: language.into(),
        text,
        notes,
    })
}
