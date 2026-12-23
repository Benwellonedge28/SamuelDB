//! # Ownership
//! Compare exact coherent provider root stamp and counted child observation
//! against original live Core permit. This is a checked borrowed projection,
//! not a counted provider token, root mutex, lease or publication authority.

use samueldb_core::{
    context::{OperationPermit, PortPhase},
    database_id::InstanceIdentity,
    SnapshotStamp,
};
use samueldb_error::{ErrorCode, Result};

/// Inert native projection of provider-owned coherent root coordinates.
/// Construct only from an existing Core instance projection and a provider
/// stamp. This type cannot open a snapshot or certify actual retention.
pub struct RootCut<'r, 'a> {
    instance: InstanceIdentity<'r, 'a>,
    stamp: SnapshotStamp,
    root_id: u64,
}
impl<'r, 'a> RootCut<'r, 'a> {
    pub fn projected(
        instance: &InstanceIdentity<'r, 'a>,
        stamp: SnapshotStamp,
        root_id: u64,
    ) -> Result<Self> {
        if instance.database_id() != stamp.database_id() {
            return Err(crate::refusal(ErrorCode::Denied));
        }
        if root_id == 0 || stamp.catalog_epoch() > stamp.frontier() {
            return Err(crate::refusal(ErrorCode::Corrupt));
        }
        Ok(Self {
            instance: instance.project_same_instance(),
            stamp,
            root_id,
        })
    }

    pub const fn instance(&self) -> &InstanceIdentity<'r, 'a> {
        &self.instance
    }
    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn root_id(&self) -> u64 {
        self.root_id
    }
    pub fn same_instance(&self, other: &RootCut<'_, 'a>) -> bool {
        self.instance.same_instance(&other.instance)
    }
    pub fn same_cut(&self, other: &RootCut<'_, 'a>) -> bool {
        self.same_instance(other) && self.stamp == other.stamp && self.root_id == other.root_id
    }
    /// Check original Core permission/generation fence, exact native instance
    /// and captured policy revision. Does not check provider pin state/security;
    /// caller must independently perform that owner-side validation.
    pub fn validate_current(&self, permit: &OperationPermit<'_, 'a>) -> Result<()> {
        permit.validate_current()?;
        if !self.instance.same_instance(permit.identity())
            || self.stamp.scope_revision() != permit.local().scope_revision()
        {
            return Err(crate::refusal(ErrorCode::Denied));
        }
        Ok(())
    }
}

/// A logical check tied to the same borrowed Core permit and original opaque
/// provider pin and counted child. The real provider must validate their
/// exact registry membership and scope before passing the observations here.
/// No raw root/pin/child IDs need to escape that owner. MVCC has no methods
/// to access storage, acquire/release dependencies or authorize disclosure.
/// This is a logical view, not a second authority; the original token types
/// and checked provider methods remain authoritative.
///
/// 's bounds the original checked operation and both provider borrows; it is
/// never extended to the longer lifetime of the instance.
pub struct SnapshotView<'s, 'p, 'r, 'a, P: ?Sized, B: ?Sized> {
    permit: &'s OperationPermit<'p, 'a>,
    instance: &'s InstanceIdentity<'r, 'a>,
    stamp: SnapshotStamp,
    _provider_pin: &'s P,
    _provider_child: &'s B,
}
impl<'s, 'p, 'r, 'a, P: ?Sized, B: ?Sized> SnapshotView<'s, 'p, 'r, 'a, P, B> {
    /// Project an already validated provider pin and its actual admitted
    /// counted child. The transaction adapter obtains these two opaque values
    /// and the coherent stamp from the actual provider, independently verifies
    /// scope and ownership through its methods, then retains their borrows.
    /// Neither an arbitrary caller reference nor a stamp is a valid provider
    /// witness: this constructor returns only a logical view and never grants
    /// actual access, pin retention or release.
    pub fn checked(
        permit: &'s OperationPermit<'p, 'a>,
        instance: &'s InstanceIdentity<'r, 'a>,
        stamp: SnapshotStamp,
        provider_pin: &'s P,
        provider_child: &'s B,
    ) -> Result<Self> {
        let view = Self {
            permit,
            instance,
            stamp,
            _provider_pin: provider_pin,
            _provider_child: provider_child,
        };
        view.validate_current()?;
        if !matches!(
            permit.phase(),
            PortPhase::BeginRead
                | PortPhase::BeginWrite
                | PortPhase::Read
                | PortPhase::Write
                | PortPhase::Commit
        ) {
            return Err(crate::refusal(ErrorCode::Denied));
        }
        Ok(view)
    }

    pub const fn stamp(&self) -> SnapshotStamp {
        self.stamp
    }
    pub const fn instance(&self) -> &InstanceIdentity<'r, 'a> {
        self.instance
    }
    pub fn validate_current(&self) -> Result<()> {
        self.permit.validate_current()?;
        if !self.instance.same_instance(self.permit.identity())
            || self.stamp.database_id() != self.instance.database_id()
            || self.stamp.scope_revision() != self.permit.local().scope_revision()
        {
            return Err(crate::refusal(ErrorCode::Denied));
        }
        if self.stamp.catalog_epoch() > self.stamp.frontier() {
            return Err(crate::refusal(ErrorCode::Corrupt));
        }
        Ok(())
    }
    pub(crate) fn require_read_phase(&self) -> Result<()> {
        self.validate_current()?;
        // Begin and Commit may inspect internal physical maintenance evidence;
        // no logical row delivery under those phases.
        if !matches!(self.permit.phase(), PortPhase::Read | PortPhase::Write) {
            return Err(crate::refusal(ErrorCode::Denied));
        }
        Ok(())
    }
    pub(crate) fn require_writer_phase(&self) -> Result<()> {
        self.validate_current()?;
        if self.permit.phase() != PortPhase::Write {
            return Err(crate::refusal(ErrorCode::Denied));
        }
        Ok(())
    }
}
