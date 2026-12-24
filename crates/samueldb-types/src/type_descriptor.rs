//! Exact profile-local descriptor and operation role qualification. It proves
//! structural admissibility only; current permission remains with the caller.

use crate::{DeclaredType, TypeVersion};
use samueldb_core::capability::{Capability, EffectiveCapabilities};
use samueldb_error::Result;
use samueldb_registry::{RequestedProfile, Role, StaticEdition};

/// Inert owner-projected reviewed static profile identity; not a live lease.
/// The caller must retain original live scope and authorization independently.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TypeContext {
    effective: EffectiveCapabilities,
    version: TypeVersion,
}
impl TypeContext {
    pub fn from_effective(effective: EffectiveCapabilities) -> Result<Self> {
        // G1-V EffectiveCapabilities is not durable evidence.
        let selected = cfg!(feature = "g1-v")
            && effective.profile() == RequestedProfile::G1V
            && effective.descriptor().role() == Role::LocalEnginePort
            && effective.descriptor().edition() == StaticEdition::G1V;
        if !selected
            || !effective.supports(Capability::TypedRead)
            || !effective.supports(Capability::ExactKeys)
        {
            return Err(crate::unsupported());
        }
        Ok(Self {
            effective,
            version: TypeVersion::from_effective(effective)?,
        })
    }
    /// Separate the volatile allocator from a checked structural durable context.
    pub fn is_volatile(self) -> bool {
        self.effective.profile() == RequestedProfile::G1V
    }
    pub const fn effective(self) -> EffectiveCapabilities {
        self.effective
    }
    pub const fn version(self) -> TypeVersion {
        self.version
    }
}

/// These roles do not authorize operations. An explicit Null belongs only to a
/// nullable Field; Key and standalone KV require a non-null canonical scalar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypeRole {
    Key,
    KvValue,
    Field { nullable: bool },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TypeDescriptor {
    context: TypeContext,
    declared: DeclaredType,
    role: TypeRole,
}
impl TypeDescriptor {
    /// Decode an existing profile-local code only under exact reviewed context.
    pub fn resolve(context: TypeContext, code: u8, role: TypeRole) -> Result<Self> {
        let declared = DeclaredType::decode(code)?;
        Self::bind(context, declared, role)
    }
    /// Assign the checked structural role without any permission or ID issuance.
    pub fn bind(context: TypeContext, declared: DeclaredType, role: TypeRole) -> Result<Self> {
        if role == TypeRole::Key && !declared.supports_key() {
            return Err(crate::unsupported());
        }
        Ok(Self {
            context,
            declared,
            role,
        })
    }
    pub const fn context(self) -> TypeContext {
        self.context
    }
    pub const fn declared(self) -> DeclaredType {
        self.declared
    }
    pub const fn role(self) -> TypeRole {
        self.role
    }
    pub const fn allows_null(self) -> bool {
        matches!(self.role, TypeRole::Field { nullable: true })
    }
}

/// Structural typed binding borrowed from the exact original D1C-ID1 attempt.
/// Caller supplies an independently admitted descriptor role/domain. This
/// checks only structural shape under the live attempt, never actual catalog
/// layout, field ownership, admission, or permission. No provider/codec.
/// ```compile_fail
/// use samueldb_types::{DurableTypeDescriptor,DeclaredType,TypeRole};
/// let forged = DurableTypeDescriptor { attempt: (), declared: DeclaredType::Integer, role:TypeRole::Key };
/// ```
#[cfg(feature = "d1c-id1")]
pub struct DurableTypeDescriptor<'s, 'p, 'a> {
    attempt: &'s samueldb_core::context::DurableAttempt<'p, 'a>,
    declared: DeclaredType,
    role: TypeRole,
}
#[cfg(feature = "d1c-id1")]
impl<'s, 'p, 'a> DurableTypeDescriptor<'s, 'p, 'a> {
    pub fn bind(
        attempt: &'s samueldb_core::context::DurableAttempt<'p, 'a>,
        declared: DeclaredType,
        role: TypeRole,
    ) -> Result<Self> {
        use samueldb_core::context::DurablePhase;
        attempt.validate_current()?;
        if !attempt.capabilities()?.effective() || matches!(attempt.phase(), DurablePhase::Resolve)
        {
            return Err(crate::unsupported());
        }
        if role == TypeRole::Key && !declared.supports_key() {
            return Err(crate::unsupported());
        }
        Ok(Self {
            attempt,
            declared,
            role,
        })
    }
    pub const fn declared(&self) -> DeclaredType {
        self.declared
    }
    pub const fn role(&self) -> TypeRole {
        self.role
    }
    pub const fn allows_null(&self) -> bool {
        matches!(self.role, TypeRole::Field { nullable: true })
    }
    pub const fn version(&self) -> TypeVersion {
        TypeVersion::durable_id1()
    }
    pub fn revalidate(&self, grant: &samueldb_core::RequestGrant<'a>) -> Result<()> {
        self.attempt.validate_current()?;
        if !self.attempt.same_ledger(grant) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        Ok(())
    }
    pub(crate) fn validates_backing(&self, value: &crate::Value<'a>) -> bool {
        value.matches_attempt(self.attempt.lineage())
    }
}

