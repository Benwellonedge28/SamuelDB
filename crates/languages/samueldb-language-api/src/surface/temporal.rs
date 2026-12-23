//! Exact inert typed lexical surface. No model binding or authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy)]
pub enum TemporalTarget<'s> {
    Base(SourceRange<'s>),
    Commit(SourceRange<'s>),
    Terminal(SourceRange<'s>),
}
#[derive(Clone, Copy)]
pub struct TemporalRead<'s> {
    pub relation: Name<'s>,
    pub target: TemporalTarget<'s>,
    pub order: Option<(Name<'s>, bool)>,
    pub limit: Option<SourceRange<'s>>,
}
impl<'s> SourceBound<'s> for TemporalRead<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.relation.span.source_matches(s)
            && match self.target {
                TemporalTarget::Base(x)
                | TemporalTarget::Commit(x)
                | TemporalTarget::Terminal(x) => x.source_matches(s),
            }
            && self.order.is_none_or(|(n, _)| n.span.source_matches(s))
            && self.limit.is_none_or(|x| x.source_matches(s))
    }
}
