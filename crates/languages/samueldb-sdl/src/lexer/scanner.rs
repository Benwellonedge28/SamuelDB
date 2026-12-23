//! Borrowed SDL lexical scanning; traversal precharged by parser.
use samueldb_language_api::{Diagnostic, Source, SourceRange};
#[cfg_attr(feature = "sdl-proc0-syntax", allow(dead_code))] // Existing common lexical enum; PROC0 constructs only its subset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    From,
    Select,
    Where,
    Order,
    By,
    Asc,
    Limit,
    And,
    Or,
    Not,
    Is,
    True,
    False,
    Null,
    Int,
    Dec,
    Rat,
    Identifier(bool),
    Parameter,
    String,
    Unsigned,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Comma,
    Open,
    Close,
    Semi,
    Star,
    Eof,
    #[cfg(any(
        feature = "sdl-proc0-syntax",
        feature = "sdl-media1-syntax",
        feature = "sdl-mediaq1-syntax",
        feature = "sdl-tensor1-syntax",
        feature = "sdl-v1-syntax",
        feature = "sdl-sp1-syntax",
        feature = "sdl-t1-syntax",
        feature = "sdl-stream1-syntax",
        feature = "sdl-ts1-syntax",
        feature = "sdl-g1-syntax",
        feature = "sdl-d1-syntax",
        feature = "sdl-pol1-syntax",
        feature = "sdl-w1-syntax"
    ))]
    ProfileKeyword,
    #[cfg(any(
        feature = "sdl-media1-syntax",
        feature = "sdl-ts1-syntax",
        feature = "sdl-g1-syntax",
        feature = "sdl-d1-syntax",
        feature = "sdl-pol1-syntax",
        feature = "sdl-w1-syntax",
        feature = "sdl-tensor1-syntax"
    ))]
    BracketOpen,
    #[cfg(any(feature = "sdl-tensor1-syntax", feature = "sdl-d1-syntax"))]
    BracketClose,
    #[cfg(any(
        feature = "sdl-proc0-syntax",
        feature = "sdl-tensor1-syntax",
        feature = "sdl-g1-syntax"
    ))]
    Colon,
    #[cfg(any(
        feature = "sdl-proc0-syntax",
        feature = "sdl-g1-syntax",
        feature = "sdl-pol1-syntax"
    ))]
    Dot,
    #[cfg(feature = "sdl-g1-syntax")]
    EdgeOpen,
    #[cfg(feature = "sdl-g1-syntax")]
    EdgeClose,
    #[cfg(any(
        feature = "sdl-proc0-syntax",
        feature = "sdl-pol1-syntax",
        feature = "sdl-w1-syntax"
    ))]
    BraceOpen,
    #[cfg(any(
        feature = "sdl-proc0-syntax",
        feature = "sdl-pol1-syntax",
        feature = "sdl-w1-syntax"
    ))]
    BraceClose,
    #[cfg(feature = "sdl-w1-syntax")]
    Plus,
    #[cfg(feature = "sdl-w1-syntax")]
    Minus,
}
#[derive(Clone, Copy)]
pub(crate) struct Token<'s> {
    pub kind: Kind,
    pub span: SourceRange<'s>,
}
pub(crate) struct Lexer<'s> {
    source: Source<'s>,
    cursor: usize,
}
impl<'s> Lexer<'s> {
    pub fn new(source: Source<'s>) -> Self {
        Self { source, cursor: 0 }
    }
    fn current(&self) -> Option<u8> {
        self.source.text().as_bytes().get(self.cursor).copied()
    }
    fn take(&mut self, b: u8) -> bool {
        if self.current() == Some(b) {
            self.cursor += 1;
            true
        } else {
            false
        }
    }
    fn span(&self, start: usize) -> SourceRange<'s> {
        self.source
            .range(start, self.cursor)
            .expect("scanner emits checked boundaries")
    }
    fn error(&self, start: usize) -> Diagnostic<'s> {
        Diagnostic::syntax(self.span(start))
    }
    fn quoted(&mut self, start: usize, delimiter: u8) -> Result<Kind, Diagnostic<'s>> {
        let mut nonempty = false;
        while let Some(b) = self.current() {
            self.cursor += 1;
            if delimiter == b'`' && b == 0 {
                return Err(self.error(start));
            }
            if b == delimiter {
                if self.take(delimiter) {
                    nonempty = true;
                    continue;
                }
                return if delimiter == b'`' {
                    if nonempty {
                        Ok(Kind::Identifier(true))
                    } else {
                        Err(self.error(start))
                    }
                } else {
                    Ok(Kind::String)
                };
            }
            nonempty = true;
        }
        Err(self.error(start))
    }
    pub fn next(&mut self) -> Result<Token<'s>, Diagnostic<'s>> {
        while self
            .current()
            .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.cursor += 1
        }
        let start = self.cursor;
        let Some(b) = self.current() else {
            return Ok(Token {
                kind: Kind::Eof,
                span: self.span(start),
            });
        };
        if !b.is_ascii() {
            self.cursor += self.source.text()[start..]
                .chars()
                .next()
                .expect("nonempty")
                .len_utf8();
            return Err(self.error(start));
        }
        self.cursor += 1;
        let kind = match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => {
                while self
                    .current()
                    .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
                {
                    self.cursor += 1
                }
                keyword(&self.source.text().as_bytes()[start..self.cursor])
            }
            b'$' => {
                if !self
                    .current()
                    .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
                {
                    return Err(self.error(start));
                }
                while self
                    .current()
                    .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
                {
                    self.cursor += 1
                }
                Kind::Parameter
            }
            b'0'..=b'9' => {
                while self.current().is_some_and(|b| b.is_ascii_digit()) {
                    self.cursor += 1
                }
                Kind::Unsigned
            }
            b'`' | b'"' => self.quoted(start, b)?,
            b'=' => Kind::Eq,
            b'!' => {
                if self.take(b'=') {
                    Kind::Ne
                } else {
                    return Err(self.error(start));
                }
            }
            b'<' => {
                if self.take(b'=') {
                    Kind::Le
                } else if self.take(b'>') {
                    return Err(Diagnostic::unsupported(self.span(start)));
                } else {
                    Kind::Lt
                }
            }
            b'>' => {
                if self.take(b'=') {
                    Kind::Ge
                } else {
                    Kind::Gt
                }
            }
            b',' => Kind::Comma,
            b'(' => Kind::Open,
            b')' => Kind::Close,
            b';' => Kind::Semi,
            b'*' => Kind::Star,
            #[cfg(any(
                feature = "sdl-media1-syntax",
                feature = "sdl-ts1-syntax",
                feature = "sdl-g1-syntax",
                feature = "sdl-d1-syntax",
                feature = "sdl-pol1-syntax",
                feature = "sdl-w1-syntax",
                feature = "sdl-tensor1-syntax"
            ))]
            b'[' => Kind::BracketOpen,
            #[cfg(feature = "sdl-g1-syntax")]
            b']' if self.take(b'-') && self.take(b'>') => Kind::EdgeClose,
            #[cfg(any(feature = "sdl-tensor1-syntax", feature = "sdl-d1-syntax"))]
            b']' => Kind::BracketClose,
            #[cfg(any(
                feature = "sdl-proc0-syntax",
                feature = "sdl-tensor1-syntax",
                feature = "sdl-g1-syntax"
            ))]
            b':' => Kind::Colon,
            #[cfg(any(
                feature = "sdl-proc0-syntax",
                feature = "sdl-g1-syntax",
                feature = "sdl-pol1-syntax"
            ))]
            b'.' => Kind::Dot,
            #[cfg(feature = "sdl-g1-syntax")]
            b'-' if self.take(b'[') => Kind::EdgeOpen,
            #[cfg(any(
                feature = "sdl-proc0-syntax",
                feature = "sdl-pol1-syntax",
                feature = "sdl-w1-syntax"
            ))]
            b'{' => Kind::BraceOpen,
            #[cfg(any(
                feature = "sdl-proc0-syntax",
                feature = "sdl-pol1-syntax",
                feature = "sdl-w1-syntax"
            ))]
            b'}' => Kind::BraceClose,
            #[cfg(feature = "sdl-w1-syntax")]
            b'+' => Kind::Plus,
            #[cfg(feature = "sdl-w1-syntax")]
            b'-' => Kind::Minus,
            _ => return Err(self.error(start)),
        };
        Ok(Token {
            kind,
            span: self.span(start),
        })
    }
}
#[cfg(not(feature = "sdl-proc0-syntax"))]
fn keyword(word: &[u8]) -> Kind {
    #[cfg(feature = "sdl-w1-syntax")]
    if [
        "CREATE",
        "COLLECTION",
        "AS",
        "RELATION",
        "PRIMARY",
        "KEY",
        "INTEGER",
        "DECIMAL",
        "RATIONAL",
        "TEXT",
        "BYTES",
        "BOOLEAN",
        "TRANSACTION",
        "INSERT",
        "INTO",
        "VALUES",
        "UPDATE",
        "SET",
        "DELETE",
    ]
    .iter()
    .any(|x| word.eq_ignore_ascii_case(x.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-pol1-syntax")]
    if [
        "POLICY",
        "ON",
        "ALLOW",
        "DENY",
        "TO",
        "ROLE",
        "PRINCIPAL",
        "WHEN",
        "DISCOVER",
        "ROW_READ",
        "FIELD_PROJECT",
        "FIELD_FILTER",
        "INSERT_NEW",
        "UPDATE_OLD",
        "UPDATE_NEW",
        "DELETE_OLD",
        "EXISTS",
        "IS_NULL",
        "SUBJECT",
        "RESOURCE",
        "REQUEST",
        "OLD",
        "NEW",
    ]
    .iter()
    .any(|x| word.eq_ignore_ascii_case(x.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-d1-syntax")]
    if ["DOCUMENT", "AS", "MISSING"]
        .iter()
        .any(|x| word.eq_ignore_ascii_case(x.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-g1-syntax")]
    if ["IN", "GRAPH", "MATCH", "RETURN", "MISSING"]
        .iter()
        .any(|x| word.eq_ignore_ascii_case(x.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    for (s, k) in [
        (&b"FROM"[..], Kind::From),
        (b"SELECT", Kind::Select),
        (b"WHERE", Kind::Where),
        (b"ORDER", Kind::Order),
        (b"BY", Kind::By),
        (b"ASC", Kind::Asc),
        (b"LIMIT", Kind::Limit),
        (b"AND", Kind::And),
        (b"OR", Kind::Or),
        (b"NOT", Kind::Not),
        (b"IS", Kind::Is),
        (b"TRUE", Kind::True),
        (b"FALSE", Kind::False),
        (b"NULL", Kind::Null),
        (b"INT", Kind::Int),
        (b"DEC", Kind::Dec),
        (b"RAT", Kind::Rat),
    ] {
        if word.eq_ignore_ascii_case(s) {
            return k;
        }
    }
    #[cfg(feature = "sdl-media1-syntax")]
    if [
        "READ",
        "MEDIA",
        "AT",
        "REVISION",
        "RETURN",
        "METADATA",
        "BYTES",
        "RANGE",
        "ANNOTATIONS",
        "KIND",
    ]
    .iter()
    .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-mediaq1-syntax")]
    if [
        "SEARCH",
        "MEDIA",
        "TEXT",
        "MATCH",
        "VECTOR",
        "NEAREST",
        "TO",
        "TOP",
        "RETURN",
        "REVISIONS",
    ]
    .iter()
    .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-tensor1-syntax")]
    if [
        "TENSOR", "SLICE", "RETURN", "VALUES", "REDUCE", "COUNT", "SUM", "MIN", "MAX",
    ]
    .iter()
    .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-v1-syntax")]
    if [
        "SEARCH",
        "NEAREST",
        "ON",
        "TO",
        "USING",
        "L2_SQUARED",
        "TOP",
        "RETURN",
        "WITH",
        "DISTANCE",
    ]
    .iter()
    .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-sp1-syntax")]
    if ["SPATIAL", "INTERSECTS", "CONTAINED_CLOSED"]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-t1-syntax")]
    if ["AS", "OF", "BASE", "COMMIT", "TERMINAL"]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-stream1-syntax")]
    if ["SUBSCRIBE", "EMIT", "CHANGES", "PROJECT", "NOW", "AFTER"]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    #[cfg(feature = "sdl-ts1-syntax")]
    if [
        "SERIES",
        "TIME",
        "RANGE",
        "BUCKET",
        "EVERY",
        "ORIGIN",
        "COUNT_ROWS",
        "COUNT_VALUES",
        "SUM",
        "MIN",
        "MAX",
        "INCLUDE",
        "EMPTY",
    ]
    .iter()
    .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    Kind::Identifier(false)
}

#[cfg(feature = "sdl-proc0-syntax")]
fn keyword(word: &[u8]) -> Kind {
    if word.eq_ignore_ascii_case(b"TRUE") {
        return Kind::True;
    }
    if word.eq_ignore_ascii_case(b"FALSE") {
        return Kind::False;
    }
    if ["PROCEDURE", "RETURNS", "PURE", "RETURN", "BOOLEAN"]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w.as_bytes()))
    {
        return Kind::ProfileKeyword;
    }
    Kind::Identifier(false)
}
