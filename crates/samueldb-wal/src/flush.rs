//! Original attempt physical stage; never a logical terminal receipt.
use crate::{invalid, parse_frame, Record, WalLocator};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_storage_api::{
    barrier_checked, reconcile_stage, submit_checked, DurableStorePort, PhysicalBinding,
    PhysicalProgress, PreparedPhysicalWrite,
};

/// Exact scalars copied from the parsed submitted reservation. Original key
/// and scope remain borrowed through the Core binding, never caller-supplied
/// as a replacement. Inert until independently checked stage progress.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReservationIdentity {
    pub store: [u8; 16],
    pub tx: [u8; 16],
    pub object: [u8; 16],
    pub window: u64,
    pub digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerminalIdentity {
    Commit {
        tx: [u8; 16],
        position: u64,
        digest: [u8; 32],
    },
    Abort {
        tx: [u8; 16],
        window: u64,
        digest: [u8; 32],
        reason: u8,
    },
}
#[derive(Clone, Copy)]
enum SemanticIdentity {
    Reservation(ReservationIdentity),
    Begin,
    Terminal(TerminalIdentity),
}
fn exact_key(
    binding: &PhysicalBinding<'_, '_>,
    key: crate::OperationKey<'_>,
    window: u64,
    digest: [u8; 32],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<bool> {
    let original = binding.attempt().original().ok_or_else(invalid)?;
    original_key_matches(original, key, window, digest, g, cancel)
}
fn original_key_matches(
    original: samueldb_core::context::OriginalOperation<'_>,
    key: crate::OperationKey<'_>,
    window: u64,
    digest: [u8; 32],
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<bool> {
    let original_key = crate::OperationKey {
        tenant: original.scope().tenant(),
        kind: original.kind(),
        client: original.scope().client(),
        key: original.key(),
    };
    Ok(crate::record::same_key(key, original_key, g, cancel)?
        && window == original.window()
        && digest == original.digest())
}

pub struct PreparedWalWrite<'p, 'a> {
    binding: &'p PhysicalBinding<'p, 'a>,
    write: PreparedPhysicalWrite<'p, 'a>,
    locator: WalLocator,
    writer: [u8; 16],
    semantic: SemanticIdentity,
    first: u64,
    candidate_digest: Option<[u8; 32]>,
    prefix: Option<ChargedBuffer<'a, Vec<u8>>>,
    require_written_prefix: bool,
}
/// Inert result of checked provider observation tied to the original
/// submitted attempt; exact-file barrier does not imply logical decision.
/// ```compile_fail
/// fn fake(stage:&mut samueldb_wal::WalStage<'_,'_>) {
/// stage.progress = samueldb_storage_api::PhysicalProgress::ExactFileBarrier{end:1};
/// }
/// ```
pub struct WalStage<'p, 'a> {
    binding: &'p PhysicalBinding<'p, 'a>,
    locator: WalLocator,
    writer: [u8; 16],
    progress: PhysicalProgress,
    semantic: SemanticIdentity,
    first: u64,
    candidate_digest: Option<[u8; 32]>,
    written_prefix_verified: bool,
}
impl<'p, 'a> WalStage<'p, 'a> {
    pub fn binding(&self) -> &PhysicalBinding<'p, 'a> {
        self.binding
    }
    pub fn writer(&self) -> [u8; 16] {
        self.writer
    }
    pub fn locator(&self) -> WalLocator {
        self.locator
    }
    pub fn reservation_identity(&self) -> Option<ReservationIdentity> {
        match self.semantic {
            SemanticIdentity::Reservation(r) => Some(r),
            _ => None,
        }
    }
    pub fn terminal_identity(&self) -> Option<TerminalIdentity> {
        match self.semantic {
            SemanticIdentity::Terminal(t) => Some(t),
            _ => None,
        }
    }
    /// Digest binds exact full scanned candidate bytes; not reachability or barrier proof.
    pub fn candidate_digest(&self) -> Option<[u8; 32]> {
        self.candidate_digest
    }
    /// True only after independent provider exact end-prefix readback under
    /// the original current barrier and binding. Not a semantic receipt.
    pub fn written_prefix_verified(&self) -> bool {
        self.written_prefix_verified
    }
    pub fn first_ordinal(&self) -> u64 {
        self.first
    }
    pub fn progress(&self) -> PhysicalProgress {
        self.progress
    }
}
/// Inert structural End preparation. The checked digest identifies bytes only;
/// the permanent append-fence and actual rotation owner have not qualified it.
/// No append or conversion into PreparedWalWrite is exposed.
/// ```compile_fail
/// fn forge(end:samueldb_wal::PreparedWalEnd) {
///     let _=end.append();
/// }
/// ```
pub struct PreparedWalEnd {
    context: crate::WalContext,
    locator: WalLocator,
    extent: (u64, u64),
    digest: [u8; 32],
}
impl PreparedWalEnd {
    pub fn context(&self) -> crate::WalContext {
        self.context
    }
    pub fn locator(&self) -> WalLocator {
        self.locator
    }
    pub fn extent(&self) -> (u64, u64) {
        self.extent
    }
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
}

impl<'p, 'a> PreparedWalWrite<'p, 'a> {
    pub fn prepare(
        binding: &'p PhysicalBinding<'p, 'a>,
        writer: [u8; 16],
        locator: WalLocator,
        frame: &[u8],
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        if locator.object == 0 || writer == [0; 16] {
            return Err(invalid());
        }
        let record = parse_frame(frame, locator.ordinal, binding.extent().offset(), g, cancel)?;
        crate::step(g, cancel, crate::n(frame.len())?)?;
        let semantic = match record.record() {
            Record::Reservation(r)
                if binding.attempt().phase() == samueldb_core::context::DurablePhase::Reserve
                    && r.store == binding.media().store
                    && exact_key(binding, r.key, r.window, r.digest, g, cancel)? =>
            {
                SemanticIdentity::Reservation(ReservationIdentity {
                    store: r.store,
                    tx: r.tx,
                    object: r.object,
                    window: r.window,
                    digest: r.digest,
                })
            }
            Record::Begin(b)
                if binding.attempt().phase() == samueldb_core::context::DurablePhase::Write
                    && b.key.is_some() =>
            {
                if !exact_key(
                    binding,
                    b.key.ok_or_else(invalid)?,
                    b.window,
                    b.digest,
                    g,
                    cancel,
                )? {
                    return Err(invalid());
                }
                SemanticIdentity::Begin
            }
            _ => return Err(invalid()),
        };
        let write = PreparedPhysicalWrite::prepare(binding, frame, g)?;
        if let Err(e) = crate::check_cancel(cancel) {
            write.release_checked()?;
            return Err(e);
        }
        Ok(Self {
            binding,
            write,
            locator,
            writer,
            semantic,
            first: locator.ordinal,
            candidate_digest: None,
            prefix: None,
            require_written_prefix: false,
        })
    }
    /// Prepare the selected exact reservation from a complete, unsealed
    /// candidate prefix. Unlike standalone frame preparation this consumes
    /// all prior bytes for an independent provider comparison before append.
    pub fn prepare_reservation(
        binding: &'p PhysicalBinding<'p, 'a>,
        scan: &crate::SegmentScan<'_, 'a>,
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        binding.validate_current(g)?;
        if binding.attempt().phase() != samueldb_core::context::DurablePhase::Reserve
            || !scan.same_ledger(g)
            || !scan.complete()
            || scan.sealed()
            || scan.has_open_batch()
            || scan.context().store != binding.media().store
        {
            return Err(invalid());
        }
        let (record, r) = check_reservation_prefix(scan, g, cancel)?;
        if r.store != binding.media().store
            || !exact_key(binding, r.key, r.window, r.digest, g, cancel)?
        {
            return Err(invalid());
        }
        let semantic = SemanticIdentity::Reservation(ReservationIdentity {
            store: r.store,
            tx: r.tx,
            object: r.object,
            window: r.window,
            digest: r.digest,
        });
        Self::prepare_suffix(binding, scan, record.ordinal(), semantic, true, g, cancel)
    }

    /// Prepare selected same-file Create batch after its exact persisted
    /// allocation frame. The provider must independently compare the full
    /// prefix including that reservation before the batch can be submitted.
    /// Transaction owns typed descriptor, logical application and receipt.
    pub fn prepare_create_batch(
        binding: &'p PhysicalBinding<'p, 'a>,
        scan: &crate::SegmentScan<'_, 'a>,
        first_ordinal: u64,
        reservation_locator: WalLocator,
        canonical_descriptor: &[u8],
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        binding.validate_current(g)?;
        if !matches!(
            binding.attempt().phase(),
            samueldb_core::context::DurablePhase::Write
                | samueldb_core::context::DurablePhase::Commit
        ) || !scan.same_ledger(g)
            || scan.context().store != binding.media().store
        {
            return Err(invalid());
        }
        let reservation = check_create_prefix(
            scan,
            first_ordinal,
            reservation_locator,
            canonical_descriptor,
            g,
            cancel,
        )?;
        if !exact_key(
            binding,
            reservation.key,
            reservation.window,
            reservation.digest,
            g,
            cancel,
        )? {
            return Err(invalid());
        }
        let terminal = scan.records().last().ok_or_else(invalid)?;
        let Record::Commit(c) = terminal.record() else {
            return Err(invalid());
        };
        Self::prepare_suffix(
            binding,
            scan,
            first_ordinal,
            SemanticIdentity::Terminal(TerminalIdentity::Commit {
                tx: c.tx,
                position: c.position,
                digest: c.digest,
            }),
            true,
            g,
            cancel,
        )
    }
    /// Exact selected nonempty row-only batch, independently typed against
    /// verified prior KV or relation descriptors in this active genesis
    /// segment. One canonical physical key per effect, in complete
    /// object-ID/key byte order, including mixed objects. One frontier advance
    /// for the batch; no allocation burn, epoch advance, Intent, row version
    /// authority or logical receipt.
    pub fn prepare_row_batch(
        binding: &'p PhysicalBinding<'p, 'a>,
        scan: &crate::SegmentScan<'_, 'a>,
        first_ordinal: u64,
        canonical_request: &[u8],
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        binding.validate_current(g)?;
        if !matches!(
            binding.attempt().phase(),
            samueldb_core::context::DurablePhase::Write
                | samueldb_core::context::DurablePhase::Commit
        ) || !scan.same_ledger(g)
            || scan.context().store != binding.media().store
        {
            return Err(invalid());
        }
        let (b, c) = check_row_prefix(scan, first_ordinal, canonical_request, g, cancel)?;
        if !exact_key(
            binding,
            b.key.ok_or_else(invalid)?,
            b.window,
            b.digest,
            g,
            cancel,
        )? {
            return Err(invalid());
        }
        Self::prepare_suffix(
            binding,
            scan,
            first_ordinal,
            SemanticIdentity::Terminal(TerminalIdentity::Commit {
                tx: c.tx,
                position: c.position,
                digest: c.digest,
            }),
            true,
            g,
            cancel,
        )
    }

    /// A terminal can be staged only from the last exact complete structural
    /// candidate frame whose validated contiguous batch/original scope match.
    /// The transaction owner must independently verify logical effects, current
    /// persisted prefix and the native WAL object/header identity. No receipt.
    pub fn prepare_terminal(
        binding: &'p PhysicalBinding<'p, 'a>,
        locator: WalLocator,
        scan: &crate::SegmentScan<'_, 'a>,
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        if !matches!(
            binding.attempt().phase(),
            samueldb_core::context::DurablePhase::Write
                | samueldb_core::context::DurablePhase::Commit
        ) || !scan.same_ledger(g)
            || !scan.complete()
            || scan.sealed()
            || scan.context().store != binding.media().store
            || scan.context().object != locator.object
        {
            return Err(invalid());
        }
        let record = scan.records().last().ok_or_else(invalid)?;
        if record.ordinal() != locator.ordinal
            || record.extent() != (binding.extent().offset(), binding.extent().end())
        {
            return Err(invalid());
        }
        let semantic = match record.record() {
            Record::Commit(c) => {
                let start = usize::try_from(c.first).map_err(|_| crate::exhausted())?;
                let begin = scan.records().get(start).ok_or_else(invalid)?.record();
                let Record::Begin(b) = begin else {
                    return Err(invalid());
                };
                if !exact_key(
                    binding,
                    b.key.ok_or_else(invalid)?,
                    b.window,
                    c.digest,
                    g,
                    cancel,
                )? {
                    return Err(invalid());
                }
                SemanticIdentity::Terminal(TerminalIdentity::Commit {
                    tx: c.tx,
                    position: c.position,
                    digest: c.digest,
                })
            }
            Record::Abort(a) if exact_key(binding, a.key, a.window, a.digest, g, cancel)? => {
                // Outcome-only refusal still requires independently established
                // owner proof; decoded abort alone is never a terminal decision.
                SemanticIdentity::Terminal(TerminalIdentity::Abort {
                    tx: a.tx,
                    window: a.window,
                    digest: a.digest,
                    reason: a.reason,
                })
            }
            _ => return Err(invalid()),
        };
        Self::prepare_suffix(binding, scan, locator.ordinal, semantic, false, g, cancel)
    }

    /// Preflight exact complete original transaction suffix, submitted once.
    /// The scanner owns framing/order/batch authentication; this does not own logical effects.
    pub fn prepare_batch(
        binding: &'p PhysicalBinding<'p, 'a>,
        scan: &crate::SegmentScan<'_, 'a>,
        first_ordinal: u64,
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        if !matches!(
            binding.attempt().phase(),
            samueldb_core::context::DurablePhase::Write
                | samueldb_core::context::DurablePhase::Commit
        ) || !scan.same_ledger(g)
            || !scan.complete()
            || scan.sealed()
            || scan.context().store != binding.media().store
        {
            return Err(invalid());
        }
        let terminal = scan.records().last().ok_or_else(invalid)?;
        let first = scan
            .records()
            .get(usize::try_from(first_ordinal).map_err(|_| crate::exhausted())?)
            .ok_or_else(invalid)?;
        let semantic = match terminal.record() {
            Record::Commit(c) if c.first == first_ordinal => {
                let Record::Begin(b) = first.record() else {
                    return Err(invalid());
                };
                if !exact_key(
                    binding,
                    b.key.ok_or_else(invalid)?,
                    b.window,
                    c.digest,
                    g,
                    cancel,
                )? {
                    return Err(invalid());
                }
                SemanticIdentity::Terminal(TerminalIdentity::Commit {
                    tx: c.tx,
                    position: c.position,
                    digest: c.digest,
                })
            }
            Record::Abort(a)
                if a.begin == Some(first_ordinal)
                    || (a.begin.is_none() && terminal.ordinal() == first_ordinal) =>
            {
                if !exact_key(binding, a.key, a.window, a.digest, g, cancel)? {
                    return Err(invalid());
                }
                SemanticIdentity::Terminal(TerminalIdentity::Abort {
                    tx: a.tx,
                    window: a.window,
                    digest: a.digest,
                    reason: a.reason,
                })
            }
            _ => return Err(invalid()),
        };
        Self::prepare_suffix(binding, scan, first_ordinal, semantic, false, g, cancel)
    }

    /// Prepare inert metadata for the final End frame. No live append is
    /// possible until exact closure/rotation authority and permanent fence exist.
    pub fn prepare_end(
        binding: &'p PhysicalBinding<'p, 'a>,
        scan: &crate::SegmentScan<'_, 'a>,
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<PreparedWalEnd> {
        binding.validate_current(g)?;
        if !matches!(
            binding.attempt().phase(),
            samueldb_core::context::DurablePhase::Write
                | samueldb_core::context::DurablePhase::Commit
        ) || !scan.same_ledger(g)
            || !scan.complete()
            || scan.has_open_batch()
            || scan.context().store != binding.media().store
        {
            return Err(invalid());
        }
        let record = scan.records().last().ok_or_else(invalid)?;
        if !matches!(record.record(), Record::End(_)) {
            return Err(invalid());
        }
        let digest = scan.sealed_digest().ok_or_else(invalid)?;
        suffix_geometry(
            scan,
            record.ordinal(),
            binding.extent().offset(),
            binding.extent().end(),
        )?;
        crate::check_cancel(cancel)?;
        Ok(PreparedWalEnd {
            context: scan.context(),
            locator: WalLocator {
                object: scan.context().object,
                ordinal: record.ordinal(),
            },
            extent: record.extent(),
            digest,
        })
    }

    fn prepare_suffix(
        binding: &'p PhysicalBinding<'p, 'a>,
        scan: &crate::SegmentScan<'_, 'a>,
        first: u64,
        semantic: SemanticIdentity,
        require_written_prefix: bool,
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let (before, suffix, terminal) = suffix_geometry(
            scan,
            first,
            binding.extent().offset(),
            binding.extent().end(),
        )?;
        let prefix = copy_prefix(
            if require_written_prefix {
                scan.bytes()
            } else {
                before
            },
            g,
            cancel,
        )?;
        let write = match PreparedPhysicalWrite::prepare(binding, suffix, g) {
            Ok(w) => w,
            Err(e) => {
                prefix.release_checked()?;
                return Err(e);
            }
        };
        if let Err(e) = crate::check_cancel(cancel) {
            settle_before_submission(write, Some(prefix))?;
            return Err(e);
        }
        Ok(Self {
            binding,
            write,
            locator: WalLocator {
                object: scan.context().object,
                ordinal: terminal,
            },
            writer: scan.context().writer,
            semantic,
            first,
            candidate_digest: Some(scan.observed_digest()),
            prefix: Some(prefix),
            require_written_prefix,
        })
    }
    /// Consume an unsubmitted candidate after final authorization or other
    /// pre-submit refusal. Both private charged owners are settled even when
    /// one settlement fails. No provider call, authority or receipt.
    pub fn discard_before_submission(self) -> Result<()> {
        settle_before_submission(self.write, self.prefix)
    }
    /// Err exclusively means the possible provider submission boundary was
    /// not entered. After entry, failures are represented by an original
    /// scoped WalStage, including UnknownPossibleSubmission; never Err.
    pub fn append<P: DurableStorePort<'a>>(
        self,
        port: &P,
        instance: &P::Instance,
        object: &P::ReachableObject,
        fence: &mut P::Fence,
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<WalStage<'p, 'a>> {
        let Self {
            binding,
            write,
            locator,
            writer,
            semantic,
            first,
            candidate_digest,
            mut prefix,
            require_written_prefix,
        } = self;
        if let Err(e) = crate::check_cancel(cancel) {
            settle_before_submission(write, prefix)?;
            return Err(e);
        }
        if let Err(e) = port.check_object_coordinate(
            instance,
            object,
            fence,
            binding,
            writer,
            locator.object,
            g,
        ) {
            settle_before_submission(write, prefix)?;
            return Err(e);
        }
        if let Some(p) = prefix.as_ref() {
            // Full frozen candidate is kept only for selected typed paths.
            // Its prior slice is still exactly the binding's append offset.
            let checked = (|| {
                let prior = p
                    .as_slice()
                    .get(
                        ..usize::try_from(binding.extent().offset())
                            .map_err(|_| crate::exhausted())?,
                    )
                    .ok_or_else(invalid)?;
                port.check_exact_prefix(instance, object, fence, binding, prior, g)?;
                crate::check_cancel(cancel)
            })();
            if let Err(e) = checked {
                settle_before_submission(write, prefix.take())?;
                return Err(e);
            }
            if !require_written_prefix {
                if let Some(p) = prefix.take() {
                    if let Err(e) = p.release_checked() {
                        write.release_checked()?;
                        return Err(e);
                    }
                }
            }
        }
        let unknown = PhysicalProgress::UnknownPossibleSubmission {
            confirmed_end: binding.extent().offset(),
        };
        // Once provider call can run, refusal/cancellation is never retried as a new append.
        let progress = match submit_checked(port, instance, object, fence, write, g) {
            Ok(observation) => {
                match reconcile_stage(port, instance, object, fence, binding, observation, g) {
                    Ok(s) => {
                        if port
                            .check_object_coordinate(
                                instance,
                                object,
                                fence,
                                binding,
                                writer,
                                locator.object,
                                g,
                            )
                            .is_ok()
                        {
                            s.progress()
                        } else {
                            retired_progress(
                                s.progress(),
                                binding.extent().offset(),
                                binding.extent().end(),
                            )
                        }
                    }
                    Err(_) => unknown,
                }
            }
            Err(_) => unknown,
        };
        let mut progress = match progress {
            PhysicalProgress::ConfirmedPrefix { end } if end == binding.extent().end() => {
                if crate::check_cancel(cancel).is_err()
                    || port
                        .check_object_coordinate(
                            instance,
                            object,
                            fence,
                            binding,
                            writer,
                            locator.object,
                            g,
                        )
                        .is_err()
                {
                    PhysicalProgress::UnknownPossibleSubmission { confirmed_end: end }
                } else {
                    match barrier_checked(port, instance, object, fence, binding, g) {
                        Ok(obs) => {
                            match reconcile_stage(port, instance, object, fence, binding, obs, g) {
                                Ok(s)
                                    if matches!(s.progress(),PhysicalProgress::ExactFileBarrier{end:e} if e==end)
                                        && port
                                            .check_object_coordinate(
                                                instance,
                                                object,
                                                fence,
                                                binding,
                                                writer,
                                                locator.object,
                                                g,
                                            )
                                            .is_ok() =>
                                {
                                    s.progress()
                                }
                                _ => PhysicalProgress::UnknownPossibleSubmission {
                                    confirmed_end: end,
                                },
                            }
                        }
                        Err(_) => {
                            PhysicalProgress::UnknownPossibleSubmission { confirmed_end: end }
                        }
                    }
                }
            }
            // submit classification cannot itself stand in for separate file barrier
            PhysicalProgress::ExactFileBarrier { end } => {
                PhysicalProgress::UnknownPossibleSubmission { confirmed_end: end }
            }
            other => other,
        };
        // No fallible post-submission path may turn an original possible
        // submission into absence. Exact typed positive proof requires the
        // provider's independent complete written-prefix observation.
        let mut written_prefix_verified = false;
        if require_written_prefix {
            if let Some(p) = prefix.take() {
                let checked = matches!(progress,PhysicalProgress::ExactFileBarrier{end} if end==binding.extent().end())
                    && crate::check_cancel(cancel).is_ok()
                    && port
                        .check_exact_written_prefix(
                            instance,
                            object,
                            fence,
                            binding,
                            p.as_slice(),
                            g,
                        )
                        .is_ok();
                let settled = p.release_checked().is_ok();
                if checked && settled {
                    written_prefix_verified = true;
                } else if !matches!(progress, PhysicalProgress::NoSubmission) {
                    progress = retired_progress(
                        progress,
                        binding.extent().offset(),
                        binding.extent().end(),
                    );
                } else if !settled {
                    progress = unknown;
                }
            } else {
                progress = unknown;
            }
        }
        if matches!(progress, PhysicalProgress::UnknownPossibleSubmission { .. }) {
            // Preserve original uncertainty even if an unsupported or stale
            // provider cannot establish its exact fence. The selected Native
            // provider poisons the exact retained root after possible submit.
            let _ = port.fence_original_uncertain(instance, object, fence, binding, g);
        }
        Ok(WalStage {
            binding,
            locator,
            writer,
            progress,
            semantic,
            first,
            candidate_digest,
            written_prefix_verified,
        })
    }
}

fn settle_before_submission<'p, 'a>(
    write: PreparedPhysicalWrite<'p, 'a>,
    prefix: Option<ChargedBuffer<'a, Vec<u8>>>,
) -> Result<()> {
    let write_settled = write.release_checked();
    let prefix_settled = match prefix {
        Some(p) => p.release_checked(),
        None => Ok(()),
    };
    write_settled.and(prefix_settled)
}

/// The selected genesis-segment mixed create/row cut. Not a logical owner
/// publication or physical authority. A closed checkpoint anchor is held.
#[derive(Clone, Copy)]
struct CatalogCut {
    high: u128,
    frontier: u64,
    epoch: u64,
}
impl CatalogCut {
    fn successor(self) -> Result<Self> {
        Ok(Self {
            high: self.high.checked_add(1).ok_or_else(crate::exhausted)?,
            frontier: self.frontier.checked_add(1).ok_or_else(crate::exhausted)?,
            epoch: self.epoch.checked_add(1).ok_or_else(crate::exhausted)?,
        })
    }
}
struct HistoricalDescriptor<'b> {
    id: [u8; 16],
    view: samueldb_encoding::D1cDescriptorView<'b>,
}
struct MixedHistory<'b, 'a> {
    cut: CatalogCut,
    selected: Option<CatalogCut>,
    descriptors: ChargedBuffer<'a, Vec<HistoricalDescriptor<'b>>>,
}
impl<'b, 'a> MixedHistory<'b, 'a> {
    fn bindings<'s>(
        &'s self,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<samueldb_encoding::D1cObjectDescriptor<'s>>>> {
        let mut out = g.try_retained_vector(crate::n(self.descriptors.as_slice().len())?)?;
        for d in self.descriptors.as_slice() {
            if out
                .try_push_owned(samueldb_encoding::D1cObjectDescriptor {
                    object_id: d.id,
                    descriptor: &d.view,
                })
                .is_err()
            {
                out.release_checked()?;
                return Err(crate::exhausted());
            }
        }
        Ok(out)
    }
    fn release_checked(self) -> Result<()> {
        self.descriptors.release_checked()
    }
}
fn complete_catalog_scan<'a>(
    scan: &crate::SegmentScan<'_, 'a>,
    g: &RequestGrant<'a>,
) -> Result<()> {
    if !scan.same_ledger(g)
        || !scan.complete()
        || scan.sealed()
        || scan.has_open_batch()
        || scan.context().previous_commit != 0
        || scan.context().preceding_sealed_digest != [0; 32]
    {
        return Err(invalid());
    }
    Ok(())
}
/// Reconstruct previous complete mixed selected catalog-create and row
/// transactions with descriptor bytes from exact verified prior Create
/// mutations. No arbitrary count bound; independently checked old row
/// versions and coherent application remain higher-level owner evidence.
fn check_mixed_history<'b, 'a>(
    scan: &crate::SegmentScan<'b, 'a>,
    prefix_records: usize,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<MixedHistory<'b, 'a>> {
    complete_catalog_scan(scan, g)?;
    reconstruct_mixed_history(scan, prefix_records, None, g, cancel)
}
/// Caller must qualify complete selected genesis geometry first. A selected
/// cut can only be captured at the end of a fully validated commit group.
fn reconstruct_mixed_history<'b, 'a>(
    scan: &crate::SegmentScan<'b, 'a>,
    prefix_records: usize,
    requested_end: Option<usize>,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<MixedHistory<'b, 'a>> {
    let prefix = scan.records().get(..prefix_records).ok_or_else(invalid)?;
    let capacity = prefix.iter().try_fold(0u64, |n, r| {
        crate::step(g, cancel, 1)?;
        if matches!(r.record(), Record::Reservation(_)) {
            n.checked_add(1).ok_or_else(crate::exhausted)
        } else {
            Ok(n)
        }
    })?;
    let mut history = MixedHistory {
        cut: CatalogCut {
            high: 1,
            frontier: 0,
            epoch: 0,
        },
        selected: None,
        descriptors: g.try_retained_vector(capacity)?,
    };
    let result = (|| {
        let mut remaining = prefix;
        while let Some(first) = remaining.first() {
            crate::step(g, cancel, 1)?;
            match first.record() {
                Record::Reservation(_) => {
                    let group = remaining.get(..4).ok_or_else(invalid)?;
                    let r =
                        check_create_group(group, scan.context(), history.cut, None, g, cancel)?;
                    let Record::Mutation(m) = group[2].record() else {
                        return Err(invalid());
                    };
                    let view = samueldb_encoding::decode_d1c_descriptor(m.value, g, cancel)?;
                    history
                        .descriptors
                        .try_push_owned(HistoricalDescriptor { id: r.object, view })
                        .map_err(|_| crate::exhausted())?;
                    history.cut = history.cut.successor()?;
                    remaining = &remaining[4..];
                }
                Record::Begin(_) => {
                    let mut len = 0usize;
                    for r in remaining {
                        crate::step(g, cancel, 1)?;
                        len = len.checked_add(1).ok_or_else(crate::exhausted)?;
                        if matches!(r.record(), Record::Commit(_)) {
                            break;
                        }
                    }
                    let group = remaining.get(..len).ok_or_else(invalid)?;
                    let bindings = history.bindings(g)?;
                    let checked = check_row_group(
                        group,
                        scan.context(),
                        history.cut,
                        bindings.as_slice(),
                        None,
                        g,
                        cancel,
                    );
                    bindings.release_checked()?;
                    checked?;
                    history.cut.frontier = history
                        .cut
                        .frontier
                        .checked_add(1)
                        .ok_or_else(crate::exhausted)?;
                    remaining = &remaining[len..];
                }
                _ => return Err(invalid()),
            }
            let processed = prefix_records
                .checked_sub(remaining.len())
                .ok_or_else(invalid)?;
            if requested_end == Some(processed) {
                history.selected = Some(history.cut);
            }
        }
        if requested_end.is_some() && history.selected.is_none() {
            return Err(invalid());
        }
        crate::check_cancel(cancel)
    })();
    if let Err(e) = result {
        history.release_checked()?;
        return Err(e);
    }
    Ok(history)
}
/// Structural observation of one exact selected mixed-history commit cut.
/// This private construction is not a reachable-file proof, a native seal,
/// a verified row-version ledger, authorization or logical receipt.
///
/// ```compile_fail
/// fn rewrite(cut: &mut samueldb_wal::SelectedWalCut<'_, '_>) {
///     cut.commit.position = 999;
/// }
/// ```
pub struct SelectedWalCut<'b, 'a> {
    context: crate::WalContext,
    observed_digest: [u8; 32],
    sealed_digest: Option<[u8; 32]>,
    locator: WalLocator,
    commit: crate::Commit,
    cut: CatalogCut,
    history: MixedHistory<'b, 'a>,
}
impl<'b, 'a> SelectedWalCut<'b, 'a> {
    pub fn context(&self) -> crate::WalContext {
        self.context
    }
    pub fn observed_digest(&self) -> [u8; 32] {
        self.observed_digest
    }
    /// A structural End digest only, not physical retirement.
    pub fn sealed_digest(&self) -> Option<[u8; 32]> {
        self.sealed_digest
    }
    pub fn locator(&self) -> WalLocator {
        self.locator
    }
    pub fn commit(&self) -> crate::Commit {
        self.commit
    }
    pub fn high_water(&self) -> u128 {
        self.cut.high
    }
    pub fn frontier(&self) -> u64 {
        self.cut.frontier
    }
    pub fn catalog_epoch(&self) -> u64 {
        self.cut.epoch
    }
    /// Only a previously created exact descriptor at this requested cut;
    /// a later descriptor must never authorize or retype an earlier row.
    /// A missing descriptor refuses rather than implying absent row.
    pub fn descriptor_at_cut(
        &self,
        object: [u8; 16],
        g: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<&samueldb_encoding::D1cDescriptorView<'b>> {
        if !self.history.descriptors.same_ledger(g) || u128::from_be_bytes(object) > self.cut.high {
            return Err(invalid());
        }
        for d in self.history.descriptors.as_slice() {
            crate::step(g, cancel, 1)?;
            if d.id == object && d.view.epoch() <= self.cut.epoch {
                crate::check_cancel(cancel)?;
                return Ok(&d.view);
            }
        }
        Err(invalid())
    }
    pub fn release_checked(self) -> Result<()> {
        self.history.release_checked()
    }
}

/// Exact requested terminal in a complete selected mixed genesis scan. All
/// semantic groups in the full observed extent (including the later suffix)
/// must verify. A checked final structural End may be present; neither it
/// nor this observation physically retires the segment. Cross-segment,
/// unmatched reservation, abort, open batch and unqualified anchors refuse.
/// The checkpoint/outcome owner still verifies exact previous row versions
/// and the native provider still qualifies the exact physical object.
pub fn verify_selected_genesis_commit<'b, 'a>(
    scan: &crate::SegmentScan<'b, 'a>,
    locator: WalLocator,
    position: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<SelectedWalCut<'b, 'a>> {
    if !scan.same_ledger(g)
        || !scan.complete()
        || scan.has_open_batch()
        || scan.context().previous_commit != 0
        || scan.context().preceding_sealed_digest != [0; 32]
        || locator.object != scan.context().object
        || position == 0
        || position > scan.last_commit()
    {
        return Err(invalid());
    }
    let ix = usize::try_from(locator.ordinal).map_err(|_| crate::exhausted())?;
    let record = scan.records().get(ix).ok_or_else(invalid)?;
    let Record::Commit(commit) = record.record() else {
        return Err(invalid());
    };
    if record.ordinal() != locator.ordinal || commit.position != position {
        return Err(invalid());
    }
    let selected_end = ix.checked_add(1).ok_or_else(crate::exhausted)?;
    let end = if scan.sealed() {
        let (seal, preceding) = scan.records().split_last().ok_or_else(invalid)?;
        if !matches!(seal.record(), Record::End(_)) {
            return Err(invalid());
        }
        preceding.len()
    } else {
        scan.records().len()
    };
    if selected_end > end {
        return Err(invalid());
    }
    let history = reconstruct_mixed_history(scan, end, Some(selected_end), g, cancel)?;
    let Some(cut) = history.selected else {
        history.release_checked()?;
        return Err(invalid());
    };
    if cut.frontier != position || history.cut.frontier != scan.last_commit() {
        history.release_checked()?;
        return Err(invalid());
    }
    Ok(SelectedWalCut {
        context: scan.context(),
        observed_digest: scan.observed_digest(),
        sealed_digest: scan.sealed_digest(),
        locator,
        commit,
        cut,
        history,
    })
}

/// Inert independently supplied comparison facts for a particular original
/// Commit in one complete currently observed genesis segment. Neither these
/// values nor scope revision certify current authorization or reachability.
#[derive(Clone, Copy)]
pub struct SelectedOriginalExpectation<'p> {
    pub context: crate::WalContext,
    pub observed_digest: [u8; 32],
    pub locator: WalLocator,
    pub position: u64,
    pub tx: [u8; 16],
    pub original: samueldb_core::context::OriginalOperation<'p>,
}

/// Structural original-scoped match kept distinct from a generic cut. This
/// private constructor does not make a durable decision, disclose a receipt,
/// prove scope revision, or permit a replacement submission.
///
/// ```compile_fail
/// fn substitute<'b,'a>(cut: samueldb_wal::SelectedWalCut<'b,'a>, begin: samueldb_wal::Begin<'b>) {
///     let _ = samueldb_wal::SelectedOriginalCommit { cut, begin };
/// }
/// ```
pub struct SelectedOriginalCommit<'b, 'a> {
    cut: SelectedWalCut<'b, 'a>,
    begin: crate::Begin<'b>,
}
impl<'b, 'a> SelectedOriginalCommit<'b, 'a> {
    pub fn cut(&self) -> &SelectedWalCut<'b, 'a> {
        &self.cut
    }
    /// Exact physical original fields only. The current policy and typed
    /// logical outcome belong to their independent owners.
    pub fn begin(&self) -> crate::Begin<'b> {
        self.begin
    }
    pub fn release_checked(self) -> Result<()> {
        self.cut.release_checked()
    }
}

/// Verify exact context, observed whole-object digest, scoped original
/// operation, expected TxID and terminal at its named position. The complete
/// typed mixed prefix and later suffix must validate before returning a
/// privately constructed match. The original request digest is not
/// regenerated at the current catalog epoch. No search, latest fallback,
/// inferred NotAdmitted/Abort or physical/authorization proof.
pub fn verify_selected_original_commit<'b, 'a>(
    scan: &crate::SegmentScan<'b, 'a>,
    expected: SelectedOriginalExpectation<'_>,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<SelectedOriginalCommit<'b, 'a>> {
    if !scan.same_ledger(g) {
        return Err(invalid());
    }
    crate::step(g, cancel, 1)?;
    if !scan.complete()
        || expected.context != scan.context()
        || expected.observed_digest != scan.observed_digest()
        || expected.original.store_id().bytes() != expected.context.store
        || expected.locator.object != expected.context.object
    {
        return Err(invalid());
    }
    let ix = usize::try_from(expected.locator.ordinal).map_err(|_| crate::exhausted())?;
    let record = scan.records().get(ix).ok_or_else(invalid)?;
    let Record::Commit(commit) = record.record() else {
        return Err(invalid());
    };
    let start = usize::try_from(commit.first).map_err(|_| crate::exhausted())?;
    let begin_record = scan.records().get(start).ok_or_else(invalid)?;
    let Record::Begin(begin) = begin_record.record() else {
        return Err(invalid());
    };
    if record.ordinal() != expected.locator.ordinal
        || begin_record.ordinal() != commit.first
        || commit.position != expected.position
        || commit.tx != expected.tx
        || begin.tx != expected.tx
        || commit.digest != begin.digest
        || !original_key_matches(
            expected.original,
            begin.key.ok_or_else(invalid)?,
            begin.window,
            begin.digest,
            g,
            cancel,
        )?
    {
        return Err(invalid());
    }
    let cut = verify_selected_genesis_commit(scan, expected.locator, expected.position, g, cancel)?;
    Ok(SelectedOriginalCommit { cut, begin })
}

fn check_catalog_history<'a>(
    scan: &crate::SegmentScan<'_, 'a>,
    prefix_records: usize,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<CatalogCut> {
    let history = check_mixed_history(scan, prefix_records, g, cancel)?;
    let cut = history.cut;
    history.release_checked()?;
    Ok(cut)
}
fn check_row_prefix<'b, 'a>(
    scan: &crate::SegmentScan<'b, 'a>,
    first: u64,
    expected_request: &[u8],
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<(crate::Begin<'b>, crate::Commit)> {
    let at = usize::try_from(first).map_err(|_| crate::exhausted())?;
    let history = check_mixed_history(scan, at, g, cancel)?;
    let result = (|| {
        let group = scan.records().get(at..).ok_or_else(invalid)?;
        if group.first().map(crate::CheckedRecord::ordinal) != Some(first) {
            return Err(invalid());
        }
        let bindings = history.bindings(g)?;
        let checked = check_row_group(
            group,
            scan.context(),
            history.cut,
            bindings.as_slice(),
            Some(expected_request),
            g,
            cancel,
        );
        bindings.release_checked()?;
        checked
    })();
    history.release_checked()?;
    result
}
/// Historical exact row-only group under independently supplied immutable
/// descriptor bindings. Local cut from Begin is not global history proof.
pub fn verify_historical_row<'b, 'a>(
    scan: &crate::SegmentScan<'b, 'a>,
    commit_ordinal: u64,
    descriptors: &[samueldb_encoding::D1cObjectDescriptor<'_>],
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<(crate::Begin<'b>, crate::Commit)> {
    if !scan.same_ledger(g) || !scan.complete() {
        return Err(invalid());
    }
    let end = usize::try_from(commit_ordinal).map_err(|_| crate::exhausted())?;
    let terminal = scan.records().get(end).ok_or_else(invalid)?;
    let Record::Commit(c) = terminal.record() else {
        return Err(invalid());
    };
    if terminal.ordinal() != commit_ordinal {
        return Err(invalid());
    }
    let start = usize::try_from(c.first).map_err(|_| crate::exhausted())?;
    let group = scan.records().get(start..=end).ok_or_else(invalid)?;
    let Record::Begin(b) = group.first().ok_or_else(invalid)?.record() else {
        return Err(invalid());
    };
    check_row_group(
        group,
        scan.context(),
        CatalogCut {
            high: 0,
            frontier: b.snapshot,
            epoch: b.catalog_epoch,
        },
        descriptors,
        None,
        g,
        cancel,
    )
}
fn check_row_group<'b, 'a>(
    records: &[crate::CheckedRecord<'b>],
    context: crate::WalContext,
    cut: CatalogCut,
    descriptors: &[samueldb_encoding::D1cObjectDescriptor<'_>],
    expected_request: Option<&[u8]>,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<(crate::Begin<'b>, crate::Commit)> {
    use samueldb_encoding::{D1cRowEffect, D1cRowMutation};
    let [rb, rest @ .., rc] = records else {
        return Err(invalid());
    };
    let (Record::Begin(b), Record::Commit(c)) = (rb.record(), rc.record()) else {
        return Err(invalid());
    };
    let key = b.key.ok_or_else(invalid)?;
    if rest.is_empty()
        || key.kind != "d1c.write"
        || key.tenant != context.store
        || b.window != 1
        || b.policy_epoch != 0
        || b.snapshot != cut.frontier
        || b.catalog_epoch != cut.epoch
        || b.catalog_epoch > b.snapshot
        || c.position != cut.frontier.checked_add(1).ok_or_else(crate::exhausted)?
        || b.tx != c.tx
        || b.digest != c.digest
        || c.first != rb.ordinal()
        || c.count
            != u32::try_from(rest.len().checked_add(1).ok_or_else(crate::exhausted)?)
                .map_err(|_| crate::exhausted())?
    {
        return Err(invalid());
    }
    let mut mutations = g.try_retained_vector(crate::n(rest.len())?)?;
    let result = (|| {
        let mut last = rb.ordinal();
        for record in rest {
            crate::step(g, cancel, 1)?;
            last = last.checked_add(1).ok_or_else(crate::exhausted)?;
            if record.ordinal() != last {
                return Err(invalid());
            }
            let Record::Mutation(m) = record.record() else {
                return Err(invalid());
            };
            if m.tx != b.tx || m.old_position.is_some_and(|x| x > cut.frontier) {
                return Err(invalid());
            }
            let effect = match (m.kind, m.value_kind) {
                (1, 1) => D1cRowEffect::Put(m.value),
                (2, 0) if m.value.is_empty() => D1cRowEffect::Delete,
                _ => return Err(invalid()),
            };
            mutations
                .try_push_owned(D1cRowMutation {
                    object_id: m.object,
                    key: m.key,
                    old_position: m.old_position,
                    effect,
                })
                .map_err(|_| crate::exhausted())?;
        }
        if c.last != last || last.checked_add(1) != Some(rc.ordinal()) {
            return Err(invalid());
        }
        let request = samueldb_encoding::encode_d1c_write_request(
            context.store,
            key.tenant,
            b.catalog_epoch,
            mutations.as_slice(),
            descriptors,
            g,
            cancel,
        )?;
        let checked = (|| {
            if let Some(expected) = expected_request {
                if !crate::record::equal_bytes(request.as_slice(), expected, g, cancel)? {
                    return Err(invalid());
                }
            }
            if crate::request_digest(request.as_slice(), g, cancel)? != b.digest {
                return Err(invalid());
            }
            crate::check_cancel(cancel)
        })();
        request.release_checked()?;
        checked
    })();
    mutations.release_checked()?;
    result?;
    Ok((b, c))
}
fn check_reservation_prefix<'s, 'b, 'a>(
    scan: &'s crate::SegmentScan<'b, 'a>,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<(&'s crate::CheckedRecord<'b>, crate::Reservation<'b>)> {
    let (record, prefix) = scan.records().split_last().ok_or_else(invalid)?;
    let cut = check_catalog_history(scan, prefix.len(), g, cancel)?;
    let Record::Reservation(reservation) = record.record() else {
        return Err(invalid());
    };
    if reservation.store != scan.context().store
        || reservation.object
            != cut
                .high
                .checked_add(1)
                .ok_or_else(crate::exhausted)?
                .to_be_bytes()
        || reservation.key.kind != "d1c.create"
        || reservation.window != 1
        || reservation.key.tenant != reservation.store
        || record.ordinal() != crate::n(prefix.len())?
    {
        return Err(invalid());
    }
    Ok((record, reservation))
}
/// Validate selected same-segment structural create and original digest
/// after any already complete exact create groups. Broader interleaved,
/// split-segment, unallocated and unresolved histories remain held.
fn check_create_prefix<'b, 'a>(
    scan: &crate::SegmentScan<'b, 'a>,
    first: u64,
    reservation_locator: WalLocator,
    descriptor: &[u8],
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<crate::Reservation<'b>> {
    crate::check_cancel(cancel)?;
    if reservation_locator.object != scan.context().object
        || reservation_locator.ordinal.checked_add(1) != Some(first)
    {
        return Err(invalid());
    }
    let at = usize::try_from(reservation_locator.ordinal).map_err(|_| crate::exhausted())?;
    let cut = check_catalog_history(scan, at, g, cancel)?;
    let records = scan.records().get(at..).ok_or_else(invalid)?;
    if records.first().map(crate::CheckedRecord::ordinal) != Some(reservation_locator.ordinal)
        || records.get(1).map(crate::CheckedRecord::ordinal) != Some(first)
    {
        return Err(invalid());
    }
    check_create_group(records, scan.context(), cut, Some(descriptor), g, cancel)
}
/// Read-only exact structural verification of one selected Create group at
/// its terminal ordinal, including historical groups in a sealed scan. The
/// caller MUST independently establish the preceding global H/F/E, complete
/// retained chain, physical identity and coherent owner effects; the local
/// predecessor here is derived from record scalars, not an authority grant.
pub fn verify_historical_create<'b, 'a>(
    scan: &crate::SegmentScan<'b, 'a>,
    commit_ordinal: u64,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<(
    crate::Reservation<'b>,
    crate::Begin<'b>,
    crate::Mutation<'b>,
    crate::Commit,
)> {
    if !scan.same_ledger(g) || !scan.complete() {
        return Err(invalid());
    }
    let start = usize::try_from(commit_ordinal.checked_sub(3).ok_or_else(invalid)?)
        .map_err(|_| crate::exhausted())?;
    let end = start.checked_add(4).ok_or_else(crate::exhausted)?;
    let group = scan.records().get(start..end).ok_or_else(invalid)?;
    let [rr, rb, rm, rc] = group else {
        return Err(invalid());
    };
    let (
        Record::Reservation(reservation),
        Record::Begin(begin),
        Record::Mutation(mutation),
        Record::Commit(commit),
    ) = (rr.record(), rb.record(), rm.record(), rc.record())
    else {
        return Err(invalid());
    };
    if rc.ordinal() != commit_ordinal || begin.catalog_epoch > begin.snapshot {
        return Err(invalid());
    }
    let cut = CatalogCut {
        high: u128::from_be_bytes(reservation.object)
            .checked_sub(1)
            .ok_or_else(invalid)?,
        frontier: begin.snapshot,
        epoch: begin.catalog_epoch,
    };
    check_create_group(group, scan.context(), cut, None, g, cancel)?;
    Ok((reservation, begin, mutation, commit))
}

fn check_create_group<'b, 'a>(
    records: &[crate::CheckedRecord<'b>],
    context: crate::WalContext,
    cut: CatalogCut,
    descriptor: Option<&[u8]>,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<crate::Reservation<'b>> {
    let [rr, rb, rm, rc] = records else {
        return Err(invalid());
    };
    let (Record::Reservation(r), Record::Begin(b), Record::Mutation(m), Record::Commit(c)) =
        (rr.record(), rb.record(), rm.record(), rc.record())
    else {
        return Err(invalid());
    };
    let next = cut.successor()?;
    if rr.ordinal().checked_add(1) != Some(rb.ordinal())
        || rb.ordinal().checked_add(1) != Some(rm.ordinal())
        || rm.ordinal().checked_add(1) != Some(rc.ordinal())
        || r.store != context.store
        || r.object != next.high.to_be_bytes()
        || r.key.kind != "d1c.create"
        || r.window != 1
        || r.key.tenant != context.store
        || b.window != r.window
        || b.policy_epoch != 0
        || b.snapshot != cut.frontier
        || b.catalog_epoch != cut.epoch
        || c.position != next.frontier
        || r.tx != b.tx
        || r.tx != m.tx
        || r.tx != c.tx
        || b.digest != r.digest
        || c.digest != r.digest
        || !crate::record::same_key(b.key.ok_or_else(invalid)?, r.key, g, cancel)?
        || m.object != 1u128.to_be_bytes()
        || m.kind != 1
        || m.old_position.is_some()
        || m.value_kind != 1
        || crate::decode_bytes_atom(m.key, g, cancel)? != r.object
        || c.first != rb.ordinal()
        || c.last != rm.ordinal()
        || c.count != 2
    {
        return Err(invalid());
    }
    if let Some(expected) = descriptor {
        if !crate::record::equal_bytes(m.value, expected, g, cancel)? {
            return Err(invalid());
        }
    }
    // For preceding groups the exact descriptor is the checked mutation value,
    // and its canonical epoch + reserved ID must recompute that original digest.
    let request = samueldb_encoding::encode_d1c_create_request(
        r.store,
        r.key.tenant,
        b.catalog_epoch,
        r.object,
        m.value,
        g,
        cancel,
    )?;
    let digest = crate::request_digest(request.as_slice(), g, cancel);
    request.release_checked()?;
    if digest? != r.digest {
        return Err(invalid());
    }
    crate::check_cancel(cancel)?;
    Ok(r)
}

/// Exact suffix geometry over a complete structural scan (no caller-supplied
/// frame or invented byte offset). A torn scan never supplies a suffix.
pub(crate) fn suffix_geometry<'b>(
    scan: &crate::SegmentScan<'b, '_>,
    first: u64,
    offset: u64,
    end: u64,
) -> Result<(&'b [u8], &'b [u8], u64)> {
    if !scan.complete() {
        return Err(invalid());
    }
    let start = scan
        .records()
        .get(usize::try_from(first).map_err(|_| crate::exhausted())?)
        .ok_or_else(invalid)?;
    let terminal = scan.records().last().ok_or_else(invalid)?;
    if start.ordinal() != first || start.extent().0 != offset || terminal.extent().1 != end {
        return Err(invalid());
    }
    let at = usize::try_from(offset).map_err(|_| crate::exhausted())?;
    let (before, suffix) = scan.bytes().split_at_checked(at).ok_or_else(invalid)?;
    if crate::n(scan.bytes().len())? != end {
        return Err(invalid());
    }
    Ok((before, suffix, terminal.ordinal()))
}
fn copy_prefix<'a>(
    before: &[u8],
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    g.check_input_bytes(crate::n(before.len())?)?;
    crate::step(g, cancel, crate::n(before.len())?)?;
    let mut prefix = g.try_retained_vector(crate::n(before.len())?)?;
    for bytes in before.chunks(64) {
        if let Err(e) = crate::check_cancel(cancel) {
            prefix.release_checked()?;
            return Err(e);
        }
        for b in bytes {
            if prefix.try_push_owned(*b).is_err() {
                prefix.release_checked()?;
                return Err(crate::exhausted());
            }
        }
    }
    Ok(prefix)
}

/// The original provider observation was separately reconciled, so losing
/// current object identity cannot erase its confirmed prefix or promote it
/// to current barrier proof.
fn retired_progress(progress: PhysicalProgress, offset: u64, end: u64) -> PhysicalProgress {
    let candidate = match progress {
        PhysicalProgress::ConfirmedPrefix { end } | PhysicalProgress::ExactFileBarrier { end } => {
            end
        }
        PhysicalProgress::UnknownPossibleSubmission { confirmed_end } => confirmed_end,
        PhysicalProgress::NoSubmission => offset,
    };
    PhysicalProgress::UnknownPossibleSubmission {
        confirmed_end: if (offset..=end).contains(&candidate) {
            candidate
        } else {
            offset
        },
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_create_requires_exact_reserved_prefix_and_canonical_request_digest() {
        use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 500000)
            .with(Dimension::RetainedBytes, 500000)
            .with(Dimension::InputBytes, 500000)
            .with(Dimension::OutputBytes, 500000)
            .with(Dimension::WorkUnits, 500000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        fn bytes(hex: &str) -> Vec<u8> {
            hex.as_bytes()
                .chunks_exact(2)
                .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
                .collect()
        }
        let header=bytes("53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000");
        let reservation=bytes("160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c57b67b972");
        let request=bytes("08d20106054431432e3107100102030405060708090a0b0c0d0e0f1007100102030405060708090a0b0c0d0e0f1003010008a101089e010710000000000000000000000000000000010302010107120710000000000000000000000000000000020100000003020101076a086803020101030201010302010106056974656d730853071000000000000000000000000000000001083f081c07100000000000000000000000000000000106026964030201010100081f07100000000000000000000000000000000206057072696365030201020200");
        let descriptor = &request[request.len() - 106..];
        let record = parse_frame(&reservation, 0, 64, &mut g, &c).unwrap();
        let Record::Reservation(r) = record.record() else {
            panic!("reservation")
        };
        let context = crate::WalContext {
            store: r.store,
            writer: header[32..48].try_into().unwrap(),
            object: 7,
            preceding_sealed_digest: [0; 32],
            previous_commit: 0,
        };
        let begin = crate::encode_begin(
            &crate::Begin {
                tx: r.tx,
                snapshot: 0,
                catalog_epoch: 0,
                policy_epoch: 0,
                window: r.window,
                digest: r.digest,
                key: Some(r.key),
            },
            1,
            &mut g,
            &c,
        )
        .unwrap();
        let key = samueldb_encoding::encode_cv1_atom(7, &r.object, &mut g, &c).unwrap();
        let mut divergent = descriptor.to_vec();
        let at = divergent.windows(5).position(|p| p == b"items").unwrap();
        divergent[at] = b'f';
        // The forged descriptor is independently canonical and the batch hash
        // matches it, but cannot match the original frozen request digest.
        for (actual, expected_ok) in [(descriptor, true), (&divergent[..], false)] {
            let mutation = crate::encode_mutation(
                &crate::Mutation {
                    tx: r.tx,
                    object: 1u128.to_be_bytes(),
                    kind: 1,
                    key: key.as_slice(),
                    old_position: None,
                    value_kind: 1,
                    value: actual,
                },
                2,
                &mut g,
                &c,
            )
            .unwrap();
            let digest = crate::batch_digest(
                header.as_slice().try_into().unwrap(),
                &[begin.as_slice(), mutation.as_slice()],
                1,
                &mut g,
                &c,
            )
            .unwrap();
            let commit = crate::encode_commit(
                &crate::Commit {
                    tx: r.tx,
                    position: 1,
                    first: 1,
                    last: 2,
                    count: 2,
                    digest: r.digest,
                    batch_digest: digest,
                },
                3,
                &mut g,
                &c,
            )
            .unwrap();
            let complete = [
                header.as_slice(),
                reservation.as_slice(),
                begin.as_slice(),
                mutation.as_slice(),
                commit.as_slice(),
            ]
            .concat();
            let scan = crate::scan_segment(&complete, context, &mut g, &c).unwrap();
            let locator = WalLocator {
                object: 7,
                ordinal: 0,
            };
            assert_eq!(
                check_create_prefix(&scan, 1, locator, actual, &mut g, &c).is_ok(),
                expected_ok
            );
            assert!(check_create_prefix(
                &scan,
                1,
                WalLocator {
                    object: 8,
                    ordinal: 0
                },
                actual,
                &mut g,
                &c
            )
            .is_err());
            assert!(check_create_prefix(&scan, 2, locator, actual, &mut g, &c).is_err());
            if expected_ok {
                assert!(check_create_prefix(&scan, 1, locator, &divergent, &mut g, &c).is_err());
                c.store(true, core::sync::atomic::Ordering::Release);
                assert!(check_create_prefix(&scan, 1, locator, actual, &mut g, &c).is_err());
                c.store(false, core::sync::atomic::Ordering::Release);
            }
            scan.release_checked().unwrap();
            mutation.release_checked().unwrap();
            commit.release_checked().unwrap();
        }
        key.release_checked().unwrap();
        begin.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn successive_selected_create_chain_checks_every_prior_allocation_and_cut() {
        use samueldb_encoding::{
            encode_d1c_create_request, encode_d1c_descriptor, encode_f1_header, D1cDescriptorShape,
            F1Header, FileKind,
        };
        use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 9000000)
            .with(Dimension::RetainedBytes, 9000000)
            .with(Dimension::InputBytes, 9000000)
            .with(Dimension::OutputBytes, 9000000)
            .with(Dimension::WorkUnits, 9000000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let cancel = AtomicBool::new(false);
        let context = crate::WalContext {
            store: [1; 16],
            writer: [2; 16],
            object: 7,
            preceding_sealed_digest: [0; 32],
            previous_commit: 0,
        };
        let header = encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: context.writer,
                object: context.object,
            },
            &mut g,
            &cancel,
        )
        .unwrap();
        let mut prefix = header.to_vec();
        let mut positive_before_last = Vec::new();
        for i in 0u64..3 {
            let target = (u128::from(i) + 2).to_be_bytes();
            let name = ["one", "two", "three"][usize::try_from(i).unwrap()];
            let descriptor = encode_d1c_descriptor(
                i + 1,
                name,
                D1cDescriptorShape::Kv {
                    key_type: 1,
                    value_type: 2,
                },
                &mut g,
                &cancel,
            )
            .unwrap();
            let req = encode_d1c_create_request(
                context.store,
                context.store,
                i,
                target,
                descriptor.as_slice(),
                &mut g,
                &cancel,
            )
            .unwrap();
            let digest = crate::request_digest(req.as_slice(), &mut g, &cancel).unwrap();
            let tx = [u8::try_from(i + 3).unwrap(); 16];
            let k = [u8::try_from(i + 10).unwrap()];
            let key = crate::OperationKey {
                tenant: context.store,
                kind: "d1c.create",
                client: [9; 16],
                key: &k,
            };
            let reserve = crate::Reservation {
                store: context.store,
                tx,
                object: target,
                window: 1,
                key,
                digest,
            };
            let ordinal = i * 4;
            if i == 2 {
                // Full structural scan accepts a skipped logical ID; selected
                // allocation preflight must reconstruct and refuse it.
                let skip = crate::encode_reservation(
                    &crate::Reservation {
                        object: 9u128.to_be_bytes(),
                        ..reserve
                    },
                    ordinal,
                    &mut g,
                    &cancel,
                )
                .unwrap();
                let bad = [prefix.as_slice(), skip.as_slice()].concat();
                let scan = crate::scan_segment(&bad, context, &mut g, &cancel).unwrap();
                assert!(check_reservation_prefix(&scan, &mut g, &cancel).is_err());
                scan.release_checked().unwrap();
                skip.release_checked().unwrap();
                // Exact earlier reservation without its terminal is not a
                // complete catalog chain eligible for a different operation.
                let before = crate::scan_segment(&prefix, context, &mut g, &cancel).unwrap();
                assert!(check_catalog_history(&before, 5, &mut g, &cancel).is_err());
                before.release_checked().unwrap();
            }
            let reservation =
                crate::encode_reservation(&reserve, ordinal, &mut g, &cancel).unwrap();
            prefix.extend_from_slice(reservation.as_slice());
            let scan = crate::scan_segment(&prefix, context, &mut g, &cancel).unwrap();
            let (record, observed) = check_reservation_prefix(&scan, &mut g, &cancel).unwrap();
            assert_eq!(record.ordinal(), ordinal);
            assert_eq!(observed.object, target);
            scan.release_checked().unwrap();
            if i == 2 {
                positive_before_last = prefix.clone();
            }
            let begin = crate::encode_begin(
                &crate::Begin {
                    tx,
                    snapshot: i,
                    catalog_epoch: i,
                    policy_epoch: 0,
                    window: 1,
                    digest,
                    key: Some(key),
                },
                ordinal + 1,
                &mut g,
                &cancel,
            )
            .unwrap();
            let typed_key =
                samueldb_encoding::encode_cv1_atom(7, &target, &mut g, &cancel).unwrap();
            let mutation = crate::encode_mutation(
                &crate::Mutation {
                    tx,
                    object: 1u128.to_be_bytes(),
                    kind: 1,
                    key: typed_key.as_slice(),
                    old_position: None,
                    value_kind: 1,
                    value: descriptor.as_slice(),
                },
                ordinal + 2,
                &mut g,
                &cancel,
            )
            .unwrap();
            let hash = crate::batch_digest(
                &header,
                &[begin.as_slice(), mutation.as_slice()],
                ordinal + 1,
                &mut g,
                &cancel,
            )
            .unwrap();
            let commit = crate::encode_commit(
                &crate::Commit {
                    tx,
                    position: i + 1,
                    first: ordinal + 1,
                    last: ordinal + 2,
                    count: 2,
                    digest,
                    batch_digest: hash,
                },
                ordinal + 3,
                &mut g,
                &cancel,
            )
            .unwrap();
            for frame in [&begin, &mutation, &commit] {
                prefix.extend_from_slice(frame.as_slice());
            }
            let scan = crate::scan_segment(&prefix, context, &mut g, &cancel).unwrap();
            let checked = check_create_prefix(
                &scan,
                ordinal + 1,
                WalLocator { object: 7, ordinal },
                descriptor.as_slice(),
                &mut g,
                &cancel,
            )
            .unwrap();
            assert_eq!(checked.object, target);
            let (r, b, m, t) =
                verify_historical_create(&scan, ordinal + 3, &mut g, &cancel).unwrap();
            assert_eq!((r.object, b.snapshot, t.position), (target, i, i + 1));
            assert_eq!(m.value, descriptor.as_slice());
            assert!(verify_historical_create(&scan, ordinal + 2, &mut g, &cancel).is_err());
            let cut = check_catalog_history(
                &scan,
                usize::try_from(ordinal + 4).unwrap(),
                &mut g,
                &cancel,
            )
            .unwrap();
            assert_eq!(
                (cut.high, cut.frontier, cut.epoch),
                (u128::from(i) + 2, i + 1, i + 1)
            );
            assert_eq!(
                check_create_prefix(
                    &scan,
                    1,
                    WalLocator {
                        object: 7,
                        ordinal: 0
                    },
                    descriptor.as_slice(),
                    &mut g,
                    &cancel
                )
                .is_err(),
                i > 0
            );
            scan.release_checked().unwrap();
            for value in [
                descriptor,
                req,
                reservation,
                begin,
                typed_key,
                mutation,
                commit,
            ] {
                value.release_checked().unwrap();
            }
        }
        let digest = samueldb_encoding::structural_digest(
            samueldb_encoding::DigestPurpose::WalPrefix,
            prefix.len() as u64,
            &[&prefix],
            &mut g,
            &cancel,
        )
        .unwrap();
        let seal = crate::encode_end(
            crate::End {
                last_ordinal: 11,
                last_commit: 3,
                preceding_sealed_digest: [0; 32],
                prefix_digest: digest,
            },
            12,
            &mut g,
            &cancel,
        )
        .unwrap();
        let sealed = [prefix.as_slice(), seal.as_slice()].concat();
        let scan = crate::scan_segment(&sealed, context, &mut g, &cancel).unwrap();
        assert!(scan.sealed());
        assert!(verify_historical_create(&scan, 3, &mut g, &cancel).is_ok());
        assert!(verify_historical_create(&scan, 11, &mut g, &cancel).is_ok());
        assert!(verify_historical_create(&scan, 12, &mut g, &cancel).is_err());
        assert!(check_catalog_history(&scan, 12, &mut g, &cancel).is_err());
        scan.release_checked().unwrap();
        seal.release_checked().unwrap();
        let scan = crate::scan_segment(&positive_before_last, context, &mut g, &cancel).unwrap();
        assert!(check_catalog_history(&scan, 9, &mut g, &cancel).is_err());
        scan.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn selected_mixed_row_history_exact_typed_request_and_cut() {
        use samueldb_encoding::{
            decode_d1c_descriptor, encode_cv1_u64, encode_d1c_create_request,
            encode_d1c_descriptor, encode_d1c_write_request, encode_f1_header, D1cDescriptorShape,
            D1cObjectDescriptor, D1cRowEffect, D1cRowMutation, F1Header, FileKind,
        };
        use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 4000000)
            .with(Dimension::RetainedBytes, 4000000)
            .with(Dimension::InputBytes, 4000000)
            .with(Dimension::OutputBytes, 4000000)
            .with(Dimension::WorkUnits, 4000000)
            .with(Dimension::NestingDepth, 4);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let cancel = AtomicBool::new(false);
        let context = crate::WalContext {
            store: [1; 16],
            writer: [2; 16],
            object: 7,
            preceding_sealed_digest: [0; 32],
            previous_commit: 0,
        };
        let header = encode_f1_header(
            F1Header {
                kind: FileKind::Wal,
                writer: context.writer,
                object: context.object,
            },
            &mut g,
            &cancel,
        )
        .unwrap();
        let mut prefix = header.to_vec();
        let descriptor = encode_d1c_descriptor(
            1,
            "rows",
            D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 1,
            },
            &mut g,
            &cancel,
        )
        .unwrap();
        let object = 2u128.to_be_bytes();
        let req = encode_d1c_create_request(
            context.store,
            context.store,
            0,
            object,
            descriptor.as_slice(),
            &mut g,
            &cancel,
        )
        .unwrap();
        let digest = crate::request_digest(req.as_slice(), &mut g, &cancel).unwrap();
        let create_digest = digest;
        let create_key = crate::OperationKey {
            tenant: context.store,
            kind: "d1c.create",
            client: [9; 16],
            key: b"create",
        };
        let reserve = crate::encode_reservation(
            &crate::Reservation {
                store: context.store,
                tx: [3; 16],
                object,
                window: 1,
                key: create_key,
                digest,
            },
            0,
            &mut g,
            &cancel,
        )
        .unwrap();
        let begin = crate::encode_begin(
            &crate::Begin {
                tx: [3; 16],
                snapshot: 0,
                catalog_epoch: 0,
                policy_epoch: 0,
                window: 1,
                digest,
                key: Some(create_key),
            },
            1,
            &mut g,
            &cancel,
        )
        .unwrap();
        let cat_key = samueldb_encoding::encode_cv1_atom(7, &object, &mut g, &cancel).unwrap();
        let mutation = crate::encode_mutation(
            &crate::Mutation {
                tx: [3; 16],
                object: 1u128.to_be_bytes(),
                kind: 1,
                key: cat_key.as_slice(),
                old_position: None,
                value_kind: 1,
                value: descriptor.as_slice(),
            },
            2,
            &mut g,
            &cancel,
        )
        .unwrap();
        let hash = crate::batch_digest(
            &header,
            &[begin.as_slice(), mutation.as_slice()],
            1,
            &mut g,
            &cancel,
        )
        .unwrap();
        let commit = crate::encode_commit(
            &crate::Commit {
                tx: [3; 16],
                position: 1,
                first: 1,
                last: 2,
                count: 2,
                digest,
                batch_digest: hash,
            },
            3,
            &mut g,
            &cancel,
        )
        .unwrap();
        for frame in [&reserve, &begin, &mutation, &commit] {
            prefix.extend_from_slice(frame.as_slice());
        }
        for x in [req, reserve, begin, cat_key, mutation, commit] {
            x.release_checked().unwrap();
        }
        let view = decode_d1c_descriptor(descriptor.as_slice(), &mut g, &cancel).unwrap();
        let bindings = [D1cObjectDescriptor {
            object_id: object,
            descriptor: &view,
        }];
        let key = encode_cv1_u64(1, &mut g, &cancel).unwrap();
        let value = encode_cv1_u64(5, &mut g, &cancel).unwrap();
        let alternate = encode_cv1_u64(8, &mut g, &cancel).unwrap();
        for i in 0u64..3 {
            let ordinal = 4 + i * 3;
            let position = 2 + i;
            let old = if i == 0 { None } else { Some(position - 1) };
            let put = i < 2;
            let val = if put { value.as_slice() } else { &[] };
            let effect = if put {
                D1cRowEffect::Put(val)
            } else {
                D1cRowEffect::Delete
            };
            let row = D1cRowMutation {
                object_id: object,
                key: key.as_slice(),
                old_position: old,
                effect,
            };
            let req = encode_d1c_write_request(
                context.store,
                context.store,
                1,
                &[row],
                &bindings,
                &mut g,
                &cancel,
            )
            .unwrap();
            let digest = crate::request_digest(req.as_slice(), &mut g, &cancel).unwrap();
            let tx = [u8::try_from(10 + i).unwrap(); 16];
            let key_bytes = [u8::try_from(20 + i).unwrap()];
            let op = crate::OperationKey {
                tenant: context.store,
                kind: "d1c.write",
                client: [9; 16],
                key: &key_bytes,
            };
            let b = crate::encode_begin(
                &crate::Begin {
                    tx,
                    snapshot: position - 1,
                    catalog_epoch: 1,
                    policy_epoch: 0,
                    window: 1,
                    digest,
                    key: Some(op),
                },
                ordinal,
                &mut g,
                &cancel,
            )
            .unwrap();
            let m = crate::encode_mutation(
                &crate::Mutation {
                    tx,
                    object,
                    kind: if put { 1 } else { 2 },
                    key: key.as_slice(),
                    old_position: old,
                    value_kind: if put { 1 } else { 0 },
                    value: val,
                },
                ordinal + 1,
                &mut g,
                &cancel,
            )
            .unwrap();
            let hash = crate::batch_digest(
                &header,
                &[b.as_slice(), m.as_slice()],
                ordinal,
                &mut g,
                &cancel,
            )
            .unwrap();
            let t = crate::encode_commit(
                &crate::Commit {
                    tx,
                    position,
                    first: ordinal,
                    last: ordinal + 1,
                    count: 2,
                    digest,
                    batch_digest: hash,
                },
                ordinal + 2,
                &mut g,
                &cancel,
            )
            .unwrap();
            if i == 0 {
                // Different canonical data with a fresh valid batch hash cannot
                // substitute for the original request digest and exact bytes.
                let changed = crate::encode_mutation(
                    &crate::Mutation {
                        tx,
                        object,
                        kind: 1,
                        key: key.as_slice(),
                        old_position: None,
                        value_kind: 1,
                        value: alternate.as_slice(),
                    },
                    ordinal + 1,
                    &mut g,
                    &cancel,
                )
                .unwrap();
                let forged_hash = crate::batch_digest(
                    &header,
                    &[b.as_slice(), changed.as_slice()],
                    ordinal,
                    &mut g,
                    &cancel,
                )
                .unwrap();
                let forged = crate::encode_commit(
                    &crate::Commit {
                        tx,
                        position,
                        first: ordinal,
                        last: ordinal + 1,
                        count: 2,
                        digest,
                        batch_digest: forged_hash,
                    },
                    ordinal + 2,
                    &mut g,
                    &cancel,
                )
                .unwrap();
                let candidate = [
                    prefix.as_slice(),
                    b.as_slice(),
                    changed.as_slice(),
                    forged.as_slice(),
                ]
                .concat();
                let scan = crate::scan_segment(&candidate, context, &mut g, &cancel).unwrap();
                assert!(check_row_prefix(&scan, ordinal, req.as_slice(), &mut g, &cancel).is_err());
                scan.release_checked().unwrap();
                changed.release_checked().unwrap();
                forged.release_checked().unwrap();
            }
            for frame in [&b, &m, &t] {
                prefix.extend_from_slice(frame.as_slice());
            }
            let scan = crate::scan_segment(&prefix, context, &mut g, &cancel).unwrap();
            assert_eq!(
                check_row_prefix(&scan, ordinal, req.as_slice(), &mut g, &cancel)
                    .unwrap()
                    .1
                    .position,
                position
            );
            assert!(check_row_prefix(&scan, ordinal + 1, req.as_slice(), &mut g, &cancel).is_err());
            assert!(verify_historical_row(&scan, ordinal + 2, &bindings, &mut g, &cancel).is_ok());
            assert!(verify_historical_row(&scan, ordinal + 2, &[], &mut g, &cancel).is_err());
            let cut = check_catalog_history(&scan, scan.records().len(), &mut g, &cancel).unwrap();
            assert_eq!((cut.high, cut.frontier, cut.epoch), (2, position, 1));
            scan.release_checked().unwrap();
            for x in [req, b, m, t] {
                x.release_checked().unwrap();
            }
        }
        // A subsequent distinct Create allocation is H3 rather than F+1.
        // Add a relation after three KV row commits; then verify one mixed
        // batch with several effects and independently typed relation values.
        let relation = 3u128.to_be_bytes();
        let fields = [
            samueldb_encoding::D1cField {
                id: 1u128.to_be_bytes(),
                name: "id",
                type_code: 1,
                nullable: false,
            },
            samueldb_encoding::D1cField {
                id: 2u128.to_be_bytes(),
                name: "score",
                type_code: 1,
                nullable: true,
            },
        ];
        let relation_desc = encode_d1c_descriptor(
            2,
            "items",
            D1cDescriptorShape::Relation {
                primary: 1u128.to_be_bytes(),
                fields: &fields,
            },
            &mut g,
            &cancel,
        )
        .unwrap();
        let request = encode_d1c_create_request(
            context.store,
            context.store,
            1,
            relation,
            relation_desc.as_slice(),
            &mut g,
            &cancel,
        )
        .unwrap();
        let digest = crate::request_digest(request.as_slice(), &mut g, &cancel).unwrap();
        let tx = [42; 16];
        let op = crate::OperationKey {
            tenant: context.store,
            kind: "d1c.create",
            client: [9; 16],
            key: b"another",
        };
        let next = crate::encode_reservation(
            &crate::Reservation {
                store: context.store,
                tx,
                object: relation,
                window: 1,
                key: op,
                digest,
            },
            13,
            &mut g,
            &cancel,
        )
        .unwrap();
        prefix.extend_from_slice(next.as_slice());
        let scan = crate::scan_segment(&prefix, context, &mut g, &cancel).unwrap();
        assert_eq!(
            check_reservation_prefix(&scan, &mut g, &cancel)
                .unwrap()
                .1
                .object,
            relation
        );
        scan.release_checked().unwrap();
        let b = crate::encode_begin(
            &crate::Begin {
                tx,
                snapshot: 4,
                catalog_epoch: 1,
                policy_epoch: 0,
                window: 1,
                digest,
                key: Some(op),
            },
            14,
            &mut g,
            &cancel,
        )
        .unwrap();
        let cat_key = samueldb_encoding::encode_cv1_atom(7, &relation, &mut g, &cancel).unwrap();
        let m = crate::encode_mutation(
            &crate::Mutation {
                tx,
                object: 1u128.to_be_bytes(),
                kind: 1,
                key: cat_key.as_slice(),
                old_position: None,
                value_kind: 1,
                value: relation_desc.as_slice(),
            },
            15,
            &mut g,
            &cancel,
        )
        .unwrap();
        let hash = crate::batch_digest(&header, &[b.as_slice(), m.as_slice()], 14, &mut g, &cancel)
            .unwrap();
        let t = crate::encode_commit(
            &crate::Commit {
                tx,
                position: 5,
                first: 14,
                last: 15,
                count: 2,
                digest,
                batch_digest: hash,
            },
            16,
            &mut g,
            &cancel,
        )
        .unwrap();
        for frame in [&b, &m, &t] {
            prefix.extend_from_slice(frame.as_slice());
        }
        for x in [request, next, b, cat_key, m, t] {
            x.release_checked().unwrap();
        }

        let relation_view =
            decode_d1c_descriptor(relation_desc.as_slice(), &mut g, &cancel).unwrap();
        let all = [
            D1cObjectDescriptor {
                object_id: object,
                descriptor: &view,
            },
            D1cObjectDescriptor {
                object_id: relation,
                descriptor: &relation_view,
            },
        ];
        let row = samueldb_encoding::encode_cv1_sequence(
            &[key.as_slice(), value.as_slice()],
            &mut g,
            &cancel,
        )
        .unwrap();
        let wrong_row = samueldb_encoding::encode_cv1_sequence(
            &[alternate.as_slice(), value.as_slice()],
            &mut g,
            &cancel,
        )
        .unwrap();
        // Distinct canonical physical keys across two descriptors. Old version
        // equality itself belongs to the outcome owner, not WAL.
        let rows = [
            D1cRowMutation {
                object_id: object,
                key: key.as_slice(),
                old_position: None,
                effect: D1cRowEffect::Put(value.as_slice()),
            },
            D1cRowMutation {
                object_id: object,
                key: alternate.as_slice(),
                old_position: Some(4),
                effect: D1cRowEffect::Delete,
            },
            D1cRowMutation {
                object_id: relation,
                key: key.as_slice(),
                old_position: None,
                effect: D1cRowEffect::Put(row.as_slice()),
            },
        ];
        let request = encode_d1c_write_request(
            context.store,
            context.store,
            2,
            &rows,
            &all,
            &mut g,
            &cancel,
        )
        .unwrap();
        let digest = crate::request_digest(request.as_slice(), &mut g, &cancel).unwrap();
        let tx = [43; 16];
        let op = crate::OperationKey {
            tenant: context.store,
            kind: "d1c.write",
            client: [9; 16],
            key: b"mixed",
        };
        // Exercise fully rehashed candidate frames, not merely corrupt bytes.
        // Structural validation may already reject a duplicate; semantic
        // validation must reject all otherwise scanner-accepted variants.
        let wrong = D1cRowMutation {
            effect: D1cRowEffect::Put(wrong_row.as_slice()),
            ..rows[2]
        };
        let future = D1cRowMutation {
            old_position: Some(6),
            ..rows[1]
        };
        let variants = [
            rows,
            [rows[0], rows[1], wrong],
            [rows[0], rows[0], rows[2]],
            [rows[1], rows[0], rows[2]],
            [rows[0], future, rows[2]],
            [rows[0], rows[1], rows[2]],
            [rows[0], rows[1], rows[2]],
            rows,
            rows,
        ];
        for (case, effects) in variants.iter().enumerate() {
            let original_digest = if case == 5 { [99; 32] } else { digest };
            let snapshot = if case == 6 { 4 } else { 5 };
            let epoch = if case == 8 { 1 } else { 2 };
            let original_op = if case == 7 {
                crate::OperationKey { key: &[20], ..op }
            } else {
                op
            };
            let b = crate::encode_begin(
                &crate::Begin {
                    tx,
                    snapshot,
                    catalog_epoch: epoch,
                    policy_epoch: 0,
                    window: 1,
                    digest: original_digest,
                    key: Some(original_op),
                },
                17,
                &mut g,
                &cancel,
            )
            .unwrap();
            let mut frames = vec![b];
            for (i, effect) in effects.iter().enumerate() {
                let (kind, value_kind, value) = match effect.effect {
                    D1cRowEffect::Put(value) => (1, 1, value),
                    D1cRowEffect::Delete => (2, 0, &[][..]),
                };
                frames.push(
                    crate::encode_mutation(
                        &crate::Mutation {
                            tx,
                            object: effect.object_id,
                            kind,
                            key: effect.key,
                            old_position: effect.old_position,
                            value_kind,
                            value,
                        },
                        18 + i as u64,
                        &mut g,
                        &cancel,
                    )
                    .unwrap(),
                );
            }
            let refs: Vec<_> = frames.iter().map(|f| f.as_slice()).collect();
            let hash = crate::batch_digest(&header, &refs, 17, &mut g, &cancel).unwrap();
            frames.push(
                crate::encode_commit(
                    &crate::Commit {
                        tx,
                        position: 6,
                        first: 17,
                        last: 20,
                        count: 4,
                        digest: original_digest,
                        batch_digest: hash,
                    },
                    21,
                    &mut g,
                    &cancel,
                )
                .unwrap(),
            );
            let mut candidate = prefix.clone();
            for f in &frames {
                candidate.extend_from_slice(f.as_slice());
            }
            match crate::scan_segment(&candidate, context, &mut g, &cancel) {
                Ok(scan) => {
                    let result = check_row_prefix(&scan, 17, request.as_slice(), &mut g, &cancel);
                    if case == 0 {
                        assert_eq!(result.unwrap().1.position, 6);
                        use samueldb_core::{
                            context::{DurableScope, OriginalOperation},
                            database_id::StoreId,
                        };
                        let store = StoreId::new(context.store).unwrap();
                        let scope = DurableScope::new(context.store, [9; 16], 9).unwrap();
                        let original =
                            OriginalOperation::new(store, scope, 1, "d1c.write", b"mixed", digest)
                                .unwrap();
                        let expectation = SelectedOriginalExpectation {
                            context,
                            observed_digest: scan.observed_digest(),
                            locator: WalLocator {
                                object: 7,
                                ordinal: 21,
                            },
                            position: 6,
                            tx,
                            original,
                        };
                        let same =
                            verify_selected_original_commit(&scan, expectation, &mut g, &cancel)
                                .unwrap();
                        assert_eq!(same.cut().frontier(), 6);
                        assert_eq!(
                            (same.cut().high_water(), same.cut().catalog_epoch()),
                            (3, 2)
                        );
                        assert_eq!(same.begin().catalog_epoch, 2);
                        assert_eq!(same.begin().digest, digest);
                        same.release_checked().unwrap();
                        // Original CREATE still resolves structurally against its
                        // exact original digest and epoch, not the later catalog.
                        let prior = OriginalOperation::new(
                            store,
                            scope,
                            1,
                            "d1c.create",
                            b"create",
                            create_digest,
                        )
                        .unwrap();
                        let historical = SelectedOriginalExpectation {
                            original: prior,
                            locator: WalLocator {
                                object: 7,
                                ordinal: 3,
                            },
                            position: 1,
                            tx: [3; 16],
                            ..expectation
                        };
                        let selected =
                            verify_selected_original_commit(&scan, historical, &mut g, &cancel)
                                .unwrap();
                        assert_eq!(
                            (
                                selected.cut().high_water(),
                                selected.cut().frontier(),
                                selected.cut().catalog_epoch()
                            ),
                            (2, 1, 1)
                        );
                        assert_eq!(selected.begin().catalog_epoch, 0);
                        selected.release_checked().unwrap();
                        let earlier_extent = samueldb_encoding::structural_digest(
                            samueldb_encoding::DigestPurpose::WalObject,
                            prefix.len() as u64,
                            &[prefix.as_slice()],
                            &mut g,
                            &cancel,
                        )
                        .unwrap();
                        assert!(verify_selected_original_commit(
                            &scan,
                            SelectedOriginalExpectation {
                                observed_digest: earlier_extent,
                                ..historical
                            },
                            &mut g,
                            &cancel
                        )
                        .is_err());

                        for wrong in [
                            OriginalOperation::new(store, scope, 2, "d1c.write", b"mixed", digest)
                                .unwrap(),
                            OriginalOperation::new(store, scope, 1, "d1c.create", b"mixed", digest)
                                .unwrap(),
                            OriginalOperation::new(store, scope, 1, "d1c.write", b"other", digest)
                                .unwrap(),
                            OriginalOperation::new(
                                store,
                                scope,
                                1,
                                "d1c.write",
                                b"mixed",
                                [99; 32],
                            )
                            .unwrap(),
                            OriginalOperation::new(
                                StoreId::new([7; 16]).unwrap(),
                                scope,
                                1,
                                "d1c.write",
                                b"mixed",
                                digest,
                            )
                            .unwrap(),
                            OriginalOperation::new(
                                store,
                                DurableScope::new([7; 16], [9; 16], 9).unwrap(),
                                1,
                                "d1c.write",
                                b"mixed",
                                digest,
                            )
                            .unwrap(),
                            OriginalOperation::new(
                                store,
                                DurableScope::new(context.store, [8; 16], 9).unwrap(),
                                1,
                                "d1c.write",
                                b"mixed",
                                digest,
                            )
                            .unwrap(),
                            prior,
                        ] {
                            assert!(verify_selected_original_commit(
                                &scan,
                                SelectedOriginalExpectation {
                                    original: wrong,
                                    ..expectation
                                },
                                &mut g,
                                &cancel
                            )
                            .is_err());
                        }
                        for wrong in [
                            SelectedOriginalExpectation {
                                observed_digest: [0; 32],
                                ..expectation
                            },
                            SelectedOriginalExpectation {
                                context: crate::WalContext {
                                    writer: [7; 16],
                                    ..context
                                },
                                ..expectation
                            },
                            SelectedOriginalExpectation {
                                tx: [7; 16],
                                ..expectation
                            },
                            SelectedOriginalExpectation {
                                position: 5,
                                ..expectation
                            },
                            SelectedOriginalExpectation {
                                locator: WalLocator {
                                    object: 7,
                                    ordinal: 20,
                                },
                                ..expectation
                            },
                            SelectedOriginalExpectation {
                                locator: WalLocator {
                                    object: 8,
                                    ordinal: 21,
                                },
                                ..expectation
                            },
                        ] {
                            assert!(
                                verify_selected_original_commit(&scan, wrong, &mut g, &cancel)
                                    .is_err()
                            );
                        }
                        // An equal-labeled foreign resource ledger cannot
                        // qualify observations charged to the original one.
                        let foreign = ResourceLedger::new(q);
                        let mut fg = foreign.admit(Estimate::known(q)).unwrap();
                        assert!(verify_selected_original_commit(
                            &scan,
                            expectation,
                            &mut fg,
                            &cancel
                        )
                        .is_err());
                        fg.release_checked().unwrap();
                        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
                        cancel.store(true, core::sync::atomic::Ordering::Release);
                        assert!(
                            matches!(verify_selected_original_commit(&scan, expectation, &mut g, &cancel), Err(e) if e.code() == samueldb_error::ErrorCode::Cancelled)
                        );
                        cancel.store(false, core::sync::atomic::Ordering::Release);
                        assert!(check_row_prefix(&scan, 17, &[0], &mut g, &cancel).is_err());
                        assert!(verify_historical_row(&scan, 21, &all, &mut g, &cancel).is_ok());
                        assert!(
                            verify_historical_row(&scan, 21, &all[..1], &mut g, &cancel).is_err()
                        );
                        let cut =
                            check_catalog_history(&scan, scan.records().len(), &mut g, &cancel)
                                .unwrap();
                        assert_eq!((cut.high, cut.frontier, cut.epoch), (3, 6, 2));
                        for (ordinal, position, high, epoch) in [
                            (3, 1, 2, 1),
                            (6, 2, 2, 1),
                            (12, 4, 2, 1),
                            (16, 5, 3, 2),
                            (21, 6, 3, 2),
                        ] {
                            let loc = WalLocator { object: 7, ordinal };
                            let exact = verify_selected_genesis_commit(
                                &scan, loc, position, &mut g, &cancel,
                            )
                            .unwrap();
                            assert_eq!(
                                (exact.high_water(), exact.frontier(), exact.catalog_epoch()),
                                (high, position, epoch)
                            );
                            assert_eq!(exact.locator(), loc);
                            assert_eq!(exact.commit().position, position);
                            assert_eq!(exact.observed_digest(), scan.observed_digest());
                            assert_eq!(exact.context(), context);
                            assert!(exact.sealed_digest().is_none());
                            assert_eq!(
                                exact
                                    .descriptor_at_cut(object, &mut g, &cancel)
                                    .unwrap()
                                    .epoch(),
                                1
                            );
                            if epoch == 1 {
                                assert!(exact
                                    .descriptor_at_cut(relation, &mut g, &cancel)
                                    .is_err());
                            } else {
                                assert_eq!(
                                    exact
                                        .descriptor_at_cut(relation, &mut g, &cancel)
                                        .unwrap()
                                        .epoch(),
                                    2
                                );
                            }
                            assert!(exact.descriptor_at_cut([0; 16], &mut g, &cancel).is_err());
                            exact.release_checked().unwrap();
                        }
                        for (loc, pos) in [
                            (
                                WalLocator {
                                    object: 7,
                                    ordinal: 3,
                                },
                                6,
                            ),
                            (
                                WalLocator {
                                    object: 7,
                                    ordinal: 21,
                                },
                                5,
                            ),
                            (
                                WalLocator {
                                    object: 7,
                                    ordinal: 18,
                                },
                                6,
                            ),
                            (
                                WalLocator {
                                    object: 8,
                                    ordinal: 21,
                                },
                                6,
                            ),
                            (
                                WalLocator {
                                    object: 7,
                                    ordinal: 22,
                                },
                                7,
                            ),
                            (
                                WalLocator {
                                    object: 7,
                                    ordinal: 0,
                                },
                                0,
                            ),
                        ] {
                            assert!(verify_selected_genesis_commit(
                                &scan, loc, pos, &mut g, &cancel
                            )
                            .is_err());
                        }
                    } else {
                        assert!(result.is_err(), "case {case} accepted");
                        let original = samueldb_core::context::OriginalOperation::new(
                            samueldb_core::database_id::StoreId::new(context.store).unwrap(),
                            samueldb_core::context::DurableScope::new(context.store, [9; 16], 9)
                                .unwrap(),
                            1,
                            "d1c.create",
                            b"create",
                            create_digest,
                        )
                        .unwrap();
                        let exact_prior = SelectedOriginalExpectation {
                            context,
                            observed_digest: scan.observed_digest(),
                            locator: WalLocator {
                                object: 7,
                                ordinal: 3,
                            },
                            position: 1,
                            tx: [3; 16],
                            original,
                        };
                        assert!(verify_selected_original_commit(
                            &scan,
                            exact_prior,
                            &mut g,
                            &cancel
                        )
                        .is_err());
                        // A semantically invalid later group cannot be omitted
                        // to establish an earlier selected terminal.
                        assert!(verify_selected_genesis_commit(
                            &scan,
                            WalLocator {
                                object: 7,
                                ordinal: 3
                            },
                            1,
                            &mut g,
                            &cancel
                        )
                        .is_err());
                    }
                    scan.release_checked().unwrap();
                }
                Err(_) => assert_ne!(case, 0),
            }
            if case == 0 {
                let digest = samueldb_encoding::structural_digest(
                    samueldb_encoding::DigestPurpose::WalPrefix,
                    candidate.len() as u64,
                    &[&candidate],
                    &mut g,
                    &cancel,
                )
                .unwrap();
                let end = crate::encode_end(
                    crate::End {
                        last_ordinal: 21,
                        last_commit: 6,
                        preceding_sealed_digest: [0; 32],
                        prefix_digest: digest,
                    },
                    22,
                    &mut g,
                    &cancel,
                )
                .unwrap();
                let sealed = [candidate.as_slice(), end.as_slice()].concat();
                let scan = crate::scan_segment(&sealed, context, &mut g, &cancel).unwrap();
                assert!(scan.sealed());
                let early = verify_selected_genesis_commit(
                    &scan,
                    WalLocator {
                        object: 7,
                        ordinal: 6,
                    },
                    2,
                    &mut g,
                    &cancel,
                )
                .unwrap();
                assert_eq!(
                    (early.high_water(), early.frontier(), early.catalog_epoch()),
                    (2, 2, 1)
                );
                assert_eq!(early.sealed_digest(), scan.sealed_digest());
                assert!(early.descriptor_at_cut(relation, &mut g, &cancel).is_err());
                early.release_checked().unwrap();
                assert!(verify_selected_genesis_commit(
                    &scan,
                    WalLocator {
                        object: 7,
                        ordinal: 22
                    },
                    6,
                    &mut g,
                    &cancel
                )
                .is_err());
                scan.release_checked().unwrap();
                let absent_member = [
                    prefix.as_slice(),
                    frames[0].as_slice(),
                    frames[1].as_slice(),
                    frames[3].as_slice(),
                    frames[4].as_slice(),
                ]
                .concat();
                assert!(crate::scan_segment(&absent_member, context, &mut g, &cancel).is_err());
                // Torn terminal and torn End cannot be treated as a valid
                // earlier commit with omitted suffix.
                for bytes in [
                    &candidate[..candidate.len() - 1],
                    &sealed[..sealed.len() - 1],
                ] {
                    let torn = crate::scan_segment(bytes, context, &mut g, &cancel).unwrap();
                    assert!(!torn.complete());
                    assert!(verify_selected_genesis_commit(
                        &torn,
                        WalLocator {
                            object: 7,
                            ordinal: 3
                        },
                        1,
                        &mut g,
                        &cancel
                    )
                    .is_err());
                    torn.release_checked().unwrap();
                }
                let mut corrupt = sealed.clone();
                let last = corrupt.last_mut().unwrap();
                *last ^= 1;
                assert!(crate::scan_segment(&corrupt, context, &mut g, &cancel).is_err());
                end.release_checked().unwrap();
            }
            for f in frames {
                f.release_checked().unwrap();
            }
        }
        for x in [
            request,
            row,
            wrong_row,
            relation_desc,
            key,
            value,
            alternate,
            descriptor,
        ] {
            x.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn prefix_copy_charges_and_refuses_cancel_or_exhaustion() {
        use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 4096)
            .with(Dimension::RetainedBytes, 4096)
            .with(Dimension::InputBytes, 4096)
            .with(Dimension::WorkUnits, 4096);
        let ledger = ResourceLedger::new(q);
        let c = AtomicBool::new(false);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let bytes = [4; 227];
        let p = copy_prefix(&bytes, &mut g, &c).unwrap();
        assert_eq!(p.as_slice(), &bytes);
        p.release_checked().unwrap();
        c.store(true, core::sync::atomic::Ordering::Release);
        assert!(copy_prefix(&bytes, &mut g, &c).is_err());
        c.store(false, core::sync::atomic::Ordering::Release);
        assert!(copy_prefix(&[0; 4097], &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn retired_coordinate_preserves_only_original_known_prefix() {
        for progress in [
            PhysicalProgress::ConfirmedPrefix { end: 80 },
            PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 80 },
            PhysicalProgress::ExactFileBarrier { end: 80 },
        ] {
            assert_eq!(
                retired_progress(progress, 64, 128),
                PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 80 }
            );
        }
        for progress in [
            PhysicalProgress::ConfirmedPrefix { end: 129 },
            PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 63 },
            PhysicalProgress::NoSubmission,
        ] {
            assert_eq!(
                retired_progress(progress, 64, 128),
                PhysicalProgress::UnknownPossibleSubmission { confirmed_end: 64 }
            );
        }
    }
}
