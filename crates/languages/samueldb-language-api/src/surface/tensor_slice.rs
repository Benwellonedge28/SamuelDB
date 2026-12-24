//! Exact inert typed lexical surface. No model binding or authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TensorResult {
    Values,
    Count,
    Sum,
    Min,
    Max,
}
#[derive(Clone, Copy)]
pub struct TensorSlice<'s> {
    pub collection: Name<'s>,
    pub result: TensorResult,
}
#[derive(Clone, Copy)]
pub struct AxisSlice<'s> {
    pub start: SourceRange<'s>,
    pub end: SourceRange<'s>,
    pub stride: Option<SourceRange<'s>>,
}
impl<'s> SourceBound<'s> for TensorSlice<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.collection.span.source_matches(s)
    }
}
impl<'s> SourceBound<'s> for AxisSlice<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.start.source_matches(s)
            && self.end.source_matches(s)
            && self.stride.is_none_or(|x| x.source_matches(s))
    }
}
