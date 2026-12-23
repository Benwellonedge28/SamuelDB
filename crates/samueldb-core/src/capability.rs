//! # Ownership
//! Native G1-V negotiation of a complete explicit capability request against a
//! single borrowed registry observation.
//! # Does not own
//! Provider qualification, live authority, Ready, initialization or durability.
//! # Invariants
//! No weaker profile fallback; unsupported required operations refuse before
//! provider initialization. Optional requests retain their exact presence/absence.
//! # Integration
//! Request + registry view -> inert negotiation result -> same-view lease admission.
//! # Resource safety
//! Borrowed request lists; checked work admission, no allocation or callbacks.

use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_registry::{
    Descriptor, LocalScope, Offer, RegistryView, Request, RequestedProfile, Role,
};
use samueldb_resource::RequestGrant;

fn refusal(code: ErrorCode) -> G1vError {
    G1vError::refusal(code, OperationPhase::Admission)
}

/// Native labels only; no public format or scope identity is assigned here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Capability {
    Volatile,
    TypedRead,
    TypedWrite,
    ExactKeys,
    Durability,
    Network,
    Protected,
    Sql,
    Sdl,
    ExportedRetryIdentity,
    Composite,
    TypedQuery,
    OrderedQuery,
    /// An unrecognized requested identity. Preserved in optional reports;
    /// an unknown identity never grants an operation.
    Unknown(u64),
}

impl Capability {
    const fn supported_g1v(self) -> bool {
        matches!(
            self,
            Self::Volatile | Self::TypedRead | Self::TypedWrite | Self::ExactKeys
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CapabilityRequest<'a> {
    pub profile: RequestedProfile,
    pub required: &'a [Capability],
    pub optional: &'a [Capability],
}

impl<'a> CapabilityRequest<'a> {
    pub const fn volatile(required: &'a [Capability], optional: &'a [Capability]) -> Self {
        Self {
            profile: RequestedProfile::G1V,
            required,
            optional,
        }
    }
}

/// Inert exact selected capability projection. Not permission, provider readiness,
/// a live port, or a commit receipt. No public constructor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EffectiveCapabilities {
    descriptor: Descriptor,
    generation: u64,
    scope: LocalScope,
    typed_query: bool,
}

impl EffectiveCapabilities {
    pub const fn supports(self, capability: Capability) -> bool {
        capability.supported_g1v()
            || (matches!(capability, Capability::TypedQuery) && self.typed_query)
    }

    /// Inert exact registered descriptor class, not authorization and not an
    /// assertion that the caller requested TypedQuery.
    pub const fn is_q0_projection_reference(self) -> bool {
        matches!(
            self.descriptor.specialization(),
            Some(samueldb_registry::StaticSpecialization::Q0Reference { .. })
        )
    }

    /// Distinct reviewed aggregate descriptor class; ordinary projection
    /// descriptors never match. Runtime query admission is still independent.
    pub const fn is_q0_aggregate_reference(self) -> bool {
        matches!(
            self.descriptor.specialization(),
            Some(samueldb_registry::StaticSpecialization::Q0AggregateReference { .. })
        )
    }

    /// Inert exact descriptor class for separately reviewed grouped reference.
    /// Neither a requested TypedQuery nor permission is inferred from this label.
    pub const fn is_q0_grouped_reference(self) -> bool {
        matches!(
            self.descriptor.specialization(),
            Some(samueldb_registry::StaticSpecialization::Q0GroupedReference { .. })
        )
    }

    /// Inert exact descriptor class for separately reviewed ordered reference.
    /// Neither a requested TypedQuery nor permission is inferred from this label.
    pub const fn is_q0_ordered_reference(self) -> bool {
        matches!(
            self.descriptor.specialization(),
            Some(samueldb_registry::StaticSpecialization::Q0OrderedReference { .. })
        )
    }

    /// Inert exact registered two-role join reference class, not permission.
    pub const fn is_q0_join_reference(self) -> bool {
        matches!(
            self.descriptor.specialization(),
            Some(samueldb_registry::StaticSpecialization::Q0JoinReference { .. })
        )
    }

    /// Inert exact registered point reference class, not permission or activation.
    pub const fn is_k1_point_reference(self) -> bool {
        matches!(
            self.descriptor.specialization(),
            Some(samueldb_registry::StaticSpecialization::K1PointReference { .. })
        )
    }

