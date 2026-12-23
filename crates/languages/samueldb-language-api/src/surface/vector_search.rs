//! Exact inert typed lexical surface. No model binding or authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy)]
pub struct VectorSearch<'s> {
    pub relation: Name<'s>,
    pub field: Name<'s>,
    pub target: SourceRange<'s>,
    pub top: SourceRange<'s>,
    pub with_distance: bool,
}
impl<'s> SourceBound<'s> for VectorSearch<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.relation.span.source_matches(s)
            && self.field.span.source_matches(s)
            && self.target.source_matches(s)
            && self.top.source_matches(s)
    }
}
