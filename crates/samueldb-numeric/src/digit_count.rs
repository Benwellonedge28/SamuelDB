//! Exact radix 10^9 grouping and digit count; no floats or logarithms.
//! Scratch groups and the inspected digit extent are charged and private.

use crate::{bigint::LimbBuffer, limb, precision, BigInt};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

pub(crate) const BASE10_GROUP: u32 = 1_000_000_000;
pub(crate) const POW10: [u32; 10] = [
    1,
    10,
    100,
    1000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
    100_000_000,
    BASE10_GROUP,
];

pub(crate) struct DigitGroups<'a> {
    pub(crate) groups: LimbBuffer<'a>,
    pub(crate) digits: usize,
    pub(crate) leading: usize,
}

pub(crate) fn groups<'a>(a: &BigInt<'_>, g: &mut RequestGrant<'a>) -> Result<DigitGroups<'a>> {
    if a.is_zero() {
        let out = limb::allocate(g, 1)?;
        return Ok(DigitGroups {
            groups: out,
            digits: 1,
            leading: 1,
        });
    }
    let bit_bound = a
        .limbs()
        .len()
        .checked_mul(32)
        .ok_or_else(precision::overflow)?;
    let group_bound = (bit_bound / 29)
        .checked_add(1)
        .ok_or_else(precision::overflow)?;
    let mut group = limb::allocate(g, group_bound)?;
    let mut scratch = limb::allocate(g, a.limbs().len())?;
    precision::work(g, a.limbs().len())?;
    scratch.as_mut_slice().copy_from_slice(a.limbs());
    let mut count = 0_usize;
    while !scratch.as_slice().is_empty() {
        let rem = limb::div_small(scratch.as_mut_slice(), BASE10_GROUP, g)?;
        let slot = group
            .as_mut_slice()
            .get_mut(count)
            .ok_or_else(precision::corrupt)?;
        *slot = rem;
        count = count.checked_add(1).ok_or_else(precision::overflow)?;
        let n = limb::significant_len(scratch.as_slice(), g)?;
        scratch.truncate(n);
    }
    group.truncate(count);
    let top = *group.as_slice().last().ok_or_else(precision::corrupt)?;
    let mut leading = 1_usize;
    while leading < 9 {
        g.consume_work(1)?;
        if top < POW10[leading] {
            break;
        }
        leading += 1;
    }
    let digits = (count - 1)
        .checked_mul(9)
        .and_then(|n| n.checked_add(leading))
        .ok_or_else(precision::overflow)?;
    Ok(DigitGroups {
        groups: group,
        digits,
        leading,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_integer;
    use crate::tests::ledger;
    #[test]
    fn exact_internal_zero_groups() {
        let l = ledger();
        let mut g = l
            .admit(samueldb_resource::Estimate::known(
                l.snapshot().unwrap().limit(),
            ))
            .unwrap();
        let a = parse_integer(b"1000000000000000001", &mut g).unwrap();
        let d = groups(&a, &mut g).unwrap();
        assert_eq!(d.digits, 19);
        assert_eq!(d.groups.as_slice(), &[1, 0, 1]);
    }
}
