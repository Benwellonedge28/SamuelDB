//! Exact inert typed lexical surface. No model binding or authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy)]
pub struct MediaSearch<'s> {
    pub collection: Name<'s>,
    pub text: Option<SourceRange<'s>>,
    pub vector: Option<SourceRange<'s>>,
    pub top: SourceRange<'s>,
}
impl<'s> SourceBound<'s> for MediaSearch<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.collection.span.source_matches(s)
            && self.top.source_matches(s)
            && (self.text.is_some() || self.vector.is_some())
            && self.text.is_none_or(|x| x.source_matches(s))
            && self.vector.is_none_or(|x| x.source_matches(s))
    }
}
