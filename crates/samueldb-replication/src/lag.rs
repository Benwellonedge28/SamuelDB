//! Comparable same-scope frontiers only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frontier {
    pub group: [u8; 16],
    pub config: u64,
    pub incarnation: u64,
    pub durable: u64,
    pub commit: u64,
    pub applied: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lag {
    pub durable_gap: u64,
    pub applied_gap: u64,
}
pub fn lag(leader: Frontier, follower: Frontier) -> Option<Lag> {
    if leader.group != follower.group
        || leader.config != follower.config
        || leader.incarnation != follower.incarnation
        || leader.applied > leader.commit
        || leader.commit > leader.durable
        || follower.applied > follower.commit
        || follower.commit > follower.durable
        || follower.commit > leader.commit
    {
        return None;
    }
    Some(Lag {
        durable_gap: leader.commit.checked_sub(follower.durable)?,
        applied_gap: leader.commit.checked_sub(follower.applied)?,
    })
}