    pub const fn descriptor(self) -> Descriptor {
        self.descriptor
    }

    pub const fn generation(self) -> u64 {
        self.generation
    }

    pub const fn scope(self) -> LocalScope {
        self.scope
    }

    pub const fn profile(self) -> RequestedProfile {
        RequestedProfile::G1V
    }
}

/// A complete negotiation refers only to the original registry observation and
/// requested lists. Consumers must obtain and adopt a genuine counted lease
/// against that same borrowed registry view; this result is not that lease.
#[derive(Clone, Copy, Debug)]
pub struct NegotiatedCapabilities<'a> {
    offer: Offer,
    effective: EffectiveCapabilities,
    optional: &'a [Capability],
}

impl<'a> NegotiatedCapabilities<'a> {
    pub const fn offer(&self) -> Offer {
        self.offer
    }

    pub const fn effective(&self) -> EffectiveCapabilities {
        self.effective
    }

    pub const fn supports(&self, capability: Capability) -> bool {
        self.effective.supports(capability)
    }

    pub const fn generation(&self) -> u64 {
        self.effective.generation
    }

    pub const fn scope(&self) -> LocalScope {
        self.effective.scope
    }

    /// Exact original request order; unsupported operands are explicitly absent,
    /// not replaced by a weaker capability. Borrowed metadata only.
    pub fn optional_results(&self) -> impl Iterator<Item = (Capability, bool)> + 'a {
        let effective = self.effective;
        self.optional
            .iter()
            .copied()
            .map(move |cap| (cap, effective.supports(cap)))
    }

    pub fn optional_absences(&self) -> impl Iterator<Item = Capability> + 'a {
        self.optional_results()
            .filter_map(|(cap, present)| if present { None } else { Some(cap) })
    }

    // Deliberately no authority recheck method here. Registry's actual Pending
    // lease must be validated with the exact original view retained by the
    // private Core admission context; equal copied offers never substitute.
}

pub fn negotiate<'req>(
    request: CapabilityRequest<'req>,
    scope: LocalScope,
    view: &RegistryView<'_, '_>,
    grant: &mut RequestGrant<'_>,
) -> Result<NegotiatedCapabilities<'req>> {
    // Obtain only an inert local offer. This validates the scope without asking
    // any provider to open; no probe of requested unsupported services.
    let offer = view.negotiate(Request {
        profile: RequestedProfile::G1V,
        role: Role::LocalEnginePort,
        scope,
    })?;
    if request.profile != RequestedProfile::G1V {
        return Err(refusal(ErrorCode::Unsupported));
    }

    // Charge list inspection even for a failing required capability; no fixed
    // request-count ceiling. Checked overflow belongs to resource refusal.
    let total = request
        .required
        .len()
        .checked_add(request.optional.len())
        .and_then(|n| u64::try_from(n).ok())
        .ok_or_else(|| G1vError::checked_bound_overflow(OperationPhase::Admission))?;
    grant.consume_work(total)?;
    // This projection derives only from an actual Registry view of a
    // reviewed specialized binding; an inert constructor cannot supply it.
    // The same-root/current-generation lease path remains mandatory.
    let q0_eligible = match offer.descriptor().specialization() {
        Some(
            samueldb_registry::StaticSpecialization::Q0Reference { .. }
            | samueldb_registry::StaticSpecialization::Q0AggregateReference { .. }
            | samueldb_registry::StaticSpecialization::Q0GroupedReference { .. }
            | samueldb_registry::StaticSpecialization::Q0OrderedReference { .. }
            | samueldb_registry::StaticSpecialization::Q0JoinReference { .. },
        ) => cfg!(feature = "q0-read-extension"),
        Some(samueldb_registry::StaticSpecialization::K1PointReference { .. }) => {
            cfg!(feature = "k1-read-extension")
        }
        None => false,
    };
    let mut typed_query = false;
    // Inspect each requested identity at most once using the existing charged
    // request-extent budget. Do not scan required list twice to find Q0.
    for &cap in request.required {
        if cap == Capability::TypedQuery && q0_eligible {
            typed_query = true;
        } else if !cap.supported_g1v() {
            return Err(refusal(ErrorCode::Unsupported));
        }
    }
    if q0_eligible && !typed_query {
        typed_query = request.optional.contains(&Capability::TypedQuery);
    }
    let effective = EffectiveCapabilities {
        descriptor: offer.descriptor(),
        generation: offer.generation(),
        scope: offer.scope(),
        typed_query,
    };
    Ok(NegotiatedCapabilities {
        offer,
        effective,
        optional: request.optional,
    })
}

