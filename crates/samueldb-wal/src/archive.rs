//! H1-ID1 structural sealed history verification. B1/source enrollment,
//! source pins, exact H1 footer, semantic replay and publication are external.
use crate::{
    exhausted, invalid, n, scan_segment, step, CheckedRecord, Record, SegmentScan, WalContext,
    WalLocator,
};
use core::sync::atomic::AtomicBool;
use samueldb_encoding::{verify_f1_header, FileKind};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};

/// Caller supplies independently verified B1 active header and prior inventory.
/// This inert input cannot establish actual B1 or source authority by itself.
#[derive(Clone, Copy)]
pub struct ArchiveAnchor<'p> {
    pub active_header: &'p [u8; 64],
    pub context: WalContext,
    pub prior_sealed_objects: &'p [u64],
}

/// Fully checked immutable structural member scans. No access to live media,
/// provider, receipt, or publication. Never equivalent to a recovery outcome.
pub struct SealedHistory<'p, 'a> {
    anchor: ArchiveAnchor<'p>,
    members: ChargedBuffer<'a, Vec<SegmentScan<'p, 'a>>>,
    frontier: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchiveRecordKind {
    Commit,
    Abort,
    Allocation,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchivePhysicalLocator {
    pub writer: [u8; 16],
    pub locator: WalLocator,
    pub kind: ArchiveRecordKind,
}
impl<'p, 'a> SealedHistory<'p, 'a> {
    pub fn anchor(&self) -> ArchiveAnchor<'p> {
        self.anchor
    }
    pub fn members(&self) -> &[SegmentScan<'p, 'a>] {
        self.members.as_slice()
    }
    pub fn frontier(&self) -> u64 {
        self.frontier
    }
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.members.same_ledger(g)
    }
    /// Exact structural Commit lookup, distinct from later abort or reservation.
    pub fn find_commit(
        &self,
        pos: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<&CheckedRecord<'p>> {
        if !self.same_ledger(g) {
            return Err(crate::error(samueldb_error::ErrorCode::Denied));
        }
        step(g, c, 1)?;
        if pos <= self.anchor.context.previous_commit || pos > self.frontier {
            return Err(invalid());
        }
        for member in self.members() {
            step(g, c, 1)?;
            if pos <= member.context().previous_commit || pos > member.last_commit() {
                continue;
            }
            for record in member.records() {
                step(g, c, 1)?;
                if matches!(record.record(),Record::Commit(x) if x.position==pos) {
                    return Ok(record);
                }
            }
        }
        Err(invalid())
    }
    /// Exact record locator/kind within the already fully checked chain.
    /// Caller independently binds StoreID, expected H1 footer and access scope.
    pub fn find_physical(
        &self,
        at: ArchivePhysicalLocator,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<&CheckedRecord<'p>> {
        if !self.same_ledger(g) {
            return Err(crate::error(samueldb_error::ErrorCode::Denied));
        }
        for member in self.members() {
            step(g, c, 1)?;
            let ctx = member.context();
            if ctx.writer != at.writer || ctx.object != at.locator.object {
                continue;
            }
            let ordinal = usize::try_from(at.locator.ordinal).map_err(|_| invalid())?;
            let record = member.records().get(ordinal).ok_or_else(invalid)?;
            step(g, c, 1)?;
            if record.ordinal() != at.locator.ordinal {
                return Err(invalid());
            }
            let kind = match record.record() {
                Record::Commit(_) => ArchiveRecordKind::Commit,
                Record::Abort(_) => ArchiveRecordKind::Abort,
                Record::Reservation(_) => ArchiveRecordKind::Allocation,
                _ => return Err(invalid()),
            };
            return if kind == at.kind {
                Ok(record)
            } else {
                Err(invalid())
            };
        }
        Err(invalid())
    }
    pub fn release_checked(self) -> Result<()> {
        release_members(self.members)
    }
}
fn release_members(mut members: ChargedBuffer<'_, Vec<SegmentScan<'_, '_>>>) -> Result<()> {
    let mut result = Ok(());
    while let Some(member) = members.swap_remove_owned(0) {
        let next = member.release_checked();
        result = result.and(next);
    }
    result.and(members.release_checked())
}

