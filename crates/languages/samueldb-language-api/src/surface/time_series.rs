//! Exact inert typed lexical surface. No model binding or authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reducer {
    CountRows,
    CountValues,
    Sum,
    Min,
    Max,
}
#[derive(Clone, Copy)]
pub struct Aggregate<'s> {
    pub kind: Reducer,
    pub field: Option<Name<'s>>,
}
#[derive(Clone, Copy)]
pub struct TimeSeries<'s> {
    pub relation: Name<'s>,
    pub axis: Name<'s>,
    pub start: SourceRange<'s>,
    pub end: SourceRange<'s>,
    pub width: SourceRange<'s>,
    pub origin: SourceRange<'s>,
    pub include_empty: bool,
}
impl<'s> SourceBound<'s> for Aggregate<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        (self.kind == Reducer::CountRows) == self.field.is_none()
            && self.field.is_none_or(|n| n.span.source_matches(s))
    }
}
impl<'s> SourceBound<'s> for TimeSeries<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.relation.span.source_matches(s)
            && self.axis.span.source_matches(s)
            && [self.start, self.end, self.width, self.origin]
                .iter()
                .all(|x| x.source_matches(s))
    }
}