#[cfg(all(test, feature = "g1-v"))]
mod tests {
    use super::*;
    use samueldb_registry::{Registry, ReviewedStaticRecord, SemanticEvidence};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    #[test]
    fn required_refusal_and_optional_absence_preserve_original_order() {
        let ledger = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000),
        );
        let bytes = Registry::required_book_bytes(1).unwrap();
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 1).unwrap();
        let descriptor = Descriptor::local_g1v([1; 32], [2; 32]);
        let scope = LocalScope::from_reviewed_label([3; 16]);
        let mut bootstrap = registry.bootstrap().unwrap();
        let adapter = ();
        let reviewed = ReviewedStaticRecord {
            descriptor,
            scope,
            semantic_evidence: SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
        };
        let approved = bootstrap
            .prepare_static(&adapter, descriptor, scope, reviewed)
            .unwrap();
        let binding = bootstrap.bind_approved_static(approved, 0).unwrap();
        let view = bootstrap.view().unwrap();
        let work = || {
            ledger
                .admit(Estimate::known(
                    Quantities::ZERO.with(Dimension::WorkUnits, 9),
                ))
                .unwrap()
        };
        let mut grant = work();
        assert!(
            matches!(negotiate(CapabilityRequest::volatile(&[Capability::TypedQuery],&[]),scope,&view,&mut grant),Err(e) if e.code()==ErrorCode::Unsupported)
        );
        let unsupported = CapabilityRequest::volatile(&[Capability::Durability], &[]);
        assert!(matches!(negotiate(unsupported, scope, &view, &mut grant),
            Err(e) if e.code() == ErrorCode::Unsupported));
        let required = [Capability::Volatile, Capability::TypedWrite];
        let optional = [
            Capability::Sql,
            Capability::TypedRead,
            Capability::Unknown(99),
            Capability::Network,
        ];
        let result = negotiate(
            CapabilityRequest::volatile(&required, &optional),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert_eq!(result.generation(), binding.generation());
        assert_eq!(
            result.optional_absences().collect::<Vec<_>>(),
            vec![
                Capability::Sql,
                Capability::Unknown(99),
                Capability::Network
            ]
        );
        assert!(result.supports(Capability::TypedRead));
        assert!(!result.supports(Capability::Durability));
        let mut tiny = ledger.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert!(
            matches!(negotiate(CapabilityRequest::volatile(&required, &optional), scope, &view, &mut tiny),
            Err(e) if e.code() == ErrorCode::ResourceExhausted)
        );
        let foreign = LocalScope::from_reviewed_label([4; 16]);
        let mut grant = work();
        assert!(
            matches!(negotiate(CapabilityRequest::volatile(&required, &optional), foreign, &view, &mut grant),
            Err(e) if e.code() == ErrorCode::Denied)
        );
        // The offer remains readable metadata after retirement, but cannot
        // acquire the original generation or substitute a newly qualified port.
        bootstrap.retire(binding.generation()).unwrap();
        let lease = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(
                        Dimension::RetainedBytes,
                        Registry::required_lease_retained_bytes().unwrap(),
                    )
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        assert!(
            matches!(binding.acquire(&view, result.offer(), Role::LocalEnginePort, scope, lease),
            Err(e) if e.code() == ErrorCode::Unavailable)
        );
        assert!(result.supports(Capability::TypedRead)); // still inert projection only
    }
    #[test]
    fn q0_requires_specialized_review_and_explicit_selection() {
        use samueldb_registry::{Q0ConformanceEvidence, ReviewedQ0StaticRecord};
        let ledger = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000),
        );
        let bytes = Registry::required_book_bytes(1).unwrap();
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 1).unwrap();
        let descriptor = Descriptor::local_q0_reference([1; 32], [2; 32], [3; 32], [4; 32]);
        let scope = LocalScope::from_reviewed_label([5; 16]);
        let mut bootstrap = registry.bootstrap().unwrap();
        let adapter = 8u64;
        let semantic = SemanticEvidence {
            read_semantics: true,
            write_semantics: true,
            key_order_semantics: true,
        };
        let review = ReviewedQ0StaticRecord::new(
            &adapter,
            descriptor,
            scope,
            semantic,
            Q0ConformanceEvidence {
                field_rights: true,
                exact_drain: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = bootstrap
            .prepare_q0_static(&adapter, descriptor, scope, review)
            .unwrap();
        let binding = bootstrap.bind_approved_static(approved, 0).unwrap();
        let view = bootstrap.view().unwrap();
        let work = || {
            ledger
                .admit(Estimate::known(
                    Quantities::ZERO.with(Dimension::WorkUnits, 8),
                ))
                .unwrap()
        };
        let mut grant = work();
        let no_query = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedRead], &[]),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert!(!no_query.supports(Capability::TypedQuery));
        let required = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedQuery], &[]),
            scope,
            &view,
            &mut grant,
        );
        let optional = negotiate(
            CapabilityRequest::volatile(
                &[Capability::TypedRead],
                &[
                    Capability::TypedQuery,
                    Capability::OrderedQuery,
                    Capability::Sql,
                ],
            ),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert_eq!(
            optional.supports(Capability::TypedQuery),
            cfg!(feature = "q0-read-extension")
        );
        assert!(!optional.supports(Capability::OrderedQuery));
        assert!(!optional.supports(Capability::Sql));
        if cfg!(feature = "q0-read-extension") {
            let selected = required.unwrap();
            assert_eq!(selected.generation(), binding.generation());
            assert_eq!(selected.effective().descriptor(), descriptor);
            assert!(selected.supports(Capability::TypedQuery));
            bootstrap.retire(binding.generation()).unwrap();
            let lease = ledger
                .admit(Estimate::known(
                    Quantities::ZERO
                        .with(
                            Dimension::RetainedBytes,
                            Registry::required_lease_retained_bytes().unwrap(),
                        )
                        .with(Dimension::WorkUnits, 1),
                ))
                .unwrap();
            assert!(
                matches!(binding.acquire(&view,selected.offer(),Role::LocalEnginePort,scope,lease),Err(e) if e.code()==ErrorCode::Unavailable)
            );
        } else {
            assert!(matches!(required, Err(e) if e.code()==ErrorCode::Unsupported));
        }
    }

    #[test]
    fn aggregate_reference_is_selected_only_by_exact_review_and_explicit_typed_query() {
        use samueldb_registry::{Q0AggregateConformanceEvidence, ReviewedQ0AggregateStaticRecord};
        let ledger = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000),
        );
        let bytes = Registry::required_book_bytes(1).unwrap();
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 1).unwrap();
        let mut bootstrap = registry.bootstrap().unwrap();
        let adapter = 8u64;
        let descriptor =
            Descriptor::local_q0_aggregate_reference([1; 32], [2; 32], [3; 32], [4; 32]);
        let scope = LocalScope::from_reviewed_label([5; 16]);
        let reviewed = ReviewedQ0AggregateStaticRecord::new(
            &adapter,
            descriptor,
            scope,
            SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
            Q0AggregateConformanceEvidence {
                operand_output_permission_separation: true,
                count_only_zero_operand: true,
                exact_drain: true,
                disjoint_envelope_custody: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = bootstrap
            .prepare_q0_aggregate_static(&adapter, descriptor, scope, reviewed)
            .unwrap();
        let binding = bootstrap.bind_approved_static(approved, 0).unwrap();
        let view = bootstrap.view().unwrap();
        let mut grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 32),
            ))
            .unwrap();
        let no_query = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedRead], &[]),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert!(no_query.effective().is_q0_aggregate_reference());
        assert!(!no_query.effective().is_q0_projection_reference());
        assert!(!no_query.supports(Capability::TypedQuery));
        let selected = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedQuery], &[]),
            scope,
            &view,
            &mut grant,
        );
        let optional = negotiate(
            CapabilityRequest::volatile(
                &[Capability::TypedRead],
                &[
                    Capability::TypedQuery,
                    Capability::Sql,
                    Capability::OrderedQuery,
                    Capability::Sdl,
                ],
            ),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert_eq!(
            optional.supports(Capability::TypedQuery),
            cfg!(feature = "q0-read-extension")
        );
        assert!(!optional.supports(Capability::Sql));
        assert!(!optional.supports(Capability::Sdl));
        assert!(!optional.supports(Capability::OrderedQuery));
        if cfg!(feature = "q0-read-extension") {
            let selected = selected.unwrap();
            assert_eq!(selected.generation(), binding.generation());
            assert_eq!(selected.effective().descriptor(), descriptor);
            assert!(selected.effective().is_q0_aggregate_reference());
            assert!(selected.supports(Capability::TypedQuery));
        } else {
            assert!(matches!(selected,Err(e) if e.code()==ErrorCode::Unsupported));
        }
    }
    #[test]
    fn grouped_reference_is_selected_only_by_exact_review_and_explicit_typed_query() {
        use samueldb_registry::{Q0GroupedConformanceEvidence, ReviewedQ0GroupedStaticRecord};
        let ledger = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000),
        );
        let bytes = Registry::required_book_bytes(1).unwrap();
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 1).unwrap();
        let mut bootstrap = registry.bootstrap().unwrap();
        let adapter = 8u64;
        let descriptor = Descriptor::local_q0_grouped_reference([1; 32], [2; 32], [3; 32], [4; 32]);
        let scope = LocalScope::from_reviewed_label([5; 16]);
        let reviewed = ReviewedQ0GroupedStaticRecord::new(
            &adapter,
            descriptor,
            scope,
            SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
            Q0GroupedConformanceEvidence {
                grouping_operand_output_permission_separation: true,
                nullable_key_exact_order: true,
                exact_drain: true,
                disjoint_envelope_custody: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = bootstrap
            .prepare_q0_grouped_static(&adapter, descriptor, scope, reviewed)
            .unwrap();
        let binding = bootstrap.bind_approved_static(approved, 0).unwrap();
        let view = bootstrap.view().unwrap();
        let mut grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 32),
            ))
            .unwrap();
        let no_query = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedRead], &[]),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert!(no_query.effective().is_q0_grouped_reference());
        assert!(!no_query.effective().is_q0_projection_reference());
        assert!(!no_query.effective().is_q0_aggregate_reference());
        assert!(!no_query.effective().is_q0_ordered_reference());
        assert!(!no_query.supports(Capability::TypedQuery));
        let selected = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedQuery], &[]),
            scope,
            &view,
            &mut grant,
        );
        let optional = negotiate(
            CapabilityRequest::volatile(
                &[Capability::TypedRead],
                &[
                    Capability::TypedQuery,
                    Capability::Sql,
                    Capability::OrderedQuery,
                    Capability::Sdl,
                ],
            ),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert_eq!(
            optional.supports(Capability::TypedQuery),
            cfg!(feature = "q0-read-extension")
        );
        assert!(!optional.supports(Capability::Sql));
        assert!(!optional.supports(Capability::Sdl));
        assert!(!optional.supports(Capability::OrderedQuery));
        if cfg!(feature = "q0-read-extension") {
            let selected = selected.unwrap();
            assert_eq!(selected.generation(), binding.generation());
            assert_eq!(selected.effective().descriptor(), descriptor);
            assert!(selected.effective().is_q0_grouped_reference());
            assert!(selected.supports(Capability::TypedQuery));
        } else {
            assert!(matches!(selected,Err(e) if e.code()==ErrorCode::Unsupported));
        }
    }
    #[test]
    fn ordered_reference_is_selected_only_by_exact_review_and_explicit_typed_query() {
        use samueldb_registry::{Q0OrderedConformanceEvidence, ReviewedQ0OrderedStaticRecord};
        let ledger = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000),
        );
        let bytes = Registry::required_book_bytes(1).unwrap();
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 1).unwrap();
        let mut bootstrap = registry.bootstrap().unwrap();
        let adapter = 8u64;
        let descriptor = Descriptor::local_q0_ordered_reference([1; 32], [2; 32], [3; 32], [4; 32]);
        let scope = LocalScope::from_reviewed_label([5; 16]);
        let reviewed = ReviewedQ0OrderedStaticRecord::new(
            &adapter,
            descriptor,
            scope,
            SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
            Q0OrderedConformanceEvidence {
                ordering_operand_output_permission_separation: true,
                exact_stable_null_last_order: true,
                exact_drain: true,
                disjoint_envelope_custody: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = bootstrap
            .prepare_q0_ordered_static(&adapter, descriptor, scope, reviewed)
            .unwrap();
        let binding = bootstrap.bind_approved_static(approved, 0).unwrap();
        let view = bootstrap.view().unwrap();
        let mut grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 32),
            ))
            .unwrap();
        let no_query = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedRead], &[]),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert!(no_query.effective().is_q0_ordered_reference());
        assert!(!no_query.effective().is_q0_projection_reference());
        assert!(!no_query.effective().is_q0_aggregate_reference());
        assert!(!no_query.effective().is_q0_grouped_reference());
        assert!(!no_query.supports(Capability::TypedQuery));
        let selected = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedQuery], &[]),
            scope,
            &view,
            &mut grant,
        );
        let optional = negotiate(
            CapabilityRequest::volatile(
                &[Capability::TypedRead],
                &[
                    Capability::TypedQuery,
                    Capability::Sql,
                    Capability::OrderedQuery,
                    Capability::Sdl,
                ],
            ),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert_eq!(
            optional.supports(Capability::TypedQuery),
            cfg!(feature = "q0-read-extension")
        );
        assert!(!optional.supports(Capability::Sql));
        assert!(!optional.supports(Capability::Sdl));
        assert!(!optional.supports(Capability::OrderedQuery));
        if cfg!(feature = "q0-read-extension") {
            let selected = selected.unwrap();
            assert_eq!(selected.generation(), binding.generation());
            assert_eq!(selected.effective().descriptor(), descriptor);
            assert!(selected.effective().is_q0_ordered_reference());
            assert!(selected.supports(Capability::TypedQuery));
        } else {
            assert!(matches!(selected,Err(e) if e.code()==ErrorCode::Unsupported));
        }
    }
    #[test]
    fn join_reference_is_selected_only_by_exact_review_and_explicit_typed_query() {
        use samueldb_registry::{Q0JoinConformanceEvidence, ReviewedQ0JoinStaticRecord};
        let ledger = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000),
        );
        let bytes = Registry::required_book_bytes(1).unwrap();
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 1).unwrap();
        let mut bootstrap = registry.bootstrap().unwrap();
        let adapter = 8u64;
        let descriptor = Descriptor::local_q0_join_reference([1; 32], [2; 32], [3; 32], [4; 32]);
        let scope = LocalScope::from_reviewed_label([5; 16]);
        let reviewed = ReviewedQ0JoinStaticRecord::new(
            &adapter,
            descriptor,
            scope,
            SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
            Q0JoinConformanceEvidence {
                distinct_role_permission_separation: true,
                exact_role_pass_completion: true,
                exact_drain: true,
                disjoint_envelope_custody: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = bootstrap
            .prepare_q0_join_static(&adapter, descriptor, scope, reviewed)
            .unwrap();
        let binding = bootstrap.bind_approved_static(approved, 0).unwrap();
        let view = bootstrap.view().unwrap();
        let mut grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 32),
            ))
            .unwrap();
        let no_query = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedRead], &[]),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert!(no_query.effective().is_q0_join_reference());
        assert!(!no_query.effective().is_q0_projection_reference());
        assert!(!no_query.effective().is_q0_aggregate_reference());
        assert!(!no_query.effective().is_q0_grouped_reference());
        assert!(!no_query.effective().is_q0_ordered_reference());
        assert!(!no_query.supports(Capability::TypedQuery));
        let selected = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedQuery], &[]),
            scope,
            &view,
            &mut grant,
        );
        let optional = negotiate(
            CapabilityRequest::volatile(
                &[Capability::TypedRead],
                &[
                    Capability::TypedQuery,
                    Capability::Sql,
                    Capability::OrderedQuery,
                    Capability::Sdl,
                ],
            ),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert_eq!(
            optional.supports(Capability::TypedQuery),
            cfg!(feature = "q0-read-extension")
        );
        assert!(!optional.supports(Capability::Sql));
        assert!(!optional.supports(Capability::Sdl));
        assert!(!optional.supports(Capability::OrderedQuery));
        if cfg!(feature = "q0-read-extension") {
            let selected = selected.unwrap();
            assert_eq!(selected.generation(), binding.generation());
            assert_eq!(selected.effective().descriptor(), descriptor);
            assert!(selected.effective().is_q0_join_reference());
            assert!(selected.supports(Capability::TypedQuery));
        } else {
            assert!(matches!(selected,Err(e) if e.code()==ErrorCode::Unsupported));
        }
    }
    #[test]
    fn point_reference_is_selected_only_by_exact_review_and_explicit_typed_query() {
        use samueldb_registry::{K1PointConformanceEvidence, ReviewedK1PointStaticRecord};
        let ledger = ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000),
        );
        let bytes = Registry::required_book_bytes(1).unwrap();
        let book = ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, bytes)
                    .with(Dimension::RetainedBytes, bytes)
                    .with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        let mut registry = Registry::new(book, 1).unwrap();
        let mut bootstrap = registry.bootstrap().unwrap();
        let adapter = 8u64;
        let descriptor = Descriptor::local_k1_point_reference([1; 32], [2; 32], [3; 32], [4; 32]);
        let scope = LocalScope::from_reviewed_label([5; 16]);
        let reviewed = ReviewedK1PointStaticRecord::new(
            &adapter,
            descriptor,
            scope,
            SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
            K1PointConformanceEvidence {
                exact_descriptor_key_rights: true,
                exact_single_point_resolution: true,
                distinct_point_child_drain: true,
                disjoint_envelope_custody: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = bootstrap
            .prepare_k1_point_static(&adapter, descriptor, scope, reviewed)
            .unwrap();
        let binding = bootstrap.bind_approved_static(approved, 0).unwrap();
        let view = bootstrap.view().unwrap();
        let mut grant = ledger
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 32),
            ))
            .unwrap();
        let no_query = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedRead], &[]),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert!(no_query.effective().is_k1_point_reference());
        assert!(!no_query.effective().is_q0_projection_reference());
        assert!(!no_query.effective().is_q0_aggregate_reference());
        assert!(!no_query.effective().is_q0_grouped_reference());
        assert!(!no_query.effective().is_q0_ordered_reference());
        assert!(!no_query.supports(Capability::TypedQuery));
        let selected = negotiate(
            CapabilityRequest::volatile(&[Capability::TypedQuery], &[]),
            scope,
            &view,
            &mut grant,
        );
        let optional = negotiate(
            CapabilityRequest::volatile(
                &[Capability::TypedRead],
                &[
                    Capability::TypedQuery,
                    Capability::Sql,
                    Capability::OrderedQuery,
                    Capability::Sdl,
                ],
            ),
            scope,
            &view,
            &mut grant,
        )
        .unwrap();
        assert_eq!(
            optional.supports(Capability::TypedQuery),
            cfg!(feature = "k1-read-extension")
        );
        assert!(!optional.supports(Capability::Sql));
        assert!(!optional.supports(Capability::Sdl));
        assert!(!optional.supports(Capability::OrderedQuery));
        if cfg!(feature = "k1-read-extension") {
            let selected = selected.unwrap();
            assert_eq!(selected.generation(), binding.generation());
            assert_eq!(selected.effective().descriptor(), descriptor);
            assert!(selected.effective().is_k1_point_reference());
            assert!(selected.supports(Capability::TypedQuery));
        } else {
            assert!(matches!(selected,Err(e) if e.code()==ErrorCode::Unsupported));
        }
    }
}

/// Requested declarations and actual effective qualification remain distinct.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DurableCapabilities {
    requested: crate::version::DurableVersion,
    effective: bool,
}
#[cfg(feature = "d1c-id1")]
impl DurableCapabilities {
    pub const fn requested(self) -> crate::version::DurableVersion {
        self.requested
    }
    pub const fn effective(self) -> bool {
        self.effective
    }
    pub const fn declared(requested: crate::version::DurableVersion) -> Self {
        Self {
            requested,
            effective: false,
        }
    }
    pub(crate) const fn qualified(requested: crate::version::DurableVersion) -> Self {
        Self {
            requested,
            effective: true,
        }
    }
}
