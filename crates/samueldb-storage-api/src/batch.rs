//! Complete owned volatile inventory; scalar shape and opaque byte extents.
//! Catalog/model owners establish type validity, key equality and ordering.
//! This boundary validates structural membership and never sorts canonical bytes.
#[cfg(feature = "g1-v")]
use crate::{
    error::{denied, exhausted, invalid, Result},
    CheckedMemberCount, MemberOrdinal,
};
#[cfg(feature = "g1-v")]
use samueldb_core::SnapshotStamp;
#[cfg(feature = "g1-v")]
use samueldb_resource::{ChargedBuffer, Dimension, RequestGrant};

#[cfg(feature = "g1-v")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalMemberShape {
    RelationHeader {
        object_id: [u8; 16],
        creation_epoch: u64,
        creation_position: u64,
        primary_field_id: [u8; 16],
        field_count: u64,
        name_bytes: u64,
    },
    KvHeader {
        object_id: [u8; 16],
        creation_epoch: u64,
        creation_position: u64,
        key_type_code: u8,
        value_type_code: u8,
        name_bytes: u64,
    },
    RelationField {
        object_id: [u8; 16],
        field_ordinal: u64,
        field_id: [u8; 16],
        type_code: u8,
        nullable: bool,
        name_bytes: u64,
    },
    RelationRow {
        object_id: [u8; 16],
        visible_commit_position: u64,
        key_bytes: u64,
        value_bytes: u64,
    },
    KvEntry {
        object_id: [u8; 16],
        visible_commit_position: u64,
        key_bytes: u64,
        value_bytes: u64,
    },
}
#[cfg(feature = "g1-v")]
impl PhysicalMemberShape {
    pub const fn object_id(self) -> [u8; 16] {
        match self {
            Self::RelationHeader { object_id, .. }
            | Self::KvHeader { object_id, .. }
            | Self::RelationField { object_id, .. }
            | Self::RelationRow { object_id, .. }
            | Self::KvEntry { object_id, .. } => object_id,
        }
    }
    pub const fn is_catalog(self) -> bool {
        matches!(
            self,
            Self::RelationHeader { .. } | Self::KvHeader { .. } | Self::RelationField { .. }
        )
    }
    pub fn extent(self) -> Result<u64> {
        if self.object_id() == [0; 16] {
            return Err(invalid());
        }
        match self {
            Self::RelationHeader {
                primary_field_id,
                field_count,
                name_bytes,
                ..
            } => {
                if primary_field_id == [0; 16] || field_count == 0 || name_bytes == 0 {
                    return Err(invalid());
                }
                Ok(name_bytes)
            }
            Self::RelationField {
                field_id,
                name_bytes,
                ..
            } => {
                if field_id == [0; 16] || name_bytes == 0 {
                    return Err(invalid());
                }
                Ok(name_bytes)
            }
            Self::KvHeader { name_bytes, .. } => {
                if name_bytes == 0 {
                    Err(invalid())
                } else {
                    Ok(name_bytes)
                }
            }
            Self::RelationRow {
                key_bytes,
                value_bytes,
                ..
            }
            | Self::KvEntry {
                key_bytes,
                value_bytes,
                ..
            } => {
                if key_bytes == 0 || value_bytes == 0 {
                    return Err(invalid());
                }
                key_bytes.checked_add(value_bytes).ok_or_else(exhausted)
            }
        }
    }
}
/// Sealed immutable byte member, with independently retained original backing.
#[cfg(feature = "g1-v")]
pub struct PhysicalMember<'a> {
    ordinal: MemberOrdinal,
    shape: PhysicalMemberShape,
    bytes: ChargedBuffer<'a, Vec<u8>>,
}
#[cfg(feature = "g1-v")]
impl PhysicalMember<'_> {
    pub const fn ordinal(&self) -> MemberOrdinal {
        self.ordinal
    }
    pub const fn shape(&self) -> PhysicalMemberShape {
        self.shape
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
}
/// Private working inventory. Caller must supply complete catalog/data coverage;
/// sealed structural completeness alone cannot establish omitted logical data.
#[cfg(feature = "g1-v")]
pub struct PreparedRootBuilder<'a> {
    expected: SnapshotStamp,
    count: CheckedMemberCount,
    members: ChargedBuffer<'a, Vec<PhysicalMember<'a>>>,
}
#[cfg(feature = "g1-v")]
impl<'a> PreparedRootBuilder<'a> {
    pub fn new(
        expected: SnapshotStamp,
        count: CheckedMemberCount,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let members = grant.try_retained_vector::<PhysicalMember<'a>>(count)?;
        Ok(Self {
            expected,
            count,
            members,
        })
    }
    pub fn append(
        &mut self,
        ordinal: MemberOrdinal,
        shape: PhysicalMemberShape,
        bytes: ChargedBuffer<'a, Vec<u8>>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.members.same_ledger(grant) || !bytes.same_ledger(grant) {
            return Err(denied());
        }
        grant.consume_work(1)?;
        let len = u64::try_from(self.members.as_slice().len()).map_err(|_| exhausted())?;
        if ordinal != len
            || len >= self.count
            || shape.extent()? != u64::try_from(bytes.as_slice().len()).map_err(|_| exhausted())?
        {
            return Err(invalid());
        }
        if bytes.actual_bytes() > bytes.held().get(Dimension::RetainedBytes) {
            return Err(exhausted());
        }
        self.members
            .try_push_owned(PhysicalMember {
                ordinal,
                shape,
                bytes,
            })
            .map_err(|_| exhausted())
    }
    pub fn seal(self, grant: &mut RequestGrant<'a>) -> Result<PreparedRootPayload<'a>> {
        if !self.members.same_ledger(grant) {
            return Err(denied());
        }
        if u64::try_from(self.members.as_slice().len()).map_err(|_| exhausted())? != self.count {
            return Err(invalid());
        }
        validate_inventory(self.members.as_slice(), grant)?;
        Ok(PreparedRootPayload {
            expected: self.expected,
            members: self.members,
        })
    }
}
/// Complete structural payload, consumed exactly once by provider preparation.
/// No mutable backing access, Clone, raw serialization or authority.
#[cfg(feature = "g1-v")]
pub struct PreparedRootPayload<'a> {
    expected: SnapshotStamp,
    members: ChargedBuffer<'a, Vec<PhysicalMember<'a>>>,
}
#[cfg(feature = "g1-v")]
impl<'a> PreparedRootPayload<'a> {
    pub const fn expected(&self) -> SnapshotStamp {
        self.expected
    }
    pub fn members(&self) -> &[PhysicalMember<'a>] {
        self.members.as_slice()
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.members.same_ledger(grant)
    }
    /// Owner loss cannot certify cleanup merely by dropping physical memory.
    pub fn retain_unresolved(&mut self) {
        for member in self.members.as_mut_slice() {
            member.bytes.retain_unresolved();
        }
        self.members.retain_unresolved();
    }
    /// Dispose all original member backing before settling the outer inventory.
    /// The provider invokes this only outside its gate after exact owner drain.
    /// A failed settlement is not substituted with implicit Drop success.
    pub fn release_checked(mut self) -> Result<()> {
        let mut result = Ok(());
        while let Some(member) = self.members.swap_remove_owned(0) {
            if let Err(e) = member.bytes.release_checked() {
                if result.is_ok() {
                    result = Err(e);
                }
            }
        }
        let outer = self.members.release_checked();
        result.and(outer)
    }
    pub fn validate_for_prepare(
        &self,
        expected: SnapshotStamp,
        grant: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.same_ledger(grant) {
            return Err(denied());
        }
        if self.expected != expected {
            return Err(crate::G1vError::refusal(
                crate::ErrorCode::Serialization,
                samueldb_error::OperationPhase::Validation,
            ));
        }
        validate_inventory(self.members(), grant)
    }
}

