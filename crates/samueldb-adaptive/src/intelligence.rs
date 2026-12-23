//! Exact deterministic advice combination; joint peak does not grant action.
use crate::{exhausted, extent, invalid, units, Context, Eligibility, Id, Scope};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Member {
    pub scope: Scope,
    pub id: Id,
    pub basis: Id,
    pub claim: Id,
    pub peak: Option<u64>,
    pub eligibility: Eligibility,
    pub no_change: u64,
}
pub(crate) struct Set<'a> {
    pub members: ChargedBuffer<'a, Vec<Member>>,
    pub joint: Eligibility,
}
impl Set<'_> {
    pub(crate) fn release_checked(self) -> Result<()> {
        self.members.release_checked()
    }
}
pub(crate) fn combine<'a>(
    c: &Context<'_, 'a>,
    input: &[Member],
    available: Option<u64>,
    g: &mut RequestGrant<'a>,
) -> Result<Set<'a>> {
    c.advice(g)?;
    extent::<Member>(input.len(), g)?;
    let mut output = g.try_retained_vector::<Member>(units(input.len())?)?;
    let result = (|| -> Result<Eligibility> {
        let mut same = true;
        let mut total = 0u128;
        let mut known = true;
        let mut possible = !input.is_empty();
        let mut basis = None;
        for m in input {
            c.series(m.scope, g)?;
            same &= m.scope == c.scope();
            if m.id == [0; 16] || m.basis == [0; 16] || m.claim == [0; 16] {
                return Err(invalid());
            }
            let mut i = 0;
            while i < output.as_slice().len() {
                c.series(m.scope, g)?;
                if output.as_slice()[i].id >= m.id {
                    break;
                }
                i += 1;
            }
            if let Some(existing) = output.as_slice().get(i) {
                if existing.id == m.id {
                    if existing != m {
                        return Err(invalid());
                    }
                    continue;
                }
            }
            for old in output.as_slice() {
                c.series(m.scope, g)?;
                if old.claim == m.claim {
                    possible = false;
                }
            }
            if let Some(v) = m.peak {
                total = total.checked_add(u128::from(v)).ok_or_else(exhausted)?;
            } else {
                known = false;
            }
            possible &= m.eligibility == Eligibility::Eligible;
            if let Some(b) = basis {
                same &= b == m.basis;
            } else {
                basis = Some(m.basis);
            }
            let shifts = output.as_slice().len() - i;
            g.consume_work(units(shifts)?)?;
            output.try_push(*m)?;
            output.as_mut_slice()[i..].rotate_right(1);
        }
        c.advice(g)?;
        Ok(match available {
            Some(n) if same && known => {
                if possible && total <= u128::from(n) {
                    Eligibility::Eligible
                } else {
                    Eligibility::Retain
                }
            }
            _ => Eligibility::Unknown,
        })
    })();
    match result {
        Ok(joint) => Ok(Set {
            members: output,
            joint,
        }),
        Err(e) => {
            output.release_checked()?;
            Err(e)
        }
    }
}
