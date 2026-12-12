//! Bounded SQL source formatting with dialect-aware tokens and protected spans.
//! Never executes queries; copied output is checked against the original tokens.
use sqlparser::dialect::{
    AnsiDialect, BigQueryDialect, Dialect, DuckDbDialect, MsSqlDialect, MySqlDialect,
    OracleDialect, PostgreSqlDialect, RedshiftSqlDialect, SQLiteDialect, SnowflakeDialect,
    SparkSqlDialect,
};
use sqlparser::tokenizer::{Location, Token, Tokenizer, Whitespace};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

pub const MAX_INPUT: usize = 256 * 1024;
pub const MAX_OUTPUT: usize = 1024 * 1024;
pub const MAX_TOKENS: usize = 100_000;
pub const MAX_DEPTH: usize = 128;
const LAYOUT_BUDGET: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Format,
    Minify,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Upper,
    Lower,
    Preserve,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub dialect: String,
    pub mode: Mode,
    pub keyword_case: Case,
    pub indent_width: usize,
    pub tabs: bool,
    pub dense_operators: bool,
}

impl Options {
    pub fn for_route(id: &str, parameters: &BTreeMap<String, String>) -> Result<Self, String> {
        if !matches!(id, "sql-formatter" | "sql-minifier") {
            return Err("Unknown SQL route.".into());
        }
        if parameters.keys().any(|key| {
            !matches!(
                key.as_str(),
                "dialect" | "mode" | "keyword_case" | "indent_width" | "tabs" | "dense_operators"
            )
        }) {
            return Err("Unknown SQL option; source was kept.".into());
        }
        let get = |key: &str, default: &str| {
            parameters
                .get(key)
                .map(String::as_str)
                .unwrap_or(default)
                .to_owned()
        };
        let boolean = |key| match get(key, "false").as_str() {
            "false" => Ok(false),
            "true" => Ok(true),
            _ => Err(format!("{key} must be true or false.")),
        };
        let mode = match get(
            "mode",
            if id == "sql-minifier" {
                "Minify"
            } else {
                "Format"
            },
        )
        .as_str()
        {
            "Format" => Mode::Format,
            "Minify" => Mode::Minify,
            _ => return Err("Choose Format or Minify.".into()),
        };
        let keyword_case = match get("keyword_case", "Upper").as_str() {
            "Upper" => Case::Upper,
            "Lower" => Case::Lower,
            "Preserve" => Case::Preserve,
            _ => return Err("Choose Upper, Lower or Preserve keyword case.".into()),
        };
        let indent_width = get("indent_width", "2")
            .parse()
            .map_err(|_| "Indent must be an integer from 1 to 8.")?;
        let result = Self {
            dialect: get("dialect", "sql"),
            mode,
            keyword_case,
            indent_width,
            tabs: boolean("tabs")?,
            dense_operators: boolean("dense_operators")?,
        };
        result.validate()?;
        Ok(result)
    }
    fn validate(&self) -> Result<(), String> {
        if !(1..=8).contains(&self.indent_width) {
            return Err("Indent must be from 1 to 8.".into());
        }
        dialect(&self.dialect).map(|_| ())
    }
}

#[derive(Debug)]
pub struct Formatted {
    pub text: String,
    pub notes: Vec<String>,
}

/// Explicit Trino lexical policy. No generic-dialect fallback.
/// Identifier/comment rules: trino.io/docs/current/language/{reserved,comments}.html
#[derive(Debug)]
struct TrinoLexical;
impl Dialect for TrinoLexical {
    fn is_identifier_start(&self, ch: char) -> bool {
        ch.is_alphabetic()
    }
    fn is_identifier_part(&self, ch: char) -> bool {
        ch.is_alphanumeric() || ch == '_'
    }
    fn is_delimited_identifier_start(&self, ch: char) -> bool {
        ch == '"'
    }
    fn supports_nested_comments(&self) -> bool {
        false
    }
    fn supports_string_literal_backslash_escape(&self) -> bool {
        false
    }
}

/// Formatting needs executable comments as opaque source, not as executable
/// SQL tokens. Preserve the MySQL lexer identity and every lexer capability,
/// overriding only its comment-body expansion. MariaDB uses the same wrapper
/// plus its distinct /*M! ... */ preservation policy in semantic_comment.
#[derive(Debug)]
struct MySqlSourceLexical(MySqlDialect);

macro_rules! forward_mysql_lexer_flags {
    ($($method:ident),* $(,)?) => {
        $(fn $method(&self) -> bool { self.0.$method() })*
    };
}

impl Dialect for MySqlSourceLexical {
    fn dialect(&self) -> std::any::TypeId {
        std::any::TypeId::of::<MySqlDialect>()
    }
    fn is_identifier_start(&self, ch: char) -> bool {
        self.0.is_identifier_start(ch)
    }
    fn is_identifier_part(&self, ch: char) -> bool {
        self.0.is_identifier_part(ch)
    }
    fn is_delimited_identifier_start(&self, ch: char) -> bool {
        self.0.is_delimited_identifier_start(ch)
    }
    fn is_custom_operator_part(&self, ch: char) -> bool {
        self.0.is_custom_operator_part(ch)
    }
    fn supports_multiline_comment_hints(&self) -> bool {
        false
    }
    // Audited against every self.dialect method invoked by the pinned
    // sqlparser 0.64.0 tokenizer. Re-audit this list on dependency upgrades.
    forward_mysql_lexer_flags!(
        ignores_wildcard_escapes,
        requires_hash_comment_space,
        requires_single_line_comment_whitespace,
        supports_copy_from_stdin_data,
        supports_dollar_as_money_prefix,
        supports_dollar_placeholder,
        supports_geometric_types,
        supports_hash_comment,
        supports_literal_prefix_in_qualified_name,
        supports_national_string_literal,
        supports_nested_comments,
        supports_non_decimal_integer_literals,
        supports_numeric_literal_underscores,
        supports_numeric_prefix,
        supports_pipe_operator,
        supports_quote_delimited_string,
        supports_string_escape_constant,
        supports_string_literal_backslash_escape,
        supports_tilde_like_match_operator,
        supports_triple_quoted_string,
        supports_tuple_element_access,
        supports_unicode_string_literal,
        supports_unterminated_block_comments,
    );
}