#[cfg(feature = "g1-v")]
fn validate_inventory(members: &[PhysicalMember<'_>], grant: &mut RequestGrant<'_>) -> Result<()> {
    let mut i = 0;
    let mut previous_epoch = None;
    // Headers and their exact consecutive field inventory precede all data.
    while i < members.len() {
        grant.consume_work(1)?;
        let header = members[i].shape;
        let (epoch, count, relation) = match header {
            PhysicalMemberShape::RelationHeader {
                creation_epoch,
                field_count,
                ..
            } => (creation_epoch, field_count, true),
            PhysicalMemberShape::KvHeader { creation_epoch, .. } => (creation_epoch, 0, false),
            PhysicalMemberShape::RelationField { .. } => return Err(invalid()),
            _ => break,
        };
        if previous_epoch.is_some_and(|e| epoch <= e) {
            return Err(invalid());
        }
        previous_epoch = Some(epoch);
        let id = header.object_id();
        // IDs must be unique across complete header inventory.
        for prior in &members[..i] {
            grant.consume_work(1)?;
            if matches!(
                prior.shape,
                PhysicalMemberShape::RelationHeader { .. } | PhysicalMemberShape::KvHeader { .. }
            ) && prior.shape.object_id() == id
            {
                return Err(invalid());
            }
        }
        i += 1;
        let field_start = i;
        if relation {
            for ordinal in 0..count {
                grant.consume_work(1)?;
                let field = members.get(i).ok_or_else(invalid)?.shape;
                match field {
                    PhysicalMemberShape::RelationField {
                        object_id,
                        field_ordinal,
                        field_id,
                        ..
                    } if object_id == id && field_ordinal == ordinal => {
                        for prior in &members[field_start..i] {
                            grant.consume_work(1)?;
                            if matches!(prior.shape,PhysicalMemberShape::RelationField{field_id:fid,..} if fid==field_id)
                            {
                                return Err(invalid());
                            }
                        }
                    }
                    _ => return Err(invalid()),
                }
                i += 1;
            }
        }
    }
    let catalog_end = i;
    let mut previous_id = None;
    for member in &members[catalog_end..] {
        grant.consume_work(1)?;
        let id = member.shape.object_id();
        let relation = match member.shape {
            PhysicalMemberShape::RelationRow { .. } => true,
            PhysicalMemberShape::KvEntry { .. } => false,
            _ => return Err(invalid()),
        };
        if previous_id.is_some_and(|p| id < p) {
            return Err(invalid());
        }
        previous_id = Some(id);
        let mut found = false;
        for header in &members[..catalog_end] {
            grant.consume_work(1)?;
            if header.shape.object_id() == id
                && matches!(
                    (header.shape, relation),
                    (PhysicalMemberShape::RelationHeader { .. }, true)
                        | (PhysicalMemberShape::KvHeader { .. }, false)
                )
            {
                found = true;
                break;
            }
        }
        if !found {
            return Err(invalid());
        }
    }
    Ok(())
}

#[cfg(feature = "g1-v")]
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 4096)
            .with(Dimension::RetainedBytes, 4096)
            .with(Dimension::WorkUnits, 1024)
    }
    fn member<'a>(
        grant: &mut RequestGrant<'a>,
        ordinal: u64,
        shape: PhysicalMemberShape,
        raw: &[u8],
    ) -> PhysicalMember<'a> {
        let mut bytes = grant.try_retained_vector(raw.len() as u64).unwrap();
        for x in raw {
            bytes.try_push(*x).unwrap();
        }
        PhysicalMember {
            ordinal,
            shape,
            bytes,
        }
    }
    fn id(n: u8) -> [u8; 16] {
        let mut id = [0; 16];
        id[15] = n;
        id
    }
    #[test]
    fn physical_order_is_owner_selected_and_missing_field_refuses() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let header = PhysicalMemberShape::RelationHeader {
            object_id: id(1),
            creation_epoch: 1,
            creation_position: 3,
            primary_field_id: id(1),
            field_count: 2,
            name_bytes: 1,
        };
        let field = PhysicalMemberShape::RelationField {
            object_id: id(1),
            field_id: id(1),
            field_ordinal: 0,
            type_code: 3,
            nullable: false,
            name_bytes: 1,
        };
        let field2 = PhysicalMemberShape::RelationField {
            object_id: id(1),
            field_id: id(2),
            field_ordinal: 1,
            type_code: 3,
            nullable: false,
            name_bytes: 1,
        };
        let row = PhysicalMemberShape::RelationRow {
            object_id: id(1),
            visible_commit_position: 3,
            key_bytes: 3,
            value_bytes: 3,
        };
        let members = [
            member(&mut g, 0, header, b"r"),
            member(&mut g, 1, field, b"k"),
            member(&mut g, 2, field2, b"v"),
            member(&mut g, 3, row, &[0x03, 1, 0xff, 0x09, 1, 0]),
            member(&mut g, 4, row, &[0x03, 1, 0x01, 0x09, 1, 0]),
        ];
        validate_inventory(&members, &mut g).unwrap();
        assert_eq!(members[3].bytes()[2], 0xff);
        assert_eq!(members[4].bytes()[2], 1);
        assert_eq!(
            validate_inventory(&members[..2], &mut g)
                .unwrap_err()
                .code(),
            crate::ErrorCode::InvalidValue
        );
        drop(members);
        drop(g);
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn wrong_role_extent_and_capacity_never_imply_complete() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let shape = PhysicalMemberShape::KvEntry {
            object_id: id(1),
            visible_commit_position: 1,
            key_bytes: 2,
            value_bytes: 2,
        };
        assert_eq!(shape.extent().unwrap(), 4);
        assert!(!crate::MemberAccessScope::CatalogBinding.includes(shape));
        assert!(crate::MemberAccessScope::ObjectData(id(1)).includes(shape));
        assert!(!crate::MemberAccessScope::ObjectData(id(2)).includes(shape));
        let m = member(&mut g, 0, shape, &[1, 2, 3, 4]);
        assert_eq!(
            validate_inventory(&[m], &mut g).unwrap_err().code(),
            crate::ErrorCode::InvalidValue
        );
        let overflow = PhysicalMemberShape::KvEntry {
            object_id: id(1),
            visible_commit_position: 1,
            key_bytes: u64::MAX,
            value_bytes: 1,
        };
        assert_eq!(
            overflow.extent().unwrap_err().code(),
            crate::ErrorCode::ResourceExhausted
        );
    }
}

