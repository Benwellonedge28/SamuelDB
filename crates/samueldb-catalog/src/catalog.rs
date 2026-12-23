//! Immutable descriptor map for one retained owner root. The coordinator alone
//! holds and synchronizes actual root pins, data frontier and authorization.
use crate::{metadata::DescriptorView, namespace, object::Descriptor, ObjectId};
use samueldb_core::{
    context::{OperationPermit, PortPhase},
    database_id::InstanceIdentity,
    ChargedBuffer, RequestGrant,
};
use samueldb_error::{ErrorCode, Result};
use samueldb_types::TypeContext;

pub struct CatalogRoot<'p, 'a> {
    pub(crate) instance: InstanceIdentity<'p, 'a>,
    pub(crate) context: TypeContext,
    pub(crate) epoch: u64,
    pub(crate) objects: ChargedBuffer<'a, Vec<Descriptor<'a>>>,
}
impl<'p, 'a> CatalogRoot<'p, 'a> {
    /// Preserve the original nested accounting after loss of exact owner
    /// custody evidence. This fences the Resource ledger, not a successful
    /// retirement or a transfer to any different root.
    pub fn retain_unresolved(&mut self) {
        for descriptor in self.objects.as_mut_slice() {
            descriptor.retain_unresolved();
        }
        self.objects.retain_unresolved();
    }
    /// Explicit disposal of one coordinator-detached immutable root.
    /// The caller must prove all exact dependent pins have drained before
    /// transferring it here. This does not independently observe retirement.
    pub fn release_checked(mut self) -> Result<()> {
        let mut outcome = Ok(());
        while let Some(descriptor) = self.objects.swap_remove_owned(0) {
            let observed = descriptor.release_checked();
            if outcome.is_ok() {
                outcome = observed;
            }
        }
        let observed = self.objects.release_checked();
        if outcome.is_ok() {
            outcome = observed;
        }
        outcome
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub(crate) fn check(
        &self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        phase: PortPhase,
    ) -> Result<()> {
        if permit.phase() != phase
            || !self.instance.same_instance(permit.identity())
            || permit.local().scope() != self.context.effective().scope()
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        permit.validate_current()?;
        if epoch != self.epoch {
            return Err(crate::error(ErrorCode::Serialization));
        }
        Ok(())
    }
    /// Validate the exact pinned Catalog/operation relationship before the
    /// caller inspects a lookup operand. This is not independent use permission.
    pub fn validate_lookup(
        &self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        let phase = permit.phase();
        if !matches!(phase, PortPhase::Read | PortPhase::Write) || !self.objects.same_ledger(grant)
        {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.check(permit, epoch, phase)
    }
    /// Commit-only internal coordinator maintenance. Not user read permission.
    /// The coordinator must separately establish complete authorized copy scope.
    pub fn validate_maintenance(
        &self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        grant: &RequestGrant<'a>,
    ) -> Result<()> {
        if !self.objects.same_ledger(grant) {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.check(permit, epoch, PortPhase::Commit)
    }
    pub fn lookup_id_for_maintenance<'r>(
        &'r self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        id: ObjectId,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Option<DescriptorView<'r, 'p, 'a>>> {
        self.validate_maintenance(permit, epoch, grant)?;
        for object in self.objects.as_slice() {
            grant.consume_work(1)?;
            if object.id == id {
                return Ok(Some(self.view(object)));
            }
        }
        Ok(None)
    }
    pub(crate) fn by_name(
        &self,
        name: &str,
        grant: &mut RequestGrant<'_>,
    ) -> Result<Option<&Descriptor<'a>>> {
        for object in self.objects.as_slice() {
            grant.consume_work(1)?;
            if namespace::matches(object.name.as_bytes(), name.as_bytes(), grant)? {
                return Ok(Some(object));
            }
        }
        Ok(None)
    }
    fn view<'r>(&'r self, descriptor: &'r Descriptor<'a>) -> DescriptorView<'r, 'p, 'a> {
        DescriptorView {
            instance: &self.instance,
            context: self.context,
            descriptor,
            epoch: self.epoch,
        }
    }
    /// The supplied root MUST be the coordinator-retained coherent root, not a
    /// freshly selected root. This API checks only the catalog portion of the cut.
    pub fn lookup_id<'r>(
        &'r self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        id: ObjectId,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Option<DescriptorView<'r, 'p, 'a>>> {
        if permit.phase() != PortPhase::Read {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.validate_lookup(permit, epoch, grant)?;
        for object in self.objects.as_slice() {
            grant.consume_work(1)?;
            if object.id == id {
                return Ok(Some(self.view(object)));
            }
        }
        Ok(None)
    }
    /// Inert exact stable-reference selection on the retained read root.
    /// Does not issue an ObjectId, authenticate object policy, or enumerate
    /// names. Coordinator must preauthorize the explicit selection and check
    /// the observed descriptor before use.
    pub fn lookup_read_id_bytes<'r>(
        &'r self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        expected: [u8; 16],
        grant: &mut RequestGrant<'a>,
    ) -> Result<Option<DescriptorView<'r, 'p, 'a>>> {
        if permit.phase() != PortPhase::Read || expected == [0; 16] {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.validate_lookup(permit, epoch, grant)?;
        let mut found = None;
        for object in self.objects.as_slice() {
            grant.consume_work(1)?;
            if object.id.bytes() == expected && found.replace(self.view(object)).is_some() {
                return Err(crate::error(ErrorCode::Corrupt));
            }
        }
        Ok(found)
    }
    /// Exact independently selected local name on this retained read root.
    /// Compare the complete name inventory under the original grant so a
    /// match does not terminate the charged walk early. Return no enumeration,
    /// descriptor authority, or data visibility evidence.
    pub fn lookup_read_name_complete<'r>(
        &'r self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        name: &str,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Option<DescriptorView<'r, 'p, 'a>>> {
        if permit.phase() != PortPhase::Read {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.validate_lookup(permit, epoch, grant)?;
        namespace::validate(name, grant)?;
        let mut found = None;
        for object in self.objects.as_slice() {
            grant.consume_work(1)?;
            if namespace::matches(object.name.as_bytes(), name.as_bytes(), grant)?
                && found.replace(self.view(object)).is_some()
            {
                return Err(crate::error(ErrorCode::Corrupt));
            }
        }
        Ok(found)
    }

    pub fn lookup_name<'r>(
        &'r self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        name: &str,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Option<DescriptorView<'r, 'p, 'a>>> {
        if permit.phase() != PortPhase::Read {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.validate_lookup(permit, epoch, grant)?;
        namespace::validate(name, grant)?;
        Ok(self.by_name(name, grant)?.map(|object| self.view(object)))
    }
    /// In a writer, the coordinator chooses the already authorized overlay
    /// descriptor root and validates the Get/Scan action separately. The write
    /// permit alone never authorizes a read. These methods check only identity,
    /// exact captured epoch, original grant ledger and descriptor metadata.
    pub fn lookup_id_for_writer<'r>(
        &'r self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        id: ObjectId,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Option<DescriptorView<'r, 'p, 'a>>> {
        if permit.phase() != PortPhase::Write {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.validate_lookup(permit, epoch, grant)?;
        for object in self.objects.as_slice() {
            grant.consume_work(1)?;
            if object.id == id {
                return Ok(Some(self.view(object)));
            }
        }
        Ok(None)
    }
    pub fn lookup_name_for_writer<'r>(
        &'r self,
        permit: &OperationPermit<'_, 'a>,
        epoch: u64,
        name: &str,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Option<DescriptorView<'r, 'p, 'a>>> {
        if permit.phase() != PortPhase::Write {
            return Err(crate::error(ErrorCode::Denied));
        }
        self.validate_lookup(permit, epoch, grant)?;
        namespace::validate(name, grant)?;
        Ok(self.by_name(name, grant)?.map(|object| self.view(object)))
    }
}
