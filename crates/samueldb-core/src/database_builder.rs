//! Effect-free validation of the explicit G1-V candidate against the original
//! registry view. No provider calls or authority issuance by this builder.
use crate::capability::{negotiate, CapabilityRequest, NegotiatedCapabilities};
use crate::context::LocalContext;
use crate::version::{negotiate_version, SoftwareRelease, VersionReport, VersionRequest};
use samueldb_error::{G1vError, OperationPhase, Result};
use samueldb_registry::RegistryView;
use samueldb_resource::{Quantities, RequestGrant};

pub struct DatabaseBuilder;
pub struct ValidatedOpenContext<'h, 'a, 'c> {
    view: RegistryView<'h, 'a>,
    local: LocalContext,
    capabilities: NegotiatedCapabilities<'c>,
    version: VersionReport,
    ceiling: Quantities,
    child_capacity: u64,
}
impl DatabaseBuilder {
    /// Independent host supplies bounded cleanup-record capacity for this
    /// attempt, not a semantic limitation of the database.
    pub fn validate<'h, 'a, 'c>(
        view: RegistryView<'h, 'a>,
        local: LocalContext,
        request: CapabilityRequest<'c>,
        ceiling: Quantities,
        child_capacity: u64,
        grant: &mut RequestGrant<'a>,
    ) -> Result<ValidatedOpenContext<'h, 'a, 'c>> {
        Self::validate_with_version(
            view,
            local,
            request,
            VersionRequest::local_g1v(SoftwareRelease {
                major: 0,
                minor: 1,
                patch: 0,
            }),
            ceiling,
            child_capacity,
            grant,
        )
    }
    pub fn validate_with_version<'h, 'a, 'c>(
        view: RegistryView<'h, 'a>,
        local: LocalContext,
        request: CapabilityRequest<'c>,
        version_request: VersionRequest,
        ceiling: Quantities,
        child_capacity: u64,
        grant: &mut RequestGrant<'a>,
    ) -> Result<ValidatedOpenContext<'h, 'a, 'c>> {
        if !grant.held().fits(ceiling) {
            return Err(G1vError::budget_exceeded(OperationPhase::Admission));
        }
        let capabilities = negotiate(request, local.scope(), &view, grant)?;
        let version = negotiate_version(version_request, capabilities.effective().descriptor())?;
        Ok(ValidatedOpenContext {
            view,
            local,
            capabilities,
            version,
            ceiling,
            child_capacity,
        })
    }
}
impl<'h, 'a, 'c> ValidatedOpenContext<'h, 'a, 'c> {
    pub const fn view(&self) -> &RegistryView<'h, 'a> {
        &self.view
    }
    pub const fn local(&self) -> LocalContext {
        self.local
    }
    pub const fn capabilities(&self) -> &NegotiatedCapabilities<'c> {
        &self.capabilities
    }
    pub const fn version(&self) -> VersionReport {
        self.version
    }
    pub const fn ceiling(&self) -> Quantities {
        self.ceiling
    }
    pub const fn child_capacity(&self) -> u64 {
        self.child_capacity
    }
}

#[cfg(feature = "d1c-id1")]
use crate::{context::DurableScope, database_id::StoreId, version::DurableVersion};
#[cfg(feature = "d1c-id1")]
use samueldb_registry::{
    Descriptor, LocalScope, Offer, Request, RequestedProfile, Role, StaticEdition,
};
#[cfg(feature = "d1c-id1")]
pub struct DurableOpenContext<'h, 'a> {
    pub(crate) view: RegistryView<'h, 'a>,
    pub(crate) offer: Offer,
    pub(crate) descriptor: Descriptor,
    pub(crate) store: StoreId,
    pub(crate) scope: DurableScope,
    pub(crate) version: DurableVersion,
    pub(crate) ceiling: Quantities,
    pub(crate) child_capacity: u64,
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub struct DurableOpenRequest {
    pub descriptor: Descriptor,
    pub expected_store: StoreId,
    pub scope: DurableScope,
    pub local_scope: LocalScope,
    pub version: DurableVersion,
    pub ceiling: Quantities,
    pub child_capacity: u64,
}
#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurableOpenContext<'h, 'a> {
    pub fn validate(
        view: RegistryView<'h, 'a>,
        request: DurableOpenRequest,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        request.version.validate()?;
        if request.descriptor.edition() != StaticEdition::D1cId1
            || request.descriptor.role() != Role::LocalDurableEnginePort
            || request.descriptor.specialization().is_some()
            || request.descriptor.provider_qualification() == [0; 32]
        {
            return Err(G1vError::refusal(
                samueldb_error::ErrorCode::Unsupported,
                OperationPhase::Admission,
            ));
        }
        if !grant.held().fits(request.ceiling) {
            return Err(G1vError::budget_exceeded(OperationPhase::Admission));
        }
        grant.consume_work(1)?;
        let offer = view.negotiate(Request {
            profile: RequestedProfile::D1cId1,
            role: Role::LocalDurableEnginePort,
            scope: request.local_scope,
        })?;
        if offer.descriptor() != request.descriptor {
            return Err(G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                OperationPhase::Scope,
            ));
        }
        Ok(Self {
            view,
            offer,
            descriptor: request.descriptor,
            store: request.expected_store,
            scope: request.scope,
            version: request.version,
            ceiling: request.ceiling,
            child_capacity: request.child_capacity,
        })
    }
    pub const fn offer(&self) -> Offer {
        self.offer
    }
    pub const fn view(&self) -> &RegistryView<'h, 'a> {
        &self.view
    }
}
