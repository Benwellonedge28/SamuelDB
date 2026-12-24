//! Synthetic fixture comparison only: no authenticated proof or authority can
//! be derived from these inputs or reports.

#[cfg(feature = "rec-evidence-v1")]
mod evidence {
    type Id = [u8; 16];

    /// Independently supplied complete context. No owner handle or key bytes.
    #[derive(Clone, Copy, Eq, PartialEq)]
    pub struct AuthorityTuple {
        pub store: Id,
        pub scope: Id,
        pub provider: Id,
        pub incarnation: Id,
        pub manifest: Id,
        pub root: Id,
        pub generation: u64,
        pub fence: u64,
        pub key_epoch: u64,
        pub wal_boundary: u64,
        pub operation: Id,
    }

    #[derive(Clone, Copy, Eq, PartialEq)]
    pub enum Purpose {
        HistoricalRead,
        CurrentLive,
    }

    /// A synthetic observation, not a proof supplied by a real authority.
    #[derive(Clone, Copy)]
    pub enum Evidence<T> {
        Confirmed(T),
        Unknown,
        Refused,
    }

    /// Distinct independently supplied fixture assertions. Requiring every full
    /// tuple to match prevents mixing contexts even if one matching field agrees.
    #[derive(Clone, Copy)]
    pub struct FixtureBank {
        pub bootstrap: Evidence<AuthorityTuple>,
        pub frame_manifest: Evidence<AuthorityTuple>,
        pub freshness: Evidence<(AuthorityTuple, Purpose)>,
        pub writer_lease: Evidence<(AuthorityTuple, Purpose)>,
        pub outcome: Evidence<AuthorityTuple>,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Comparison {
        Match,
        Mismatch,
        Unavailable,
    }

    /// Per-source and per-tuple-dimension inert outcomes. No secret values returned.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct EvidenceReport {
        dimensions: [Comparison; 11],
        bootstrap: Comparison,
        frame_manifest: Comparison,
        freshness: Comparison,
        writer_lease: Comparison,
        outcome: Comparison,
    }

    fn compare<T: Eq>(expected: &T, observed: Evidence<T>) -> Comparison {
        match observed {
            Evidence::Confirmed(actual) if actual == *expected => Comparison::Match,
            Evidence::Confirmed(_) => Comparison::Mismatch,
            Evidence::Unknown | Evidence::Refused => Comparison::Unavailable,
        }
    }

    fn merge(a: Comparison, b: Comparison) -> Comparison {
        use Comparison::*;
        match (a, b) {
            (Mismatch, _) | (_, Mismatch) => Mismatch,
            (Unavailable, _) | (_, Unavailable) => Unavailable,
            _ => Match,
        }
    }

    fn dimensions(
        expected: AuthorityTuple,
        observed: Evidence<AuthorityTuple>,
    ) -> [Comparison; 11] {
        let Evidence::Confirmed(actual) = observed else {
            return [Comparison::Unavailable; 11];
        };
        let flag = |same: bool| {
            if same {
                Comparison::Match
            } else {
                Comparison::Mismatch
            }
        };
        [
            flag(expected.store == actual.store),
            flag(expected.scope == actual.scope),
            flag(expected.provider == actual.provider),
            flag(expected.incarnation == actual.incarnation),
            flag(expected.manifest == actual.manifest),
            flag(expected.root == actual.root),
            flag(expected.generation == actual.generation),
            flag(expected.fence == actual.fence),
            flag(expected.key_epoch == actual.key_epoch),
            flag(expected.wal_boundary == actual.wal_boundary),
            flag(expected.operation == actual.operation),
        ]
    }

    fn tuple(observed: Evidence<(AuthorityTuple, Purpose)>) -> Evidence<AuthorityTuple> {
        match observed {
            Evidence::Confirmed((t, _)) => Evidence::Confirmed(t),
            Evidence::Unknown => Evidence::Unknown,
            Evidence::Refused => Evidence::Refused,
        }
    }

