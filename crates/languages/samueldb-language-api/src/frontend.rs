//! Exact immutable source and byte-range identity; no value or grant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edition {
    Sdl01,
}
#[derive(Clone, Copy)]
pub struct Source<'s>(&'s str);
impl<'s> Source<'s> {
    pub const fn new(text: &'s str) -> Self {
        Self(text)
    }
    pub const fn text(self) -> &'s str {
        self.0
    }
    pub fn same(self, other: Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
    pub fn range(self, start: usize, end: usize) -> Option<SourceRange<'s>> {
        self.0.get(start..end)?;
        Some(SourceRange {
            source: self,
            start,
            end,
        })
    }
}
#[derive(Clone, Copy)]
pub struct SourceRange<'s> {
    source: Source<'s>,
    start: usize,
    end: usize,
}
impl<'s> SourceRange<'s> {
    pub const fn offsets(self) -> (usize, usize) {
        (self.start, self.end)
    }
    pub fn raw(self) -> &'s str {
        &self.source.0[self.start..self.end]
    }
    pub fn source_matches(self, source: Source<'s>) -> bool {
        self.source.same(source)
    }
    pub fn through(self, end: Self) -> Option<Self> {
        if !self.source_matches(end.source) {
            return None;
        }
        self.source.range(self.start, end.end)
    }
}
