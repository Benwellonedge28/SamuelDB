//! Physical evidence is provider-associated. No common public constructor for
//! installed proof, no barrier, no conversion to transaction receipt.
#[cfg(feature = "g1-v")]
use samueldb_core::SnapshotStamp;
#[cfg(feature = "g1-v")]
pub trait InstalledRootEvidence {
    fn root_id(&self) -> u64;
    fn stamp(&self) -> SnapshotStamp;
}

/// An observed physical stage, with no logical terminal or issued-ID variant.
/// Inert observation fields come from the selected provider; authority resides
/// in its actual bound native operation, never these values by themselves.
#[cfg(feature = "d1c-id1")]
pub struct StageObservation<'p> {
    pub media: crate::MediaTuple,
    pub extent: crate::ObjectExtent,
    pub operation: samueldb_core::context::OriginalOperation<'p>,
    pub attempt_sequence: u64,
    pub sequence: u64,
    pub progress: PhysicalProgress,
    pub barrier: Option<crate::BarrierFact>,
    pub reachability: Option<crate::Reachability>,
}
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhysicalProgress {
    NoSubmission,
    ConfirmedPrefix { end: u64 },
    UnknownPossibleSubmission { confirmed_end: u64 },
    ExactFileBarrier { end: u64 },
}
/// A consistency-checked, original-bound physical observation. Not a
/// cryptographic proof of media persistence, and no logical receipt API.
#[cfg(feature = "d1c-id1")]
pub struct PhysicalStage<'p, 'a> {
    binding: &'p crate::PhysicalBinding<'p, 'a>,
    progress: PhysicalProgress,
}
#[cfg(feature = "d1c-id1")]
impl<'p, 'a> PhysicalStage<'p, 'a> {
    pub(crate) fn check(
        binding: &'p crate::PhysicalBinding<'p, 'a>,
        observed: StageObservation<'p>,
        grant: &samueldb_resource::RequestGrant<'a>,
        provider_current: bool,
    ) -> crate::Result<Self> {
        let extent = binding.extent();
        // Exact original identity and provider coordinates are independently
        // required even when numeric byte ranges happen to match.
        if observed.media != binding.media()
            || observed.extent != extent
            || observed.attempt_sequence != binding.attempt().sequence()
            || observed.sequence != binding.sequence()
            || binding.attempt().original() != Some(observed.operation)
        {
            return Err(crate::error::denied());
        }
        // A lost current binding never turns a possibly submitted operation
        // into a safe retry. Keep original unknown status and no positive proof.
        if !binding.attempt().same_ledger(grant) {
            return Err(crate::error::denied());
        }
        if !provider_current || binding.validate_current(grant).is_err() {
            if matches!(observed.progress, PhysicalProgress::NoSubmission) {
                return Err(crate::error::denied());
            }
            return Ok(Self {
                binding,
                progress: retired_progress(
                    binding.media(),
                    extent,
                    binding.sequence(),
                    observed.progress,
                    observed.barrier,
                ),
            });
        }
        let progress = classify(
            binding.media(),
            extent,
            binding.sequence(),
            observed.progress,
            observed.barrier,
            observed.reachability,
        );
        Ok(Self { binding, progress })
    }
    pub fn progress(&self) -> PhysicalProgress {
        self.progress
    }
    pub fn binding(&self) -> &crate::PhysicalBinding<'p, 'a> {
        self.binding
    }
}

/// A retired provider observation may retain positively observed bytes from
/// the original exact operation, never a live barrier or terminal decision.
#[cfg(feature = "d1c-id1")]
fn retired_progress(
    media: crate::MediaTuple,
    extent: crate::ObjectExtent,
    sequence: u64,
    progress: PhysicalProgress,
    barrier: Option<crate::BarrierFact>,
) -> PhysicalProgress {
    let valid = |end| end >= extent.offset() && end <= extent.end();
    let confirmed_end = match progress {
        PhysicalProgress::ConfirmedPrefix { end } if valid(end) && barrier.is_none() => end,
        PhysicalProgress::UnknownPossibleSubmission { confirmed_end } if valid(confirmed_end) => {
            confirmed_end
        }
        PhysicalProgress::ExactFileBarrier { end }
            if end == extent.end()
                && barrier.is_some_and(|b| b.check(media, extent, sequence).is_ok()) =>
        {
            end
        }
        _ => extent.offset(),
    };
    PhysicalProgress::UnknownPossibleSubmission { confirmed_end }
}

