//! Narrowing-only pure fixture values and provenance; no effective runtime profile.
use crate::{validation::Slots, BudgetFact, Origin, Refusal};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Pair {
    pub(crate) data: BudgetFact,
    pub(crate) operation: BudgetFact,
}
fn relation(pair: Pair) -> Result<Pair, Refusal> {
    if pair.operation.bytes > pair.data.bytes {
        Err(Refusal::RelationRejected)
    } else {
        Ok(pair)
    }
}
fn narrow(mut fact: BudgetFact, value: Option<u64>, origin: Origin) -> Result<BudgetFact, Refusal> {
    if let Some(bytes) = value {
        if bytes > fact.bytes {
            return Err(Refusal::WideningRejected);
        }
        fact.bytes = bytes;
        fact.origin = origin;
    }
    Ok(fact)
}
fn apply(pair: Pair, slots: Slots, origin: Origin) -> Result<Pair, Refusal> {
    let data = narrow(pair.data, slots[0], origin)?;
    let operation = narrow(pair.operation, slots[1], origin)?;
    relation(Pair { data, operation })
}
fn cap(mut fact: BudgetFact) -> BudgetFact {
    fact.host_limited = fact.host_cap < fact.bytes;
    fact.bytes = fact.bytes.min(fact.host_cap);
    fact
}
pub(crate) fn compose(
    seed: [u64; 2],
    deployment: Slots,
    caps: [u64; 2],
    session: Slots,
    operation: Slots,
) -> Result<Pair, Refusal> {
    let pair = Pair {
        data: BudgetFact {
            bytes: seed[0],
            origin: Origin::Seed,
            host_cap: caps[0],
            host_limited: false,
        },
        operation: BudgetFact {
            bytes: seed[1],
            origin: Origin::Seed,
            host_cap: caps[1],
            host_limited: false,
        },
    };
    let pair = apply(pair, deployment, Origin::Deployment)?;
    let pair = relation(Pair {
        data: cap(pair.data),
        operation: cap(pair.operation),
    })?;
    let pair = apply(pair, session, Origin::Session)?;
    apply(pair, operation, Origin::Operation)
}
