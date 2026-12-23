//! Fixed inert SDL-K1 syntax view. Never a descriptor, key, or authority.
#[cfg(feature = "neutral-sdl-k1-local")]
use crate::{Atom, AtomKind, Edition, Name, Source};
#[cfg(feature = "neutral-sdl-k1-local")]
pub struct LocalLookup<'s> {
    source: Source<'s>,
    namespace: Name<'s>,
    key: Atom<'s>,
}
#[cfg(feature = "neutral-sdl-k1-local")]
impl<'s> LocalLookup<'s> {
    /// Structural shape only; Query checks whole grammar and exact source
    /// before dispatch. No public owner token or typed key is constructible.
    pub fn from_syntax(source: Source<'s>, namespace: Name<'s>, key: Atom<'s>) -> Option<Self> {
        if !namespace.span.source_matches(source)
            || !key.span.source_matches(source)
            || !matches!(
                key.kind,
                AtomKind::Parameter | AtomKind::Int | AtomKind::Text
            )
        {
            return None;
        }
        let body = key.body?;
        let (a, b) = key.span.offsets();
        let (c, d) = body.offsets();
        if !body.source_matches(source) || a > c || d > b || namespace.span.offsets().1 > a {
            return None;
        }
        Some(Self {
            source,
            namespace,
            key,
        })
    }
    pub const fn edition(&self) -> Edition {
        Edition::Sdl01
    }
    pub const fn profile(&self) -> &'static str {
        "sdl-k1-local"
    }
    pub const fn source(&self) -> Source<'s> {
        self.source
    }
    pub const fn namespace(&self) -> Name<'s> {
        self.namespace
    }
    pub const fn key(&self) -> Atom<'s> {
        self.key
    }
}
#[cfg(all(test, feature = "neutral-sdl-k1-local"))]
mod tests {
    use super::*;
    #[test]
    fn neutral_lookup_excludes_wrong_source_invalid_shapes() {
        let one = String::from("LOOKUP t KEY $x RETURN VALUE");
        let two = one.clone();
        let a = Source::new(&one);
        let b = Source::new(&two);
        let name = Name {
            span: a.range(7, 8).unwrap(),
            quoted: false,
        };
        let key = Atom {
            kind: AtomKind::Parameter,
            span: a.range(13, 15).unwrap(),
            body: a.range(14, 15),
        };
        assert!(LocalLookup::from_syntax(a, name, key).is_some());
        assert!(LocalLookup::from_syntax(b, name, key).is_none());
        assert!(LocalLookup::from_syntax(
            a,
            name,
            Atom {
                body: b.range(14, 15),
                ..key
            }
        )
        .is_none());
        assert!(LocalLookup::from_syntax(
            a,
            name,
            Atom {
                kind: AtomKind::Null,
                ..key
            }
        )
        .is_none());
    }
}

#[cfg(feature = "neutral-sdl-d1-syntax")]
use crate::{Name, Source, SourceBound, SourceRange};
#[cfg(feature = "neutral-sdl-d1-syntax")]
#[derive(Clone, Copy)]
pub struct DocumentRead<'s> {
    pub collection: Name<'s>,
    pub root: Name<'s>,
    pub limit: Option<SourceRange<'s>>,
}
#[cfg(feature = "neutral-sdl-d1-syntax")]
#[derive(Clone, Copy)]
pub struct DocumentPath<'s> {
    pub root: Name<'s>,
    pub span: SourceRange<'s>,
    pub first: usize,
    pub count: usize,
}
#[cfg(feature = "neutral-sdl-d1-syntax")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathStepKind {
    Member,
    Index,
}
#[cfg(feature = "neutral-sdl-d1-syntax")]
#[derive(Clone, Copy)]
pub struct PathStep<'s> {
    pub kind: PathStepKind,
    pub span: SourceRange<'s>,
}
#[cfg(feature = "neutral-sdl-d1-syntax")]
#[derive(Clone, Copy)]
pub enum DocumentExtra<'s> {
    Step(PathStep<'s>),
    Projection {
        path: DocumentPath<'s>,
        alias: Name<'s>,
    },
}
#[cfg(feature = "neutral-sdl-d1-syntax")]
impl<'s> SourceBound<'s> for DocumentRead<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.collection.source_matches(s)
            && self.root.source_matches(s)
            && self.limit.is_none_or(|x| x.source_matches(s))
    }
}
#[cfg(feature = "neutral-sdl-d1-syntax")]
impl<'s> SourceBound<'s> for DocumentPath<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        self.root.source_matches(s)
            && self.span.source_matches(s)
            && self.count > 0
            && self.first.checked_add(self.count).is_some()
    }
}
#[cfg(feature = "neutral-sdl-d1-syntax")]
impl<'s> SourceBound<'s> for DocumentExtra<'s> {
    fn source_matches(&self, s: Source<'s>) -> bool {
        match self {
            Self::Step(x) => x.span.source_matches(s),
            Self::Projection { path, alias } => path.source_matches(s) && alias.source_matches(s),
        }
    }
}
