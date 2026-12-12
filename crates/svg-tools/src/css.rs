use crate::{Error, Result};
use cssparser::{Parser, Token};
use std::ops::Range;

#[derive(Debug)]
enum Kind {
    Url(String),
    String(String),
    Function(String),
    At(String),
    Block,
    Semi,
    Colon,
    Other,
    InvalidValue,
}
#[derive(Debug)]
struct Item {
    range: Range<usize>,
    kind: Kind,
    children: Vec<Item>,
}
fn tokens<'i>(
    p: &mut Parser<'i>,
    depth: usize,
    count: &mut usize,
) -> std::result::Result<Vec<Item>, cssparser::ParseError<()>> {
    if depth > 64 {
        return Err(cssparser::ParseError::custom(()));
    }
    let mut out = Vec::new();
    while !p.is_exhausted() {
        let start = p.position().byte_index();
        let token = p.next_including_whitespace_and_comments()?.clone();
        *count += 1;
        if *count > 100_000 {
            return Err(cssparser::ParseError::custom(()));
        }
        let (kind, nested) = match token {
            Token::UnquotedUrl(v) => (Kind::Url(v.to_string()), false),
            Token::QuotedString(v) => (Kind::String(v.to_string()), false),
            Token::Function(v) => (Kind::Function(v.to_ascii_lowercase()), true),
            Token::CurlyBracketBlock => (Kind::Block, true),
            Token::ParenthesisBlock | Token::SquareBracketBlock => (Kind::Other, true),
            Token::AtKeyword(v) => (Kind::At(v.to_ascii_lowercase()), false),
            Token::Semicolon => (Kind::Semi, false),
            Token::Colon => (Kind::Colon, false),
            // CSS Syntax consumes malformed URL/string tokens to a recovery boundary.
            // Keep their span so only the enclosing declaration is removed; the token
            // must never become a safe ordinary token or cause safe siblings to vanish.
            Token::BadString(_) | Token::BadUrl(_) => (Kind::InvalidValue, false),
            Token::CloseParenthesis | Token::CloseSquareBracket | Token::CloseCurlyBracket => {
                return Err(cssparser::ParseError::custom(()));
            }
            _ => (Kind::Other, false),
        };
        let children = if nested {
            p.parse_nested_block(|p| tokens(p, depth + 1, count))?
        } else {
            Vec::new()
        };
        out.push(Item {
            range: start..p.position().byte_index(),
            kind,
            children,
        });
    }
    Ok(out)
}
pub fn local(value: &str) -> bool {
    value.starts_with('#')
        && value.len() > 1
        && !value.chars().any(|c| c.is_control() || c.is_whitespace())
}
fn safe(items: &[Item]) -> bool {
    items.iter().all(|item| match &item.kind {
        Kind::Url(value) => local(value),
        Kind::At(_) | Kind::InvalidValue => false,
        Kind::Function(name) if name == "url" => {
            let strings: Vec<_> = item
                .children
                .iter()
                .filter_map(|v| {
                    if let Kind::String(s) = &v.kind {
                        Some(s)
                    } else {
                        None
                    }
                })
                .collect();
            strings.len() == 1 && local(strings[0]) && safe(&item.children)
        }
        Kind::Function(name)
            if matches!(
                name.as_str(),
                "image"
                    | "image-set"
                    | "-webkit-image-set"
                    | "cross-fade"
                    | "-webkit-cross-fade"
                    | "expression"
                    | "paint"
                    | "element"
                    | "-moz-element"
            ) =>
        {
            false
        }
        _ => safe(&item.children),
    })
}
fn parsed(value: &str) -> Result<Vec<Item>> {
    let mut parser = Parser::new(value);
    tokens(&mut parser, 0, &mut 0).map_err(|_| {
        Error::new(
            "invalid-css",
            "SVG CSS contains malformed or excessively nested tokens.",
        )
    })
}
pub fn safe_value(value: &str) -> Result<bool> {
    Ok(safe(&parsed(value)?))
}
fn declarations(source: &str, items: &[Item], range: Range<usize>) -> (String, bool) {
    let mut out = String::new();
    let mut begin = range.start;
    let mut first = 0;
    let mut changed = false;
    for index in 0..=items.len() {
        if index < items.len() && !matches!(items[index].kind, Kind::Semi) {
            continue;
        }
        let end = if index < items.len() {
            items[index].range.end
        } else {
            range.end
        };
        let part = &items[first..index];
        let property = part
            .iter()
            .find(|i| matches!(i.kind, Kind::Colon))
            .map(|i| source[begin..i.range.start].trim().to_ascii_lowercase())
            .unwrap_or_default();
        // CSS escapes in a property cannot turn a value into a local resource; all values are inspected.
        let allowed = safe(part)
            && !part.iter().any(|i| matches!(i.kind, Kind::Block))
            && !matches!(property.as_str(), "behavior" | "-moz-binding");
        if allowed {
            out.push_str(&source[begin..end]);
        } else {
            changed = true;
        }
        begin = end;
        first = index + 1;
    }
    (out, changed)
}
pub fn inline(source: &str) -> Result<(String, bool)> {
    let items = parsed(source)?;
    Ok(declarations(source, &items, 0..source.len()))
}
pub fn stylesheet(source: &str) -> Result<(String, bool)> {
    let items = parsed(source)?;
    for item in &items {
        if let Kind::At(name) = &item.kind {
            if !matches!(name.as_str(), "import" | "font-face") {
                return Err(Error::new(
                    "unsupported-css",
                    "This SVG uses a CSS at-rule that cannot be preserved by the local renderer. Flatten that rule into ordinary selectors first.",
                ));
            }
        }
        if matches!(item.kind, Kind::Block)
            && item
                .children
                .iter()
                .any(|child| matches!(child.kind, Kind::Block | Kind::At(_)))
        {
            return Err(Error::new(
                "unsupported-css",
                "Nested CSS rules cannot be preserved. Flatten the stylesheet before optimizing.",
            ));
        }
    }
    let mut out = String::new();
    let mut start = 0;
    let mut first = 0;
    let mut changed = false;
    for (index, item) in items.iter().enumerate() {
        if matches!(item.kind, Kind::Block) {
            let head = &items[first..index];
            if safe(head) && !head.iter().any(|i| matches!(i.kind, Kind::At(_))) {
                let body_start = source[item.range.clone()]
                    .find('{')
                    .map(|i| item.range.start + i + 1)
                    .ok_or_else(|| Error::new("invalid-css", "Invalid CSS rule."))?;
                let body_end = item.range.end.saturating_sub(1);
                let (body, removed) = declarations(source, &item.children, body_start..body_end);
                out.push_str(&source[start..body_start]);
                out.push_str(&body);
                out.push('}');
                changed |= removed;
            } else {
                changed = true;
            }
            start = item.range.end;
            first = index + 1;
        } else if matches!(item.kind, Kind::Semi) {
            // Top-level at-rules, imports and namespaces are deliberately unsupported.
            changed |= !source[start..item.range.end].trim().is_empty();
            start = item.range.end;
            first = index + 1;
        }
    }
    if first < items.len() {
        let tail = &source[start..];
        if tail.trim().is_empty() {
            out.push_str(tail);
        } else {
            changed = true;
        }
    }
    Ok((out, changed))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escaped_resources_removed_without_losing_safe_declarations() {
        let (s,changed)=stylesheet(r#"@\69mport "https://invalid/a";rect{fill:red;stroke:u\72l(https://invalid/b);opacity:.5}"#).unwrap();
        assert!(changed);
        assert!(s.contains("fill:red"));
        assert!(s.contains("opacity:.5"));
        assert!(!s.contains("invalid"));
    }
    #[test]
    fn malformed_url_recovery_removes_only_its_declaration() {
        let (value, changed) =
            inline("fill:URL( /*a*/ 'https://invalid/x' /*b*/ );stroke:blue;filter:url('#clip')")
                .unwrap();
        assert!(changed);
        assert_eq!(value, "stroke:blue;filter:url('#clip')");
        let (sheet, changed) =
            stylesheet("rect{fill:URL( /*a*/ 'https://invalid/x' /*b*/ );stroke:blue}").unwrap();
        assert!(changed);
        assert_eq!(sheet, "rect{stroke:blue}");
    }
    #[test]
    fn local_fragment_and_comment_wrapped_external_url() {
        assert!(safe_value("url('#p')").unwrap());
        assert!(!safe_value("URL( /*a*/ 'https://invalid/x' /*b*/ )").unwrap());
    }
}

pub fn local_references(source: &str) -> Result<Vec<String>> {
    fn visit(items: &[Item], out: &mut Vec<String>) {
        for item in items {
            match &item.kind {
                Kind::Url(s) if local(s) => out.push(s[1..].to_owned()),
                Kind::Function(name) if name == "url" => {
                    for child in &item.children {
                        if let Kind::String(s) = &child.kind {
                            if local(s) {
                                out.push(s[1..].to_owned());
                            }
                        }
                    }
                }
                _ => visit(&item.children, out),
            }
        }
    }
    let mut refs = Vec::new();
    visit(&parsed(source)?, &mut refs);
    Ok(refs)
}