fn dialect(id: &str) -> Result<Box<dyn Dialect>, String> {
    Ok(match id {
        "sql" => Box::new(AnsiDialect {}),
        "postgresql" => Box::new(PostgreSqlDialect {}),
        // MariaDB deliberately shares this lexical base, with a separate adapter
        // below retaining /*M! ... */ and rejecting unimplemented DELIMITER.
        "mysql" | "mariadb" => Box::new(MySqlSourceLexical(MySqlDialect {})),
        "sqlite" => Box::new(SQLiteDialect {}),
        "transactsql" => Box::new(MsSqlDialect {}),
        "plsql" => Box::new(OracleDialect {}),
        "bigquery" => Box::new(BigQueryDialect {}),
        "snowflake" => Box::new(SnowflakeDialect {}),
        "redshift" => Box::new(RedshiftSqlDialect {}),
        "spark" => Box::new(SparkSqlDialect {}),
        "duckdb" => Box::new(DuckDbDialect {}),
        "trino" => Box::new(TrinoLexical),
        _ => return Err("Unsupported SQL dialect; choose a listed dialect.".into()),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Word,
    Atom,
    Operator,
    Open(char),
    Close(char),
    Comma,
    Semicolon,
    Dot,
    Colon,
    Comment { line: bool, semantic: bool },
    Batch,
}

#[derive(Clone, Debug)]
struct Part<'a> {
    raw: &'a str,
    start: usize,
    end: usize,
    kind: Kind,
    keyword: bool,
    gap: &'a str,
}

// The lexer advances columns by Unicode scalar, not UTF-8 byte or UTF-16 unit.
// LF advances line; CR by itself advances column. A sorted boundary index keeps
// many tokens on one long Unicode line O(n log n), rather than rescanning n².
struct Locations(Vec<((u64, u64), usize)>);
impl Locations {
    fn new(source: &str) -> Self {
        let mut index = Vec::with_capacity(source.chars().count() + 1);
        let (mut line, mut column) = (1, 1);
        for (byte, ch) in source.char_indices() {
            index.push(((line, column), byte));
            if ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        index.push(((line, column), source.len()));
        Self(index)
    }
    fn byte(&self, at: Location) -> Result<usize, String> {
        self.0
            .binary_search_by_key(&(at.line, at.column), |item| item.0)
            .map(|position| self.0[position].1)
            .map_err(|_| "SQL tokenizer reported an unmappable source position.".into())
    }
}

fn fail_at(source: &str, byte: usize, message: &str) -> String {
    let prefix = &source[..byte.min(source.len())];
    let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
    let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    format!("SQL, line {line}, column {column}: {message}")
}

fn semantic_comment(raw: &str, id: &str) -> bool {
    // Keep hints conservatively in every dialect. MariaDB-specific executable
    // forms are retained even in MySQL files, never interpreted or expanded.
    raw.starts_with("/*+")
        || raw.starts_with("--+")
        || raw.starts_with("/*!")
        || (matches!(id, "mysql" | "mariadb") && raw.starts_with("/*M!"))
}

fn lex<'a>(source: &'a str, id: &str, mode: Mode) -> Result<Vec<Part<'a>>, String> {
    let selected = dialect(id)?;
    let source_locations = Locations::new(source);
    // Upstream's public API materializes the vector; the input-byte bound limits
    // this allocation, but strict streaming token/CPU budgets remain a gate.
    let tokens = Tokenizer::new(selected.as_ref(), source)
        .with_unescape(false)
        .tokenize_with_location()
        .map_err(|error| {
            format!(
                "SQL, line {}, column {}: {}",
                error.location.line, error.location.column, error.message
            )
        })?;
    if tokens.len() > MAX_TOKENS {
        return Err("SQL exceeds 100,000 tokens.".into());
    }
    let mut result: Vec<Part<'a>> = Vec::new();
    let mut covered = 0;
    let mut previous_end = 0;
    let mut nesting = Vec::new();
    for item in tokens {
        if matches!(item.token, Token::CopyData { .. }) {
            return Err(
                "COPY FROM STDIN data blocks are not supported. Format the SQL statements separately.".into(),
            );
        }
        if item.token == Token::EOF {
            continue;
        }
        let start = source_locations.byte(item.span.start)?;
        let end = source_locations.byte(item.span.end)?;
        // Actual tokenizer source uses the state AFTER consumption for span.end.
        // Reject unordered/missing spans; do not guess from Token::Display.
        if start != covered || end <= start || end > source.len() {
            return Err("SQL tokenizer spans do not cover the source in order.".into());
        }
        covered = end;
        let raw = &source[start..end];
        let kind = match &item.token {
            Token::Whitespace(Whitespace::SingleLineComment { .. }) => Kind::Comment {
                line: true,
                semantic: semantic_comment(raw, id),
            },
            Token::Whitespace(Whitespace::MultiLineComment(_)) => Kind::Comment {
                line: false,
                semantic: semantic_comment(raw, id),
            },
            Token::Whitespace(_) => continue,
            Token::Word(word) if word.quote_style.is_none() => Kind::Word,
            Token::Char(ch) => {
                return Err(fail_at(
                    source,
                    start,
                    &format!("Unsupported SQL character {ch:?}; source was kept."),
                ));
            }
            _ => match raw {
                "(" => Kind::Open('('),
                "[" => Kind::Open('['),
                ")" => Kind::Close(')'),
                "]" => Kind::Close(']'),
                "," => Kind::Comma,
                ";" => Kind::Semicolon,
                "." => Kind::Dot,
                ":" | "::" => Kind::Colon,
                "{" | "}" => {
                    return Err(fail_at(
                        source,
                        start,
                        "ODBC/template braces require a dedicated policy; source was kept.",
                    ));
                }
                _ if raw.chars().all(|c| "+-*/%=<>!~^|&?#@".contains(c)) => Kind::Operator,
                _ => Kind::Atom,
            },
        };
        match kind {
            Kind::Open(ch) => {
                nesting.push(ch);
                if nesting.len() > MAX_DEPTH {
                    return Err(fail_at(source, start, "Nesting exceeds 128 levels."));
                }
            }
            Kind::Close(ch) => {
                if nesting.pop() != Some(if ch == ')' { '(' } else { '[' }) {
                    return Err(fail_at(source, start, "Unbalanced SQL delimiter."));
                }
            }
            _ => {}
        }
        if mode == Mode::Minify
            && matches!(
                kind,
                Kind::Comment {
                    semantic: false,
                    ..
                }
            )
        {
            continue;
        }
        let gap = &source[previous_end..start];
        result.push(Part {
            raw,
            start,
            end,
            kind,
            keyword: false,
            gap,
        });
        previous_end = end;
    }
    if covered != source.len() {
        return Err("SQL tokenizer left uncovered source bytes.".into());
    }
    if !nesting.is_empty() {
        return Err("SQL has an unclosed delimiter.".into());
    }
    adapt(&mut result, source, id)?;
    for index in 0..result.len() {
        result[index].keyword = keyword_at(&result, index, id);
    }
    protect_object_identifiers(&mut result);
    mark_declaration_types(&mut result, id);
    Ok(result)
}

