//! Exact inert typed lexical surface. No model binding or authority.
use crate::{Name, Source, SourceBound, SourceRange};
#[derive(Clone, Copy)]
pub enum MediaSelection<'s> {
    Metadata(SourceRange<'s>),
    Bytes {
        from: SourceRange<'s>,
        to: SourceRange<'s>,
    },
    Annotations(Name<'s>),
}
#[derive(Clone, Copy)]
pub struct MediaRead<'s> {
    pub asset: SourceRange<'s>,
    pub revision: SourceRange<'s>,
    pub selection: MediaSelection<'s>,
}
impl<'s> SourceBound<'s> for MediaRead<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.asset.source_matches(s)
            && self.revision.source_matches(s)
            && match self.selection {
                MediaSelection::Metadata(x) => x.source_matches(s),
                MediaSelection::Bytes { from, to } => {
                    from.source_matches(s) && to.source_matches(s)
                }
                MediaSelection::Annotations(n) => n.span.source_matches(s),
            }
    }
}