/// Complete preflight of the exact private candidate bytes before a provider
/// can be called. Physical storage owns no logical allocation or outcome.
#[cfg(feature = "d1c-id1")]
pub struct PreparedPhysicalWrite<'p, 'a> {
    binding: &'p crate::PhysicalBinding<'p, 'a>,
    bytes: samueldb_resource::ChargedBuffer<'a, Vec<u8>>,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> PreparedPhysicalWrite<'p, 'a> {
    pub fn prepare(
        binding: &'p crate::PhysicalBinding<'p, 'a>,
        source: &[u8],
        grant: &mut samueldb_resource::RequestGrant<'a>,
    ) -> crate::Result<Self> {
        binding.validate_current(grant)?;
        let n = u64::try_from(source.len()).map_err(|_| crate::error::exhausted())?;
        if binding.extent().len() != n {
            return Err(crate::error::invalid());
        }
        grant.check_input_bytes(n)?;
        grant.consume_work(n)?;
        let mut bytes = grant.try_retained_vector(n)?;
        for b in source {
            if bytes.try_push_owned(*b).is_err() {
                bytes.release_checked()?;
                return Err(crate::error::exhausted());
            }
        }
        if let Err(e) = binding.validate_current(grant) {
            bytes.release_checked()?;
            return Err(e);
        }
        Ok(Self { binding, bytes })
    }
    pub fn binding(&self) -> &crate::PhysicalBinding<'p, 'a> {
        self.binding
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub fn release_checked(self) -> crate::Result<()> {
        self.bytes.release_checked()
    }
}