    impl EvidenceReport {
        pub const fn dimensions(&self) -> &[Comparison; 11] {
            &self.dimensions
        }
        pub const fn bootstrap(&self) -> Comparison {
            self.bootstrap
        }
        pub const fn frame_manifest(&self) -> Comparison {
            self.frame_manifest
        }
        pub const fn freshness(&self) -> Comparison {
            self.freshness
        }
        pub const fn writer_lease(&self) -> Comparison {
            self.writer_lease
        }
        pub const fn outcome(&self) -> Comparison {
            self.outcome
        }
        /// Positive fixture agreement only when every required source and purpose agrees.
        pub fn evidence_match(&self) -> bool {
            self.dimensions.iter().all(|s| *s == Comparison::Match)
                && [
                    self.bootstrap,
                    self.frame_manifest,
                    self.freshness,
                    self.writer_lease,
                    self.outcome,
                ]
                .iter()
                .all(|s| *s == Comparison::Match)
        }
    }

    /// Fixed finite comparisons, deterministic, no allocation or I/O. All values
    /// are independently admitted fixture observations; this is not authentication.
    pub fn reconcile(
        expected: AuthorityTuple,
        purpose: Purpose,
        bank: FixtureBank,
    ) -> EvidenceReport {
        let mut ds = [Comparison::Match; 11];
        for source in [
            bank.bootstrap,
            bank.frame_manifest,
            tuple(bank.freshness),
            tuple(bank.writer_lease),
            bank.outcome,
        ] {
            for (status, next) in ds.iter_mut().zip(dimensions(expected, source)) {
                *status = merge(*status, next);
            }
        }
        EvidenceReport {
            dimensions: ds,
            bootstrap: compare(&expected, bank.bootstrap),
            frame_manifest: compare(&expected, bank.frame_manifest),
            freshness: compare(&(expected, purpose), bank.freshness),
            writer_lease: compare(&(expected, purpose), bank.writer_lease),
            outcome: compare(&expected, bank.outcome),
        }
    }

    /// Separate synthetic rewrap receipt input with exact original context and epoch.
    #[derive(Clone, Copy, Eq, PartialEq)]
    pub struct RewrapObservation {
        pub original: AuthorityTuple,
        pub target_epoch: u64,
        pub receipt: Id,
    }

    /// Caller-held, non-clone synthetic cursor. One matching proposal may be emitted;
    /// duplicate exact receipt does not cause new progress and unresolved receipts
    /// never advance. No durable cursor is modified here.
    pub struct RewrapCursor {
        expected: RewrapObservation,
        proposed: bool,
    }

    impl RewrapCursor {
        pub const fn new(expected: RewrapObservation) -> Self {
            Self {
                expected,
                proposed: false,
            }
        }
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum RewrapProposal {
        MatchedOnce,
        AlreadyProposed,
        Unresolved,
    }

