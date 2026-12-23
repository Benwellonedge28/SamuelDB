//! Complete selected SQL0 or SQL-J1 lexical recognition over already admitted UTF-8 bytes.
use super::{Span, SqlError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    Select,
    From,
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
    Identifier(bool),
    Parameter,
    Integer,
    Decimal,
    Text,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Star,
    Comma,
    Open,
    Close,
    Semi,
    Dot,
    #[cfg(feature = "sqlj1-local")]
    As,
    #[cfg(feature = "sqlj1-local")]
    Inner,
    #[cfg(feature = "sqlj1-local")]
    Left,
    #[cfg(feature = "sqlj1-local")]
    Join,
    #[cfg(feature = "sqlj1-local")]
    On,
    Eof,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Token {
    pub(super) kind: Kind,
    pub(super) span: Span,
}
pub(super) struct Lexer<'a> {
    source: &'a str,
    cursor: usize,
    #[cfg(feature = "sqlj1-local")]
    join: bool,
}

impl<'a> Lexer<'a> {
    pub(super) fn new(source: &'a str) -> Self {
        Self {
            source,
            cursor: 0,
            #[cfg(feature = "sqlj1-local")]
            join: false,
        }
    }
    #[cfg(feature = "sqlj1-local")]
    pub(super) fn new_join(source: &'a str) -> Self {
        Self {
            source,
            cursor: 0,
            join: true,
        }
    }
    fn bytes(&self) -> &'a [u8] {
        self.source.as_bytes()
    }
    fn current(&self) -> Option<u8> {
        self.bytes().get(self.cursor).copied()
    }
    fn take(&mut self, byte: u8) -> bool {
        if self.current() == Some(byte) {
            self.cursor += 1;
            true
        } else {
            false
        }
    }
    fn syntax(&self, start: usize) -> SqlError {
        // Cursor can be within a multibyte codepoint only while scanning a
        // quoted value; every emitted error coordinate is a UTF-8 boundary.
        let mut end = self.cursor.max(start);
        while !self.source.is_char_boundary(end) {
            end += 1;
        }
        SqlError::Syntax(Span { start, end })
    }
    fn unexpected(&mut self, start: usize) -> SqlError {
        // current is a codepoint start outside quoted data.
        if let Some(ch) = self.source[self.cursor..].chars().next() {
            self.cursor += ch.len_utf8();
        }
        self.syntax(start)
    }
    fn quoted(&mut self, start: usize, delimiter: u8) -> Result<Kind, SqlError> {
        let mut nonempty = false;
        while let Some(byte) = self.current() {
            self.cursor += 1;
            if byte == 0 {
                return Err(self.syntax(start));
            }
            if byte == delimiter {
                if self.take(delimiter) {
                    nonempty = true;
                } else {
                    if delimiter == b'"' && !nonempty {
                        return Err(self.syntax(start));
                    }
                    return Ok(if delimiter == b'"' {
                        Kind::Identifier(true)
                    } else {
                        Kind::Text
                    });
                }
            } else {
                nonempty = true;
            }
        }
        Err(self.syntax(start))
    }
    fn number(&mut self, start: usize) -> Result<Kind, SqlError> {
        // The first byte was already consumed, including optional adjacent '-'.
        if self.bytes()[start] == b'-' && !self.current().is_some_and(|b| b.is_ascii_digit()) {
            return Err(self.syntax(start));
        }
        while self.current().is_some_and(|b| b.is_ascii_digit()) {
            self.cursor += 1;
        }
        if self.take(b'.') {
            if !self.current().is_some_and(|b| b.is_ascii_digit()) {
                return Err(self.syntax(start));
            }
            while self.current().is_some_and(|b| b.is_ascii_digit()) {
                self.cursor += 1;
            }
            Ok(Kind::Decimal)
        } else {
            Ok(Kind::Integer)
        }
    }
    fn parameter(&mut self, start: usize) -> Result<Kind, SqlError> {
        if !self.current().is_some_and(|b| matches!(b, b'1'..=b'9')) {
            if self.current() == Some(b'0') {
                self.cursor += 1;
            }
            return Err(self.syntax(start));
        }
        while self.current().is_some_and(|b| b.is_ascii_digit()) {
            self.cursor += 1;
        }
        Ok(Kind::Parameter)
    }
    pub(super) fn next(&mut self) -> Result<Token, SqlError> {
        while self
            .current()
            .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.cursor += 1;
        }
        let start = self.cursor;
        let Some(first) = self.current() else {
            return Ok(Token {
                kind: Kind::Eof,
                span: Span { start, end: start },
            });
        };
        // Unknown bytes must be refused with the whole first codepoint span.
        if !first.is_ascii() {
            return Err(self.unexpected(start));
        }
        self.cursor += 1;
        let kind = match first {
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => {
                while self
                    .current()
                    .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
                {
                    self.cursor += 1;
                }
                let word = &self.bytes()[start..self.cursor];
                #[cfg(feature = "sqlj1-local")]
                if self.join {
                    join_keyword(word)
                } else {
                    keyword(word)
                }
                #[cfg(not(feature = "sqlj1-local"))]
                keyword(word)
            }
            b'0'..=b'9' | b'-' => self.number(start)?,
            b'$' => self.parameter(start)?,
            b'"' | b'\'' => self.quoted(start, first)?,
            b'=' => Kind::Eq,
            b'<' => {
                if self.take(b'=') {
                    Kind::Le
                } else if self.take(b'>') {
                    Kind::Ne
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
            b'*' => Kind::Star,
            b',' => Kind::Comma,
            b'(' => Kind::Open,
            b')' => Kind::Close,
            b';' => Kind::Semi,
            b'.' => Kind::Dot,
            _ => return Err(self.syntax(start)),
        };
        Ok(Token {
            kind,
            span: Span {
                start,
                end: self.cursor,
            },
        })
    }
}

