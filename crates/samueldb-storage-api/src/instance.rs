//! Owner-selected private physical role intent. Selection itself is not a
//! policy grant; actual provider records and upstream owner authorization
//! must be checked before any member metadata or byte disclosure.
#[cfg(feature = "g1-v")]
use crate::error::{denied, invalid, Result};
#[cfg(feature = "g1-v")]
use samueldb_core::context::{OperationPermit, PortPhase};
#[cfg(feature = "g1-v")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberAccessScope {
    ObjectData([u8; 16]),
    CatalogBinding,
    MaintenanceCopy,
}
#[cfg(feature = "g1-v")]
impl MemberAccessScope {
    pub fn validate(self, permit: &OperationPermit<'_, '_>) -> Result<()> {
        permit.validate_current()?;
        match (self, permit.phase()) {
            (Self::MaintenanceCopy, PortPhase::Write | PortPhase::Commit) => Ok(()),
            (Self::ObjectData(id), PortPhase::Read | PortPhase::Write | PortPhase::Commit)
                if id == [0; 16] =>
            {
                Err(invalid())
            }
            (
                Self::ObjectData(_) | Self::CatalogBinding,
                PortPhase::Read | PortPhase::Write | PortPhase::Commit,
            ) => Ok(()),
            _ => Err(denied()),
        }
    }
    /// Membership in a view (not permission to acquire that view).
    pub fn includes(self, shape: crate::PhysicalMemberShape) -> bool {
        match self {
            Self::ObjectData(id) => !shape.is_catalog() && shape.object_id() == id,
            Self::CatalogBinding => shape.is_catalog(),
            Self::MaintenanceCopy => true,
        }
    }
}

/// Provider-private physical object coordinates, not a logical ObjectID.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectExtent {
    object: [u8; 16],
    offset: u64,
    end: u64,
}
#[cfg(feature = "d1c-id1")]
impl ObjectExtent {
    pub fn checked(object: [u8; 16], offset: u64, len: u64) -> crate::Result<Self> {
        if object == [0; 16] || len == 0 {
            return Err(crate::error::invalid());
        }
        let end = offset
            .checked_add(len)
            .ok_or_else(crate::error::exhausted)?;
        Ok(Self {
            object,
            offset,
            end,
        })
    }
    pub fn object(self) -> [u8; 16] {
        self.object
    }
    pub fn offset(self) -> u64 {
        self.offset
    }
    pub fn end(self) -> u64 {
        self.end
    }
    pub fn len(self) -> u64 {
        self.end - self.offset
    }
    pub fn is_empty(self) -> bool {
        self.offset == self.end
    }
}
/// The exact original Core borrow, media review and provider observation are
/// distinct. This comparison wrapper is not a native provider lease.
#[cfg(feature = "d1c-id1")]
pub struct PhysicalBinding<'p, 'a> {
    attempt: &'p samueldb_core::context::DurableAttempt<'p, 'a>,
    media: crate::MediaTuple,
    extent: ObjectExtent,
    sequence: u64,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> PhysicalBinding<'p, 'a> {
    pub fn check(
        attempt: &'p samueldb_core::context::DurableAttempt<'p, 'a>,
        config: &crate::DurableConfig,
        review: &crate::MediaReview,
        extent: ObjectExtent,
        sequence: u64,
        grant: &samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<Self> {
        attempt.validate_current()?;
        let media = review.tuple();
        let id = attempt.identity();
        if config.expected() != media
            || !attempt.same_ledger(grant)
            || id.store_id().bytes() != media.store
            || id.incarnation() != media.incarnation
            || id.provider() != media.provider
            || id.generation() != media.generation
            || sequence == 0
            || attempt.original().is_none()
        {
            return Err(crate::error::denied());
        }
        use samueldb_core::context::DurablePhase;
        if !matches!(
            attempt.phase(),
            DurablePhase::Reserve | DurablePhase::Write | DurablePhase::Commit
        ) {
            return Err(crate::error::denied());
        }
        Ok(Self {
            attempt,
            media,
            extent,
            sequence,
        })
    }
    pub fn attempt(&self) -> &samueldb_core::context::DurableAttempt<'p, 'a> {
        self.attempt
    }
    pub fn media(&self) -> crate::MediaTuple {
        self.media
    }
    pub fn extent(&self) -> ObjectExtent {
        self.extent
    }
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
    pub fn validate_current(
        &self,
        grant: &samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<()> {
        self.attempt.validate_current()?;
        if !self.attempt.same_ledger(grant) {
            return Err(crate::error::denied());
        }
        Ok(())
    }
}
