//! Immutable local static provider metadata; inert identity, never a live lease.
//! Native edition and role identifiers have no assigned wire or global ID.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StaticEdition {
    G1V,
    #[cfg(feature = "d1c-id1")]
    D1cId1,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    LocalEnginePort,
    #[cfg(feature = "d1c-id1")]
    LocalDurableEnginePort,
}

/// Native static assembly specialization. Fingerprints are inert reviewed
/// labels; they do not authenticate code or grant runtime query permissions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StaticSpecialization {
    Q0Reference {
        executor: [u8; 32],
        provider_clock: [u8; 32],
    },
    /// Separately reviewed static global aggregate specialization, not a
    /// projection grant, wire identifier or authority by itself.
    Q0AggregateReference {
        executor: [u8; 32],
        provider_clock: [u8; 32],
    },
    /// Independent reviewed grouped native static reference (inert label only).
    Q0GroupedReference {
        executor: [u8; 32],
        provider_clock: [u8; 32],
    },
    /// Independent reviewed ordered native static reference (inert label only).
    Q0OrderedReference {
        executor: [u8; 32],
        provider_clock: [u8; 32],
    },
    /// Independently reviewed join static reference; inert only.
    Q0JoinReference {
        executor: [u8; 32],
        provider_clock: [u8; 32],
    },
    /// Independently reviewed point static reference; inert only.
    K1PointReference {
        executor: [u8; 32],
        provider_clock: [u8; 32],
    },
}