    pub fn reconcile_rewrap(
        cursor: &mut RewrapCursor,
        observed: Evidence<RewrapObservation>,
    ) -> RewrapProposal {
        if compare(&cursor.expected, observed) != Comparison::Match {
            return RewrapProposal::Unresolved;
        }
        if cursor.proposed {
            return RewrapProposal::AlreadyProposed;
        }
        cursor.proposed = true;
        RewrapProposal::MatchedOnce
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        fn sample() -> AuthorityTuple {
            AuthorityTuple {
                store: [1; 16],
                scope: [2; 16],
                provider: [3; 16],
                incarnation: [4; 16],
                manifest: [5; 16],
                root: [6; 16],
                generation: 7,
                fence: 4,
                key_epoch: 2,
                wal_boundary: 10,
                operation: [8; 16],
            }
        }
        fn bank(t: AuthorityTuple, p: Purpose) -> FixtureBank {
            FixtureBank {
                bootstrap: Evidence::Confirmed(t),
                frame_manifest: Evidence::Confirmed(t),
                freshness: Evidence::Confirmed((t, p)),
                writer_lease: Evidence::Confirmed((t, p)),
                outcome: Evidence::Confirmed(t),
            }
        }
        #[test]
        fn exact_tuple_and_independent_current() {
            let t = sample();
            let p = Purpose::CurrentLive;
            assert!(reconcile(t, p, bank(t, p)).evidence_match());
            let mut b = bank(t, p);
            b.freshness = Evidence::Confirmed((t, Purpose::HistoricalRead));
            let report = reconcile(t, p, b);
            assert!(!report.evidence_match());
            assert_eq!(report.freshness, Comparison::Mismatch);
            let mut other = t;
            other.key_epoch = 3;
            b = bank(t, p);
            b.bootstrap = Evidence::Confirmed(other);
            let report = reconcile(t, p, b);
            assert_eq!(report.dimensions[8], Comparison::Mismatch);
            assert!(!report.evidence_match());
            b = bank(t, p);
            b.outcome = Evidence::Unknown;
            b.writer_lease = Evidence::Refused;
            let report = reconcile(t, p, b);
            assert_eq!(report.outcome, Comparison::Unavailable);
            assert_eq!(report.writer_lease, Comparison::Unavailable);
            assert!(!report.evidence_match());
        }
        #[test]
        fn every_tuple_dimension_and_every_source_independent() {
            let t = sample();
            let p = Purpose::CurrentLive;
            let mut mutations = [t; 11];
            mutations[0].store = [50; 16];
            mutations[1].scope = [50; 16];
            mutations[2].provider = [50; 16];
            mutations[3].incarnation = [50; 16];
            mutations[4].manifest = [50; 16];
            mutations[5].root = [50; 16];
            mutations[6].generation = 9;
            mutations[7].fence = 9;
            mutations[8].key_epoch = 9;
            mutations[9].wal_boundary = 9;
            mutations[10].operation = [50; 16];
            for (index, other) in mutations.iter().enumerate() {
                for source in 0..5 {
                    let mut b = bank(t, p);
                    match source {
                        0 => b.bootstrap = Evidence::Confirmed(*other),
                        1 => b.frame_manifest = Evidence::Confirmed(*other),
                        2 => b.freshness = Evidence::Confirmed((*other, p)),
                        3 => b.writer_lease = Evidence::Confirmed((*other, p)),
                        4 => b.outcome = Evidence::Confirmed(*other),
                        _ => unreachable!(),
                    }
                    let r = reconcile(t, p, b);
                    assert_eq!(r.dimensions[index], Comparison::Mismatch);
                    assert!(!r.evidence_match());
                    assert!(r
                        .dimensions
                        .iter()
                        .enumerate()
                        .all(|(at, status)| at == index || *status == Comparison::Match));
                }
            }
        }
        #[test]
        fn exact_original_receipt_once_not_new_wrapper() {
            let expected = RewrapObservation {
                original: sample(),
                target_epoch: 3,
                receipt: [9; 16],
            };
            let mut c = RewrapCursor::new(expected);
            let mut later = expected;
            later.target_epoch = 4;
            assert_eq!(
                reconcile_rewrap(&mut c, Evidence::Confirmed(later)),
                RewrapProposal::Unresolved
            );
            assert_eq!(
                reconcile_rewrap(&mut c, Evidence::Unknown),
                RewrapProposal::Unresolved
            );
            assert_eq!(
                reconcile_rewrap(&mut c, Evidence::Confirmed(expected)),
                RewrapProposal::MatchedOnce
            );
            assert_eq!(
                reconcile_rewrap(&mut c, Evidence::Confirmed(expected)),
                RewrapProposal::AlreadyProposed
            );
        }
    }
}
#[cfg(feature = "rec-evidence-v1")]
pub use evidence::*;

// Private inert P011 v1.0 metadata only: no provider, authenticated digest or root open.
#[cfg(feature = "rec-boot-struct1")]
#[cfg_attr(not(test), allow(dead_code))]
mod bootstrap {
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    type Id = [u8; 16];
    #[derive(Debug, PartialEq, Eq)]
    pub(super) struct BootMetadataView<'a> {
        original: &'a [u8],
        profile: &'a [u8; 4],
        store: &'a Id,
        generation: u64,
        slot: u8,
        digest: &'a [u8; 32],
        context: &'a Id,
    }
    #[derive(Copy, Clone)]
    pub(super) struct Expected {
        pub store: Id,
        pub generation: u64,
        pub slot: u8,
        pub digest: [u8; 32],
        pub context: Id,
    }
    #[derive(Debug, Eq, PartialEq)]
    pub(super) enum StructuralMatch {
        Match,
        Mismatch,
    }
    pub(super) struct Work {
        pub remaining: u64,
        pub stop: bool,
    }
    fn err(code: ErrorCode) -> G1vError {
        G1vError::refusal(code, OperationPhase::Validation)
    }
    fn invalid() -> G1vError {
        err(ErrorCode::InvalidValue)
    }
    impl Work {
        fn pay(&mut self, n: usize) -> Result<()> {
            if self.stop {
                return Err(err(ErrorCode::Cancelled));
            }
            let n = u64::try_from(n).map_err(|_| err(ErrorCode::ResourceExhausted))?;
            self.remaining = self
                .remaining
                .checked_sub(n)
                .ok_or_else(|| err(ErrorCode::ResourceExhausted))?;
            Ok(())
        }
    }
    fn take<'a>(remaining: &mut &'a [u8], n: usize, work: &mut Work) -> Result<&'a [u8]> {
        work.pay(1)?;
        if remaining.len() < n {
            return Err(invalid());
        }
        work.pay(n)?;
        let (head, tail) = remaining.split_at(n);
        *remaining = tail;
        Ok(head)
    }
    fn field<'a, const N: usize>(
        remaining: &mut &'a [u8],
        id: u16,
        work: &mut Work,
    ) -> Result<&'a [u8; N]> {
        let hdr = take(remaining, 8, work)?;
        if u16::from_le_bytes(hdr[..2].try_into().map_err(|_| invalid())?) != id
            || u16::from_le_bytes(hdr[2..4].try_into().map_err(|_| invalid())?) != 1
            || u32::from_le_bytes(hdr[4..8].try_into().map_err(|_| invalid())?)
                != u32::try_from(N).map_err(|_| invalid())?
        {
            return Err(invalid());
        }
        take(remaining, N, work)?.try_into().map_err(|_| invalid())
    }
    pub(super) fn parse<'a>(
        bytes: &'a [u8],
        admitted: bool,
        complete: bool,
        work: &mut Work,
    ) -> Result<BootMetadataView<'a>> {
        work.pay(1)?;
        if !admitted {
            return Err(err(ErrorCode::Denied));
        }
        if !complete {
            return Err(err(ErrorCode::Unavailable));
        }
        let mut remaining = bytes;
        let header = take(&mut remaining, 16, work)?;
        if &header[..8] != b"SDBBOOT1" {
            return Err(invalid());
        }
        let major = u16::from_le_bytes(header[8..10].try_into().map_err(|_| invalid())?);
        let minor = u16::from_le_bytes(header[10..12].try_into().map_err(|_| invalid())?);
        let len = usize::try_from(u32::from_le_bytes(
            header[12..16].try_into().map_err(|_| invalid())?,
        ))
        .map_err(|_| invalid())?;
        if len != remaining.len() {
            return Err(invalid());
        }
        if major != 1 || minor != 0 {
            return Err(err(ErrorCode::Unsupported));
        }
        if len != 125 {
            return Err(invalid());
        }
        let profile = field::<4>(&mut remaining, 1, work)?;
        if profile != b"P1R1" {
            return Err(invalid());
        }
        let store = field::<16>(&mut remaining, 2, work)?;
        if *store == [0; 16] {
            return Err(invalid());
        }
        let generation = u64::from_le_bytes(*field::<8>(&mut remaining, 3, work)?);
        let slot = field::<1>(&mut remaining, 4, work)?[0];
        if u64::from(slot) != generation % 2 {
            return Err(invalid());
        }
        let digest = field::<32>(&mut remaining, 5, work)?;
        let context = field::<16>(&mut remaining, 6, work)?;
        if *context == [0; 16] || !remaining.is_empty() {
            return Err(invalid());
        }
        work.pay(1)?;
        Ok(BootMetadataView {
            original: bytes,
            profile,
            store,
            generation,
            slot,
            digest,
            context,
        })
    }
    impl BootMetadataView<'_> {
        pub(super) fn original(&self) -> &[u8] {
            self.original
        }
        pub(super) fn metadata(&self) -> (&[u8; 4], &Id, u64, u8, &[u8; 32], &Id) {
            (
                self.profile,
                self.store,
                self.generation,
                self.slot,
                self.digest,
                self.context,
            )
        }
        pub(super) fn matches(
            &self,
            expected: Expected,
            work: &mut Work,
        ) -> Result<StructuralMatch> {
            work.pay(146)?; // 2 operands each: 16+8+1+32+16; fixed typed comparison.
            let matched = *self.store == expected.store
                && self.generation == expected.generation
                && self.slot == expected.slot
                && *self.digest == expected.digest
                && *self.context == expected.context;
            work.pay(1)?;
            Ok(if matched {
                StructuralMatch::Match
            } else {
                StructuralMatch::Mismatch
            })
        }
    }
}

#[cfg(all(test, feature = "rec-boot-struct1"))]
#[path = "../../../tests/compatibility/protected_bootstrap_metadata.rs"]
mod protected_bootstrap_metadata;
