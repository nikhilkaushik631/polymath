//! Reader's lightweight source palette and language rules, without a GUI dependency.
//! Language keyword tables adapted from egui_extras 0.36.2 syntax_highlighting.rs.
//! Copyright Emil Ernerfeldt and contributors; MIT, see resources/licenses/EGUI-MIT.txt.
use gpui::{HighlightStyle, rgb};
use std::ops::Range;

pub fn highlights(
    text: &str,
    extension: &str,
    dark: bool,
    selection: Option<Range<usize>>,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let name = match extension.to_ascii_lowercase().as_str() {
        "c" | "h" | "cc" | "cpp" | "hpp" | "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "css"
        | "scss" | "html" | "svg" | "xml" => "cpp",
        "json" | "yaml" | "yml" | "toml" => "toml",
        "rs" => "rust",
        "py" => "python",
        _ => "text",
    };
    static CPP: std::sync::OnceLock<Language> = std::sync::OnceLock::new();
    static RUST: std::sync::OnceLock<Language> = std::sync::OnceLock::new();
    static PYTHON: std::sync::OnceLock<Language> = std::sync::OnceLock::new();
    static TOML: std::sync::OnceLock<Language> = std::sync::OnceLock::new();
    let language = match name {
        "cpp" => Some(CPP.get_or_init(Language::cpp)),
        "rust" => Some(RUST.get_or_init(Language::rust)),
        "python" => Some(PYTHON.get_or_init(Language::python)),
        "toml" => Some(TOML.get_or_init(Language::toml)),
        _ => None,
    };
    let colors = if dark {
        [0x787878, 0xff6464, 0x57a5ab, 0x6d93e2, 0xd3d3d3]
    } else {
        [0x808080, 0xeb0000, 0x9986ff, 0x25cb69, 0x404040]
    };
    let mut tokens = Vec::new();
    let mut offset = 0;
    while offset < text.len() {
        let rest = &text[offset..];
        let first = rest.chars().next().unwrap_or_default();
        let (length, color) = if let Some(lang) = &language {
            if (lang.double_slash_comments && rest.starts_with("//"))
                || (lang.hash_comments && rest.starts_with('#'))
            {
                (rest.len(), Some(colors[0]))
            } else if first == '"' {
                let mut end = rest.len();
                let mut escaped = false;
                for (i, c) in rest.char_indices().skip(1) {
                    if c == '"' && !escaped {
                        end = i + 1;
                        break;
                    }
                    escaped = c == '\\' && !escaped;
                }
                (end, Some(colors[3]))
            } else if first.is_ascii_alphanumeric() {
                let end = rest
                    .char_indices()
                    .find(|(_, c)| !c.is_ascii_alphanumeric())
                    .map(|(i, _)| i)
                    .unwrap_or(rest.len());
                (
                    end,
                    Some(colors[if lang.is_keyword(&rest[..end]) { 1 } else { 2 }]),
                )
            } else {
                (
                    first.len_utf8(),
                    if first.is_whitespace() {
                        None
                    } else {
                        Some(colors[4])
                    },
                )
            }
        } else {
            (rest.len(), None)
        };
        let end = offset + length;
        let mut boundaries = vec![offset, end];
        if let Some(range) = &selection {
            for point in [range.start, range.end] {
                if point > offset && point < end && text.is_char_boundary(point) {
                    boundaries.push(point);
                }
            }
        }
        boundaries.sort_unstable();
        for points in boundaries.windows(2) {
            let selected = selection
                .as_ref()
                .is_some_and(|r| points[0] >= r.start && points[1] <= r.end);
            tokens.push((
                points[0]..points[1],
                HighlightStyle {
                    color: color.map(|c| rgb(c).into()),
                    background_color: selected
                        .then(|| rgb(if dark { 0x355469 } else { 0xc3ddeb }).into()),
                    ..Default::default()
                },
            ));
        }
        offset = end;
    }
    tokens
}

struct Language {
    /// `// comment`
    double_slash_comments: bool,

