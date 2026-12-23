//! Separate exact majority arithmetic on complete sorted fixture evidence.
use crate::{invalid, step, NodeKey};
use core::{cmp::Ordering, sync::atomic::AtomicBool};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub group: [u8; 16],
    pub epoch: u64,
    pub term: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vote {
    pub binding: Binding,
    pub key: NodeKey,
    pub yes: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub old_yes: u64,
    pub old_count: u64,
    pub new_yes: u64,
    pub new_count: u64,
    pub both: bool,
}
pub(crate) fn validate(
    keys: &[NodeKey],
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<u64> {
    step(g, stop)?;
    let n = u64::try_from(keys.len()).map_err(|_| invalid())?;
    let mut prior: Option<NodeKey> = None;
    for &k in keys {
        step(g, stop)?;
        if let Some(p) = prior {
            step(g, stop)?;
            if p >= k || p.id == k.id {
                return Err(invalid());
            }
        }
        prior = Some(k);
    }
    Ok(n)
}
fn count(
    binding: Binding,
    keys: &[NodeKey],
    votes: &[Vote],
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<u64> {
    let mut i = 0;
    let mut j = 0;
    let mut yes = 0u64;
    loop {
        step(g, stop)?;
        let Some(k) = keys.get(i) else {
            break;
        };
        step(g, stop)?;
        let Some(v) = votes.get(j) else {
            break;
        };
        step(g, stop)?;
        match k.cmp(&v.key) {
            Ordering::Less => i += 1,
            Ordering::Greater => j += 1,
            Ordering::Equal => {
                step(g, stop)?;
                if v.binding == binding && v.yes {
                    yes = yes.checked_add(1).ok_or_else(invalid)?;
                }
                i += 1;
                j += 1;
            }
        }
    }
    Ok(yes)
}
pub fn joint_count(
    binding: Binding,
    old: &[NodeKey],
    new: &[NodeKey],
    votes: &[Vote],
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<Counts> {
    let old_count = validate(old, g, stop)?;
    let new_count = validate(new, g, stop)?;
    if old_count == 0 || new_count == 0 {
        return Err(invalid());
    }
    let mut prior: Option<NodeKey> = None;
    step(g, stop)?;
    for v in votes {
        step(g, stop)?;
        if let Some(p) = prior {
            step(g, stop)?;
            if p >= v.key || p.id == v.key.id {
                return Err(invalid());
            }
        }
        prior = Some(v.key);
    }
    let old_yes = count(binding, old, votes, g, stop)?;
    let new_yes = count(binding, new, votes, g, stop)?;
    step(g, stop)?;
    Ok(Counts {
        old_yes,
        old_count,
        new_yes,
        new_count,
        both: old_yes > old_count / 2 && new_yes > new_count / 2,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn exact_joint_counts_and_stale() {
        let q = Quantities::ZERO.with(Dimension::WorkUnits, 10000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let b = Binding {
            group: [1; 16],
            epoch: 8,
            term: 1,
        };
        let k = |n| NodeKey {
            id: [n; 16],
            incarnation: 1,
        };
        let vote = |n| Vote {
            binding: b,
            key: k(n),
            yes: true,
        };
        let old = [k(1), k(2), k(3)];
        let new = [k(3), k(4), k(5)];
        let result = joint_count(b, &old, &new, &[vote(1), vote(2), vote(4)], &mut g, &s).unwrap();
        assert_eq!((result.old_yes, result.new_yes, result.both), (2, 1, false));
        let result = joint_count(b, &old, &new, &[vote(1), vote(3), vote(4)], &mut g, &s).unwrap();
        assert_eq!((result.old_yes, result.new_yes, result.both), (2, 2, true));
        let stale = Vote {
            key: NodeKey {
                incarnation: 0,
                ..k(3)
            },
            ..vote(3)
        };
        let result = joint_count(b, &old, &new, &[vote(1), stale, vote(4)], &mut g, &s).unwrap();
        assert_eq!((result.old_yes, result.new_yes, result.both), (1, 1, false));
        assert!(joint_count(b, &old, &new, &[vote(1), vote(1)], &mut g, &s).is_err());
        assert!(joint_count(
            b,
            &[
                k(1),
                NodeKey {
                    incarnation: 2,
                    ..k(1)
                }
            ],
            &new,
            &[],
            &mut g,
            &s
        )
        .is_err());
        let a = crate::Topology {
            group: b.group,
            epoch: 8,
            complete: true,
            nodes: &old,
        };
        let t = crate::Topology { epoch: 9, ..a };
        assert_eq!(
            crate::compare_topology(a, t, &mut g, &s).unwrap(),
            crate::TopologyComparison::NotComparable
        );
        let a = crate::Peer {
            binding: b,
            key: k(1),
            endpoint: [7; 16],
            observer: false,
        };
        let t = crate::Peer { key: k(2), ..a };
        assert_eq!(
            crate::compare_peer(a, t, &mut g, &s).unwrap(),
            crate::PeerComparison::Replacement
        );
        let short = ResourceLedger::new(Quantities::ZERO.with(Dimension::WorkUnits, 3));
        let mut short = short
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 3),
            ))
            .unwrap();
        assert!(joint_count(b, &old, &new, &[vote(1), vote(3), vote(4)], &mut short, &s).is_err());
        short.release_checked().unwrap();
        g.release_checked().unwrap();
    }
}

#[cfg(test)]
#[path = "../../../tests/integration/frontier_and_membership.rs"]
mod frontier_and_membership;
