//! EXT-OPAQUE1 private registered bytes carrier with exact provenance.
//! No provider execution, key ordering, semantic comparison, or public type.
use crate::CheckedBytes;
use samueldb_core::RequestGrant;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
type Id = [u8; 16];
#[derive(Clone, Copy, PartialEq, Eq)]
struct Registration {
    scope: Id,
    tenant: Id,
    type_id: Id,
    edition: u64,
    profile: Id,
    purpose: Id,
    opaque_allowed: bool,
}
struct OpaqueCarrier<'s, 'a> {
    registration: &'s Registration,
    provenance: Id,
    bytes: CheckedBytes<'a>,
}
fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
impl Registration {
    fn validate(&self) -> Result<()> {
        if self.edition == 0
            || [
                self.scope,
                self.tenant,
                self.type_id,
                self.profile,
                self.purpose,
            ]
            .contains(&[0; 16])
        {
            return Err(crate::invalid());
        }
        if !self.opaque_allowed {
            return Err(denied());
        }
        Ok(())
    }
}
impl<'s, 'a> OpaqueCarrier<'s, 'a> {
    fn new(
        registration: &'s Registration,
        expected: &Registration,
        provenance: Id,
        payload: &[u8],
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        g.consume_work(1)?;
        registration.validate()?;
        if registration != expected {
            return Err(denied());
        }
        if provenance == [0; 16] {
            return Err(crate::invalid());
        }
        let bytes = CheckedBytes::from_bytes(payload, g)?;
        if let Err(e) = ck() {
            bytes.release_checked()?;
            return Err(e);
        }
        Ok(Self {
            registration,
            provenance,
            bytes,
        })
    }
    fn access(
        &self,
        registration: &Registration,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<(&Registration, Id, &[u8])> {
        ck()?;
        g.consume_work(1)?;
        registration.validate()?;
        if self.registration != registration {
            return Err(denied());
        }
        ck()?;
        Ok((self.registration, self.provenance, self.bytes.as_bytes()))
    }
    fn copy<'b>(
        &self,
        registration: &'s Registration,
        g: &mut RequestGrant<'b>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<OpaqueCarrier<'s, 'b>> {
        let (_, provenance, _) = self.access(registration, g, ck)?;
        let bytes = self.bytes.copy_charged(g)?;
        if let Err(e) = ck() {
            bytes.release_checked()?;
            return Err(e);
        }
        Ok(OpaqueCarrier {
            registration,
            provenance,
            bytes,
        })
    }
    fn release_checked(self) -> Result<()> {
        self.bytes.release_checked()
    }
}
