//! Deterministic complete eligible count, distinct domain first-fit candidate only.
use crate::{classify_health, invalid, step, Descriptor, Health, Role};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    pub group: [u8; 16],
    pub object: [u8; 16],
    pub generation: u64,
    pub epoch: u64,
    pub region: [u8; 16],
    pub required_domain: Option<[u8; 16]>,
    pub class: [u8; 32],
    pub key_domain: [u8; 32],
    pub required_role: Option<Role>,
    pub replicas: u64,
    pub distinct_domains: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    Infeasible {
        eligible: u64,
    },
    Candidate {
        eligible: u64,
        ordinal: u64,
        id: [u8; 16],
        incarnation: u64,
    },
}
fn eligible(
    p: Policy,
    n: Descriptor,
    now: u64,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<bool> {
    step(g, stop)?;
    let health = classify_health(n.identity.incarnation, p.epoch, now, n.health, g, stop)?;
    // Charge each independent fixed-field comparison, even on excluded rows.
    for _ in 0..13 {
        step(g, stop)?;
    }
    Ok(n.identity.authenticated_fixture
        && n.group == p.group
        && n.object == p.object
        && n.policy_generation == p.generation
        && n.identity.epoch == p.epoch
        && n.region == p.region
        && p.required_domain.is_none_or(|d| d == n.domain)
        && n.class == p.class
        && n.key_domain == p.key_domain
        && p.required_role.is_none_or(|r| r == n.role)
        && n.capable
        && n.authorized
        && health == Health::Healthy)
}
pub fn propose(
    p: Policy,
    nodes: &[Descriptor],
    now: u64,
    ordinal: u64,
    g: &mut RequestGrant<'_>,
    stop: &AtomicBool,
) -> Result<Placement> {
    step(g, stop)?;
    if p.replicas == 0 || ordinal >= p.replicas {
        return Err(invalid());
    }
    let mut previous = None;
    for n in nodes {
        step(g, stop)?;
        if previous.is_some_and(|x| x >= n.identity.id) {
            return Err(invalid());
        }
        previous = Some(n.identity.id);
    }
    let mut count = 0u64;
    let mut selected = None;
    for (i, &node) in nodes.iter().enumerate() {
        step(g, stop)?;
        if !eligible(p, node, now, g, stop)? {
            continue;
        }
        let mut seen = false;
        if p.distinct_domains {
            for &prior in &nodes[..i] {
                step(g, stop)?;
                if prior.domain == node.domain && eligible(p, prior, now, g, stop)? {
                    seen = true;
                    break;
                }
            }
        }
        if seen {
            continue;
        }
        if count == ordinal {
            selected = Some(node.identity);
        }
        count = count.checked_add(1).ok_or_else(invalid)?;
    }
    step(g, stop)?;
    if count < p.replicas {
        Ok(Placement::Infeasible { eligible: count })
    } else {
        let s = selected.ok_or_else(invalid)?;
        Ok(Placement::Candidate {
            eligible: count,
            ordinal,
            id: s.id,
            incarnation: s.incarnation,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HealthFact, Identity};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn complete_distinct_placement_and_advisory_only() {
        let q = Quantities::ZERO.with(Dimension::WorkUnits, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let stop = AtomicBool::new(false);
        let p = Policy {
            group: [1; 16],
            object: [2; 16],
            generation: 1,
            epoch: 8,
            region: [3; 16],
            required_domain: None,
            class: [4; 32],
            key_domain: [5; 32],
            required_role: None,
            replicas: 2,
            distinct_domains: true,
        };
        let node = |id, domain, region| Descriptor {
            identity: Identity {
                id: [id; 16],
                incarnation: 1,
                endpoint: [id; 16],
                epoch: 8,
                authenticated_fixture: true,
            },
            group: p.group,
            object: p.object,
            policy_generation: 1,
            region: [region; 16],
            domain: [domain; 16],
            class: p.class,
            key_domain: p.key_domain,
            role: Role::Voter,
            capable: true,
            authorized: true,
            health: HealthFact {
                incarnation: 1,
                epoch: 8,
                observed: 1,
                expiry: 5,
                state: Health::Healthy,
            },
        };
        let mut nodes = [node(1, 1, 3), node(2, 1, 3), node(3, 2, 3), node(4, 3, 9)];
        assert_eq!(
            propose(p, &nodes, 2, 0, &mut g, &stop).unwrap(),
            Placement::Candidate {
                eligible: 2,
                ordinal: 0,
                id: [1; 16],
                incarnation: 1
            }
        );
        assert_eq!(
            propose(p, &nodes, 2, 1, &mut g, &stop).unwrap(),
            Placement::Candidate {
                eligible: 2,
                ordinal: 1,
                id: [3; 16],
                incarnation: 1
            }
        );
        nodes[2].health.expiry = 2;
        assert_eq!(
            propose(p, &nodes, 2, 1, &mut g, &stop).unwrap(),
            Placement::Infeasible { eligible: 1 }
        );
        let original = nodes[0].identity;
        let changed = Identity {
            incarnation: 2,
            ..original
        };
        assert_eq!(
            crate::compare_discovery(original, changed, &mut g, &stop).unwrap(),
            crate::Discovery::Replacement
        );
        assert_eq!(
            classify_health(2, 8, 2, nodes[0].health, &mut g, &stop).unwrap(),
            Health::Unknown
        );
        nodes[1].identity.id = nodes[0].identity.id;
        assert!(propose(p, &nodes, 2, 0, &mut g, &stop).is_err());
        let short = ResourceLedger::new(Quantities::ZERO.with(Dimension::WorkUnits, 8));
        let mut short = short
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 8),
            ))
            .unwrap();
        let valid = [node(1, 1, 3), node(2, 1, 3), node(3, 2, 3)];
        assert!(propose(p, &valid, 2, 0, &mut short, &stop).is_err());
        short.release_checked().unwrap();
        g.release_checked().unwrap();
    }
}
