//! Detached exact B1-ID1 wire framing. No source/cut/publication authority.
use crate::*;
use samueldb_storage_api::{structural_digest, DigestPurpose};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct B1Cut {
    pub store: [u8; 16],
    pub generation: u64,
    pub position: u64,
    pub catalog_epoch: u64,
    pub policy_epoch: u64,
    pub manifest_digest: [u8; 32],
    pub state_digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExpectedMember<'b> {
    pub kind: u16,
    pub writer: [u8; 16],
    pub object: u64,
    pub bytes: &'b [u8],
}
#[derive(Clone, Copy)]
pub struct B1Member<'b> {
    pub kind: u16,
    pub writer: [u8; 16],
    pub object: u64,
    pub bytes: &'b [u8],
    pub digest: [u8; 32],
}
pub struct B1Archive<'b, 'a> {
    cut: B1Cut,
    raw: &'b [u8],
    members: ChargedBuffer<'a, Vec<B1Member<'b>>>,
    footer: [u8; 32],
}
impl<'b, 'a> B1Archive<'b, 'a> {
    pub fn cut(&self) -> B1Cut {
        self.cut
    }
    pub fn bytes(&self) -> &'b [u8] {
        self.raw
    }
    pub fn members(&self) -> &[B1Member<'b>] {
        self.members.as_slice()
    }
    pub fn footer(&self) -> [u8; 32] {
        self.footer
    }
    pub fn release_checked(self) -> Result<()> {
        self.members.release_checked()
    }
    pub(crate) fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.members.same_ledger(g)
    }
}
pub(crate) fn array<const N: usize>(b: &[u8], at: usize) -> Result<[u8; N]> {
    b.get(at..at.checked_add(N).ok_or_else(shortage)?)
        .ok_or_else(invalid)?
        .try_into()
        .map_err(|_| invalid())
}
pub(crate) fn u16at(b: &[u8], at: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(array(b, at)?))
}
pub(crate) fn u32at(b: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(array(b, at)?))
}
pub(crate) fn u64at(b: &[u8], at: usize) -> Result<u64> {
    Ok(u64::from_le_bytes(array(b, at)?))
}
pub(crate) fn hash(
    p: DigestPurpose,
    b: &[u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<[u8; 32]> {
    structural_digest(p, n(b.len())?, &[b], g, c)
}
pub fn inspect_b1<'b, 'a>(
    bytes: &'b [u8],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<B1Archive<'b, 'a>> {
    g.check_input_bytes(n(bytes.len())?)?;
    step(g, c, 136)?;
    let hdr = bytes.get(..136).ok_or_else(invalid)?;
    if &hdr[..8] != b"SDBBKP01"
        || u16at(hdr, 8)? != 1
        || u16at(hdr, 10)? != 1
        || u32at(hdr, 12)? != 1
    {
        return Err(error(ErrorCode::Unsupported));
    }
    let cut = B1Cut {
        store: array(hdr, 16)?,
        generation: u64at(hdr, 32)?,
        position: u64at(hdr, 40)?,
        catalog_epoch: u64at(hdr, 48)?,
        policy_epoch: u64at(hdr, 56)?,
        manifest_digest: array(hdr, 64)?,
        state_digest: array(hdr, 96)?,
    };
    let count = u64::from(u32at(hdr, 128)?);
    if cut.store == [0; 16]
        || cut.catalog_epoch > cut.position
        || cut.policy_epoch != 0
        || u32at(hdr, 132)? != 0
        || count < 4
    {
        return Err(invalid());
    }
    let end = bytes.len().checked_sub(32).ok_or_else(invalid)?;
    let body = bytes.get(..end).ok_or_else(invalid)?;
    if end < 136 || count > n((end - 136) / 69)? {
        return Err(invalid());
    }
    let footer = array(bytes, end)?;
    if hash(DigestPurpose::B1Bundle, body, g, c)? != footer {
        return Err(error(ErrorCode::Corrupt));
    }
    let mut out = g.try_retained_vector(count)?;
    let result = (|| {
        let mut at = 136usize;
        let mut counts = [0u64; 8];
        let mut prior = None;
        for _ in 0..count {
            step(g, c, 68)?;
            let prefix = body
                .get(at..at.checked_add(68).ok_or_else(shortage)?)
                .ok_or_else(invalid)?;
            at += 68;
            let kind = u16at(prefix, 0)?;
            let writer = array(prefix, 4)?;
            let object = u64at(prefix, 20)?;
            let size = usize::try_from(u64at(prefix, 28)?).map_err(|_| shortage())?;
            let digest = array(prefix, 36)?;
            if !(1..=7).contains(&kind) || u16at(prefix, 2)? != 0 || size == 0 {
                return Err(invalid());
            }
            if kind <= 2 {
                if writer != [0; 16] || object != 0 {
                    return Err(invalid());
                }
            } else if writer == [0; 16] || object == 0 {
                return Err(invalid());
            }
            let identity = (kind, writer, object);
            if prior.is_some_and(|p| p >= identity) {
                return Err(invalid());
            }
            prior = Some(identity);
            if kind >= 3 {
                for old in out.as_slice() {
                    step(g, c, 1)?;
                    let old: &B1Member<'_> = old;
                    if old.writer == writer && old.object == object {
                        return Err(invalid());
                    }
                }
            }
            let tail = at.checked_add(size).ok_or_else(shortage)?;
            let payload = body.get(at..tail).ok_or_else(invalid)?;
            at = tail;
            if (kind == 1 && size != 68)
                || (kind == 2 && size != 100)
                || (kind == 7 && size != 64)
                || (kind >= 3 && size < 64)
            {
                return Err(invalid());
            }
            if hash(DigestPurpose::B1Member, payload, g, c)? != digest {
                return Err(error(ErrorCode::Corrupt));
            }
            counts[usize::from(kind)] = counts[usize::from(kind)]
                .checked_add(1)
                .ok_or_else(shortage)?;
            push(
                &mut out,
                B1Member {
                    kind,
                    writer,
                    object,
                    bytes: payload,
                    digest,
                },
            )?;
        }
        if at != end
            || counts[1] != 1
            || counts[2] != 1
            || counts[3] != 1
            || counts[4] > 1
            || counts[7] != 1
        {
            return Err(invalid());
        }
        step(g, c, 1)?;
        Ok(())
    })();
    if let Err(e) = result {
        out.release_checked()?;
        return Err(e);
    }
    Ok(B1Archive {
        cut,
        raw: bytes,
        members: out,
        footer,
    })
}

#[cfg(test)]
mod literal_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const HEX:&str="534442424b50303101000100010000000102030405060708090a0b0c0d0e0f10010000000000000000000000000000000000000000000000000000000000000038c1c7494c2d4bdab8cef52f89d4d3045feccf7f43be99e73c8ae595072991fd7118e2ee277c88b34f92b935a8b7f348e353fe6a46a0090f1e1daf8be152344c0600000000000000010000000000000000000000000000000000000000000000000000004400000000000000c65c80ff25c19ee6d15c03ba88a54387f081d09443ace3066648d44cdac315425344424d4554413101000000000000000102030405060708090a0b0c0d0e0f1020202020202020202020202020202020070000000000000003000000000000008a2a862f0200000000000000000000000000000000000000000000000000000064000000000000005086af9990ac26ee3c7b37ae07afc5b77f0464618a77c4634f3671336ca7def5534442435552303101000000010000000102030405060708090a0b0c0d0e0f100100000000000000101112131415161718191a1b1c1d1e1f020000000000000038c1c7494c2d4bdab8cef52f89d4d3045feccf7f43be99e73c8ae595072991fd4ab9398d03000000101112131415161718191a1b1c1d1e1f0200000000000000fb010000000000004d2e2318e63700323029c93cf047cb052ff3b3d58c76e7a7eb4fd466fc1095ed5344424d414e303101000000400000000c000000000000000000000000000000101112131415161718191a1b1c1d1e1f0200000000000000d02c47810000000001000000a701000000000000000000000102030405060708090a0b0c0d0e0f100100000000000000e682c36f86e7aa02e9cd4f58f9bbfae5269893eea395fad1e740f8ff4b8d68bb00000000000000000000000000000000000000000000000001101112131415161718191a1b1c1d1e1f090000000000000002000000101112131415161718191a1b1c1d1e1f090000000000000004006f010000000000002bc65eefff303f7add3d35b36aa78b50cbd9d9328fabb01cbb26dc73878b694a101112131415161718191a1b1c1d1e1f070000000000000005004701000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f01000000101112131415161718191a1b1c1d1e1f070000000000000005004701000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000101112131415161718191a1b1c1d1e1f08000000000000000000000000000000612374186f6880c0383658a5946f6f3b32374ce7c14525cc95f5fd063517b58f16a9d3d604000000101112131415161718191a1b1c1d1e1f09000000000000006f010000000000002036c2e967dbfc6cdc50d8f160f80f2f6f369d93a402b19e829a15dbea81dd085344424f5554303101000000400000000c000000000000000000000000000000101112131415161718191a1b1c1d1e1f0900000000000000fd23779b00000000060000005800000000000000000000000102030405060708090a0b0c0d0e0f100000000000000000101112131415161718191a1b1c1d1e1f07000000000000000100000000000000000000000000000000000000000000000000000000000002010000000000000087404f5f07000000af00000001000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c5101112131415161718191a1b1c1d1e1f07000000000000000000000000000000e27b467b06000000101112131415161718191a1b1c1d1e1f070000000000000047010000000000009b330e2d7d3328a63d87be4197931de0e8e300a4ef5787af3a3fdd406344c3d653444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f070000000000000016968cee00000000160000008f00000000000000000000000102030405060708090a0b0c0d0e0f10303030303030303030303030303030300000000000000000000000000000000201000000000000000102030405060708090a0b0c0d0e0f100c000000060a6431632e6372656174655050505050505050505050505050505003000000070141d53165741acc70c3239625d964e06246002880b2fffeefc5f2dc3e69bd97b5c57b67b97214000000500000000100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e3164583c7a5fe78af3586da5e09ab352f7bf0f569ac8808418c369624ef89f6cacf28b107000000101112131415161718191a1b1c1d1e1f08000000000000004000000000000000ae74f849d20f391a531869daff05736356a38765cddc1263de2db0f148a1977753444257414c303101000000400000000a000000000000000000000000000000101112131415161718191a1b1c1d1e1f0800000000000000297595b20000000098be6df13d404d79b266d9b6019f6c78dd5cf0d8321ae4ce2eee2feaf9dd94e1";

    #[test]
    fn independent_doc67_doc80_reserve_only_b1() {
        let bytes: Vec<u8> = (0..HEX.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&HEX[i..i + 2], 16).unwrap())
            .collect();
        assert_eq!(bytes.len(), 2009);
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 1000000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::OutputBytes, 100000)
            .with(Dimension::NestingDepth, 4);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let cut = B1Cut {
            store: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
            generation: 1,
            position: 0,
            catalog_epoch: 0,
            policy_epoch: 0,
            manifest_digest: bytes[64..96].try_into().unwrap(),
            state_digest: bytes[96..128].try_into().unwrap(),
        };
        let writer = [
            16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
        ];
        let members = [
            ExpectedMember {
                kind: 1,
                writer: [0; 16],
                object: 0,
                bytes: &bytes[204..272],
            },
            ExpectedMember {
                kind: 2,
                writer: [0; 16],
                object: 0,
                bytes: &bytes[340..440],
            },
            ExpectedMember {
                kind: 3,
                writer,
                object: 2,
                bytes: &bytes[508..1015],
            },
            ExpectedMember {
                kind: 4,
                writer,
                object: 9,
                bytes: &bytes[1083..1450],
            },
            ExpectedMember {
                kind: 6,
                writer,
                object: 7,
                bytes: &bytes[1518..1845],
            },
            ExpectedMember {
                kind: 7,
                writer,
                object: 8,
                bytes: &bytes[1913..1977],
            },
        ];
        let expected = SnapshotExpectation {
            cut,
            members: &members,
        };
        let a = inspect_b1(&bytes, &mut g, &c).unwrap();
        let bound = compare_snapshot(&a, expected, &mut g, &c).unwrap();
        assert_eq!(bound.high_water(), 2);
        assert_eq!(bound.allocation_count(), 1);
        assert_eq!(bound.coverage().unwrap().ordinal, 1);
        assert!(bound.empty_state_checked());
        assert!(compare_snapshot(
            &a,
            SnapshotExpectation {
                members: &members[..5],
                ..expected
            },
            &mut g,
            &c
        )
        .is_err());
        a.release_checked().unwrap();
        let wrong = SnapshotExpectation {
            cut: B1Cut {
                state_digest: [9; 32],
                ..cut
            },
            ..expected
        };
        assert!(assemble_b1(wrong, &mut g, &c).is_err());
        let generated = assemble_b1(expected, &mut g, &c).unwrap();
        assert_eq!(generated.as_slice(), bytes.as_slice());
        generated.release_checked().unwrap();
        let mut bad = bytes.clone();
        bad[1976] ^= 1;
        assert!(inspect_b1(&bad, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(test)]
mod reopened_observation_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_storage_api::{MediaTuple, ReopenedMaterialization};
    struct Legacy;
    impl ReopenedMaterialization for Legacy {
        fn media(&self) -> MediaTuple {
            MediaTuple {
                store: [1; 16],
                incarnation: 1,
                provider: [2; 32],
                generation: 1,
                fence: 1,
                namespace: 1,
            }
        }
        fn selected_manifest(&self) -> &[u8] {
            panic!("no manifest access before missing bootstrap refusal")
        }
        fn required_count(&self) -> usize {
            panic!("no roster access")
        }
        fn required_bytes(&self, _: usize) -> Option<&[u8]> {
            panic!("no roster access")
        }
        fn active_bytes(&self) -> &[u8] {
            panic!("no active access")
        }
        fn recheck(&self, _: &mut RequestGrant<'_>) -> Result<()> {
            Ok(())
        }
    }
    #[test]
    fn default_absent_bootstrap_observation_refuses_before_member_access() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::WorkUnits, 10000)
            .with(Dimension::InputBytes, 10000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let source = Legacy;
        let c = AtomicBool::new(false);
        assert!(source.store_meta_bytes().is_none() && source.current_descriptor_bytes().is_none());
        let cut = B1Cut {
            store: [1; 16],
            generation: 1,
            position: 0,
            catalog_epoch: 0,
            policy_epoch: 0,
            manifest_digest: [0; 32],
            state_digest: [0; 32],
        };
        assert!(
            matches!(assemble_reopened_b1(&source,source.media(),cut,&mut g,&c),Err(e) if e.code()==ErrorCode::Unavailable)
        );
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