fn line_bounds(line_starts: &[usize], start: usize, source_len: usize) -> (usize, usize) {
    let next = line_starts.partition_point(|byte| *byte <= start);
    (
        line_starts[next.saturating_sub(1)],
        line_starts.get(next).copied().unwrap_or(source_len),
    )
}

fn adapt<'a>(parts: &mut Vec<Part<'a>>, source: &'a str, id: &str) -> Result<(), String> {
    let line_starts: Vec<_> = std::iter::once(0)
        .chain(source.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    // Consume each source part once. Repeated vector splices used to move the
    // entire remaining tail for every GO count or stage path in a long script.
    let mut adapted = Vec::with_capacity(parts.len());
    let mut input = std::mem::take(parts).into_iter().peekable();
    while let Some(mut p) = input.next() {
        if p.kind == Kind::Word
            && matches!(
                p.raw.to_ascii_uppercase().as_str(),
                "DELIMITER" | "SPOOL" | "PROMPT"
            )
        {
            return Err(fail_at(
                source,
                p.start,
                "SQL client directives are not supported; source was kept.",
            ));
        }
        if matches!(id, "transactsql" | "plsql")
            && (p.raw.eq_ignore_ascii_case("GO") || p.raw == "/")
        {
            let (a, b) = line_bounds(&line_starts, p.start, source.len());
            let line = source[a..b].trim();
            let mut words = line.split_whitespace();
            let first = words.next().unwrap_or("");
            let count = words.next();
            let is_go = id == "transactsql"
                && first.eq_ignore_ascii_case("GO")
                && count.is_none_or(|v| v.bytes().all(|c| c.is_ascii_digit()))
                && words.next().is_none();
            let is_slash = id == "plsql" && line == "/";
            if is_go || is_slash {
                while input.peek().is_some_and(|next| next.start < b) {
                    input.next();
                }
                p.raw = &source[a..b];
                p.start = a;
                p.end = b;
                p.kind = Kind::Batch;
                p.keyword = false;
            }
        }
        // Snowflake stage paths are not arithmetic. Preserve the whole original
        // contiguous span, including slashes/dots; formatting it tokenwise is unsafe.
        if id == "snowflake" && p.raw.starts_with('@') && !matches!(p.kind, Kind::Comment { .. }) {
            while input.peek().is_some_and(|next| {
                next.start == p.end
                    && !matches!(next.kind, Kind::Comma | Kind::Semicolon | Kind::Close(_))
            }) {
                if let Some(next) = input.next() {
                    p.end = next.end;
                }
            }
            p.raw = &source[p.start..p.end];
            p.kind = Kind::Atom;
            p.keyword = false;
        }
        adapted.push(p);
    }
    *parts = adapted;
    Ok(())
}