fn keyword(word: &[u8]) -> Kind {
    // No normalization or allocation; token retains original spelling.
    for (spelling, kind) in [
        (&b"SELECT"[..], Kind::Select),
        (b"FROM", Kind::From),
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
    ] {
        if word.eq_ignore_ascii_case(spelling) {
            return kind;
        }
    }
    Kind::Identifier(false)
}

#[cfg(feature = "sqlj1-local")]
fn join_keyword(word: &[u8]) -> Kind {
    for (spelling, kind) in [
        (&b"AS"[..], Kind::As),
        (b"INNER", Kind::Inner),
        (b"LEFT", Kind::Left),
        (b"JOIN", Kind::Join),
        (b"ON", Kind::On),
    ] {
        if word.eq_ignore_ascii_case(spelling) {
            return kind;
        }
    }
    keyword(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "sqlj1-local")]
    #[test]
    fn sqlj1_lexes_role_table_qualifier_dots_and_decimal_exactly() {
        let source = r#"AS inner LEFT JOIN on l."é.β", r.k 0.300"#;
        let mut lex = Lexer::new_join(source);
        for (kind, raw) in [
            (Kind::As, "AS"),
            (Kind::Inner, "inner"),
            (Kind::Left, "LEFT"),
            (Kind::Join, "JOIN"),
            (Kind::On, "on"),
            (Kind::Identifier(false), "l"),
            (Kind::Dot, "."),
            (Kind::Identifier(true), r#""é.β""#),
            (Kind::Comma, ","),
            (Kind::Identifier(false), "r"),
            (Kind::Dot, "."),
            (Kind::Identifier(false), "k"),
            (Kind::Decimal, "0.300"),
        ] {
            let token = lex.next().unwrap();
            assert_eq!(token.kind, kind);
            assert_eq!(token.span.raw(source), Some(raw));
        }
        assert_eq!(lex.next().unwrap().kind, Kind::Eof);
        let mut old = Lexer::new("INNER LEFT AS JOIN ON");
        for _ in 0..5 {
            assert_eq!(old.next().unwrap().kind, Kind::Identifier(false));
        }
        let mut invalid = Lexer::new_join("l.\"bad");
        assert_eq!(invalid.next().unwrap().kind, Kind::Identifier(false));
        assert_eq!(invalid.next().unwrap().kind, Kind::Dot);
        assert!(matches!(invalid.next(), Err(SqlError::Syntax(_))));
    }
    #[test]
    fn sql0_lexer_exact_utf8_and_longest_comparisons() {
        let mut lexer = Lexer::new(" \"é\"	<= <> >= > < = \"a\"\"b\" 'c''d' -000.02 $12");
        for (kind, raw) in [
            (Kind::Identifier(true), "\"é\""),
            (Kind::Le, "<="),
            (Kind::Ne, "<>"),
            (Kind::Ge, ">="),
            (Kind::Gt, ">"),
            (Kind::Lt, "<"),
            (Kind::Eq, "="),
            (Kind::Identifier(true), "\"a\"\"b\""),
            (Kind::Text, "'c''d'"),
            (Kind::Decimal, "-000.02"),
            (Kind::Parameter, "$12"),
        ] {
            let t = lexer.next().unwrap();
            assert_eq!(t.kind, kind);
            assert_eq!(t.span.raw(lexer.source), Some(raw));
        }
        assert_eq!(
            lexer.next().unwrap().span,
            Span {
                start: lexer.source.len(),
                end: lexer.source.len()
            }
        );
    }
    #[test]
    fn sql0_lexer_refuses_bad_tokens() {
        for source in [
            "\"", "\"\"", "'\0'", "'abc", "-", "1.", "$0", "$01", "$", "+2", "é", "\u{a0}", "/",
        ] {
            let err = Lexer::new(source).next().unwrap_err();
            let SqlError::Syntax(span) = err else {
                panic!("wrong category")
            };
            assert!(span.raw(source).is_some());
        }
    }
}
