//! Exact sorted nonfinancial grow-only synthetic union, no mutable output slice.
use crate::{compare_schema, invalid, step, Compatibility, FieldShape, Operation, Semantic};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnionProof {
    pub original: Operation,
    pub historical: FieldShape,
    pub current: FieldShape,
    pub grow_only: bool,
    pub add_only: bool,
    pub base_proved: bool,
    pub original_effect: [u8; 32],
    pub derived_effect: [u8; 32],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Union {
    Denied,
    Candidate { count: u64, nth: Option<[u8; 16]> },
}
pub fn union_nth(
    proof: UnionProof,
    old: &[[u8; 16]],
    additions: &[[u8; 16]],
    ordinal: u64,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<Union> {
    step(g, s)?;
    if proof.original.semantic != Semantic::NonfinancialGrowOnly
        || !proof.grow_only
        || !proof.add_only
        || !proof.base_proved
        || proof.original_effect != proof.historical.effect
        || proof.derived_effect != proof.current.effect
        || compare_schema(proof.historical, proof.current, g, s)? != Compatibility::Compatible
    {
        return Ok(Union::Denied);
    }
    for list in [old, additions] {
        let mut prior = None;
        for &x in list {
            step(g, s)?;
            if prior.is_some_and(|p| p >= x) {
                return Err(invalid());
            }
            prior = Some(x);
        }
    }
    let (mut i, mut j, mut count, mut nth) = (0, 0, 0u64, None);
    loop {
        step(g, s)?;
        let x = match (old.get(i), additions.get(j)) {
            (Some(a), Some(b)) => match a.cmp(b) {
                core::cmp::Ordering::Less => {
                    i += 1;
                    *a
                }
                core::cmp::Ordering::Greater => {
                    j += 1;
                    *b
                }
                core::cmp::Ordering::Equal => {
                    i += 1;
                    j += 1;
                    *a
                }
            },
            (Some(a), None) => {
                i += 1;
                *a
            }
            (None, Some(b)) => {
                j += 1;
                *b
            }
            (None, None) => break,
        };
        if count == ordinal {
            nth = Some(x);
        }
        count = count.checked_add(1).ok_or_else(invalid)?;
    }
    step(g, s)?;
    Ok(Union::Candidate { count, nth })
}
