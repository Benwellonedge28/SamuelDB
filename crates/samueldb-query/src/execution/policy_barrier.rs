//! Query's private structural phase after Transaction-owned field authority.
//! No Boolean here can replace Security admission or Core's final current
//! scope/clock/attempt check at actual transfer.
use crate::{logical_plan::LogicalPlan, statement::FieldManifest, validation::StructuralBinding};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;
use samueldb_types::RecordLayout;

pub(crate) fn bind<'m, 's, 'v, 'p, 'a, 'r, 'h>(
    manifest: &'m FieldManifest<'s, 'v, 'p, 'a>,
    layout: &'r RecordLayout<'h, 'a, 'r>,
    grant: &mut RequestGrant<'a>,
) -> Result<StructuralBinding<'m, 's, 'v, 'p, 'a, 'r, 'h>> {
    StructuralBinding::derive(manifest, layout, grant)
}

/// Reject structural drift before opening the original owner scanner; no
/// second lookup or authorization callback. The exact owner still controls
/// source and final publication, including concurrent invalidation.
pub(crate) fn check_plan<'a>(
    plan: &LogicalPlan<'_, '_, 'a>,
    layout: &RecordLayout<'_, 'a, '_>,
    grant: &mut RequestGrant<'a>,
) -> Result<()> {
    grant.consume_work(1)?;
    if !plan.layout().same_layout(layout.identity()) || plan.primary() != layout.primary() {
        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
    }
    Ok(())
}
