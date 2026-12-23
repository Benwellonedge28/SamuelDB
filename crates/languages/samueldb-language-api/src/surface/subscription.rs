//! Exact inert typed lexical surface. No model binding or authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy)]
pub enum StreamStart<'s> {
    Now(SourceRange<'s>),
    After(SourceRange<'s>),
}
#[derive(Clone, Copy)]
pub struct Subscription<'s> {
    pub relation: Name<'s>,
    pub project: bool,
    pub start: StreamStart<'s>,
}
impl<'s> SourceBound<'s> for Subscription<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.relation.span.source_matches(s)
            && match self.start {
                StreamStart::Now(x) | StreamStart::After(x) => x.source_matches(s),
            }
    }
}
