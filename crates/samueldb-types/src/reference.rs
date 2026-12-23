//! REF-CARRIER1 exact local fixture reference identity; never dereference or
//! imply target existence. Scope/registration remains an outer owner.
use samueldb_core::RequestGrant;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
type Id = [u8; 16];
#[derive(Clone, Copy, PartialEq, Eq)]
struct Binding {
    scope: Id,
    tenant: Id,
    incarnation: Id,
    origin: Id,
    edition: u64,
    class: Id,
    purpose: Id,
}
#[derive(Clone, Copy)]
struct Coordinates {
    binding: Binding,
    target: Id,
}
// The original admitted registration is borrowed, never inferred from
// coordinates. The outer admission checkpoint carries current permission.
struct LogicalReference<'s> {
    registration: &'s Binding,
    coordinates: Coordinates,
}
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
impl Binding {
    fn validate(&self) -> Result<()> {
        if self.edition == 0
            || [
                self.scope,
                self.tenant,
                self.incarnation,
                self.origin,
                self.class,
                self.purpose,
            ]
            .contains(&[0; 16])
        {
            return Err(crate::invalid());
        }
        Ok(())
    }
}
impl<'s> LogicalReference<'s> {
    fn new(
        registration: &'s Binding,
        coordinates: Coordinates,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        registration.validate()?;
        coordinates.binding.validate()?;
        if *registration != coordinates.binding {
            return Err(denied());
        }
        if coordinates.target == [0; 16] {
            return Err(crate::invalid());
        }
        ck()?;
        Ok(Self {
            registration,
            coordinates,
        })
    }
    fn access(
        &self,
        registration: &Binding,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<&Coordinates> {
        ck()?;
        g.consume_work(1)?;
        if self.registration != registration {
            return Err(denied());
        }
        ck()?;
        Ok(&self.coordinates)
    }
    fn copy(
        &self,
        registration: &'s Binding,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        Self::new(registration, *self.access(registration, g, ck)?, g, ck)
    }
    fn same_identity(
        &self,
        other: &Self,
        registration: &Binding,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<bool> {
        let a = self.access(registration, g, ck)?;
        let b = other.access(registration, g, ck)?;
        g.consume_work(1)?;
        let result = a.target == b.target;
        ck()?;
        Ok(result)
    }
}
