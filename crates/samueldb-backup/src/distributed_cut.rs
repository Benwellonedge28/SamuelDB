//! Compare exact independently admitted global and partition-local fixture cut inventory.
use crate::{invalid, n, push, step, unavailable, AtomicBool, ChargedBuffer, RequestGrant, Result};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GlobalCut {
    pub id: [u8; 16],
    pub topology: u64,
    pub admitted: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Participant {
    pub id: [u8; 16],
    pub lo: u64,
    pub hi: u64,
    pub root: [u8; 32],
    pub retention: [u8; 16],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParticipantObservation {
    pub global: GlobalCut,
    pub participant: Participant,
    pub retained_lo: u64,
    pub retained_hi: u64,
    pub retained: bool,
}
pub struct DistributedPlan<'a> {
    cut: GlobalCut,
    participants: ChargedBuffer<'a, Vec<Participant>>,
}
impl DistributedPlan<'_> {
    pub fn cut(&self) -> GlobalCut {
        self.cut
    }
    pub fn participants(&self) -> &[Participant] {
        self.participants.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.participants.release_checked()
    }
}
pub fn plan_distributed<'a>(
    cut: GlobalCut,
    expected: &[Participant],
    observed: &[ParticipantObservation],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<DistributedPlan<'a>> {
    step(g, c, 1)?;
    if !cut.admitted || cut.id == [0; 16] || cut.topology == 0 {
        return Err(unavailable());
    }
    if expected.is_empty() || expected.len() != observed.len() {
        return Err(unavailable());
    }
    let mut participants = g.try_retained_vector(n(expected.len())?)?;
    let result = (|| {
        let mut prior = [0; 16];
        for (&p, &o) in expected.iter().zip(observed) {
            step(g, c, 1)?;
            if p.id <= prior || p.lo > p.hi || p.retention == [0; 16] {
                return Err(invalid());
            }
            prior = p.id;
            if o.global != cut
                || o.participant != p
                || !o.retained
                || o.retained_lo > p.lo
                || o.retained_hi < p.hi
            {
                return Err(unavailable());
            }
            push(&mut participants, p)?;
        }
        step(g, c, 1)?;
        Ok(())
    })();
    if let Err(e) = result {
        participants.release_checked()?;
        return Err(e);
    }
    Ok(DistributedPlan { cut, participants })
}