/// Verify the complete supplied extent before any ordinary result is returned.
/// Chain order is the supplied verified physical order; no name sorting, empty
/// bridge, recovery or attempt to fill missing bytes. Resource-limited input
/// extent preflight and actual per-member checked WAL scan both apply.
pub fn verify_sealed_history<'p, 'a>(
    anchor: ArchiveAnchor<'p>,
    members: &[&'p [u8]],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<SealedHistory<'p, 'a>> {
    step(g, c, 1)?;
    if members.is_empty() || anchor.context.store == [0; 16] {
        return Err(invalid());
    }
    let mut input = 64u64;
    for member in members {
        step(g, c, 1)?;
        input = input.checked_add(n(member.len())?).ok_or_else(exhausted)?;
    }
    input = input
        .checked_add(
            n(anchor.prior_sealed_objects.len())?
                .checked_mul(8)
                .ok_or_else(exhausted)?,
        )
        .ok_or_else(exhausted)?;
    g.check_input_bytes(input)?;
    let original = verify_f1_header(FileKind::Wal, anchor.active_header, g, c)?;
    if original.writer != anchor.context.writer || original.object != anchor.context.object {
        return Err(invalid());
    }
    for (i, &old) in anchor.prior_sealed_objects.iter().enumerate() {
        step(g, c, 1)?;
        if old == 0 || old == original.object {
            return Err(invalid());
        }
        for &prior in &anchor.prior_sealed_objects[..i] {
            step(g, c, 1)?;
            if prior == old {
                return Err(invalid());
            }
        }
    }
    let mut scanned = g.try_retained_vector::<SegmentScan<'p, 'a>>(n(members.len())?)?;
    let result = (|| {
        let mut expected = anchor.context;
        for (index, &bytes) in members.iter().enumerate() {
            step(g, c, 1)?;
            let raw_header = bytes.get(..64).ok_or_else(invalid)?;
            let header = verify_f1_header(FileKind::Wal, raw_header, g, c)?;
            if index == 0 {
                step(g, c, 64)?;
                if raw_header != anchor.active_header {
                    return Err(invalid());
                }
            } else {
                expected.writer = header.writer;
                expected.object = header.object;
            }
            for &old in anchor.prior_sealed_objects {
                step(g, c, 1)?;
                if old == header.object {
                    return Err(invalid());
                }
            }
            for prior in scanned.as_slice() {
                step(g, c, 1)?;
                if prior.context().object == header.object {
                    return Err(invalid());
                }
            }
            let scan = scan_segment(bytes, expected, g, c)?;
            // A fully sealed abandoned batch is physical evidence only; it
            // never turns into a terminal. End-only headers are not bridges.
            let valid = scan.complete() && scan.records().len() > 1;
            let Some(digest) = scan.sealed_digest().filter(|_| valid) else {
                scan.release_checked()?;
                return Err(invalid());
            };
            expected.preceding_sealed_digest = digest;
            expected.previous_commit = scan.last_commit();
            if let Err(scan) = scanned.try_push_owned(scan) {
                scan.release_checked()?;
                return Err(exhausted());
            }
        }
        crate::check_cancel(c)?;
        Ok(expected.previous_commit)
    })();
    match result {
        Ok(frontier) => Ok(SealedHistory {
            anchor,
            members: scanned,
            frontier,
        }),
        Err(e) => {
            release_members(scanned)?;
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const FIRST:&str="53444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c57b67b97214000000500000000100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e3164583c7a5fe78af3586da5e09ab352f7bf0f569ac8808418c369624ef89f6cacf28b1";
    const FIRST_HASH: &str = "612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f";
    const SECOND:&str="53444257414c303101000000400000000a0000000000000000000000000000002121212121212121212121212121212108000000000000007320671600000000160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10313131313131313131313131313131310000000000000000000000000000000301000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070142d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5882472cd1400000050000000010000000000000000000000000000000000000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f41b60c137676e99f1c5793d49375b4b4c2374c5a8fb0029578042e9c5f63e08262a9ae87";
    const SECOND_HASH: &str = "6d8e564a6607ce8eb0bbb09b3128d41df4e5d60fc2d2edaab6faee6c7c78c20f";
    const THIRD:&str="53444257414c303101000000400000000a0000000000000000000000000000002222222222222222222222222222222209000000000000007ad480cd00000000160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10323232323232323232323232323232320000000000000000000000000000000401000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070143d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5aeea827910000000880000000100000000000000323232323232323232323232323232320000000000000000000000000000000000000000000000000100000000000000d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5010102030405060708090a0b0c0d0e0f100c000000060a6431632e63726561746550505050505050505050505050505050030000000701433bc6f0f211000000320000000200000000000000323232323232323232323232323232320000000000000000000000000000000201040000000302010100010300000006014181fcfeab130000006c00000003000000000000003232323232323232323232323232323201000000000000000100000000000000020000000000000002000000d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5f6c1144cf396cacd51a13c2d5f33c2a72805fc96f41e2c47ab1647edb3516c0f2bc3ad2b14000000500000000400000000000000030000000000000001000000000000006d8e564a6607ce8eb0bbb09b3128d41df4e5d60fc2d2edaab6faee6c7c78c20f4222ee8c28ed3120b043fe7aa74863485d9ed970505bd2b9e4df9922ebf1cc192eacaf72";
    const THIRD_HASH: &str = "24c9e131b7277702f60214c2fdb2c7926be39aab5ab6fc581224aae1bf5fa9f2";
    fn unhex(s: &str) -> Vec<u8> {
        s.as_bytes()
            .chunks_exact(2)
            .map(|x| u8::from_str_radix(core::str::from_utf8(x).unwrap(), 16).unwrap())
            .collect()
    }
    fn bounds(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, work)
    }
    fn anchor(header: &[u8; 64]) -> ArchiveAnchor<'_> {
        ArchiveAnchor {
            active_header: header,
            context: WalContext {
                store: core::array::from_fn(|i| u8::try_from(i + 1).unwrap()),
                writer: core::array::from_fn(|i| u8::try_from(i + 16).unwrap()),
                object: 7,
                preceding_sealed_digest: [0; 32],
                previous_commit: 0,
            },
            prior_sealed_objects: &[],
        }
    }
    #[test]
    fn exact_sealed_chain_reservation_coverage_and_locator() {
        let first = unhex(FIRST);
        let second = unhex(SECOND);
        let third = unhex(THIRD);
        let header = first[..64].try_into().unwrap();
        let q = bounds(1000000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let cancel = AtomicBool::new(false);
        let base = anchor(header);
        let h = verify_sealed_history(base, &[&first, &second, &third], &mut g, &cancel).unwrap();
        assert_eq!(h.frontier(), 1);
        for (scan, hash) in h
            .members()
            .iter()
            .zip([FIRST_HASH, SECOND_HASH, THIRD_HASH])
        {
            assert_eq!(scan.sealed_digest().unwrap().as_slice(), unhex(hash));
        }
        assert_eq!(h.members()[0].last_commit(), 0);
        assert_eq!(h.members()[1].last_commit(), 0);
        let allocation = ArchivePhysicalLocator {
            writer: [0x21; 16],
            locator: WalLocator {
                object: 8,
                ordinal: 0,
            },
            kind: ArchiveRecordKind::Allocation,
        };
        assert!(
            matches!(h.find_physical(allocation,&mut g,&cancel).unwrap().record(),Record::Reservation(x) if x.object==3u128.to_be_bytes())
        );
        assert!(
            matches!(h.find_commit(1,&mut g,&cancel).unwrap().record(),Record::Commit(x) if x.position==1)
        );
        assert!(h.find_commit(0, &mut g, &cancel).is_err());
        assert!(h
            .find_physical(
                ArchivePhysicalLocator {
                    kind: ArchiveRecordKind::Abort,
                    ..allocation
                },
                &mut g,
                &cancel
            )
            .is_err());
        assert!(h
            .find_physical(
                ArchivePhysicalLocator {
                    locator: WalLocator {
                        object: 8,
                        ordinal: 1
                    },
                    ..allocation
                },
                &mut g,
                &cancel
            )
            .is_err());
        h.release_checked().unwrap();

        let wrong_header = second[..64].try_into().unwrap();
        let mut damaged = third.clone();
        let last = damaged.len() - 1;
        damaged[last] ^= 1;
        for chain in [
            &[first.as_slice(), third.as_slice()][..],
            &[first.as_slice(), second.as_slice(), damaged.as_slice()],
            &[
                first.as_slice(),
                second.as_slice(),
                &third[..third.len() - 1],
            ],
            &[&first[..64]],
            &[first.as_slice(), first.as_slice()],
        ] {
            assert!(verify_sealed_history(base, chain, &mut g, &cancel).is_err());
            assert_eq!(ledger.snapshot().unwrap().held(), g.held());
        }
        assert!(verify_sealed_history(
            ArchiveAnchor {
                active_header: wrong_header,
                ..base
            },
            &[&first],
            &mut g,
            &cancel
        )
        .is_err());
        assert!(verify_sealed_history(
            ArchiveAnchor {
                prior_sealed_objects: &[8],
                ..base
            },
            &[&first, &second],
            &mut g,
            &cancel
        )
        .is_err());
        cancel.store(true, core::sync::atomic::Ordering::Release);
        assert_eq!(
            verify_sealed_history(base, &[&first], &mut g, &cancel)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Cancelled
        );
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let q = bounds(1);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        assert_eq!(
            verify_sealed_history(base, &[&first], &mut g, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::ResourceExhausted
        );
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    // This fixture exercises actual checked owner encoders rather than an
    // independently fabricated Commit tag. Logical application remains external.
    fn header_for(context: WalContext, g: &mut RequestGrant<'_>, c: &AtomicBool) -> [u8; 64] {
        samueldb_encoding::encode_f1_header(
            samueldb_encoding::F1Header {
                kind: FileKind::Wal,
                writer: context.writer,
                object: context.object,
            },
            g,
            c,
        )
        .unwrap()
    }
    fn append_checked(prefix: &mut Vec<u8>, frame: ChargedBuffer<'_, Vec<u8>>) {
        prefix.extend_from_slice(frame.as_slice());
        frame.release_checked().unwrap();
    }
    fn seal_fixture(
        prefix: &mut Vec<u8>,
        context: WalContext,
        last_ordinal: u64,
        local_commit: u64,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> [u8; 32] {
        let hash = samueldb_encoding::structural_digest(
            samueldb_encoding::DigestPurpose::WalPrefix,
            prefix.len().try_into().unwrap(),
            &[prefix],
            g,
            c,
        )
        .unwrap();
        append_checked(
            prefix,
            crate::encode_end(
                crate::End {
                    last_ordinal,
                    last_commit: local_commit,
                    preceding_sealed_digest: context.preceding_sealed_digest,
                    prefix_digest: hash,
                },
                last_ordinal + 1,
                g,
                c,
            )
            .unwrap(),
        );
        samueldb_encoding::structural_digest(
            samueldb_encoding::DigestPurpose::WalObject,
            prefix.len().try_into().unwrap(),
            &[prefix],
            g,
            c,
        )
        .unwrap()
    }

    #[test]
    fn typed_committed_history_across_sealed_abort_only_bridge_and_rehashed_suffix() {
        use crate::{Abort, Begin, Commit, Mutation, OperationKey, Reservation};
        use samueldb_encoding::{
            decode_d1c_descriptor, encode_cv1_atom, encode_cv1_u64, encode_d1c_create_request,
            encode_d1c_descriptor, encode_d1c_write_request, D1cDescriptorShape,
            D1cObjectDescriptor, D1cRowEffect, D1cRowMutation,
        };
        let q = bounds(4_000_000)
            .with(Dimension::OutputBytes, 4_000_000)
            .with(Dimension::NestingDepth, 4);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let first_ctx = WalContext {
            store: [1; 16],
            writer: [2; 16],
            object: 7,
            preceding_sealed_digest: [0; 32],
            previous_commit: 0,
        };
        let store = first_ctx.store;
        let key = |kind, key_bytes| OperationKey {
            tenant: store,
            client: [9; 16],
            kind,
            key: key_bytes,
        };
        let header = header_for(first_ctx, &mut g, &c);
        let mut first = header.to_vec();
        let descriptor = encode_d1c_descriptor(
            1,
            "items",
            D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 1,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let object = 2u128.to_be_bytes();
        let req =
            encode_d1c_create_request(store, store, 0, object, descriptor.as_slice(), &mut g, &c)
                .unwrap();
        let d = crate::request_digest(req.as_slice(), &mut g, &c).unwrap();
        let tx = [3; 16];
        let creation = key("d1c.create", b"create-two");
        append_checked(
            &mut first,
            crate::encode_reservation(
                &Reservation {
                    store,
                    tx,
                    object,
                    window: 1,
                    key: creation,
                    digest: d,
                },
                0,
                &mut g,
                &c,
            )
            .unwrap(),
        );
        let b = crate::encode_begin(
            &Begin {
                tx,
                snapshot: 0,
                catalog_epoch: 0,
                policy_epoch: 0,
                window: 1,
                digest: d,
                key: Some(creation),
            },
            1,
            &mut g,
            &c,
        )
        .unwrap();
        let cat_key = encode_cv1_atom(7, &object, &mut g, &c).unwrap();
        let m = crate::encode_mutation(
            &Mutation {
                tx,
                object: 1u128.to_be_bytes(),
                kind: 1,
                key: cat_key.as_slice(),
                old_position: None,
                value_kind: 1,
                value: descriptor.as_slice(),
            },
            2,
            &mut g,
            &c,
        )
        .unwrap();
        let batch =
            crate::batch_digest(&header, &[b.as_slice(), m.as_slice()], 1, &mut g, &c).unwrap();
        let commit = crate::encode_commit(
            &Commit {
                tx,
                position: 1,
                first: 1,
                last: 2,
                count: 2,
                digest: d,
                batch_digest: batch,
            },
            3,
            &mut g,
            &c,
        )
        .unwrap();
        for part in [b, m, commit] {
            append_checked(&mut first, part);
        }
        let first_hash = seal_fixture(&mut first, first_ctx, 3, 1, &mut g, &c);

        // Distinct WriterID, no local commit. Abort still participates in the
        // chain and remains physically addressable without advancing F/E.
        let second_ctx = WalContext {
            writer: [4; 16],
            object: 8,
            preceding_sealed_digest: first_hash,
            previous_commit: 1,
            ..first_ctx
        };
        let mut second = header_for(second_ctx, &mut g, &c).to_vec();
        let desc3 = encode_d1c_descriptor(
            2,
            "unused",
            D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 1,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let r3 = encode_d1c_create_request(
            store,
            store,
            1,
            3u128.to_be_bytes(),
            desc3.as_slice(),
            &mut g,
            &c,
        )
        .unwrap();
        let rd = crate::request_digest(r3.as_slice(), &mut g, &c).unwrap();
        let k3 = key("d1c.create", b"abort-three");
        let tx3 = [5; 16];
        append_checked(
            &mut second,
            crate::encode_reservation(
                &Reservation {
                    store,
                    tx: tx3,
                    object: 3u128.to_be_bytes(),
                    window: 1,
                    key: k3,
                    digest: rd,
                },
                0,
                &mut g,
                &c,
            )
            .unwrap(),
        );
        append_checked(
            &mut second,
            crate::encode_abort(
                &Abort {
                    tx: tx3,
                    window: 1,
                    key: k3,
                    digest: rd,
                    reason: 4,
                    trace: None,
                    begin: None,
                },
                1,
                &mut g,
                &c,
            )
            .unwrap(),
        );
        let second_hash = seal_fixture(&mut second, second_ctx, 1, 0, &mut g, &c);

        let third_ctx = WalContext {
            writer: [6; 16],
            object: 9,
            preceding_sealed_digest: second_hash,
            previous_commit: 1,
            ..first_ctx
        };
        let third_header = header_for(third_ctx, &mut g, &c);
        let view = decode_d1c_descriptor(descriptor.as_slice(), &mut g, &c).unwrap();
        let bindings = [D1cObjectDescriptor {
            object_id: object,
            descriptor: &view,
        }];
        let k1 = encode_cv1_u64(1, &mut g, &c).unwrap();
        let k2 = encode_cv1_u64(2, &mut g, &c).unwrap();
        let val1 = encode_cv1_u64(5, &mut g, &c).unwrap();
        let val2 = encode_cv1_u64(8, &mut g, &c).unwrap();
        let row_cases = [
            [
                D1cRowMutation {
                    object_id: object,
                    key: k1.as_slice(),
                    old_position: None,
                    effect: D1cRowEffect::Put(val1.as_slice()),
                },
                D1cRowMutation {
                    object_id: object,
                    key: k2.as_slice(),
                    old_position: None,
                    effect: D1cRowEffect::Put(val2.as_slice()),
                },
            ],
            [
                D1cRowMutation {
                    object_id: object,
                    key: k1.as_slice(),
                    old_position: Some(2),
                    effect: D1cRowEffect::Put(val2.as_slice()),
                },
                D1cRowMutation {
                    object_id: object,
                    key: k2.as_slice(),
                    old_position: Some(2),
                    effect: D1cRowEffect::Delete,
                },
            ],
        ];
        // Two independently canonical request digests; a second candidate has
        // a changed value in the later batch but freshly computed frame CRC,
        // batch digest, seal digest and whole chain hash.
        for changed_later in [false, true] {
            let mut third = third_header.to_vec();
            for (i, effects) in row_cases.iter().enumerate() {
                let offset = 4 * u64::try_from(i).unwrap();
                let pos = 2 + u64::try_from(i).unwrap();
                let tx = [u8::try_from(10 + i).unwrap(); 16];
                let op = if i == 0 {
                    key("d1c.write", b"put-both")
                } else {
                    key("d1c.write", b"change-and-delete")
                };
                let request =
                    encode_d1c_write_request(store, store, 1, effects, &bindings, &mut g, &c)
                        .unwrap();
                let digest = crate::request_digest(request.as_slice(), &mut g, &c).unwrap();
                let begin = crate::encode_begin(
                    &Begin {
                        tx,
                        snapshot: pos - 1,
                        catalog_epoch: 1,
                        policy_epoch: 0,
                        window: 1,
                        digest,
                        key: Some(op),
                    },
                    offset,
                    &mut g,
                    &c,
                )
                .unwrap();
                let mut frames = vec![begin];
                for (j, effect) in effects.iter().enumerate() {
                    let (kind, value_kind, value) = match effect.effect {
                        D1cRowEffect::Put(v) => (
                            1,
                            1,
                            if changed_later && i == 1 && j == 0 {
                                val1.as_slice()
                            } else {
                                v
                            },
                        ),
                        D1cRowEffect::Delete => (2, 0, &[][..]),
                    };
                    frames.push(
                        crate::encode_mutation(
                            &Mutation {
                                tx,
                                object: effect.object_id,
                                kind,
                                key: effect.key,
                                old_position: effect.old_position,
                                value_kind,
                                value,
                            },
                            offset + 1 + u64::try_from(j).unwrap(),
                            &mut g,
                            &c,
                        )
                        .unwrap(),
                    );
                }
                let parts: Vec<&[u8]> = frames.iter().map(|f| f.as_slice()).collect();
                let batch = crate::batch_digest(&third_header, &parts, offset, &mut g, &c).unwrap();
                frames.push(
                    crate::encode_commit(
                        &Commit {
                            tx,
                            position: pos,
                            first: offset,
                            last: offset + 2,
                            count: 3,
                            digest,
                            batch_digest: batch,
                        },
                        offset + 3,
                        &mut g,
                        &c,
                    )
                    .unwrap(),
                );
                for frame in frames {
                    append_checked(&mut third, frame);
                }
                request.release_checked().unwrap();
            }
            let last_hash = seal_fixture(&mut third, third_ctx, 7, 3, &mut g, &c);
            let anchor = ArchiveAnchor {
                active_header: &header,
                context: first_ctx,
                prior_sealed_objects: &[],
            };
            let history =
                verify_sealed_history(anchor, &[&first, &second, &third], &mut g, &c).unwrap();
            assert_eq!(history.frontier(), 3);
            assert_eq!(history.members()[2].sealed_digest(), Some(last_hash));
            for (pos, ordinal) in [(1, 3), (2, 3), (3, 7)] {
                assert_eq!(
                    history.find_commit(pos, &mut g, &c).unwrap().ordinal(),
                    ordinal
                );
            }
            let abort = ArchivePhysicalLocator {
                writer: second_ctx.writer,
                locator: WalLocator {
                    object: 8,
                    ordinal: 1,
                },
                kind: ArchiveRecordKind::Abort,
            };
            assert!(
                matches!(history.find_physical(abort,&mut g,&c).unwrap().record(),Record::Abort(a) if a.tx==tx3)
            );
            assert!(
                matches!(history.find_physical(ArchivePhysicalLocator{locator:WalLocator{object:8,ordinal:0},kind:ArchiveRecordKind::Allocation,..abort},&mut g,&c).unwrap().record(),Record::Reservation(r) if r.object==3u128.to_be_bytes())
            );
            assert!(history.find_commit(4, &mut g, &c).is_err());
            assert!(history
                .find_physical(
                    ArchivePhysicalLocator {
                        kind: ArchiveRecordKind::Commit,
                        ..abort
                    },
                    &mut g,
                    &c
                )
                .is_err());
            assert!(history
                .find_physical(
                    ArchivePhysicalLocator {
                        writer: third_ctx.writer,
                        ..abort
                    },
                    &mut g,
                    &c
                )
                .is_err());
            let a = crate::verify_historical_create(&history.members()[0], 3, &mut g, &c).unwrap();
            assert_eq!(a.0.object, object);
            assert_eq!(a.3.position, 1);
            let b = crate::verify_historical_row(&history.members()[2], 3, &bindings, &mut g, &c)
                .unwrap();
            assert_eq!((b.0.snapshot, b.1.position), (1, 2));
            assert_eq!(
                crate::verify_historical_row(&history.members()[2], 7, &bindings, &mut g, &c)
                    .is_ok(),
                !changed_later
            );
            assert!(crate::verify_selected_genesis_commit(
                &history.members()[2],
                WalLocator {
                    object: 9,
                    ordinal: 3
                },
                2,
                &mut g,
                &c
            )
            .is_err());
            assert!(
                crate::verify_historical_row(&history.members()[2], 3, &[], &mut g, &c).is_err()
            );
            let foreign = ResourceLedger::new(q);
            let mut f = foreign.admit(Estimate::known(q)).unwrap();
            assert_eq!(
                history.find_commit(1, &mut f, &c).err().unwrap().code(),
                ErrorCode::Denied
            );
            f.release_checked().unwrap();
            history.release_checked().unwrap();
            // No fallback to earlier commit even if its bytes are intact.
            let mut damaged = third.clone();
            let last = damaged.len() - 1;
            damaged[last] ^= 1;
            for suffix in [&damaged[..], &third[..third.len() - 1]] {
                assert!(
                    verify_sealed_history(anchor, &[&first, &second, suffix], &mut g, &c).is_err()
                );
            }
            assert!(verify_sealed_history(anchor, &[&first, &third], &mut g, &c).is_err());
            assert_eq!(
                ledger.snapshot().unwrap().held().get(Dimension::WorkUnits),
                g.held().get(Dimension::WorkUnits)
            );
        }
        for item in [descriptor, req, cat_key, desc3, r3, k1, k2, val1, val2] {
            item.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
