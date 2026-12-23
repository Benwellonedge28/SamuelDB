//! Exclusive consumed composition preflight, delivering only Core's exact
//! open context after current Registry/root/config/role revalidation.
//! Never calls a factory, owns a lease, or declares service ready.
use crate::{
    ports::provider_set::ProviderSet,
    profile::{negotiation, ProfileRequest},
    ReadinessReport,
};
use samueldb_core::database_builder::DurableOpenContext;
use samueldb_registry::{BootstrapAuthority, Registry, RegistryView};
use samueldb_resource::RequestGrant;
use samueldb_storage_api::{DurableConfig, MediaReview};

#[must_use]
pub struct PreparedAssembly<'h, 'a> {
    context: DurableOpenContext<'h, 'a>,
    request: ProfileRequest,
    providers: ProviderSet,
}
pub fn prepare_assembly<'h, 'a>(
    registry: &'h Registry<'a>,
    request: ProfileRequest,
    config: &DurableConfig,
    review: &MediaReview,
    grant: &mut RequestGrant<'a>,
) -> samueldb_error::Result<PreparedAssembly<'h, 'a>> {
    prepare_from_current_view(registry.view()?, request, config, review, grant)
}
/// Host can retain its exact ActiveBinding and bootstrap owner while
/// obtaining the same fresh view. No additional registry lease or factory.
pub fn prepare_bootstrap_assembly<'h, 'a>(
    owner: &BootstrapAuthority<'h, 'a>,
    request: ProfileRequest,
    config: &DurableConfig,
    review: &MediaReview,
    grant: &mut RequestGrant<'a>,
) -> samueldb_error::Result<PreparedAssembly<'h, 'a>> {
    prepare_from_current_view(owner.view()?, request, config, review, grant)
}
fn prepare_from_current_view<'h, 'a>(
    view: RegistryView<'h, 'a>,
    request: ProfileRequest,
    config: &DurableConfig,
    review: &MediaReview,
    grant: &mut RequestGrant<'a>,
) -> samueldb_error::Result<PreparedAssembly<'h, 'a>> {
    let context = negotiation::negotiate(view, request, grant)?;
    let providers = ProviderSet::bind(request, context.offer(), config, review)?;
    Ok(PreparedAssembly {
        context,
        request,
        providers,
    })
}
impl<'h, 'a> PreparedAssembly<'h, 'a> {
    pub fn report(&self) -> ReadinessReport {
        ReadinessReport::preflight()
    }
    /// Consume original proposal once and re-read actual current Registry.
    /// Core returns only its own validated context, no active binding or lease.
    pub fn into_core_context(
        self,
        registry: &'h Registry<'a>,
        request: ProfileRequest,
        config: &DurableConfig,
        review: &MediaReview,
        grant: &mut RequestGrant<'a>,
    ) -> samueldb_error::Result<DurableOpenContext<'h, 'a>> {
        self.into_current_view(registry.view()?, request, config, review, grant)
    }
    pub fn into_bootstrap_context(
        self,
        owner: &BootstrapAuthority<'h, 'a>,
        request: ProfileRequest,
        config: &DurableConfig,
        review: &MediaReview,
        grant: &mut RequestGrant<'a>,
    ) -> samueldb_error::Result<DurableOpenContext<'h, 'a>> {
        self.into_current_view(owner.view()?, request, config, review, grant)
    }
    fn into_current_view(
        self,
        view: RegistryView<'h, 'a>,
        request: ProfileRequest,
        config: &DurableConfig,
        review: &MediaReview,
        grant: &mut RequestGrant<'a>,
    ) -> samueldb_error::Result<DurableOpenContext<'h, 'a>> {
        if !self.request.exact(request) {
            return Err(crate::denied());
        }
        let context = negotiation::negotiate(view, request, grant)?;
        if !self.context.view().same_root(context.view())
            || self.context.view().generation() != context.view().generation()
            || self.context.offer() != context.offer()
        {
            return Err(crate::denied());
        }
        let providers = ProviderSet::bind(request, context.offer(), config, review)?;
        if !self.providers.same(&providers) {
            return Err(crate::denied());
        }
        Ok(context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ReadinessState;
    use samueldb_core::{
        context::DurableScope, database_builder::DurableOpenRequest, database_id::StoreId,
        version::DurableVersion,
    };
    use samueldb_registry::{
        D1cConformanceEvidence, Descriptor, LocalScope, RequestedProfile, ReviewedD1cStaticRecord,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_storage_api::{MediaFacts, MediaTuple};
    fn root<'a>(
        ledger: &'a ResourceLedger,
        descriptor: Descriptor,
        scope: LocalScope,
    ) -> Registry<'a> {
        let grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(
                        Dimension::MemoryBytes,
                        Registry::required_book_bytes(2).unwrap(),
                    )
                    .with(Dimension::WorkUnits, 2),
            ))
            .unwrap();
        let mut root = Registry::new(grant, 2).unwrap();
        {
            let mut owner = root.bootstrap().unwrap();
            let adapter = 17u8;
            let reviewed = ReviewedD1cStaticRecord::new(
                &adapter,
                descriptor,
                scope,
                D1cConformanceEvidence {
                    provider_qualification: [4; 32],
                    exact_identity: true,
                    fenced_writer: true,
                    recovery: true,
                    durable_barrier: true,
                    exact_cleanup: true,
                },
            );
            let approved = owner
                .prepare_d1c_static(&adapter, descriptor, scope, reviewed)
                .unwrap();
            let _binding = owner.bind_approved_static(approved, 0).unwrap();
        }
        root
    }
    #[test]
    fn actual_registry_and_core_context_exact_no_activation() {
        let budget = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 1_000_000);
        let ledger = ResourceLedger::new(budget);
        let descriptor = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
        let scope = LocalScope::from_reviewed_label([1; 16]);
        let root_a = root(&ledger, descriptor, scope);
        let root_b = root(&ledger, descriptor, scope);
        let ceiling = Quantities::ZERO.with(Dimension::WorkUnits, 100);
        let mut grant = ledger.admit(Estimate::known(ceiling)).unwrap();
        let request = ProfileRequest {
            profile: RequestedProfile::D1cId1,
            config_generation: 8,
            open: DurableOpenRequest {
                descriptor,
                expected_store: StoreId::new([1; 16]).unwrap(),
                scope: DurableScope::new([1; 16], [2; 16], 1).unwrap(),
                local_scope: scope,
                version: DurableVersion::mode3(),
                ceiling,
                child_capacity: 1,
            },
        };
        let media = MediaTuple {
            store: [1; 16],
            incarnation: 1,
            provider: [4; 32],
            generation: 1,
            fence: 1,
            namespace: 1,
        };
        let config = DurableConfig::mode3(media, 3).unwrap();
        let review = MediaReview::compare(
            media,
            MediaFacts {
                file: Some(media),
                parent: Some(media),
                writer: Some(media),
                replacement: Some(media),
            },
        )
        .unwrap();
        let proposal = prepare_assembly(&root_a, request, &config, &review, &mut grant).unwrap();
        assert_eq!(proposal.report().state(), ReadinessState::PreflightMatched);
        assert!(!proposal.report().ordinary_ready());
        assert_eq!(root_a.usage().unwrap().pending, 0);
        assert_eq!(root_a.usage().unwrap().adopted, 0);
        assert!(proposal
            .into_core_context(&root_b, request, &config, &review, &mut grant)
            .is_err());
        let proposal = prepare_assembly(&root_a, request, &config, &review, &mut grant).unwrap();
        assert!(proposal
            .into_core_context(
                &root_a,
                ProfileRequest {
                    config_generation: 9,
                    ..request
                },
                &config,
                &review,
                &mut grant
            )
            .is_err());
        assert!(prepare_assembly(
            &root_a,
            ProfileRequest {
                profile: RequestedProfile::G1V,
                ..request
            },
            &config,
            &review,
            &mut grant
        )
        .is_err());
        let wrong = MediaTuple { fence: 2, ..media };
        let wrong_config = DurableConfig::mode3(wrong, 3).unwrap();
        assert!(prepare_assembly(&root_a, request, &wrong_config, &review, &mut grant).is_err());
        let proposal = prepare_assembly(&root_a, request, &config, &review, &mut grant).unwrap();
        let context = proposal
            .into_core_context(&root_a, request, &config, &review, &mut grant)
            .unwrap();
        assert_eq!(context.offer().descriptor(), descriptor);
        assert_eq!(context.offer().generation(), 1);
        assert_eq!(root_a.usage().unwrap().pending, 0);
        assert_eq!(root_a.usage().unwrap().adopted, 0);
        grant.release_checked().unwrap();
        drop(root_a);
        drop(root_b);
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_bootstrap_owner_view_rejects_retirement_after_prepare() {
        let budget = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 1_000_000);
        let ledger = ResourceLedger::new(budget);
        let descriptor = Descriptor::local_d1c_id1([2; 32], [3; 32], [4; 32]);
        let scope = LocalScope::from_reviewed_label([1; 16]);
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(
                        Dimension::MemoryBytes,
                        Registry::required_book_bytes(2).unwrap(),
                    )
                    .with(Dimension::WorkUnits, 2),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 2).unwrap();
        let mut owner = registry.bootstrap().unwrap();
        let adapter = 17u8;
        let reviewed = ReviewedD1cStaticRecord::new(
            &adapter,
            descriptor,
            scope,
            D1cConformanceEvidence {
                provider_qualification: [4; 32],
                exact_identity: true,
                fenced_writer: true,
                recovery: true,
                durable_barrier: true,
                exact_cleanup: true,
            },
        );
        let approved = owner
            .prepare_d1c_static(&adapter, descriptor, scope, reviewed)
            .unwrap();
        let _binding = owner.bind_approved_static(approved, 0).unwrap();
        let ceiling = Quantities::ZERO.with(Dimension::WorkUnits, 100);
        let mut grant = ledger.admit(Estimate::known(ceiling)).unwrap();
        let request = ProfileRequest {
            profile: RequestedProfile::D1cId1,
            config_generation: 8,
            open: DurableOpenRequest {
                descriptor,
                expected_store: StoreId::new([1; 16]).unwrap(),
                scope: DurableScope::new([1; 16], [2; 16], 1).unwrap(),
                local_scope: scope,
                version: DurableVersion::mode3(),
                ceiling,
                child_capacity: 1,
            },
        };
        let m = MediaTuple {
            store: [1; 16],
            incarnation: 1,
            provider: [4; 32],
            generation: 1,
            fence: 1,
            namespace: 1,
        };
        let config = DurableConfig::mode3(m, 3).unwrap();
        let review = MediaReview::compare(
            m,
            MediaFacts {
                file: Some(m),
                parent: Some(m),
                writer: Some(m),
                replacement: Some(m),
            },
        )
        .unwrap();
        let exact = prepare_bootstrap_assembly(&owner, request, &config, &review, &mut grant)
            .unwrap()
            .into_bootstrap_context(&owner, request, &config, &review, &mut grant)
            .unwrap();
        assert_eq!(exact.offer().generation(), 1);
        let stale =
            prepare_bootstrap_assembly(&owner, request, &config, &review, &mut grant).unwrap();
        assert_eq!(owner.retire(1).unwrap(), 2);
        assert!(stale
            .into_bootstrap_context(&owner, request, &config, &review, &mut grant)
            .is_err());
        assert_eq!(owner.usage().unwrap().pending, 0);
        assert_eq!(owner.usage().unwrap().adopted, 0);
        grant.release_checked().unwrap();
    }
}
