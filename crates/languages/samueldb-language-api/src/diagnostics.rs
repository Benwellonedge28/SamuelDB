//! Redacted diagnostics; no source/token bytes leave the diagnostic.
use crate::{Source, SourceRange};
use samueldb_error::{ErrorCode, G1vError, OperationPhase};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticKind {
    Syntax,
    Unsupported,
    Resource,
}
#[derive(Clone, Copy)]
pub struct Diagnostic<'s> {
    kind: DiagnosticKind,
    span: Option<SourceRange<'s>>,
    error: G1vError,
}
impl<'s> Diagnostic<'s> {
    pub fn syntax(span: SourceRange<'s>) -> Self {
        Self {
            kind: DiagnosticKind::Syntax,
            span: Some(span),
            error: G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation),
        }
    }
    pub fn unsupported(span: SourceRange<'s>) -> Self {
        Self {
            kind: DiagnosticKind::Unsupported,
            span: Some(span),
            error: G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Validation),
        }
    }
    pub fn resource(error: G1vError) -> Self {
        Self {
            kind: DiagnosticKind::Resource,
            span: None,
            error,
        }
    }
    pub const fn kind(self) -> DiagnosticKind {
        self.kind
    }
    pub const fn error(self) -> G1vError {
        self.error
    }
    pub fn location(self, exact_authorized_source: Source<'s>) -> Option<(usize, usize)> {
        self.span
            .filter(|span| span.source_matches(exact_authorized_source))
            .map(SourceRange::offsets)
    }
}
impl core::fmt::Debug for Diagnostic<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Diagnostic")
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sdl0_diagnostic_stale_and_mid_scalar_span_are_excluded() {
        let one = String::from("é");
        let two = String::from("é");
        let s = Source::new(&one);
        let t = Source::new(&two);
        assert!(s.range(0, 1).is_none());
        let d = Diagnostic::syntax(s.range(2, 2).unwrap());
        assert_eq!(d.location(s), Some((2, 2)));
        assert_eq!(d.location(t), None);
        assert!(!format!("{d:?}").contains("é"));
    }
}