/// Scope label is inert. Equal labels in different roots do not alias authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalScope([u8; 16]);
impl LocalScope {
    pub const fn from_reviewed_label(label: [u8; 16]) -> Self {
        Self(label)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Descriptor {
    identity: [u8; 32],
    artifact: [u8; 32],
    edition: StaticEdition,
    role: Role,
    specialization: Option<StaticSpecialization>,
    #[cfg(feature = "d1c-id1")]
    provider: [u8; 32],
}
impl Descriptor {
    /// Constructs an inert exact local candidate, not proof of artifact or provider.
    #[cfg(feature = "g1-v")]
    pub const fn local_g1v(identity: [u8; 32], artifact: [u8; 32]) -> Self {
        Self {
            identity,
            artifact,
            edition: StaticEdition::G1V,
            role: Role::LocalEnginePort,
            specialization: None,
            #[cfg(feature = "d1c-id1")]
            provider: [0; 32],
        }
    }
    /// Inert candidate for the selected reference-query static assembly only.
    /// Separate reviewed host preparation is mandatory before any binding.
    #[cfg(feature = "g1-v")]
    pub const fn local_q0_reference(
        identity: [u8; 32],
        artifact: [u8; 32],
        executor: [u8; 32],
        provider_clock: [u8; 32],
    ) -> Self {
        Self {
            specialization: Some(StaticSpecialization::Q0Reference {
                executor,
                provider_clock,
            }),
            ..Self::local_g1v(identity, artifact)
        }
    }

    /// Inert candidate for a separately reviewed global aggregate assembly.
    #[cfg(feature = "g1-v")]
    pub const fn local_q0_aggregate_reference(
        identity: [u8; 32],
        artifact: [u8; 32],
        executor: [u8; 32],
        provider_clock: [u8; 32],
    ) -> Self {
        Self {
            specialization: Some(StaticSpecialization::Q0AggregateReference {
                executor,
                provider_clock,
            }),
            ..Self::local_g1v(identity, artifact)
        }
    }

    /// Inert candidate for a separately reviewed grouped reference assembly.
    #[cfg(feature = "g1-v")]
    pub const fn local_q0_grouped_reference(
        identity: [u8; 32],
        artifact: [u8; 32],
        executor: [u8; 32],
        provider_clock: [u8; 32],
    ) -> Self {
        Self {
            specialization: Some(StaticSpecialization::Q0GroupedReference {
                executor,
                provider_clock,
            }),
            ..Self::local_g1v(identity, artifact)
        }
    }

    /// Inert candidate for a separately reviewed ordered reference assembly.
    #[cfg(feature = "g1-v")]
    pub const fn local_q0_ordered_reference(
        identity: [u8; 32],
        artifact: [u8; 32],
        executor: [u8; 32],
        provider_clock: [u8; 32],
    ) -> Self {
        Self {
            specialization: Some(StaticSpecialization::Q0OrderedReference {
                executor,
                provider_clock,
            }),
            ..Self::local_g1v(identity, artifact)
        }
    }

    /// Inert candidate for a separately reviewed join reference.
    #[cfg(feature = "g1-v")]
    pub const fn local_q0_join_reference(
        identity: [u8; 32],
        artifact: [u8; 32],
        executor: [u8; 32],
        provider_clock: [u8; 32],
    ) -> Self {
        Self {
            specialization: Some(StaticSpecialization::Q0JoinReference {
                executor,
                provider_clock,
            }),
            ..Self::local_g1v(identity, artifact)
        }
    }

    /// Inert candidate for a separately reviewed point reference.
    #[cfg(feature = "g1-v")]
    pub const fn local_k1_point_reference(
        identity: [u8; 32],
        artifact: [u8; 32],
        executor: [u8; 32],
        provider_clock: [u8; 32],
    ) -> Self {
        Self {
            specialization: Some(StaticSpecialization::K1PointReference {
                executor,
                provider_clock,
            }),
            ..Self::local_g1v(identity, artifact)
        }
    }

    pub const fn specialization(self) -> Option<StaticSpecialization> {
        self.specialization
    }

    #[cfg(feature = "g1-v")]
    pub(crate) fn complete_q0_review_identity(self) -> bool {
        match self.specialization {
            Some(StaticSpecialization::Q0Reference {
                executor,
                provider_clock,
            }) => self.complete_query_fingerprints(executor, provider_clock),
            _ => false,
        }
    }

    #[cfg(feature = "g1-v")]
    pub(crate) fn complete_q0_aggregate_review_identity(self) -> bool {
        match self.specialization {
            Some(StaticSpecialization::Q0AggregateReference {
                executor,
                provider_clock,
            }) => self.complete_query_fingerprints(executor, provider_clock),
            _ => false,
        }
    }

    #[cfg(feature = "g1-v")]
    pub(crate) fn complete_q0_grouped_review_identity(self) -> bool {
        match self.specialization {
            Some(StaticSpecialization::Q0GroupedReference {
                executor,
                provider_clock,
            }) => self.complete_query_fingerprints(executor, provider_clock),
            _ => false,
        }
    }

    #[cfg(feature = "g1-v")]
    pub(crate) fn complete_q0_ordered_review_identity(self) -> bool {
        match self.specialization {
            Some(StaticSpecialization::Q0OrderedReference {
                executor,
                provider_clock,
            }) => self.complete_query_fingerprints(executor, provider_clock),
            _ => false,
        }
    }

    #[cfg(feature = "g1-v")]
    pub(crate) fn complete_q0_join_review_identity(self) -> bool {
        match self.specialization {
            Some(StaticSpecialization::Q0JoinReference {
                executor,
                provider_clock,
            }) => self.complete_query_fingerprints(executor, provider_clock),
            _ => false,
        }
    }

    #[cfg(feature = "g1-v")]
    pub(crate) fn complete_k1_point_review_identity(self) -> bool {
        match self.specialization {
            Some(StaticSpecialization::K1PointReference {
                executor,
                provider_clock,
            }) => self.complete_query_fingerprints(executor, provider_clock),
            _ => false,
        }
    }

    #[cfg(feature = "g1-v")]
    fn complete_query_fingerprints(self, executor: [u8; 32], provider_clock: [u8; 32]) -> bool {
        [self.identity, self.artifact, executor, provider_clock]
            .iter()
            .all(|fingerprint| *fingerprint != [0; 32])
    }

    pub const fn edition(self) -> StaticEdition {
        self.edition
    }
    pub const fn role(self) -> Role {
        self.role
    }
}

#[cfg(feature = "d1c-id1")]
impl Descriptor {
    /// Inert exact mode3 build/provider labels, no live eligibility.
    pub const fn local_d1c_id1(identity: [u8; 32], artifact: [u8; 32], provider: [u8; 32]) -> Self {
        Self {
            identity,
            artifact,
            edition: StaticEdition::D1cId1,
            role: Role::LocalDurableEnginePort,
            specialization: None,
            provider,
        }
    }
    /// Inert reviewed provider qualification label, not physical authority.
    pub const fn provider_qualification(self) -> [u8; 32] {
        self.provider
    }

    pub(crate) fn complete_d1c_review_identity(self, provider: [u8; 32]) -> bool {
        self.edition == StaticEdition::D1cId1
            && self.role == Role::LocalDurableEnginePort
            && self.specialization.is_none()
            && self.provider == provider
            && [self.identity, self.artifact, provider]
                .iter()
                .all(|p| *p != [0; 32])
    }
}
