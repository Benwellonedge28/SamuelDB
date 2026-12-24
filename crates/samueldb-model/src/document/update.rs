//! Ordered existing scalar Set only, complete independently owned replacement.
use super::fixture::check;
use super::path::resolve_for;
use super::{Document, DocumentBasis, PathPermission, PathStep, PathUse};
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{DocKind, DocValue, DocView, Presence, TypeDescriptor, Value};

pub struct Set<'v, 'a> {
    pub route: &'v [PathStep<'v, 'a>],
    pub replacement: &'v Value<'a>,
}
pub struct SetProposal<'v, 'a> {
    basis: DocumentBasis,
    value: DocValue<'v, 'a>,
}
impl<'v, 'a> SetProposal<'v, 'a> {
    pub fn basis(&self) -> DocumentBasis {
        self.basis
    }
    pub fn value(&self) -> &DocValue<'v, 'a> {
        &self.value
    }
    pub fn release_checked(self) -> Result<()> {
        self.value.release_checked()
    }
}
pub fn propose_set<'v, 'a>(
    doc: &Document<'v, 'a>,
    expected: DocumentBasis,
    steps: &[Set<'v, 'a>],
    permissions: &[PathPermission<'_, 'a>],
    index_type: TypeDescriptor,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<SetProposal<'v, 'a>> {
    check(g, c)?;
    if expected != doc.basis() || steps.is_empty() {
        return Err(crate::invalid());
    }
    let mut slots =
        g.try_retained_vector(u64::try_from(steps.len()).map_err(|_| crate::exhausted())?)?;
    let stage = (|| {
        for step in steps {
            check(g, c)?;
            if step.route.is_empty() || !step.replacement.same_ledger(g) {
                return Err(crate::invalid());
            }
            let Presence::Present(view) =
                resolve_for(doc, step.route, permissions, index_type, PathUse::Set, g, c)?
            else {
                return Err(crate::invalid());
            };
            if view.descriptor().kind() != DocKind::Scalar {
                return Err(crate::invalid());
            }
            // Validate every replacement, including superseded earlier operations.
            view.descriptor()
                .validate_scalar_replacement(step.replacement, g)?;
            let mut found = false;
            for pair in slots.as_mut_slice() {
                check(g, c)?;
                let pair: &mut (DocView<'v, 'a>, &Value<'a>) = pair;
                if pair.0.same_node(view) {
                    pair.1 = step.replacement;
                    found = true;
                    break;
                }
            }
            if !found {
                slots
                    .try_push_owned((view, step.replacement))
                    .map_err(|_| crate::exhausted())?;
            }
        }
        let mut ck = || {
            if c.load(Ordering::Acquire) {
                Err(samueldb_error::G1vError::refusal(
                    samueldb_error::ErrorCode::Cancelled,
                    samueldb_error::OperationPhase::Validation,
                ))
            } else {
                Ok(())
            }
        };
        doc.value()
            .rebuild_scalar_slots(slots.as_slice(), g, &mut ck)
    })();
    let settled = slots.release_checked();
    if let Err(e) = settled {
        if let Ok(v) = stage {
            v.release_checked()?
        }
        return Err(e);
    }
    let value = stage?;
    if let Err(e) = check(g, c) {
        value.release_checked()?;
        return Err(e);
    }
    Ok(SetProposal {
        basis: expected,
        value,
    })
}

#[cfg(all(
    test,
    feature = "model-fixture-verification",
    feature = "model-doc1-set-proposal"
))]
#[path = "../../../../tests/integration/typed_document_patch.rs"]
mod verification;