/// Structural historical fixture per-field domain bound to one exact original
/// Core history attempt. Not ordinary DurableTypeDescriptor or catalog authority.
#[cfg(feature = "history-comparison-fixture")]
pub struct HistoricalFixtureTypeDescriptor<'s, 'p, 'a> {
    attempt: &'s samueldb_core::HistoryFixtureAttempt<'s, 'p, 'a>,
    field: [u8; 16],
    declared: DeclaredType,
    nullable: bool,
}
#[cfg(feature = "history-comparison-fixture")]
impl<'s, 'p, 'a> HistoricalFixtureTypeDescriptor<'s, 'p, 'a> {
    pub fn bind(
        attempt: &'s samueldb_core::HistoryFixtureAttempt<'s, 'p, 'a>,
        field: [u8; 16],
        declared: DeclaredType,
        nullable: bool,
        g: &mut samueldb_core::RequestGrant<'a>,
    ) -> Result<Self> {
        attempt.validate_current(g)?;
        let mut matches = 0u64;
        for id in attempt.point().projection {
            g.consume_work(1)?;
            if *id == field {
                matches = matches.checked_add(1).ok_or_else(crate::invalid)?;
            }
        }
        if matches != 1 || field == [0; 16] {
            return Err(crate::invalid());
        }
        attempt.validate_current(g)?;
        Ok(Self {
            attempt,
            field,
            declared,
            nullable,
        })
    }
    pub fn check(
        &self,
        field: [u8; 16],
        declared: DeclaredType,
        nullable: bool,
        lineage: samueldb_core::AttemptLineage<'a>,
        g: &samueldb_core::RequestGrant<'a>,
    ) -> Result<()> {
        self.attempt.validate_current(g)?;
        if self.field != field
            || self.declared != declared
            || self.nullable != nullable
            || !lineage.matches_grant(g)
        {
            return Err(crate::invalid());
        }
        Ok(())
    }
    pub(crate) fn validate(
        &self,
        value: &crate::Value<'a>,
        g: &mut samueldb_core::RequestGrant<'a>,
    ) -> Result<()> {
        self.attempt.validate_current(g)?;
        g.consume_work(1)?;
        if !value.matches_attempt(self.attempt.lineage())
            || match value.declared_type() {
                None => !self.nullable,
                Some(t) => t != self.declared,
            }
        {
            return Err(crate::invalid());
        }
        self.attempt.validate_current(g)
    }
    pub(crate) fn check_pair(
        &self,
        other: &Self,
        left: &samueldb_core::RequestGrant<'a>,
        right: &samueldb_core::RequestGrant<'a>,
    ) -> Result<()> {
        self.attempt.validate_current(left)?;
        other.attempt.validate_current(right)?;
        if !self
            .attempt
            .identity()
            .same_instance(other.attempt.identity())
            || self.attempt.scope() != other.attempt.scope()
            || self.field != other.field
            || self.declared != other.declared
            || self.nullable != other.nullable
            || self.attempt.lineage().matches_grant(right)
            || other.attempt.lineage().matches_grant(left)
        {
            return Err(crate::invalid());
        }
        Ok(())
    }
}
