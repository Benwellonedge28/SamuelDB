//! Opaque non-copyable provider-issued physical tokens. The recorded IDs and
//! exact instance borrow identify dependencies; they do not grant logical use.
use crate::engine::ProviderOwner;
use samueldb_core::{database_id::InstanceIdentity, SnapshotStamp};
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct RootKey {
    pub slot: usize,
    pub id: u64,
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct Child {
    pub generation: u64,
    pub sequence: u64,
}
pub struct Instance<'h, 'a> {
    pub(crate) identity: InstanceIdentity<'h, 'a>,
    pub(crate) owner: &'h ProviderOwner,
}
pub struct ReadPin<'h, 'a> {
    pub(crate) identity: InstanceIdentity<'h, 'a>,
    pub(crate) owner: &'h ProviderOwner,
    pub(crate) id: u64,
    pub(crate) slot: usize,
    pub(crate) root: RootKey,
    pub(crate) child: Child,
}
pub struct Writer<'h, 'a> {
    pub(crate) id: u64,
    pub(crate) pin: ReadPin<'h, 'a>,
}
pub struct ReadBorrow<'h, 'a> {
    pub(crate) identity: InstanceIdentity<'h, 'a>,
    pub(crate) owner: &'h ProviderOwner,
    pub(crate) id: u64,
    pub(crate) slot: usize,
    pub(crate) pin_id: u64,
    pub(crate) pin_slot: usize,
    pub(crate) root: RootKey,
    pub(crate) child: Child,
}
pub struct PreparedRoot<'h, 'a> {
    pub(crate) identity: InstanceIdentity<'h, 'a>,
    pub(crate) owner: &'h ProviderOwner,
    pub(crate) root: RootKey,
    pub(crate) base: RootKey,
    pub(crate) writer: u64,
}
/// Physical installation only, not a logical receipt or a retry token.
pub struct InstalledVolatile {
    pub(crate) root_id: u64,
    pub(crate) stamp: SnapshotStamp,
}