// A deliberately small original keyword policy, NOT sqlparser's union of every
// dialect's keyword table (which can rename ordinary identifiers). Comprehensive
// per-dialect reserved/contextual policies are an explicit promotion gate.
fn keyword_at(parts: &[Part<'_>], index: usize, id: &str) -> bool {
    let p = &parts[index];
    if p.kind != Kind::Word {
        return false;
    }
    if index > 0
        && (matches!(parts[index - 1].kind, Kind::Dot | Kind::Colon)
            || (parts[index - 1].raw.eq_ignore_ascii_case("AS")
                && !matches!(p.raw.to_ascii_uppercase().as_str(), "SELECT" | "WITH")))
    {
        return false;
    }
    // A qualifier is an identifier too: current.item must not become
    // CURRENT.item merely because CURRENT also occurs in window syntax.
    if parts
        .get(index + 1)
        .is_some_and(|next| next.kind == Kind::Dot)
    {
        return false;
    }
    let upper = p.raw.to_ascii_uppercase();
    let common = matches!(
        upper.as_str(),
        "SELECT"
            | "FROM"
            | "WHERE"
            | "AS"
            | "AND"
            | "OR"
            | "NOT"
            | "ON"
            | "JOIN"
            | "INNER"
            | "LEFT"
            | "RIGHT"
            | "FULL"
            | "CROSS"
            | "OUTER"
            | "GROUP"
            | "BY"
            | "ORDER"
            | "HAVING"
            | "DISTINCT"
            | "UNION"
            | "ALL"
            | "EXCEPT"
            | "INTERSECT"
            | "WITH"
            | "RECURSIVE"
            | "INSERT"
            | "INTO"
            | "VALUES"
            | "UPDATE"
            | "SET"
            | "DELETE"
            | "CREATE"
            | "ALTER"
            | "DROP"
            | "TABLE"
            | "VIEW"
            | "INDEX"
            | "EXISTS"
            | "NULL"
            | "TRUE"
            | "FALSE"
            | "CASE"
            | "WHEN"
            | "THEN"
            | "ELSE"
            | "END"
            | "BEGIN"
            | "COMMIT"
            | "ROLLBACK"
            | "IN"
            | "IS"
            | "LIKE"
            | "BETWEEN"
            | "ASC"
            | "DESC"
            | "OVER"
            | "PARTITION"
            | "ROWS"
            | "RANGE"
            | "ROW"
    );
    // These are contextual; classify only in an established clause position.
    let contextual = matches!(
        upper.as_str(),
        "LIMIT" | "OFFSET" | "FETCH" | "RETURNING" | "QUALIFY"
    ) && index > 0
        && !matches!(parts[index - 1].kind, Kind::Comma | Kind::Open(_))
        && !parts[index - 1].raw.eq_ignore_ascii_case("SELECT")
        && !parts[index - 1].raw.eq_ignore_ascii_case("FROM");
    let array_constructor = upper == "ARRAY"
        && parts.get(index + 1).is_some_and(|n| n.raw == "[")
        && matches!(id, "trino" | "postgresql" | "duckdb" | "bigquery" | "spark");
    let procedural = matches!(id, "plsql" | "transactsql" | "mysql" | "mariadb")
        && matches!(
            upper.as_str(),
            "DECLARE"
                | "IF"
                | "ELSIF"
                | "LOOP"
                | "WHILE"
                | "FOR"
                | "EXIT"
                | "RETURN"
                | "PRINT"
                | "BREAK"
                | "CONTINUE"
        );
    let current_row = upper == "CURRENT"
        && parts
            .get(index + 1)
            .is_some_and(|next| next.raw.eq_ignore_ascii_case("ROW"))
        && index > 0
        && matches!(
            parts[index - 1].raw.to_ascii_uppercase().as_str(),
            "AND" | "BETWEEN" | "ROWS" | "RANGE"
        );
    common || contextual || array_constructor || procedural || current_row
}

fn protect_object_identifiers(parts: &mut [Part<'_>]) {
    // This is a conservative lexical context, not a complete SQL name resolver.
    // Nonreserved words can name case-sensitive MySQL tables and aliases. Keep
    // their bytes even when the same word is in our cross-dialect keyword list.
    let mut expect_name = false;
    let mut after_name = false;
    let mut relation_list = false;
    let mut declaration = false;
    for part in parts {
        if matches!(part.kind, Kind::Comment { .. }) {
            continue;
        }
        let upper = part.raw.to_ascii_uppercase();
        if expect_name {
            if declaration && matches!(upper.as_str(), "IF" | "NOT" | "EXISTS" | "ONLY") {
                continue;
            }
            if matches!(part.kind, Kind::Word | Kind::Atom) {
                part.keyword = false;
                expect_name = false;
                after_name = true;
                continue;
            }
            expect_name = false;
        }
        if after_name && part.kind == Kind::Dot {
            expect_name = true;
            after_name = false;
            continue;
        }
        let boundary = matches!(
            upper.as_str(),
            "WHERE"
                | "ON"
                | "USING"
                | "GROUP"
                | "ORDER"
                | "HAVING"
                | "LIMIT"
                | "OFFSET"
                | "FETCH"
                | "RETURNING"
                | "QUALIFY"
                | "SET"
                | "VALUES"
                | "UNION"
                | "EXCEPT"
                | "INTERSECT"
                | "SELECT"
                | "WITH"
                | "DEFAULT"
        );
        let join = matches!(
            upper.as_str(),
            "JOIN" | "INNER" | "LEFT" | "RIGHT" | "FULL" | "CROSS" | "OUTER"
        );
        if after_name && part.kind == Kind::Word && !boundary && !join {
            if upper == "AS" {
                expect_name = !declaration;
            } else {
                part.keyword = false;
            }
            after_name = false;
            continue;
        }
        if part.keyword
            && matches!(
                upper.as_str(),
                "FROM" | "JOIN" | "INTO" | "UPDATE" | "TABLE" | "VIEW" | "INDEX"
            )
        {
            expect_name = true;
            after_name = false;
            declaration = matches!(upper.as_str(), "TABLE" | "VIEW" | "INDEX");
            relation_list = !declaration;
        } else if part.kind == Kind::Comma && relation_list {
            expect_name = true;
            after_name = false;
        } else if boundary
            || matches!(
                part.kind,
                Kind::Open(_) | Kind::Close(_) | Kind::Semicolon | Kind::Batch
            )
        {
            expect_name = false;
            after_name = false;
            relation_list = false;
        }
    }
}

fn mark_declaration_types(parts: &mut [Part<'_>], id: &str) {
    if !matches!(id, "plsql" | "transactsql") {
        return;
    }
    let mut active = false;
    let mut position = 0usize;
    for part in parts {
        if part.kind == Kind::Word && part.raw.eq_ignore_ascii_case("DECLARE") {
            active = true;
            position = 0;
            continue;
        }
        if part.kind == Kind::Word && part.raw.eq_ignore_ascii_case("BEGIN") {
            active = false;
        }
        if !active || matches!(part.kind, Kind::Comment { .. }) {
            continue;
        }
        if part.kind == Kind::Semicolon {
            if id == "transactsql" {
                active = false;
            }
            position = 0;
            continue;
        }
        if position == 1
            && part.kind == Kind::Word
            && matches!(
                part.raw.to_ascii_uppercase().as_str(),
                "INT"
                    | "INTEGER"
                    | "NUMBER"
                    | "NUMERIC"
                    | "DECIMAL"
                    | "VARCHAR"
                    | "VARCHAR2"
                    | "NVARCHAR"
                    | "CHAR"
                    | "NCHAR"
                    | "BOOLEAN"
                    | "DATE"
                    | "TIMESTAMP"
                    | "BIGINT"
                    | "SMALLINT"
            )
        {
            part.keyword = true;
        }
        position += 1;
    }
}

fn transformed_word(part: &Part<'_>, option: Case) -> String {
    if !part.keyword {
        return part.raw.into();
    }
    match option {
        Case::Upper => part.raw.to_ascii_uppercase(),
        Case::Lower => part.raw.to_ascii_lowercase(),
        Case::Preserve => part.raw.into(),
    }
}

fn wordlike(part: &Part<'_>) -> bool {
    matches!(part.kind, Kind::Word | Kind::Atom | Kind::Close(_))
}
fn is_literal(part: &Part<'_>) -> bool {
    part.kind == Kind::Atom
        && (part.raw.contains('\'') || part.raw.starts_with('"') || part.raw.starts_with('$'))
}

fn needs_space(left: &Part<'_>, right: &Part<'_>, dense: bool) -> bool {
    if left.raw == ":" && right.raw == ":" {
        return true; // Separate original colons must not become a cast token.
    }
    if matches!(left.kind, Kind::Batch) || matches!(right.kind, Kind::Batch) {
        return false;
    }
    if matches!(left.kind, Kind::Comment { .. }) || matches!(right.kind, Kind::Comment { .. }) {
        return true;
    }
    if matches!(
        right.kind,
        Kind::Comma | Kind::Semicolon | Kind::Close(_) | Kind::Dot | Kind::Colon
    ) || matches!(
        left.kind,
        Kind::Open(_) | Kind::Dot | Kind::Colon | Kind::Comma | Kind::Semicolon
    ) {
        return false;
    }
    if matches!(right.kind, Kind::Open(_)) {
        // Preserve original function/constructor adjacency; IN/EXISTS subqueries
        // still separate. Unknown call-like grammar is not normalized by guesses.
        return !right.gap.is_empty() && left.raw != "ARRAY";
    }
    if left.kind == Kind::Operator || right.kind == Kind::Operator {
        // Separate *independent* operator tokens. Dense must not manufacture
        // --, /*, */, ++, ->, <= etc. Existing multi-char operators stay atomic.
        if left.kind == Kind::Operator && right.kind == Kind::Operator {
            return true;
        }
        if !dense {
            // Prefix parameters and unary signs retain original adjacency.
            if right.kind == Kind::Operator && matches!(right.raw, "@" | "?" | ":") {
                return true;
            }
            if left.kind == Kind::Operator && matches!(left.raw, "@" | "?" | ":") {
                return false;
            }
            return true;
        }
        return false;
    }
    wordlike(left) && matches!(right.kind, Kind::Word | Kind::Atom)
}

struct Writer {
    text: String,
    indent: String,
    started: Instant,
}
impl Writer {
    fn push(&mut self, text: &str) -> Result<(), String> {
        if self.text.len().saturating_add(text.len()) > MAX_OUTPUT {
            return Err("SQL result exceeds 1 MiB.".into());
        }
        if self.started.elapsed() > LAYOUT_BUDGET {
            return Err("SQL layout exceeded its time budget; source was kept.".into());
        }
        self.text.push_str(text);
        Ok(())
    }
    fn space(&mut self) -> Result<(), String> {
        if !self.text.is_empty() && !self.text.ends_with(char::is_whitespace) {
            self.push(" ")?;
        }
        Ok(())
    }
    fn line(&mut self, depth: usize) -> Result<(), String> {
        // Remove layout whitespace only; this method is never called in a literal.
        while self.text.ends_with(' ') || self.text.ends_with('\t') {
            self.text.pop();
        }
        if !self.text.is_empty() && !self.text.ends_with('\n') {
            self.push("\n")?;
        }
        let indent = self.indent.repeat(depth.min(MAX_DEPTH));
        self.push(&indent)
    }
}

#[derive(Clone, Copy)]
struct Frame {
    query: bool,
    list: bool,
}

fn layout(parts: &[Part<'_>], options: &Options) -> Result<String, String> {
    layout_at_depth(parts, options, 0)
}

fn layout_at_depth(parts: &[Part<'_>], options: &Options, base: usize) -> Result<String, String> {
    let mut writer = Writer {
        text: String::new(),
        indent: if options.tabs {
            "\t".into()
        } else {
            " ".repeat(options.indent_width)
        },
        started: Instant::now(),
    };
    let mut frames = vec![Frame {
        query: false,
        list: false,
    }];
    let mut previous: Option<&Part<'_>> = None;
    let mut i = 0;
    let format = options.mode == Mode::Format;
    if format {
        writer.line(base)?;
    }
    while i < parts.len() {
        let part = &parts[i];
        let upper = if part.keyword {
            part.raw.to_ascii_uppercase()
        } else {
            String::new()
        };
        let level = frames.len() - 1;
        if part.kind == Kind::Batch {
            writer.line(0)?;
            writer.push(part.raw)?;
            if i + 1 < parts.len() && !part.raw.ends_with('\n') {
                writer.push("\n")?;
            }
            previous = None;
            i += 1;
            continue;
        }
        if let Some(left) = previous {
            if matches!(left.kind, Kind::Comment { line: true, .. }) {
                writer.line(if format && frames[level].query {
                    base + level + 1
                } else {
                    base
                })?;
            } else if is_literal(left) && is_literal(part) && part.gap.contains('\n') {
                // SQL's newline string concatenation must not become a space.
                // Preserve the exact intervening raw bytes, including CRLF.
                writer.push(part.gap)?;
            } else if needs_space(left, part, options.dense_operators) {
                writer.space()?;
            }
        }
        let multi = if part.keyword
            && matches!(upper.as_str(), "GROUP" | "ORDER")
            && parts
                .get(i + 1)
                .is_some_and(|p| p.keyword && p.raw.eq_ignore_ascii_case("BY"))
        {
            2
        } else {
            1
        };
        let clause = part.keyword
            && matches!(
                upper.as_str(),
                "SELECT"
                    | "FROM"
                    | "WHERE"
                    | "HAVING"
                    | "GROUP"
                    | "ORDER"
                    | "LIMIT"
                    | "OFFSET"
                    | "RETURNING"
                    | "QUALIFY"
                    | "WITH"
                    | "VALUES"
                    | "SET"
            );
        if format && clause {
            writer.line(base + level)?;
            writer.push(&transformed_word(part, options.keyword_case))?;
            if multi == 2 {
                writer.space()?;
                writer.push(&transformed_word(&parts[i + 1], options.keyword_case))?;
            }
            frames[level].query = true;
            frames[level].list = matches!(
                upper.as_str(),
                "SELECT" | "FROM" | "GROUP" | "ORDER" | "WITH" | "VALUES" | "SET"
            );
            writer.line(base + level + 1)?;
            previous = None;
            i += multi;
            continue;
        }
        match part.kind {
            Kind::Open(_) => {
                if base + frames.len() >= MAX_DEPTH {
                    return Err("SQL nesting exceeds 128 levels.".into());
                }
                frames.push(Frame {
                    query: false,
                    list: false,
                });
            }
            Kind::Close(_) => {
                if frames[level].query && format {
                    writer.line(base + level.saturating_sub(1))?;
                }
                frames.pop();
            }
            _ => {}
        }
        writer.push(&transformed_word(part, options.keyword_case))?;
        if format && part.kind == Kind::Comma && frames.last().is_some_and(|f| f.list) {
            writer.line(base + frames.len())?;
            previous = None;
        } else if format && part.kind == Kind::Semicolon && i + 1 < parts.len() {
            writer.line(base)?;
            frames[0] = Frame {
                query: false,
                list: false,
            };
            previous = None;
        } else {
            previous = Some(part);
        }
        i += 1;
    }
    Ok(writer.text)
}

fn verify_tokens(before: &[Part<'_>], after: &[Part<'_>], case: Case) -> Result<(), String> {
    if before.len() != after.len() {
        return Err("SQL preservation check failed: token count changed; source was kept.".into());
    }
    for (index, (a, b)) in before.iter().zip(after).enumerate() {
        if a.kind != b.kind || transformed_word(a, case) != b.raw {
            return Err(
                "SQL preservation check failed: a protected token changed; source was kept.".into(),
            );
        }
        if index > 0
            && is_literal(&before[index - 1])
            && is_literal(a)
            && a.gap.contains('\n')
            && !b.gap.contains('\n')
        {
            // Adjacent string literals separated by a newline are semantically
            // different from two literals separated only by spaces.
            return Err(
                "SQL preservation check failed: significant literal newline removed.".into(),
            );
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Block {
    Begin,
    Declare,
    If,
    Loop,
    SingleStatement,
}

fn word(part: &Part<'_>, expected: &str) -> bool {
    part.kind == Kind::Word && part.raw.eq_ignore_ascii_case(expected)
}

fn push_block(blocks: &mut Vec<Block>, block: Block) -> Result<(), String> {
    if blocks.len() >= MAX_DEPTH {
        return Err("SQL procedural nesting exceeds 128 levels.".into());
    }
    blocks.push(block);
    Ok(())
}

/// Find a header terminator outside parenthesized expressions and CASE branches.
/// Never inspect text inside protected literal/comment tokens.
fn header_end(parts: &[Part<'_>], from: usize, markers: &[&str]) -> Result<usize, String> {
    let (mut delimiters, mut cases) = (0usize, 0usize);
    for (index, part) in parts.iter().enumerate().skip(from) {
        if matches!(part.kind, Kind::Comment { .. }) {
            continue;
        }
        match part.kind {
            Kind::Open(_) => delimiters += 1,
            Kind::Close(_) => delimiters = delimiters.saturating_sub(1),
            Kind::Semicolon | Kind::Batch if delimiters == 0 && cases == 0 => break,
            _ => {}
        }
        if word(part, "CASE") {
            cases += 1;
        } else if word(part, "END") && cases > 0 {
            cases -= 1;
        } else if delimiters == 0 && cases == 0 && markers.iter().any(|key| word(part, key)) {
            return Ok(index);
        }
    }
    Err("SQL procedural header is missing its supported THEN, LOOP or statement body.".into())
}

fn inline_line(
    writer: &mut Writer,
    parts: &[Part<'_>],
    options: &Options,
    depth: usize,
) -> Result<(), String> {
    let mut inline = options.clone();
    inline.mode = Mode::Minify;
    let text = layout(parts, &inline)?;
    writer.line(depth)?;
    writer.push(&text)
}

fn ordinary_statement_end(parts: &[Part<'_>], from: usize) -> usize {
    let (mut delimiters, mut cases) = (0usize, 0usize);
    for (index, part) in parts.iter().enumerate().skip(from) {
        match part.kind {
            Kind::Open(_) => delimiters += 1,
            Kind::Close(_) => delimiters = delimiters.saturating_sub(1),
            _ => {}
        }
        if word(part, "CASE") {
            cases += 1;
            continue;
        }
        if word(part, "END") && cases > 0 {
            cases -= 1;
            continue;
        }
        if delimiters == 0 && cases == 0 {
            if part.kind == Kind::Semicolon {
                return index + 1;
            }
            if index > from
                && (part.kind == Kind::Batch
                    || ["BEGIN", "END", "ELSE", "ELSIF"]
                        .iter()
                        .any(|key| word(part, key)))
            {
                return index;
            }
        }
    }
    parts.len()
}

/// Original bounded structural layout for basic Oracle/T-SQL blocks. It shares
/// all source tokens and final preservation checking with ordinary SQL layout.
fn procedural_layout(parts: &[Part<'_>], options: &Options) -> Result<String, String> {
    let mut writer = Writer {
        text: String::new(),
        indent: if options.tabs {
            "\t".into()
        } else {
            " ".repeat(options.indent_width)
        },
        started: Instant::now(),
    };
    let mut blocks = Vec::new();
    let tsql = options.dialect == "transactsql";
    let mut i = 0;
    while i < parts.len() {
        let part = &parts[i];
        if writer.started.elapsed() > LAYOUT_BUDGET {
            return Err("SQL procedural layout exceeded its time budget.".into());
        }
        if part.kind == Kind::Batch {
            if !blocks.is_empty() {
                return Err(
                    "SQL batch terminator appears inside an unclosed procedural block.".into(),
                );
            }
            writer.line(0)?;
            writer.push(part.raw)?;
            if i + 1 < parts.len() && !part.raw.ends_with('\n') {
                writer.push("\n")?;
            }
            i += 1;
            continue;
        }
        if matches!(part.kind, Kind::Comment { .. }) {
            inline_line(&mut writer, &parts[i..i + 1], options, blocks.len())?;
            i += 1;
            continue;
        }
        if word(part, "DECLARE") && !tsql {
            inline_line(&mut writer, &parts[i..i + 1], options, blocks.len())?;
            push_block(&mut blocks, Block::Declare)?;
            i += 1;
            continue;
        }
        if word(part, "BEGIN") {
            if transaction_begin(parts, i) {
                let end = ordinary_statement_end(parts, i);
                inline_line(&mut writer, &parts[i..end], options, blocks.len())?;
                i = end;
                continue;
            }
            if blocks.last() == Some(&Block::Declare) {
                blocks.pop();
            }
            inline_line(&mut writer, &parts[i..i + 1], options, blocks.len())?;
            push_block(&mut blocks, Block::Begin)?;
            i += 1;
            continue;
        }
        if word(part, "IF") || word(part, "ELSIF") || word(part, "WHILE") || word(part, "FOR") {
            let elsif = word(part, "ELSIF");
            if elsif && blocks.last() != Some(&Block::If) {
                return Err("ELSIF has no matching IF block.".into());
            }
            if tsql {
                if elsif || word(part, "FOR") {
                    return Err("This T-SQL procedural header is not supported.".into());
                }
                let end = header_end(
                    parts,
                    i + 1,
                    &[
                        "BEGIN", "SELECT", "SET", "PRINT", "RETURN", "THROW", "EXEC", "BREAK",
                        "CONTINUE",
                    ],
                )?;
                inline_line(&mut writer, &parts[i..end], options, blocks.len())?;
                if !word(&parts[end], "BEGIN") {
                    push_block(&mut blocks, Block::SingleStatement)?;
                }
                i = end;
                continue;
            }
            let looping = word(part, "WHILE") || word(part, "FOR");
            let end = header_end(parts, i + 1, &[if looping { "LOOP" } else { "THEN" }])?;
            let depth = blocks.len().saturating_sub(usize::from(elsif));
            inline_line(&mut writer, &parts[i..end + 1], options, depth)?;
            if !elsif {
                push_block(&mut blocks, if looping { Block::Loop } else { Block::If })?;
            }
            i = end + 1;
            continue;
        }
        if word(part, "ELSE") {
            let depth = if tsql {
                blocks.len()
            } else {
                if blocks.last() != Some(&Block::If) {
                    return Err("ELSE has no matching IF block.".into());
                }
                blocks.len() - 1
            };
            inline_line(&mut writer, &parts[i..i + 1], options, depth)?;
            i += 1;
            if tsql
                && parts
                    .get(i)
                    .is_some_and(|p| !word(p, "BEGIN") && !word(p, "IF"))
            {
                push_block(&mut blocks, Block::SingleStatement)?;
            }
            continue;
        }
        if word(part, "LOOP") {
            inline_line(&mut writer, &parts[i..i + 1], options, blocks.len())?;
            push_block(&mut blocks, Block::Loop)?;
            i += 1;
            continue;
        }
        if word(part, "END") {
            let next = parts.get(i + 1);
            let ending = if next.is_some_and(|p| word(p, "IF")) {
                Block::If
            } else if next.is_some_and(|p| word(p, "LOOP")) {
                Block::Loop
            } else {
                Block::Begin
            };
            if blocks.pop() != Some(ending) {
                return Err("END does not match the active procedural block.".into());
            }
            let mut end = i + 1 + usize::from(ending != Block::Begin);
            if parts.get(end).is_some_and(|p| p.kind == Kind::Semicolon) {
                end += 1;
            }
            inline_line(&mut writer, &parts[i..end], options, blocks.len())?;
            i = end;
            continue;
        }
        if word(part, "EXCEPTION") {
            return Err(
                "Exception-handler layout needs an explicit branch policy; source was kept.".into(),
            );
        }
        let end = ordinary_statement_end(parts, i);
        if end <= i {
            return Err("Cannot advance through this procedural statement.".into());
        }
        if word(part, "SELECT")
            || word(part, "WITH")
            || word(part, "UPDATE")
            || word(part, "INSERT")
            || word(part, "DELETE")
        {
            let text = layout_at_depth(&parts[i..end], options, blocks.len())?;
            writer.line(0)?;
            writer.push(&text)?;
        } else {
            inline_line(&mut writer, &parts[i..end], options, blocks.len())?;
        }
        if blocks.last() == Some(&Block::SingleStatement) {
            blocks.pop();
        }
        i = end;
    }
    if !blocks.is_empty() {
        return Err("SQL procedural block is missing its closing END.".into());
    }
    Ok(writer.text)
}

fn transaction_begin(parts: &[Part<'_>], index: usize) -> bool {
    if !word(&parts[index], "BEGIN") {
        return false;
    }
    let next = parts[index + 1..]
        .iter()
        .find(|part| !matches!(part.kind, Kind::Comment { .. }));
    next.is_none_or(|part| {
        part.kind == Kind::Semicolon
            || matches!(
                part.raw.to_ascii_uppercase().as_str(),
                "TRAN"
                    | "TRANSACTION"
                    | "WORK"
                    | "DEFERRED"
                    | "IMMEDIATE"
                    | "EXCLUSIVE"
                    | "ISOLATION"
                    | "READ"
                    | "DEFERRABLE"
                    | "NOT"
            )
    })
}

pub fn format_sql(input: &str, options: &Options) -> Result<Formatted, String> {
    options.validate()?;
    if input.len() > MAX_INPUT {
        return Err("SQL source must fit within 256 KiB of UTF-8 text.".into());
    }
    let (bom, source) = input
        .strip_prefix('\u{feff}')
        .map_or(("", input), |s| ("\u{feff}", s));
    let parts = lex(source, &options.dialect, options.mode)?;
    let procedural = parts.iter().enumerate().any(|(index, p)| {
        p.keyword
            && ((p.raw.eq_ignore_ascii_case("BEGIN") && !transaction_begin(&parts, index))
                || p.raw.eq_ignore_ascii_case("DECLARE")
                || (index == 0
                    && matches!(
                        p.raw.to_ascii_uppercase().as_str(),
                        "IF" | "LOOP" | "WHILE" | "FOR"
                    )))
    });
    let body = if procedural && options.mode == Mode::Format {
        procedural_layout(&parts, options)?
    } else {
        layout(&parts, options)?
    };
    let check = lex(&body, &options.dialect, options.mode)?;
    verify_tokens(&parts, &check, options.keyword_case)?;
    if bom.len() + body.len() > MAX_OUTPUT {
        return Err("SQL result exceeds 1 MiB.".into());
    }
    let mut notes = vec![
        "Strings, quoted identifiers and executable comments keep their original text.".into(),
    ];
    if options.mode == Mode::Minify && body.contains('\n') {
        notes.push(
            "Required batch boundaries and semantic comments keep this result multiline.".into(),
        );
    }
    Ok(Formatted {
        text: format!("{bom}{body}"),
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn options(id: &str) -> Options {
        Options {
            dialect: id.into(),
            mode: Mode::Minify,
            keyword_case: Case::Upper,
            indent_width: 2,
            tabs: false,
            dense_operators: true,
        }
    }

    #[test]
    fn original_source_offsets_keep_unicode_and_crlf_literals() {
        let source = "select '界\r\n café' as note;";
        let result = format_sql(source, &options("sql")).unwrap();
        assert_eq!(result.text, "SELECT '界\r\n café' AS note;");
    }
    #[test]
    fn dense_does_not_create_a_comment() {
        assert_eq!(
            format_sql("select 1 - -2;", &options("sql")).unwrap().text,
            "SELECT 1- -2;"
        );
    }
    #[test]
    fn mariadb_executable_comment_is_not_ordinary_whitespace() {
        let source = "select 1; /*M!100100 SET @x=2 */";
        assert!(
            format_sql(source, &options("mariadb"))
                .unwrap()
                .text
                .contains("/*M!100100 SET @x=2 */")
        );
    }
    #[test]
    fn mysql_executable_comments_keep_wrappers_and_adjacent_tokens() {
        for dialect in ["mysql", "mariadb"] {
            for mode in [Mode::Format, Mode::Minify] {
                let mut setup = options(dialect);
                setup.mode = mode;
                for source in ["/*!40101 SET @x=1 */", "/*! */", "/*M!100100 SET @x=2 */"] {
                    let result = format_sql(source, &setup).unwrap();
                    assert_eq!(result.text, source);
                }
                assert!(format_sql("/*!40101 SET @x=1", &setup).is_err());
            }
            let setup = options(dialect);
            assert_eq!(
                format_sql("select /*!40101 SQL_NO_CACHE */ 1;", &setup)
                    .unwrap()
                    .text,
                "SELECT /*!40101 SQL_NO_CACHE */ 1;"
            );
            assert_eq!(
                format_sql("select '/*! text */';", &setup).unwrap().text,
                "SELECT '/*! text */';"
            );
        }
    }
    #[test]
    fn trino_array_and_quoted_identifier_keep_source_bytes() {
        assert_eq!(
            format_sql("select ARRAY[1,2], \"a\"\"b\";", &options("trino"))
                .unwrap()
                .text,
            "SELECT ARRAY[1,2],\"a\"\"b\";"
        );
    }
    #[test]
    fn batch_go_remains_on_its_own_line() {
        assert_eq!(
            format_sql("select 1;\r\nGO\r\nselect 2;", &options("transactsql"))
                .unwrap()
                .text,
            "SELECT 1;\nGO\r\nSELECT 2;"
        );
    }
    #[test]
    fn procedural_format_changes_layout_and_keeps_client_terminator() {
        let source = "begin null; end;\n/\n";
        let mut setup = options("plsql");
        setup.mode = Mode::Format;
        let result = format_sql(source, &setup).unwrap();
        assert_eq!(result.text, "BEGIN\n  NULL;\nEND;\n/\n");
    }
    #[test]
    fn procedural_loop_header_and_protected_strings_are_not_reinterpreted() {
        let source = "begin while n < 2 loop log('end if; -- not code'); end loop; end;\n/\n";
        let mut setup = options("plsql");
        setup.mode = Mode::Format;
        setup.dense_operators = false;
        let result = format_sql(source, &setup).unwrap();
        assert_eq!(
            result.text,
            "BEGIN\n  WHILE n < 2 LOOP\n    log('end if; -- not code');\n  END LOOP;\nEND;\n/\n"
        );
    }
    #[test]
    fn procedural_stack_rejects_excessive_and_mismatched_blocks() {
        let mut setup = options("plsql");
        setup.mode = Mode::Format;
        let source = format!(
            "{}null;{}",
            "begin ".repeat(MAX_DEPTH + 1),
            "end;".repeat(MAX_DEPTH + 1)
        );
        assert!(format_sql(&source, &setup).unwrap_err().contains("128"));
        assert!(format_sql("begin end if;", &setup).is_err());
        assert!(format_sql("begin null;", &setup).is_err());
    }
    #[test]
    fn no_unchecked_silent_dialect_fallback() {
        assert!(format_sql("select 1", &options("unknown")).is_err());
        assert!(format_sql("select 'broken", &options("sql")).is_err());
    }

    #[test]
    fn unknown_sql_option_is_rejected_instead_of_silently_ignored() {
        let parameters = BTreeMap::from([
            ("mode".into(), "Minify".into()),
            ("strip_hints".into(), "true".into()),
        ]);
        for route in ["sql-formatter", "sql-minifier"] {
            let error = Options::for_route(route, &parameters).unwrap_err();
            assert_eq!(error, "Unknown SQL option; source was kept.");
        }
    }

    #[test]
    fn mysql_nonreserved_table_names_and_aliases_keep_exact_case() {
        let mut setup = options("mysql");
        setup.dense_operators = false;
        for (source, expected) in [
            ("select * from current;", "SELECT * FROM current;"),
            ("select * from view current;", "SELECT * FROM view current;"),
            (
                "select * from view as current;",
                "SELECT * FROM view AS current;",
            ),
            (
                "select current.item from current.view;",
                "SELECT current.item FROM current.view;",
            ),
            ("select * from view,current;", "SELECT * FROM view,current;"),
            (
                "insert into current select item from view;",
                "INSERT INTO current SELECT item FROM view;",
            ),
            (
                "create view current as select item from view;",
                "CREATE VIEW current AS SELECT item FROM view;",
            ),
            (
                "create table if not exists current (id INT);",
                "CREATE TABLE IF NOT EXISTS current (id INT);",
            ),
        ] {
            assert_eq!(format_sql(source, &setup).unwrap().text, expected);
        }
        setup.keyword_case = Case::Lower;
        assert_eq!(
            format_sql("SELECT * FROM Current AS View;", &setup)
                .unwrap()
                .text,
            "select * from Current as View;"
        );
    }

    #[test]
    fn format_keeps_qualified_identifiers_but_formats_real_window_keywords() {
        let mut setup = options("mysql");
        setup.mode = Mode::Format;
        setup.dense_operators = false;
        assert_eq!(
            format_sql("select current.item from current.view;", &setup)
                .unwrap()
                .text,
            "SELECT\n  current.item\nFROM\n  current.view;"
        );
        setup.mode = Mode::Minify;
        assert_eq!(
            format_sql(
                "select sum(n) over (rows between unbounded preceding and current row) from items;",
                &setup
            )
            .unwrap()
            .text,
            "SELECT sum(n) OVER (ROWS BETWEEN unbounded preceding AND CURRENT ROW) FROM items;"
        );
    }

    #[test]
    fn ordinary_transactions_do_not_require_procedural_end_blocks() {
        for dialect in ["sql", "postgresql", "sqlite", "mysql", "transactsql"] {
            let mut setup = options(dialect);
            setup.mode = Mode::Format;
            assert_eq!(
                format_sql("begin; select 1; commit;", &setup).unwrap().text,
                "BEGIN;\nSELECT\n  1;\nCOMMIT;"
            );
            assert_eq!(format_sql("begin", &setup).unwrap().text, "BEGIN");
        }
        for (dialect, start) in [
            ("postgresql", "BEGIN WORK"),
            ("sqlite", "BEGIN IMMEDIATE TRANSACTION"),
            ("transactsql", "BEGIN TRANSACTION"),
        ] {
            let mut setup = options(dialect);
            setup.mode = Mode::Format;
            let source = format!("{start}; select 1; rollback;");
            let expected = format!("{start};\nSELECT\n  1;\nROLLBACK;");
            assert_eq!(format_sql(&source, &setup).unwrap().text, expected);
        }
    }

    #[test]
    fn repeated_counted_go_batches_preserve_every_line_with_bounded_processing() {
        let source = "GO 1\n".repeat(20_000);
        assert!(source.len() <= MAX_INPUT);
        let started = Instant::now();
        let output = format_sql(&source, &options("transactsql")).unwrap();
        assert_eq!(output.text, source);
        // Broad regression bound, not a throughput benchmark. The adapter uses
        // one consuming pass; it must not repeatedly relocate the remaining tail.
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}
