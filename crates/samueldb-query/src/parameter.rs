//! Frozen, exact, one-operation typed parameters; not a permission or plan.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;
use samueldb_types::{DeclaredType, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Domain {
    pub declared: DeclaredType,
    pub nullable: bool,
}
impl Domain {
    pub(crate) fn validate(self, value: &Value<'_>) -> Result<()> {
        match value.declared_type() {
            Some(ty) if ty == self.declared => Ok(()),
            None if self.nullable => Ok(()),
            _ => Err(invalid()),
        }
    }
}
pub struct Argument<'v, 'a> {
    pub slot: u64,
    pub domain: Domain,
    pub value: &'v Value<'a>,
}
/// Host-owned exact SDL parameter binding; name excludes the dollar prefix.
/// The carrier never stores these typed values.
#[cfg(any(feature = "sdl0-q0", feature = "sdl-k1-local"))]
pub struct NamedArgument<'v, 'a> {
    pub name: &'v str,
    pub domain: Domain,
    pub value: &'v Value<'a>,
}
pub(crate) struct FrozenParameters<'v, 'a> {
    args: &'v [Argument<'v, 'a>],
}
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
pub(crate) fn count(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| G1vError::checked_bound_overflow(OperationPhase::Admission))
}
impl<'v, 'a> FrozenParameters<'v, 'a> {
    pub(crate) fn bind(
        expected: &[Domain],
        supplied: &'v [Argument<'v, 'a>],
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if expected.len() != supplied.len() {
            return Err(invalid());
        }
        for (i, (domain, arg)) in expected.iter().zip(supplied).enumerate() {
            grant.consume_work(1)?;
            let slot = count(i)?.checked_add(1).ok_or_else(invalid)?;
            if slot != arg.slot || *domain != arg.domain {
                return Err(invalid());
            }
            if !arg.value.same_ledger(grant) {
                return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
            }
            domain.validate(arg.value)?;
        }
        Ok(Self { args: supplied })
    }
    pub(crate) fn get(&self, slot: u64) -> Result<(Domain, &'v Value<'a>)> {
        let i = usize::try_from(slot.checked_sub(1).ok_or_else(invalid)?).map_err(|_| invalid())?;
        self.args
            .get(i)
            .map(|arg| (arg.domain, arg.value))
            .ok_or_else(invalid)
    }
    pub(crate) fn len(&self) -> usize {
        self.args.len()
    }
    pub(crate) fn check_owners(&self, grant: &mut RequestGrant<'a>) -> Result<()> {
        for arg in self.args {
            grant.consume_work(1)?;
            if !arg.value.same_ledger(grant) {
                return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
            }
        }
        Ok(())
    }
}
