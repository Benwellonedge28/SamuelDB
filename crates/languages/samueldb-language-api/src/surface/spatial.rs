//! Exact inert typed lexical surface. No model binding or authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpatialPredicate {
    Intersects,
    ContainedClosed,
}
#[derive(Clone, Copy)]
pub struct SpatialRead<'s> {
    pub relation: Name<'s>,
    pub field: Name<'s>,
    pub rectangle: SourceRange<'s>,
    pub test: SpatialPredicate,
    pub limit: Option<SourceRange<'s>>,
}
impl<'s> SourceBound<'s> for SpatialRead<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.relation.span.source_matches(s)
            && self.field.span.source_matches(s)
            && self.rectangle.source_matches(s)
            && self.limit.is_none_or(|x| x.source_matches(s))
    }
}