    /// `# comment`
    hash_comments: bool,

    keywords: std::collections::BTreeSet<&'static str>,
}

impl Language {
    fn new(language: &str) -> Option<Self> {
        match language.to_lowercase().as_str() {
            "c" | "h" | "hpp" | "cpp" | "c++" => Some(Self::cpp()),
            "py" | "python" => Some(Self::python()),
            "rs" | "rust" => Some(Self::rust()),
            "toml" => Some(Self::toml()),
            _ => {
                None // unsupported language
            }
        }
    }

    fn is_keyword(&self, word: &str) -> bool {
        self.keywords.contains(word)
    }

    fn cpp() -> Self {
        Self {
            double_slash_comments: true,
            hash_comments: false,
            keywords: [
                "alignas",
                "alignof",
                "and_eq",
                "and",
                "asm",
                "atomic_cancel",
                "atomic_commit",
                "atomic_noexcept",
                "auto",
                "bitand",
                "bitor",
                "bool",
                "break",
                "case",
                "catch",
                "char",
                "char16_t",
                "char32_t",
                "char8_t",
                "class",
                "co_await",
                "co_return",
                "co_yield",
                "compl",
                "concept",
                "const_cast",
                "const",
                "consteval",
                "constexpr",
                "constinit",
                "continue",
                "decltype",
                "default",
                "delete",
                "do",
                "double",
                "dynamic_cast",
                "else",
                "enum",
                "explicit",
                "export",
                "extern",
                "false",
                "float",
                "for",
                "friend",
                "goto",
                "if",
                "inline",
                "int",
                "long",
                "mutable",
                "namespace",
                "new",
                "noexcept",
                "not_eq",
                "not",
                "nullptr",
                "operator",
                "or_eq",
                "or",
                "private",
                "protected",
                "public",
                "reflexpr",
                "register",
                "reinterpret_cast",
                "requires",
                "return",
                "short",
                "signed",
                "sizeof",
                "static_assert",
                "static_cast",
                "static",
                "struct",
                "switch",
                "synchronized",
                "template",
                "this",
                "thread_local",
                "throw",
                "true",
                "try",
                "typedef",
                "typeid",
                "typename",
                "union",
                "unsigned",
                "using",
                "virtual",
                "void",
                "volatile",
                "wchar_t",
                "while",
                "xor_eq",
                "xor",
            ]
            .into_iter()
            .collect(),
        }
    }

    fn python() -> Self {
        Self {
            double_slash_comments: false,
            hash_comments: true,
            keywords: [
                "and", "as", "assert", "break", "class", "continue", "def", "del", "elif", "else",
                "except", "False", "finally", "for", "from", "global", "if", "import", "in", "is",
                "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return", "True",
                "try", "while", "with", "yield",
            ]
            .into_iter()
            .collect(),
        }
    }

    fn rust() -> Self {
        Self {
            double_slash_comments: true,
            hash_comments: false,
            keywords: [
                "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
                "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match",
                "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct",
                "super", "trait", "true", "type", "unsafe", "use", "where", "while",
            ]
            .into_iter()
            .collect(),
        }
    }

    fn toml() -> Self {
        Self {
            double_slash_comments: false,
            hash_comments: true,
            keywords: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_selection_and_escaped_strings_keep_nonoverlapping_byte_ranges() {
        let text = "let café = \"a\\\"b 🌍\"; // end";
        let selection = text.find("café").map(|start| start..start + "café".len());
        let runs = highlights(text, "rs", true, selection);
        assert_eq!(runs.first().map(|r| r.0.start), Some(0));
        assert_eq!(runs.last().map(|r| r.0.end), Some(text.len()));
        for (range, _) in &runs {
            assert!(text.get(range.clone()).is_some());
        }
        assert!(runs.windows(2).all(|pair| pair[0].0.end == pair[1].0.start));
        assert!(
            runs.iter()
                .any(|(_, style)| style.background_color.is_some())
        );
    }
}