#[cfg(feature = "d1c-id1")]
fn classify(
    media: crate::MediaTuple,
    extent: crate::ObjectExtent,
    sequence: u64,
    progress: PhysicalProgress,
    barrier: Option<crate::BarrierFact>,
    reachability: Option<crate::Reachability>,
) -> PhysicalProgress {
    let fallback = PhysicalProgress::UnknownPossibleSubmission {
        confirmed_end: extent.offset(),
    };
    let in_range = |end| end >= extent.offset() && end <= extent.end();
    match progress {
        PhysicalProgress::NoSubmission if barrier.is_none() => PhysicalProgress::NoSubmission,
        PhysicalProgress::ConfirmedPrefix { end } if in_range(end) && barrier.is_none() => {
            PhysicalProgress::ConfirmedPrefix { end }
        }
        PhysicalProgress::UnknownPossibleSubmission { confirmed_end }
            if in_range(confirmed_end) =>
        {
            PhysicalProgress::UnknownPossibleSubmission { confirmed_end }
        }
        PhysicalProgress::ExactFileBarrier { end } if end == extent.end() => {
            let qualified = barrier.is_some_and(|b| b.check(media, extent, sequence).is_ok())
                && reachability.is_some_and(|r| r.check(media, extent.object(), sequence).is_ok());
            if qualified {
                PhysicalProgress::ExactFileBarrier { end }
            } else {
                PhysicalProgress::UnknownPossibleSubmission {
                    confirmed_end: extent.offset(),
                }
            }
        }
        _ => fallback,
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod durable_tests {
    use super::*;
    use crate::{BarrierFact, MediaTuple, NamespaceFact, ObjectExtent, Reachability};
    #[test]
    fn independent_partial_and_namespace_facts() {
        let m = MediaTuple {
            store: [1; 16],
            incarnation: 1,
            provider: [2; 32],
            generation: 1,
            fence: 9,
            namespace: 3,
        };
        let x = ObjectExtent::checked([6; 16], 64, 64).unwrap();
        let unknown = PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 80 };
        assert_eq!(classify(m, x, 5, unknown, None, None), unknown);
        let exact = PhysicalProgress::ExactFileBarrier { end: 128 };
        let b = BarrierFact {
            media: m,
            extent: x,
            sequence: 5,
        };
        let existing = Reachability::Existing {
            media: m,
            object: x.object(),
            sequence: 4,
        };
        assert_eq!(classify(m, x, 5, exact, Some(b), Some(existing)), exact);
        let namespace = NamespaceFact {
            media: m,
            object: x.object(),
            same_parent: true,
            slot_published: true,
            parent_barrier: false,
            sequence: 4,
        };
        assert_eq!(
            classify(
                m,
                x,
                5,
                exact,
                Some(b),
                Some(Reachability::Changed(namespace))
            ),
            PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 64 }
        );
        assert_eq!(
            classify(
                m,
                x,
                5,
                exact,
                Some(b),
                Some(Reachability::Changed(NamespaceFact {
                    parent_barrier: true,
                    ..namespace
                }))
            ),
            exact
        );
        assert_eq!(
            classify(
                m,
                x,
                5,
                PhysicalProgress::ConfirmedPrefix { end: 129 },
                None,
                None
            ),
            PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 64 }
        );
        assert_eq!(
            classify(m, x, 5, PhysicalProgress::NoSubmission, None, None),
            PhysicalProgress::NoSubmission
        );
        assert_eq!(
            classify(m, x, 5, PhysicalProgress::NoSubmission, Some(b), None),
            PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 64 }
        );
        assert_eq!(retired_progress(m, x, 5, unknown, None), unknown);
        assert_eq!(
            retired_progress(m, x, 5, exact, Some(b)),
            PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 128 }
        );
        assert_eq!(
            retired_progress(m, x, 5, PhysicalProgress::ConfirmedPrefix { end: 80 }, None),
            unknown
        );
        assert_eq!(
            retired_progress(
                m,
                x,
                5,
                PhysicalProgress::ConfirmedPrefix { end: 130 },
                None
            ),
            PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 64 }
        );
    }
}
