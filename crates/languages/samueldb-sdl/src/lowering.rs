//! Same-source inert handoff; no typed argument or owner API.
#[cfg(feature = "sdl0-q0")]
use crate::Parsed;
use samueldb_error::{ErrorCode, G1vError, OperationPhase};
use samueldb_language_api::Diagnostic;
#[cfg(feature = "sdl0-q0")]
use samueldb_language_api::LocalRead;
use samueldb_resource::RequestGrant;
#[cfg(feature = "sdl0-q0")]
impl<'s, 'g> Parsed<'s, 'g> {
    pub fn lower<'a>(
        &'a self,
        grant: &mut RequestGrant<'g>,
    ) -> Result<LocalRead<'a, 's>, Diagnostic<'s>> {
        if let Some(span) = self.order.or(self.limit) {
            return Err(Diagnostic::unsupported(span));
        }
        if !self.projection.same_ledger(grant) || !self.predicate.same_ledger(grant) {
            return Err(Diagnostic::resource(G1vError::refusal(
                ErrorCode::Denied,
                OperationPhase::Scope,
            )));
        }
        let work = u64::try_from(self.projection.as_slice().len())
            .ok()
            .and_then(|n| {
                u64::try_from(self.predicate.as_slice().len())
                    .ok()
                    .and_then(|m| n.checked_add(m))
            })
            .ok_or_else(|| {
                Diagnostic::resource(G1vError::checked_bound_overflow(OperationPhase::Admission))
            })?;
        grant.consume_work(work).map_err(Diagnostic::resource)?;
        LocalRead::from_syntax(
            self.source,
            self.relation,
            self.projection.as_slice(),
            self.predicate.as_slice(),
        )
        .ok_or_else(|| Diagnostic::syntax(self.relation.span))
    }
}

#[cfg(feature = "sdl-k1-local")]
impl<'s, 'g> crate::ParsedK1<'s, 'g> {
    pub fn lower<'a>(
        &'a self,
        grant: &mut RequestGrant<'g>,
    ) -> Result<&'a samueldb_language_api::LocalLookup<'s>, Diagnostic<'s>> {
        if !self.neutral.same_ledger(grant) {
            return Err(Diagnostic::resource(G1vError::refusal(
                ErrorCode::Denied,
                OperationPhase::Scope,
            )));
        }
        grant.consume_work(1).map_err(Diagnostic::resource)?;
        match self.neutral.as_slice() {
            [one] => Ok(one),
            _ => Err(Diagnostic::resource(G1vError::refusal(
                ErrorCode::InvalidValue,
                OperationPhase::Validation,
            ))),
        }
    }
}
