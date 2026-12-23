use crate::{indeterminate, invalid, overflow, refused};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
/// Original independently admitted immutable opaque fixture, never a real page.
pub struct PageFixture<'p> {
    medium: [u8; 16],
    generation: u64,
    ordinal: u64,
    payload: &'p [u8],
}
pub struct CheckedPage<'p> {
    payload: &'p [u8],
}
impl<'p> CheckedPage<'p> {
    pub fn payload(&self) -> &'p [u8] {
        self.payload
    }
}
fn n(v: usize) -> Result<u64> {
    u64::try_from(v).map_err(|_| overflow())
}
impl<'p> PageFixture<'p> {
    pub fn admit(
        closure_known: bool,
        medium: [u8; 16],
        generation: u64,
        ordinal: u64,
        payload: &'p [u8],
        g: &mut RequestGrant<'_>,
    ) -> Result<Self> {
        if !closure_known {
            return Err(indeterminate());
        }
        if medium == [0; 16] || generation == 0 {
            return Err(invalid());
        }
        g.check_input_bytes(n(payload.len())?)?;
        g.consume_work(n(payload.len())?)?;
        Ok(Self {
            medium,
            generation,
            ordinal,
            payload,
        })
    }
    pub fn encode<'a>(&self, g: &mut RequestGrant<'a>) -> Result<ChargedBuffer<'a, Vec<u8>>> {
        let length = n(self.payload.len())?;
        g.check_input_bytes(length)?;
        let total = 48_u64.checked_add(length).ok_or_else(overflow)?;
        let mut out = g.try_retained_vector(total)?;
        for b in b"NPV1"
            .iter()
            .chain(&[1, 0, 0, 0])
            .chain(&self.medium)
            .chain(&self.generation.to_be_bytes())
            .chain(&self.ordinal.to_be_bytes())
            .chain(&length.to_be_bytes())
            .chain(self.payload)
        {
            g.consume_work(1)?;
            out.try_push(*b)?
        }
        Ok(out)
    }
    pub fn decode<'b>(&self, frame: &'b [u8], g: &mut RequestGrant<'_>) -> Result<CheckedPage<'b>> {
        g.check_input_bytes(n(frame.len())?)?;
        let h = frame.get(..48).ok_or_else(invalid)?;
        g.consume_work(48)?;
        if &h[..8] != b"NPV1\x01\x00\x00\x00" {
            return Err(invalid());
        }
        let length = u64::from_be_bytes(h[40..48].try_into().map_err(|_| invalid())?);
        let payload = &frame[48..];
        if length != n(payload.len())? {
            return Err(invalid());
        }
        if h[8..24] != self.medium
            || h[24..32] != self.generation.to_be_bytes()
            || h[32..40] != self.ordinal.to_be_bytes()
        {
            return Err(refused());
        }
        g.consume_work(n(payload.len())?.max(n(self.payload.len())?))?;
        let equal = payload
            .iter()
            .zip(self.payload)
            .fold(payload.len() == self.payload.len(), |eq, (a, b)| {
                eq & (a == b)
            });
        if !equal {
            return Err(refused());
        }
        Ok(CheckedPage { payload })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000)
            .with(Dimension::RetainedBytes, 1000)
            .with(Dimension::InputBytes, 1000)
            .with(Dimension::WorkUnits, 10000)
    }
    #[test]
    fn np02_exact_and_malformed() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let f = PageFixture::admit(true, [0x11; 16], 1, 0, &[1, 2, 3], &mut g).unwrap();
        let b = f.encode(&mut g).unwrap();
        assert_eq!(b.as_slice().len(), 51);
        assert_eq!(&b.as_slice()[..8], b"NPV1\x01\x00\x00\x00");
        assert_eq!(
            f.decode(b.as_slice(), &mut g).unwrap().payload(),
            &[1, 2, 3]
        );
        let mut bad = [0u8; 52];
        bad[..51].copy_from_slice(b.as_slice());
        assert!(f.decode(&bad, &mut g).is_err());
        assert!(f.decode(&bad[..50], &mut g).is_err());
        bad[7] = 1;
        assert!(f.decode(&bad[..51], &mut g).is_err());
        bad[7] = 0;
        bad[8] = 2;
        assert!(f.decode(&bad[..51], &mut g).is_err());
        bad[8] = 0x11;
        bad[31] = 2;
        assert!(f.decode(&bad[..51], &mut g).is_err());
        bad[31] = 1;
        bad[50] = 4;
        assert!(f.decode(&bad[..51], &mut g).is_err());
        b.release_checked().unwrap();
        let f = PageFixture::admit(true, [0x11; 16], 1, 0, &[], &mut g).unwrap();
        let b = f.encode(&mut g).unwrap();
        assert_eq!(b.as_slice().len(), 48);
        assert!(f.decode(b.as_slice(), &mut g).unwrap().payload().is_empty());
        b.release_checked().unwrap();
        g.release_checked().unwrap();
    }
    #[test]
    fn unknown_and_budget_refuse() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        assert!(PageFixture::admit(false, [1; 16], 1, 0, &[], &mut g).is_err());
        assert!(PageFixture::admit(true, [0; 16], 1, 0, &[], &mut g).is_err());
        let f = PageFixture::admit(true, [1; 16], 1, 0, &[1], &mut g).unwrap();
        let mut small = g
            .split(Quantities::ZERO.with(Dimension::InputBytes, 1))
            .unwrap();
        assert!(f.encode(&mut small).is_err());
        small.release_checked().unwrap();
        g.release_checked().unwrap();
    }
}
