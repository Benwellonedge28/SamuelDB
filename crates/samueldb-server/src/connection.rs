#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConnectionToken {
    pub startup: u64,
    pub generation: u64,
    pub id: [u8; 16],
}
