//! Passive fixture health reduction, not a writer/readiness grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Known<T> {
    Known(T),
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HealthFact {
    pub generation: u64,
    pub liveness: Known<bool>,
    pub recovery: Known<bool>,
    pub policy: Known<bool>,
    pub readiness: Known<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthObservation {
    Stale,
    NotReady,
    Unresolved,
    ObservedReady,
}
pub(crate) fn observe(expected: u64, f: HealthFact) -> HealthObservation {
    use self::Known::{Known as Value, Unknown};
    if f.generation != expected {
        return HealthObservation::Stale;
    }
    let facts = [f.liveness, f.recovery, f.policy, f.readiness];
    if facts.contains(&Value(false)) {
        HealthObservation::NotReady
    } else if facts.contains(&Unknown) {
        HealthObservation::Unresolved
    } else {
        HealthObservation::ObservedReady
    }
}
