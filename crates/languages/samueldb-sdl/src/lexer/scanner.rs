//! Borrowed SDL lexical scanning; traversal precharged by parser.
use samueldb_language_api::{Diagnostic, Source, SourceRange};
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
            _ => return Err(self.error(start)),
        };
        Ok(Token {
            kind,
            span: self.span(start),
        })
    }
}
fn keyword(word: &[u8]) -> Kind {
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
    Kind::Identifier(false)
}
