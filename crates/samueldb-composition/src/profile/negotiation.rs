//! Exact current Registry owner offer delegates mode/role checks to Core.
//! No alternate profile, capability reduction or host factory selection.
use super::ProfileRequest;
use samueldb_core::database_builder::DurableOpenContext;
use samueldb_registry::{RegistryView, RequestedProfile};
use samueldb_resource::RequestGrant;
pub(crate) fn negotiate<'h, 'a>(
    view: RegistryView<'h, 'a>,
    request: ProfileRequest,
    grant: &mut RequestGrant<'a>,
) -> samueldb_error::Result<DurableOpenContext<'h, 'a>> {
    if request.profile != RequestedProfile::D1cId1 {
        return Err(crate::unsupported());
    }
    request.open.version.validate()?;
    DurableOpenContext::validate(view, request.open, grant)
}
