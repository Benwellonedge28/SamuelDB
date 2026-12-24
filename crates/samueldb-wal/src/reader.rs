//! Ordered prefix scanner; no resynchronization, retirement or logical receipt.
use crate::{exhausted, invalid, n, parse_frame, step, CheckedRecord, Record};
use core::sync::atomic::AtomicBool;
use samueldb_encoding::{structural_digest, verify_f1_header, DigestPurpose, FileKind};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalContext {
    pub store: [u8; 16],
    pub writer: [u8; 16],
    pub object: u64,
    pub preceding_sealed_digest: [u8; 32],
    pub previous_commit: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanStatus {
    Complete,
    Torn,
}
pub struct SegmentScan<'p, 'a> {
    context: WalContext,
    bytes: &'p [u8],
    records: ChargedBuffer<'a, Vec<CheckedRecord<'p>>>,
    status: ScanStatus,
    sealed_digest: Option<[u8; 32]>,
    observed_digest: [u8; 32],
    last_commit: u64,
    open_batch: bool,
}
impl<'p, 'a> SegmentScan<'p, 'a> {
    pub fn records(&self) -> &[CheckedRecord<'p>] {
        self.records.as_slice()
    }
    pub fn context(&self) -> WalContext {
        self.context
    }
    pub fn status(&self) -> ScanStatus {
        self.status
    }
    pub fn complete(&self) -> bool {
        self.status == ScanStatus::Complete
    }
    pub fn sealed(&self) -> bool {
        self.sealed_digest.is_some()
    }
    /// Digest binds this exact observed byte extent, including any torn suffix; not a sealed/reachability proof.
    pub fn observed_digest(&self) -> [u8; 32] {
        self.observed_digest
    }
    pub fn sealed_digest(&self) -> Option<[u8; 32]> {
        self.sealed_digest
    }
    /// Structural open logical batch; no inference about durable closure.
    pub fn has_open_batch(&self) -> bool {
        self.open_batch
    }
    pub fn last_commit(&self) -> u64 {
        self.last_commit
    }
    pub fn bytes(&self) -> &'p [u8] {
        self.bytes
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.records.same_ledger(grant)
    }
    pub fn release_checked(self) -> Result<()> {
        self.records.release_checked()
    }
}
// Extent preflight counts exact complete frames. A torn suffix can be reported
// only as incomplete; malformed checked frames are refused, never skipped.
fn next_extent(
    bytes: &[u8],
    at: usize,
    g: &mut RequestGrant<'_>,
    cancel: &AtomicBool,
) -> Result<Option<usize>> {
    step(g, cancel, 1)?;
    let remaining = bytes.len().checked_sub(at).ok_or_else(invalid)?;
    if remaining < 16 {
        return Ok(None);
    }
    let len = usize::try_from(u32::from_le_bytes(
        bytes[at + 4..at + 8].try_into().map_err(|_| invalid())?,
    ))
    .map_err(|_| exhausted())?;
    let extent = len.checked_add(20).ok_or_else(exhausted)?;
    if extent > remaining {
        return Ok(None);
    }
    Ok(Some(at.checked_add(extent).ok_or_else(exhausted)?))
}
pub fn scan_segment<'p, 'a>(
    bytes: &'p [u8],
    expected: WalContext,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<SegmentScan<'p, 'a>> {
    if expected.store == [0; 16] {
        return Err(invalid());
    }
    g.check_input_bytes(n(bytes.len())?)?;
    let header = bytes.get(..64).ok_or_else(invalid)?;
    let actual = verify_f1_header(FileKind::Wal, header, g, cancel)?;
    if actual.writer != expected.writer || actual.object != expected.object {
        return Err(invalid());
    }
    let mut count = 0u64;
    let mut at = 64;
    while at < bytes.len() {
        match next_extent(bytes, at, g, cancel)? {
            Some(end) => {
                count = crate::sequence::successor(count)?;
                at = end
            }
            None => break,
        }
    }
    let status = if at == bytes.len() {
        ScanStatus::Complete
    } else {
        ScanStatus::Torn
    };
    let mut records = g.try_retained_vector::<CheckedRecord>(count)?;
    let mut at = 64;
    let mut ordinal = 0u64;
    let mut batch: Option<(usize, crate::Begin<'p>, u64)> = None;
    let mut last_commit = expected.previous_commit;
    let mut local_commit = 0;
    let mut sealed_digest = None;
    let header_digest = structural_digest(DigestPurpose::Raw, 64, &[header], g, cancel)?;
    for _ in 0..count {
        let end = next_extent(bytes, at, g, cancel)?.ok_or_else(invalid)?;
        let checked = parse_frame(&bytes[at..end], ordinal, n(at)?, g, cancel)?;
        let record = checked.record();
        if sealed_digest.is_some() {
            return Err(invalid());
        }
        match record {
            Record::Reservation(r) => {
                if batch.is_some() || r.store != expected.store {
                    return Err(invalid());
                }
                for prior in records.as_slice() {
                    step(g, cancel, 1)?;
                    match prior.record() {
                        Record::Reservation(p)
                            if p.tx == r.tx
                                || p.object == r.object
                                || (p.window == r.window
                                    && crate::record::same_key(p.key, r.key, g, cancel)?) =>
                        {
                            return Err(invalid())
                        }
                        Record::Begin(p)
                            if p.tx == r.tx
                                || (p.window == r.window
                                    && crate::record::same_optional_key(
                                        p.key,
                                        Some(r.key),
                                        g,
                                        cancel,
                                    )?) =>
                        {
                            return Err(invalid())
                        }
                        Record::Commit(p) if p.tx == r.tx => return Err(invalid()),
                        Record::Abort(p)
                            if p.tx == r.tx
                                || (p.window == r.window
                                    && crate::record::same_key(p.key, r.key, g, cancel)?) =>
                        {
                            return Err(invalid())
                        }
                        _ => {}
                    }
                }
            }
            Record::Begin(b) => {
                if batch.is_some() {
                    return Err(invalid());
                }
                for prior in records.as_slice() {
                    step(g, cancel, 1)?;
                    match prior.record() {
                        Record::Begin(p)
                            if p.tx == b.tx
                                || (b.key.is_some()
                                    && b.window == p.window
                                    && crate::record::same_optional_key(
                                        p.key, b.key, g, cancel,
                                    )?) =>
                        {
                            return Err(invalid())
                        }
                        Record::Commit(p) if p.tx == b.tx => return Err(invalid()),
                        Record::Abort(p) if p.tx == b.tx => return Err(invalid()),
                        Record::Reservation(p)
                            if (p.tx == b.tx
                                && (!crate::record::same_optional_key(
                                    b.key,
                                    Some(p.key),
                                    g,
                                    cancel,
                                )? || b.window != p.window
                                    || b.digest != p.digest))
                                || (p.tx != b.tx
                                    && b.window == p.window
                                    && crate::record::same_optional_key(
                                        b.key,
                                        Some(p.key),
                                        g,
                                        cancel,
                                    )?) =>
                        {
                            return Err(invalid())
                        }
                        _ => {}
                    }
                }
                batch = Some((records.as_slice().len(), b, 0));
            }
            Record::Mutation(m) => {
                if batch.is_none_or(|(_, b, _)| b.tx != m.tx) {
                    return Err(invalid());
                }
            }
            Record::Intent(i) => {
                let (_, b, next) = batch.as_mut().ok_or_else(invalid)?;
                if b.tx != i.tx || *next != i.local_ordinal {
                    return Err(invalid());
                }
                *next = crate::sequence::successor(*next)?;
            }
            Record::Commit(c) => {
                let (start, b, _) = batch.take().ok_or_else(invalid)?;
                let logical = &records.as_slice()[start..];
                if b.tx != c.tx
                    || b.digest != c.digest
                    || logical.first().map(CheckedRecord::ordinal) != Some(c.first)
                    || n(logical.len())? != u64::from(c.count)
                    || c.position != crate::sequence::successor(last_commit)?
                {
                    return Err(invalid());
                }
                let got = crate::writer::checked_batch_digest(&header_digest, logical, g, cancel)?;
                if got != c.batch_digest {
                    return Err(invalid());
                }
                last_commit = c.position;
                local_commit = c.position;
            }
            Record::Abort(a) => {
                for prior in records.as_slice() {
                    step(g, cancel, 1)?;
                    match prior.record() {
                        Record::Commit(p) if p.tx == a.tx => return Err(invalid()),
                        Record::Abort(p)
                            if p.tx == a.tx
                                || p.window == a.window
                                    && crate::record::same_key(p.key, a.key, g, cancel)? =>
                        {
                            return Err(invalid())
                        }
                        Record::Reservation(p)
                            if (p.tx == a.tx
                                && (!crate::record::same_key(p.key, a.key, g, cancel)?
                                    || p.window != a.window
                                    || p.digest != a.digest))
                                || (p.tx != a.tx
                                    && p.window == a.window
                                    && crate::record::same_key(p.key, a.key, g, cancel)?) =>
                        {
                            return Err(invalid())
                        }
                        _ => {}
                    }
                }
                match (batch.take(), a.begin) {
                    (Some((start, b, _)), Some(o))
                        if records.as_slice()[start].ordinal() == o
                            && b.tx == a.tx
                            && crate::record::same_optional_key(b.key, Some(a.key), g, cancel)?
                            && b.window == a.window
                            && b.digest == a.digest => {}
                    (None, None) => {}
                    _ => return Err(invalid()),
                }
            }
            Record::End(e) => {
                if end != bytes.len()
                    || status != ScanStatus::Complete
                    || e.last_commit != local_commit
                    || e.preceding_sealed_digest != expected.preceding_sealed_digest
                {
                    return Err(invalid());
                }
                let got = structural_digest(
                    DigestPurpose::WalPrefix,
                    n(at)?,
                    &[&bytes[..at]],
                    g,
                    cancel,
                )?;
                if got != e.prefix_digest {
                    return Err(invalid());
                }
                sealed_digest = Some(structural_digest(
                    DigestPurpose::WalObject,
                    n(end)?,
                    &[&bytes[..end]],
                    g,
                    cancel,
                )?);
            }
        }
        records.try_push_owned(checked).map_err(|_| exhausted())?;
        ordinal = crate::sequence::successor(ordinal)?;
        at = end;
    }
    let observed_digest = match sealed_digest {
        Some(d) => d,
        None => structural_digest(
            DigestPurpose::WalObject,
            n(bytes.len())?,
            &[bytes],
            g,
            cancel,
        )?,
    };
    crate::check_cancel(cancel)?;
    Ok(SegmentScan {
        context: expected,
        bytes,
        records,
        status,
        sealed_digest,
        observed_digest,
        last_commit,
        open_batch: batch.is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn budget(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000000)
            .with(Dimension::RetainedBytes, 1000000)
            .with(Dimension::InputBytes, 1000000)
            .with(Dimension::OutputBytes, 1000000)
            .with(Dimension::WorkUnits, work)
    }
    fn unhex(s: &str) -> Vec<u8> {
        s.as_bytes()
            .chunks_exact(2)
            .map(|x| u8::from_str_radix(core::str::from_utf8(x).unwrap(), 16).unwrap())
            .collect()
    }
    fn context() -> WalContext {
        WalContext {
            store: core::array::from_fn(|i| u8::try_from(i + 1).unwrap()),
            writer: core::array::from_fn(|i| u8::try_from(i + 16).unwrap()),
            object: 7,
            preceding_sealed_digest: [0; 32],
            previous_commit: 0,
        }
    }
    const HEADER:&str="53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000";
    const RESERVATION:&str="160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c57b67b972";
    const END:&str="14000000500000000100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e3164583c7a5fe78af3586da5e09ab352f7bf0f569ac8808418c369624ef89f6cacf28b1";
    const REQUEST:&str="08d20106054431432e3107100102030405060708090a0b0c0d0e0f1007100102030405060708090a0b0c0d0e0f1003010008a101089e010710000000000000000000000000000000010302010107120710000000000000000000000000000000020100000003020101076a086803020101030201010302010106056974656d730853071000000000000000000000000000000001083f081c07100000000000000000000000000000000106026964030201010100081f07100000000000000000000000000000000206057072696365030201020200";
    const DIGEST: &str = "d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5";
    const SEALED_COMMIT:&str="53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c57b67b97210000000880000000100000000000000303030303030303030303030303030300000000000000000000000000000000000000000000000000100000000000000d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5010102030405060708090a0b0c0d0e0f100c000000060a6431632e63726561746550505050505050505050505050505050030000000701410ec46255110000003200000002000000000000003030303030303030303030303030303000000000000000000000000000000002010400000003020101000103000000060141e4ad71ce130000006c00000003000000000000003030303030303030303030303030303001000000000000000100000000000000020000000000000002000000d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c52cb8f955e43975e587218cf12c13d4c37ac710700b028e9a19961b11e4aea0e15f1044771400000050000000040000000000000003000000000000000100000000000000000000000000000000000000000000000000000000000000000000000000000065a854fc2946499539cd13f5a6daf68c67337ee7dd0011742e41d58efff262156f28650a";
    const ABORT:&str="15000000720000000100000000000000303030303030303030303030303030300102030405060708090a0b0c0d0e0f1001000000000000000c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c504000007ce63f2";
    const COMMIT:&str="130000006c00000003000000000000003030303030303030303030303030303001000000000000000100000000000000020000000000000002000000d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c52cb8f955e43975e587218cf12c13d4c37ac710700b028e9a19961b11e4aea0e15f104477";
    const SEALED_HASH: &str = "612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f";

    #[test]
    fn typed_record_writers_and_shared_batch_digest_exact() {
        let l = ResourceLedger::new(budget(2000000));
        let c = AtomicBool::new(false);
        let mut g = l.admit(Estimate::known(budget(1000000))).unwrap();
        let raw = unhex(SEALED_COMMIT);
        let scan = scan_segment(&raw, context(), &mut g, &c).unwrap();
        let records = scan.records();
        let Record::Begin(begin) = records[1].record() else {
            panic!("begin")
        };
        let Record::Mutation(mutation) = records[2].record() else {
            panic!("mutation")
        };
        let Record::Commit(commit) = records[3].record() else {
            panic!("commit")
        };
        let b = encode_begin(&begin, 1, &mut g, &c).unwrap();
        let m = encode_mutation(&mutation, 2, &mut g, &c).unwrap();
        let t = encode_commit(&commit, 3, &mut g, &c).unwrap();
        assert_eq!(b.as_slice(), records[1].raw());
        assert_eq!(m.as_slice(), records[2].raw());
        assert_eq!(t.as_slice(), records[3].raw());
        let header: &[u8; 64] = raw[..64].try_into().unwrap();
        assert_eq!(
            batch_digest(header, &[b.as_slice(), m.as_slice()], 1, &mut g, &c).unwrap(),
            commit.batch_digest
        );
        assert!(batch_digest(header, &[m.as_slice(), b.as_slice()], 1, &mut g, &c).is_err());
        assert!(batch_digest(header, &[b.as_slice(), t.as_slice()], 1, &mut g, &c).is_err());
        assert!(batch_digest(header, &[b.as_slice(), m.as_slice()], 2, &mut g, &c).is_err());
        assert!(batch_digest(header, &[], 1, &mut g, &c).is_err());
        let foreign = encode_mutation(
            &Mutation {
                tx: [9; 16],
                ..mutation
            },
            2,
            &mut g,
            &c,
        )
        .unwrap();
        assert!(batch_digest(header, &[b.as_slice(), foreign.as_slice()], 1, &mut g, &c).is_err());
        foreign.release_checked().unwrap();
        let i = Intent {
            tx: begin.tx,
            kind: 1,
            local_ordinal: 0,
            payload: &[7, 1, b'A'],
        };
        let intent = encode_intent(&i, 3, &mut g, &c).unwrap();
        assert_eq!(
            parse_frame(intent.as_slice(), 3, 0, &mut g, &c)
                .unwrap()
                .record(),
            Record::Intent(i)
        );
        let with_intent = batch_digest(
            header,
            &[b.as_slice(), m.as_slice(), intent.as_slice()],
            1,
            &mut g,
            &c,
        )
        .unwrap();
        assert_ne!(with_intent, commit.batch_digest);
        let bad_intent = encode_intent(
            &Intent {
                local_ordinal: 1,
                ..i
            },
            3,
            &mut g,
            &c,
        )
        .unwrap();
        assert!(batch_digest(
            header,
            &[b.as_slice(), m.as_slice(), bad_intent.as_slice()],
            1,
            &mut g,
            &c
        )
        .is_err());
        let raw_abort = unhex(ABORT);
        let parsed = parse_frame(&raw_abort, 1, 227, &mut g, &c).unwrap();
        let Record::Abort(abort) = parsed.record() else {
            panic!("abort")
        };
        let a = encode_abort(&abort, 1, &mut g, &c).unwrap();
        assert_eq!(a.as_slice(), raw_abort);
        let traced = Abort {
            trace: Some("trace"),
            begin: Some(0),
            ..abort
        };
        let a2 = encode_abort(&traced, 1, &mut g, &c).unwrap();
        assert_eq!(
            parse_frame(a2.as_slice(), 1, 0, &mut g, &c)
                .unwrap()
                .record(),
            Record::Abort(traced)
        );
        assert!(encode_abort(&Abort { reason: 0, ..abort }, 1, &mut g, &c).is_err());
        assert!(encode_mutation(
            &Mutation {
                old_position: Some(0),
                ..mutation
            },
            2,
            &mut g,
            &c
        )
        .is_err());
        assert!(encode_begin(&Begin { window: 0, ..begin }, 1, &mut g, &c).is_err());
        assert!(encode_commit(&commit, 4, &mut g, &c).is_err());
        c.store(true, core::sync::atomic::Ordering::Release);
        assert!(encode_mutation(&mutation, 2, &mut g, &c).is_err());
        assert!(batch_digest(header, &[b.as_slice(), m.as_slice()], 1, &mut g, &c).is_err());
        for x in [b, m, t, intent, bad_intent, a, a2] {
            x.release_checked().unwrap();
        }
        scan.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn golden_id1_reserve_only_exact_and_no_terminal() {
        let l = ResourceLedger::new(budget(1000000));
        let base = l.snapshot().unwrap().held();
        let c = AtomicBool::new(false);
        let mut g = l.admit(Estimate::known(budget(500000))).unwrap();
        let request = unhex(REQUEST);
        let digest = request_digest(&request, &mut g, &c).unwrap();
        assert_eq!(digest.as_slice(), unhex(DIGEST));
        let raw = unhex(RESERVATION);
        let record = parse_frame(&raw, 0, 64, &mut g, &c).unwrap();
        let Record::Reservation(r) = record.record() else {
            panic!("reservation")
        };
        assert_eq!(r.object, 2u128.to_be_bytes());
        assert_eq!(r.key.kind, "d1c.create");
        assert_eq!(r.key.key, b"A");
        assert_eq!(r.digest, digest);
        let encoded = encode_reservation(&r, 0, &mut g, &c).unwrap();
        assert_eq!(encoded.as_slice(), raw);
        encoded.release_checked().unwrap();
        let end_raw = unhex(END);
        let end = parse_frame(&end_raw, 1, 227, &mut g, &c).unwrap();
        let Record::End(e) = end.record() else {
            panic!("end")
        };
        let encoded = encode_end(e, 1, &mut g, &c).unwrap();
        assert_eq!(encoded.as_slice(), end_raw);
        encoded.release_checked().unwrap();
        let bytes = [unhex(HEADER), raw.clone(), end_raw].concat();
        let scan = scan_segment(&bytes, context(), &mut g, &c).unwrap();
        assert!(scan.complete() && scan.sealed());
        assert_eq!(scan.records().len(), 2);
        assert_eq!(scan.last_commit(), 0);
        assert_eq!(scan.sealed_digest().unwrap().as_slice(), unhex(SEALED_HASH));
        assert_eq!(scan.records()[0].extent(), (64, 227));
        scan.release_checked().unwrap();
        let expected = AllocationExpectation {
            store: r.store,
            high: 1u128.to_be_bytes(),
            tx: r.tx,
            window: r.window,
            key: r.key,
            digest: r.digest,
            locator: WalLocator {
                object: 7,
                ordinal: 0,
            },
        };
        assert_eq!(
            check_reservation_candidate(expected, r, expected.locator, &mut g, &c).unwrap(),
            r.object
        );
        assert!(check_reservation_candidate(
            AllocationExpectation {
                high: 3u128.to_be_bytes(),
                ..expected
            },
            r,
            expected.locator,
            &mut g,
            &c
        )
        .is_err());
        assert!(check_reservation_candidate(
            AllocationExpectation {
                high: u128::MAX.to_be_bytes(),
                ..expected
            },
            r,
            expected.locator,
            &mut g,
            &c
        )
        .is_err());
        assert!(check_reservation_candidate(
            AllocationExpectation {
                store: [9; 16],
                ..expected
            },
            r,
            expected.locator,
            &mut g,
            &c
        )
        .is_err());
        let mut duplicate = [unhex(HEADER), raw.clone()].concat();
        let encoded = encode_reservation(&r, 1, &mut g, &c).unwrap();
        duplicate.extend(encoded.as_slice());
        encoded.release_checked().unwrap();
        assert!(scan_segment(&duplicate, context(), &mut g, &c).is_err());
        for cut in [65, 79, 100, 226, 228, 326] {
            let scan = scan_segment(&bytes[..cut], context(), &mut g, &c).unwrap();
            assert!(!scan.complete() && !scan.sealed());
            scan.release_checked().unwrap();
        }
        let mut extra = bytes.clone();
        extra.push(0);
        assert!(scan_segment(&extra, context(), &mut g, &c).is_err());
        let mut wrong = bytes.clone();
        wrong[100] ^= 1;
        assert!(scan_segment(&wrong, context(), &mut g, &c).is_err());
        assert!(scan_segment(
            &bytes,
            WalContext {
                preceding_sealed_digest: [1; 32],
                ..context()
            },
            &mut g,
            &c
        )
        .is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), base);
    }
    #[test]
    fn exact_reserved_batch_suffix_and_torn_or_wrong_extent_refused() {
        let l = ResourceLedger::new(budget(1000000));
        let c = AtomicBool::new(false);
        let mut g = l.admit(Estimate::known(budget(500000))).unwrap();
        assert_eq!(
            decode_bytes_atom(&[7, 2, 0, 1], &mut g, &c).unwrap(),
            &[0, 1]
        );
        for bad in [&[6, 1, b'A'][..], &[7, 2, 0], &[7, 1, 0, 1]] {
            assert!(decode_bytes_atom(bad, &mut g, &c).is_err());
        }
        let bytes = unhex(SEALED_COMMIT);
        let end = bytes.len() - 100;
        let scan = scan_segment(&bytes[..end], context(), &mut g, &c).unwrap();
        assert!(scan.complete() && !scan.sealed() && !scan.has_open_batch());
        let (before, suffix, terminal) =
            crate::flush::suffix_geometry(&scan, 1, 227, end as u64).unwrap();
        assert_eq!(before, &bytes[..227]);
        assert_eq!(suffix, &bytes[227..end]);
        assert_eq!(terminal, 3);
        assert!(crate::flush::suffix_geometry(&scan, 1, 226, end as u64).is_err());
        assert!(crate::flush::suffix_geometry(&scan, 1, 227, end as u64 - 1).is_err());
        assert!(crate::flush::suffix_geometry(&scan, 2, 227, end as u64).is_err());
        let begin_end = scan.records()[1].extent().1 as usize;
        scan.release_checked().unwrap();
        let open = scan_segment(&bytes[..begin_end], context(), &mut g, &c).unwrap();
        assert!(open.has_open_batch());
        open.release_checked().unwrap();
        let torn = scan_segment(&bytes[..end - 1], context(), &mut g, &c).unwrap();
        assert!(!torn.complete());
        assert!(crate::flush::suffix_geometry(&torn, 1, 227, end as u64 - 1).is_err());
        torn.release_checked().unwrap();
        let abort = [unhex(HEADER), unhex(RESERVATION), unhex(ABORT)].concat();
        let scan = scan_segment(&abort, context(), &mut g, &c).unwrap();
        assert!(!scan.has_open_batch());
        let (before, suffix, last) =
            crate::flush::suffix_geometry(&scan, 1, 227, abort.len() as u64).unwrap();
        assert_eq!(before, &abort[..227]);
        assert_eq!(suffix, &abort[227..]);
        assert_eq!(last, 1);
        scan.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn exact_commit_batch_and_abort_prefix_and_budget() {
        let l = ResourceLedger::new(budget(1000000));
        let base = l.snapshot().unwrap().held();
        let c = AtomicBool::new(false);
        let mut g = l.admit(Estimate::known(budget(500000))).unwrap();
        let bytes = unhex(SEALED_COMMIT);
        let scan = scan_segment(&bytes, context(), &mut g, &c).unwrap();
        assert!(scan.complete() && scan.sealed());
        assert_eq!(scan.last_commit(), 1);
        let Record::Commit(commit) = scan.records()[3].record() else {
            panic!("commit")
        };
        assert_eq!(
            (commit.first, commit.last, commit.count, commit.position),
            (1, 2, 2, 1)
        );
        scan.release_checked().unwrap();
        let commit = unhex(COMMIT);
        let cframe = parse_frame(&commit, 3, 0, &mut g, &c).unwrap();
        let mut payload = cframe.payload().to_vec();
        payload[99] ^= 1;
        let wrong =
            samueldb_encoding::encode_f1_frame(FileKind::Wal, 0x13, 3, &payload, &mut g, &c)
                .unwrap();
        let prefix_len = bytes.len() - commit.len() - 100;
        let candidate = [bytes[..prefix_len].to_vec(), wrong.as_slice().to_vec()].concat();
        wrong.release_checked().unwrap();
        assert!(scan_segment(&candidate, context(), &mut g, &c).is_err());
        let abort = [unhex(HEADER), unhex(RESERVATION), unhex(ABORT)].concat();
        let scan = scan_segment(&abort, context(), &mut g, &c).unwrap();
        assert!(scan.complete() && !scan.sealed());
        assert_eq!(scan.last_commit(), 0);
        assert!(matches!(scan.records()[1].record(), Record::Abort(_)));
        scan.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), base);
        for work in [0, 64, 500, 1000] {
            let mut g = l.admit(Estimate::known(budget(work))).unwrap();
            assert!(scan_segment(&bytes, context(), &mut g, &c).is_err());
            g.release_checked().unwrap();
            assert_eq!(l.snapshot().unwrap().held(), base);
        }
        c.store(true, core::sync::atomic::Ordering::Release);
        let mut g = l.admit(Estimate::known(budget(50000))).unwrap();
        assert!(scan_segment(&bytes, context(), &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), base);
    }
}
