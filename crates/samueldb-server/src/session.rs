use crate::ConnectionToken;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    Read,
    Write,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rights {
    pub read: bool,
    pub write: bool,
}
impl Rights {
    pub fn intersection(self, b: Self) -> Self {
        Self {
            read: self.read && b.read,
            write: self.write && b.write,
        }
    }
    pub fn includes(self, c: Capability) -> bool {
        match c {
            Capability::Read => self.read,
            Capability::Write => self.write,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SessionIdentity {
    pub parent: ConnectionToken,
    pub generation: u64,
    pub principal: [u8; 16],
    pub tenant: [u8; 16],
    pub audience: [u8; 16],
    pub policy_epoch: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Session {
    pub identity: SessionIdentity,
    pub rights: Rights,
}
