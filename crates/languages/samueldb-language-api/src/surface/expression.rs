use crate::SourceRange;
#[derive(Clone, Copy)]
pub struct Name<'s> {
    pub span: SourceRange<'s>,
    pub quoted: bool,
}
#[derive(Clone, Copy)]
pub enum AtomKind<'s> {
    Field(Name<'s>),
    Parameter,
    Int,
    Dec,
    Rat,
    Text,
    True,
    False,
    Null,
}
#[derive(Clone, Copy)]
pub struct Atom<'s> {
    pub span: SourceRange<'s>,
    pub kind: AtomKind<'s>,
    pub body: Option<SourceRange<'s>>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Compare {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
#[derive(Clone, Copy)]
pub enum ExprKind<'s> {
    Bool(Atom<'s>),
    IsNull(Atom<'s>, bool),
    Compare(Compare, Atom<'s>, Atom<'s>),
    Not(usize),
    And(usize, usize),
    Or(usize, usize),
}
#[derive(Clone, Copy)]
pub struct Expr<'s> {
    pub span: SourceRange<'s>,
    pub kind: ExprKind<'s>,
    pub first: usize,
}
