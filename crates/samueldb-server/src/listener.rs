#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Endpoint {
    A,
    B,
}
impl Endpoint {
    pub(crate) fn mask(self) -> u8 {
        match self {
            Self::A => 1,
            Self::B => 2,
        }
    }
}
