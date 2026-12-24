//! Inert one-directed-edge shape, never graph traversal authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy)]
pub struct GraphRole<'s> {
    pub alias: Name<'s>,
    pub label: Name<'s>,
}
#[derive(Clone, Copy)]
pub struct GraphField<'s> {
    pub role: Name<'s>,
    pub property: Name<'s>,
    pub span: SourceRange<'s>,
}
#[derive(Clone, Copy)]
pub struct GraphRead<'s> {
    pub graph: Name<'s>,
    pub from: GraphRole<'s>,
    pub edge: GraphRole<'s>,
    pub to: GraphRole<'s>,
    pub limit: Option<SourceRange<'s>>,
}
impl<'s> SourceBound<'s> for GraphField<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.role.source_matches(s)
            && self.property.source_matches(s)
            && self.span.source_matches(s)
    }
}
impl<'s> SourceBound<'s> for GraphRead<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.graph.source_matches(s)
            && [self.from, self.edge, self.to]
                .iter()
                .all(|r| r.alias.source_matches(s) && r.label.source_matches(s))
            && self.limit.is_none_or(|x| x.source_matches(s))
    }
}
