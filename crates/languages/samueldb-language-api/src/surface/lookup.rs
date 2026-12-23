//! Fixed inert SDL-K1 syntax view. Never a descriptor, key, or authority.
use crate::{Atom, AtomKind, Edition, Name, Source};
pub struct LocalLookup<'s> {
    source: Source<'s>,
    namespace: Name<'s>,
    key: Atom<'s>,
}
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
#[cfg(test)]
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
