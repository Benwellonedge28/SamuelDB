//! Exact private volatile transaction/continuation identity; no wire/retry identifier.
#[cfg(feature = "g1-v")]
use core::cmp::Ordering;
#[cfg(feature = "g1-v")]
use samueldb_catalog::ObjectId;
#[cfg(feature = "g1-v")]
use samueldb_core::{
    context::{CleanupPermit, LocalContext, OperationPermit, PortPhase},
    database_id::{HostRootIdentity, InstanceIdentity},
    RequestGrant, SnapshotStamp,
};
#[cfg(feature = "g1-v")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "g1-v")]
use samueldb_model::{compare_keys, Key, Range, TypeDescriptor};

#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg(feature = "g1-v")]
enum Kind {
    Read,
    Write,
}
#[cfg(feature = "g1-v")]
pub(crate) struct TxnIdentity<'h, 'a> {
    instance: InstanceIdentity<'h, 'a>,
    // Core's original admitted nonreused child sequence and fence generation.
    // These are private projections, never independently minted authority.
    ordinal: u64,
    generation: u64,
    local: LocalContext,
    kind: Kind,
}
#[cfg(feature = "g1-v")]
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
#[cfg(feature = "g1-v")]
fn stale() -> G1vError {
    G1vError::refusal(ErrorCode::StaleCursor, OperationPhase::Validation)
}
#[cfg(feature = "g1-v")]
impl<'h, 'a> TxnIdentity<'h, 'a> {
    pub(crate) fn admit(
        permit: &OperationPermit<'_, 'a>,
        host: &HostRootIdentity<'h, 'a>,
    ) -> Result<Self> {
        let kind = match permit.phase() {
            PortPhase::BeginRead => Kind::Read,
            PortPhase::BeginWrite => Kind::Write,
            _ => return Err(denied()),
        };
        permit.validate_current()?;
        if permit.child_sequence() == 0 {
            return Err(denied());
        }
        Ok(Self {
            instance: permit.identity().project_to_host(host)?,
            ordinal: permit.child_sequence(),
            generation: permit.generation(),
            local: permit.local(),
            kind,
        })
    }
    pub(crate) fn instance(&self) -> &InstanceIdentity<'h, 'a> {
        &self.instance
    }
    fn same(&self, other: &Self) -> bool {
        self.instance.same_instance(&other.instance)
            && self.ordinal == other.ordinal
            && self.generation == other.generation
            && self.local == other.local
            && self.kind == other.kind
    }
    fn project(&self) -> Self {
        Self {
            instance: self.instance.project_same_instance(),
            ordinal: self.ordinal,
            generation: self.generation,
            local: self.local,
            kind: self.kind,
        }
    }
    pub(crate) fn check_operation(&self, permit: &OperationPermit<'_, 'a>) -> Result<()> {
        if !self.instance.same_instance(permit.identity())
            || self.ordinal != permit.child_sequence()
            || self.generation != permit.generation()
            || self.local != permit.local()
            || !matches!(
                (self.kind, permit.phase()),
                (Kind::Read, PortPhase::Read) | (Kind::Write, PortPhase::Write | PortPhase::Commit)
            )
        {
            return Err(denied());
        }
        permit.validate_current()
    }
    pub(crate) fn check_cleanup(&self, permit: &CleanupPermit<'_, 'a>) -> Result<()> {
        if !self.instance.same_instance(permit.identity())
            || self.local != permit.local()
            || permit.admitted_child() != Some((self.ordinal, self.generation))
        {
            return Err(denied());
        }
        Ok(())
    }
}

/// Move-only private continuation. Charged range and key remain owned until
/// continuation is consumed/dropped. No independent pin or wire decoder.
/// ```compile_fail
/// use samueldb_transaction::TxnCursor;
/// fn clone_cursor(cursor: &TxnCursor<'_, '_>) { let _: TxnCursor<'_, '_> = cursor.clone(); }
/// ```
#[cfg(feature = "g1-v")]
pub struct TxnCursor<'h, 'a> {
    owner: TxnIdentity<'h, 'a>,
    stamp: SnapshotStamp,
    object: ObjectId,
    overlay_generation: u64,
    range: Range<'a>,
    last: Key<'a>,
}
#[cfg(feature = "g1-v")]
impl<'h, 'a> TxnCursor<'h, 'a> {
    /// Caller must have proved exact delivered position and range coverage by
    /// the original live provider/model path before issuing a continuation.
    pub(crate) fn issue(
        identity: &TxnIdentity<'h, 'a>,
        stamp: SnapshotStamp,
        object: ObjectId,
        overlay_generation: u64,
        range: Range<'a>,
        last: Key<'a>,
    ) -> Self {
        Self {
            owner: identity.project(),
            stamp,
            object,
            overlay_generation,
            range,
            last,
        }
    }

    /// Before lookup or comparison. Foreign owner is nondisclosing Denied;
    /// invalidated same-owner generation is StaleCursor.
    pub(crate) fn check_scope(
        &self,
        identity: &TxnIdentity<'h, 'a>,
        permit: &OperationPermit<'_, 'a>,
        stamp: SnapshotStamp,
        overlay_generation: u64,
    ) -> Result<()> {
        identity.check_operation(permit)?;
        if !self.owner.same(identity)
            || self.stamp != stamp
            || stamp.database_id() != identity.instance().database_id()
            || stamp.scope_revision() != permit.local().scope_revision()
            || stamp.catalog_epoch() > stamp.frontier()
        {
            return Err(denied());
        }
        if self.overlay_generation != overlay_generation {
            return Err(stale());
        }
        Ok(())
    }

    /// Scope is rechecked independently before touching ranges. The caller
    /// resolves exact object against the pinned catalog and supplies its owner
    /// key comparator; no byte ordering substitute or hidden allocation.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn validate(
        self,
        identity: &TxnIdentity<'h, 'a>,
        permit: &OperationPermit<'_, 'a>,
        stamp: SnapshotStamp,
        object: ObjectId,
        overlay_generation: u64,
        range: &Range<'a>,
        key_type: TypeDescriptor,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Key<'a>> {
        self.check_scope(identity, permit, stamp, overlay_generation)?;
        if self.object != object {
            return Err(stale());
        }
        if !self.range.lower().same_ledger(grant)
            || !self.range.upper().same_ledger(grant)
            || !range.lower().same_ledger(grant)
            || !range.upper().same_ledger(grant)
            || !self.last.same_ledger(grant)
        {
            return Err(denied());
        }
        if compare_keys(key_type, self.range.lower(), range.lower(), grant)? != Ordering::Equal
            || compare_keys(key_type, self.range.upper(), range.upper(), grant)? != Ordering::Equal
            || compare_keys(key_type, range.lower(), &self.last, grant)? == Ordering::Greater
            || compare_keys(key_type, &self.last, range.upper(), grant)? != Ordering::Less
        {
            return Err(stale());
        }
        Ok(self.last)
    }
}

/// Exact inert replay TxID; not a live writer or an allocation token.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Eq, PartialEq, Debug)]
pub struct ReplayTxId([u8; 16]);
#[cfg(feature = "d1c-id1")]
impl ReplayTxId {
    pub fn checked(bytes: [u8; 16]) -> samueldb_error::Result<Self> {
        if bytes == [0; 16] {
            return Err(crate::replay_corrupt());
        }
        Ok(Self(bytes))
    }
    pub const fn bytes(self) -> [u8; 16] {
        self.0
    }
}
