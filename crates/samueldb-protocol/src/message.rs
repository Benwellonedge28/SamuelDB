//! Borrowed structural frame observations only; no decoded typed payload.
/// Only the two existing selected shape tags; not a typed Hello/Chosen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameKind {
    HelloShape,
    ChosenShape,
}
/// Inert borrowed view. Its constructor is private to the crate.
/// ```compile_fail
/// let _ = samueldb_protocol::FrameView { kind: samueldb_protocol::FrameKind::HelloShape, major: 1, correlation: 0, payload: &[] };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameView<'a> {
    pub(crate) kind: FrameKind,
    pub(crate) major: u8,
    pub(crate) correlation: u64,
    pub(crate) payload: &'a [u8],
}
impl<'a> FrameView<'a> {
    pub fn kind(self) -> FrameKind {
        self.kind
    }
    pub fn major(self) -> u8 {
        self.major
    }
    pub fn correlation(self) -> u64 {
        self.correlation
    }
    pub fn payload(self) -> &'a [u8] {
        self.payload
    }
}
