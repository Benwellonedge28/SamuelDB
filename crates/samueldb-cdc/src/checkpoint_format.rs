//! Fixed C1 260-byte structural codec, never a durable slot decision.
use crate::{error, invalid, step, AtomicBool, ErrorCode, RequestGrant, Result, Scope, Slot};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum C1Status {
    Active,
    Retired,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum C1Cut {
    Base,
    Commit,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct C1Record {
    pub slot: Slot,
    pub status: C1Status,
    pub cut: C1Cut,
    pub generation: u64,
    pub store: [u8; 16],
    pub tenant: [u8; 16],
    pub subscription: [u8; 16],
    pub definition: [u8; 32],
    pub base: [u8; 32],
    pub extent: [u8; 32],
    pub writer: [u8; 16],
    pub file: u64,
    pub ordinal: u64,
    pub position: u64,
    pub catalog: u64,
    pub policy: u64,
    pub batch: [u8; 32],
}
fn shape(r: &C1Record, slot: Slot) -> Result<()> {
    if r.subscription == [0; 16]
        || r.slot != slot
        || !r.slot.parity(r.generation)
        || r.generation == 0 && (r.status != C1Status::Active || r.cut != C1Cut::Base)
    {
        return Err(invalid());
    }
    match r.cut {
        C1Cut::Base
            if r.extent != [0; 32]
                || r.writer != [0; 16]
                || r.file != 0
                || r.ordinal != 0
                || r.batch != [0; 32] =>
        {
            Err(invalid())
        }
        C1Cut::Commit if r.extent == [0; 32] => Err(invalid()),
        _ => Ok(()),
    }
}
fn scope(r: &C1Record, s: Scope) -> Result<()> {
    if r.store != s.store
        || r.tenant != s.tenant
        || r.subscription != s.subscription
        || r.definition != s.definition
        || r.base != s.base
        || r.catalog != s.catalog
        || r.policy != s.policy
        || (r.cut == C1Cut::Base && r.position != s.base_position)
    {
        return Err(error(ErrorCode::Denied));
    }
    Ok(())
}
fn crc32c(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 == 1 { 0x82f63b78 } else { 0 };
        }
    }
    !crc
}
fn read<const N: usize>(b: &[u8], start: usize) -> Result<[u8; N]> {
    b.get(start..start.checked_add(N).ok_or_else(invalid)?)
        .ok_or_else(invalid)?
        .try_into()
        .map_err(|_| invalid())
}
fn u64_at(b: &[u8], start: usize) -> Result<u64> {
    Ok(u64::from_le_bytes(read(b, start)?))
}
pub fn decode_c1_structural(
    bytes: &[u8],
    expected: Scope,
    slot: Slot,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<C1Record> {
    step(g, c, 1)?;
    if bytes.len() != 260 {
        return Err(invalid());
    }
    step(g, c, 260)?;
    if read::<8>(bytes, 0)? != *b"SDBCDA01" {
        return Err(invalid());
    }
    if read::<4>(bytes, 8)? != [1, 0, 0, 0] {
        return Err(error(ErrorCode::Unsupported));
    }
    let [s, status, cut, reserved] = read::<4>(bytes, 12)?;
    if reserved != 0 {
        return Err(invalid());
    }
    let r = C1Record {
        slot: match s {
            0 => Slot::A,
            1 => Slot::B,
            _ => return Err(invalid()),
        },
        status: match status {
            1 => C1Status::Active,
            2 => C1Status::Retired,
            _ => return Err(invalid()),
        },
        cut: match cut {
            0 => C1Cut::Base,
            1 => C1Cut::Commit,
            _ => return Err(invalid()),
        },
        generation: u64_at(bytes, 16)?,
        store: read(bytes, 24)?,
        tenant: read(bytes, 40)?,
        subscription: read(bytes, 56)?,
        definition: read(bytes, 72)?,
        base: read(bytes, 104)?,
        extent: read(bytes, 136)?,
        writer: read(bytes, 168)?,
        file: u64_at(bytes, 184)?,
        ordinal: u64_at(bytes, 192)?,
        position: u64_at(bytes, 200)?,
        catalog: u64_at(bytes, 208)?,
        policy: u64_at(bytes, 216)?,
        batch: read(bytes, 224)?,
    };
    shape(&r, slot)?;
    step(g, c, 2048)?;
    if crc32c(bytes.get(..256).ok_or_else(invalid)?) != u32::from_le_bytes(read(bytes, 256)?) {
        return Err(error(ErrorCode::Corrupt));
    }
    scope(&r, expected)?;
    step(g, c, 1)?;
    Ok(r)
}
fn write(b: &mut [u8], start: usize, source: &[u8]) -> Result<()> {
    b.get_mut(start..start.checked_add(source.len()).ok_or_else(invalid)?)
        .ok_or_else(invalid)?
        .copy_from_slice(source);
    Ok(())
}
pub fn encode_fixture_c1(
    r: C1Record,
    expected: Scope,
    slot: Slot,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<[u8; 260]> {
    step(g, c, 1)?;
    shape(&r, slot)?;
    scope(&r, expected)?;
    step(g, c, 260 + 2048)?;
    let mut out = [0u8; 260];
    write(&mut out, 0, b"SDBCDA01")?;
    write(&mut out, 8, &[1, 0, 0, 0])?;
    write(
        &mut out,
        12,
        &[
            if r.slot == Slot::A { 0 } else { 1 },
            if r.status == C1Status::Active { 1 } else { 2 },
            if r.cut == C1Cut::Base { 0 } else { 1 },
            0,
        ],
    )?;
    for (at, v) in [
        (16, r.generation),
        (184, r.file),
        (192, r.ordinal),
        (200, r.position),
        (208, r.catalog),
        (216, r.policy),
    ] {
        write(&mut out, at, &v.to_le_bytes())?;
    }
    for (at, v) in [
        (24, r.store.as_slice()),
        (40, r.tenant.as_slice()),
        (56, r.subscription.as_slice()),
        (72, r.definition.as_slice()),
        (104, r.base.as_slice()),
        (136, r.extent.as_slice()),
        (168, r.writer.as_slice()),
        (224, r.batch.as_slice()),
    ] {
        write(&mut out, at, v)?;
    }
    let crc = crc32c(&out[..256]);
    write(&mut out, 256, &crc.to_le_bytes())?;
    step(g, c, 1)?;
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const S: Scope = Scope {
        store: [0x11; 16],
        tenant: [0x22; 16],
        subscription: [0x33; 16],
        definition: [0x44; 32],
        base: [0x55; 32],
        catalog: 7,
        policy: 9,
        base_position: 41,
    };
    fn base() -> C1Record {
        C1Record {
            slot: Slot::A,
            status: C1Status::Active,
            cut: C1Cut::Base,
            generation: 0,
            store: S.store,
            tenant: S.tenant,
            subscription: S.subscription,
            definition: S.definition,
            base: S.base,
            extent: [0; 32],
            writer: [0; 16],
            file: 0,
            ordinal: 0,
            position: 41,
            catalog: 7,
            policy: 9,
            batch: [0; 32],
        }
    }
    fn grant(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::WorkUnits, work)
            .with(Dimension::InputBytes, 1000)
    }
    #[test]
    fn exact_independent_documentary_crc_vectors() {
        let q = grant(20_000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let r = base();
        let bytes = encode_fixture_c1(r, S, Slot::A, &mut g, &c).unwrap();
        assert_eq!(&bytes[256..], [0x1a, 0x83, 0xc7, 0x83]);
        assert_eq!(
            decode_c1_structural(&bytes, S, Slot::A, &mut g, &c).unwrap(),
            r
        );
        let r = C1Record {
            slot: Slot::B,
            cut: C1Cut::Commit,
            generation: 7,
            extent: [0x66; 32],
            writer: [0x77; 16],
            file: 5,
            ordinal: 3,
            position: 49,
            batch: [0x88; 32],
            ..r
        };
        let bytes = encode_fixture_c1(r, S, Slot::B, &mut g, &c).unwrap();
        assert_eq!(&bytes[256..], [0x14, 0x3f, 0x04, 0x5f]);
        assert_eq!(
            decode_c1_structural(&bytes, S, Slot::B, &mut g, &c).unwrap(),
            r
        );
        assert_eq!(crc32c(b"123456789"), 0xe3069283);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn malformed_bytes_and_short_grant_refuse() {
        let q = grant(40_000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let bytes = encode_fixture_c1(base(), S, Slot::A, &mut g, &c).unwrap();
        let repair = |mut b: [u8; 260]| {
            let crc = crc32c(&b[..256]);
            b[256..].copy_from_slice(&crc.to_le_bytes());
            b
        };
        let mut bad = bytes;
        bad[192] = 1;
        assert!(decode_c1_structural(&repair(bad), S, Slot::A, &mut g, &c).is_err());
        let mut edition = bytes;
        edition[8] = 2;
        assert!(decode_c1_structural(&repair(edition), S, Slot::A, &mut g, &c).is_err());
        let mut corrupt = bytes;
        corrupt[259] ^= 1;
        assert!(decode_c1_structural(&corrupt, S, Slot::A, &mut g, &c).is_err());
        assert!(decode_c1_structural(&bytes[..259], S, Slot::A, &mut g, &c).is_err());
        assert!(
            decode_c1_structural(&bytes, Scope { policy: 10, ..S }, Slot::A, &mut g, &c).is_err()
        );
        assert!(decode_c1_structural(&bytes, S, Slot::B, &mut g, &c).is_err());
        let mut tiny = g
            .split(Quantities::ZERO.with(Dimension::WorkUnits, 260))
            .unwrap();
        assert!(decode_c1_structural(&bytes, S, Slot::A, &mut tiny, &c).is_err());
        tiny.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
