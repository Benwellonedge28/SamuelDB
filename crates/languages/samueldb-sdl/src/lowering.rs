//! Same-source inert handoff; no typed argument or owner API.
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
use crate::Parsed;
use samueldb_error::{ErrorCode, G1vError, OperationPhase};
use samueldb_language_api::Diagnostic;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
use samueldb_language_api::LocalRead;
use samueldb_resource::RequestGrant;
#[cfg(any(feature = "sdl0-q0", feature = "sdl-fmt1-q0-syntax"))]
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

#[cfg(any(
    feature = "sdl-media1-syntax",
    feature = "sdl-mediaq1-syntax",
    feature = "sdl-tensor1-syntax",
    feature = "sdl-v1-syntax",
    feature = "sdl-sp1-syntax",
    feature = "sdl-t1-syntax",
    feature = "sdl-stream1-syntax",
    feature = "sdl-ts1-syntax",
    feature = "sdl-g1-syntax",
    feature = "sdl-d1-syntax",
    feature = "sdl-pol1-syntax",
    feature = "sdl-w1-syntax"
))]
impl<
        's,
        'g,
        T: Copy + samueldb_language_api::SourceBound<'s>,
        E: Copy + samueldb_language_api::SourceBound<'s>,
    > crate::ParsedSyntax<'s, 'g, T, E>
{
    pub fn lower<'a>(
        &'a self,
        grant: &mut RequestGrant<'g>,
    ) -> Result<samueldb_language_api::SyntaxView<'a, 's, T, E>, Diagnostic<'s>> {
        if !self.shape.same_ledger(grant)
            || !self.projection.same_ledger(grant)
            || !self.predicate.same_ledger(grant)
            || !self.extra.same_ledger(grant)
        {
            return Err(Diagnostic::resource(G1vError::refusal(
                ErrorCode::Denied,
                OperationPhase::Scope,
            )));
        }
        let work = 1usize
            .checked_add(self.projection.as_slice().len())
            .and_then(|x| x.checked_add(self.predicate.as_slice().len()))
            .and_then(|x| x.checked_add(self.extra.as_slice().len()))
            .and_then(|x| u64::try_from(x).ok())
            .ok_or_else(|| {
                Diagnostic::resource(G1vError::checked_bound_overflow(OperationPhase::Admission))
            })?;
        grant.consume_work(work).map_err(Diagnostic::resource)?;
        let [shape] = self.shape.as_slice() else {
            return Err(Diagnostic::resource(G1vError::refusal(
                ErrorCode::InvalidValue,
                OperationPhase::Validation,
            )));
        };
        samueldb_language_api::SyntaxView::from_syntax(
            self.source,
            shape,
            self.projection.as_slice(),
            self.predicate.as_slice(),
            self.extra.as_slice(),
        )
        .ok_or_else(|| {
            Diagnostic::resource(G1vError::refusal(
                ErrorCode::InvalidValue,
                OperationPhase::Validation,
            ))
        })
    }
}
#[cfg(feature = "sdl-w1-syntax")]
mod write;
