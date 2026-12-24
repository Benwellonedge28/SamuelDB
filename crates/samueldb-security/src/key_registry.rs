//! Key metadata only: coupled rotation/retirement proposals, no crypto/keys.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyRef {
    pub store: u128,
    pub scope: u128,
    pub domain: u128,
    pub provider: u128,
    pub immutable_key_id: u128,
    pub version: u64,
}
impl KeyRef {
    pub(crate) fn valid(self) -> bool {
        self.store != 0
            && self.scope != 0
            && self.domain != 0
            && self.provider != 0
            && self.immutable_key_id != 0
            && self.version != 0
    }
    fn same_domain(self, other: Self) -> bool {
        self.store == other.store && self.scope == other.scope && self.domain == other.domain
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyState {
    Pending,
    ActiveWrite,
    ReadOnly,
    Retired,
    Destroyed,
    DestroyPending,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyRecord {
    pub key: KeyRef,
    pub state: KeyState,
    pub authority_generation: u64,
    pub write_epoch: u64,
    pub quarantine: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyPlanError {
    Stale,
    Denied,
    Unresolved,
    DependenciesOpen,
    Exhausted,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)] // Exact fixed owner observations; no allocation/indirection.
pub enum RotationFacts {
    Unknown,
    Observed {
        predecessor: KeyRecord,
        successor: KeyRecord,
        qualified: bool,
        approved: bool,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActivatePlan {
    expected: [KeyRecord; 2],
    proposed: [KeyRecord; 2],
}
impl ActivatePlan {
    pub fn expected(&self) -> [KeyRecord; 2] {
        self.expected
    }
    pub fn proposed(&self) -> [KeyRecord; 2] {
        self.proposed
    }
}
pub fn activate_plan(
    predecessor: KeyRecord,
    successor: KeyRecord,
    generation: u64,
    epoch: u64,
    facts: RotationFacts,
) -> Result<ActivatePlan, KeyPlanError> {
    if !predecessor.key.valid()
        || !successor.key.valid()
        || !predecessor.key.same_domain(successor.key)
        || (predecessor.key.immutable_key_id, predecessor.key.version)
            == (successor.key.immutable_key_id, successor.key.version)
        || predecessor.authority_generation != generation
        || successor.authority_generation != generation
        || predecessor.write_epoch != epoch
        || successor.write_epoch != epoch
    {
        return Err(KeyPlanError::Stale);
    }
    if predecessor.quarantine
        || successor.quarantine
        || predecessor.state != KeyState::ActiveWrite
        || successor.state != KeyState::Pending
    {
        return Err(KeyPlanError::Denied);
    }
    match facts {
        RotationFacts::Unknown => return Err(KeyPlanError::Unresolved),
        RotationFacts::Observed {
            predecessor: a,
            successor: b,
            qualified: true,
            approved: true,
        } if a == predecessor && b == successor => {}
        _ => return Err(KeyPlanError::Denied),
    }
    let generation = generation.checked_add(1).ok_or(KeyPlanError::Exhausted)?;
    let epoch = epoch.checked_add(1).ok_or(KeyPlanError::Exhausted)?;
    Ok(ActivatePlan {
        expected: [predecessor, successor],
        proposed: [
            KeyRecord {
                state: KeyState::ReadOnly,
                authority_generation: generation,
                write_epoch: epoch,
                ..predecessor
            },
            KeyRecord {
                state: KeyState::ActiveWrite,
                authority_generation: generation,
                write_epoch: epoch,
                ..successor
            },
        ],
    })
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DependencyProof {
    CompleteZero,
    Present,
    Unknown,
}
/// Exact order: live objects, snapshots, checkpoint stages, restores,
/// archives, process leases, holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DependencyClosure {
    pub key: KeyRef,
    pub generation: u64,
    pub classes: [DependencyProof; 7],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetirePlan {
    expected: KeyRecord,
    proposed: KeyRecord,
}
impl RetirePlan {
    pub fn expected(&self) -> KeyRecord {
        self.expected
    }
    pub fn proposed(&self) -> KeyRecord {
        self.proposed
    }
}
pub fn retire_plan(
    record: KeyRecord,
    generation: u64,
    closure: DependencyClosure,
) -> Result<RetirePlan, KeyPlanError> {
    if !record.key.valid()
        || record.authority_generation != generation
        || closure.key != record.key
        || closure.generation != generation
    {
        return Err(KeyPlanError::Stale);
    }
    if record.quarantine || record.state != KeyState::ReadOnly {
        return Err(KeyPlanError::Denied);
    }
    if closure.classes.contains(&DependencyProof::Present) {
        return Err(KeyPlanError::DependenciesOpen);
    }
    if closure.classes.contains(&DependencyProof::Unknown) {
        return Err(KeyPlanError::Unresolved);
    }
    let generation = generation.checked_add(1).ok_or(KeyPlanError::Exhausted)?;
    Ok(RetirePlan {
        expected: record,
        proposed: KeyRecord {
            state: KeyState::Retired,
            authority_generation: generation,
            ..record
        },
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coupled_rotation_and_all_seven_retention_proofs() {
        let k = KeyRef {
            store: 1,
            scope: 2,
            domain: 3,
            provider: 4,
            immutable_key_id: 5,
            version: 1,
        };
        let a = KeyRecord {
            key: k,
            state: KeyState::ActiveWrite,
            authority_generation: 7,
            write_epoch: 4,
            quarantine: false,
        };
        let b = KeyRecord {
            key: KeyRef {
                immutable_key_id: 6,
                ..k
            },
            state: KeyState::Pending,
            ..a
        };
        let facts = RotationFacts::Observed {
            predecessor: a,
            successor: b,
            qualified: true,
            approved: true,
        };
        let out = activate_plan(a, b, 7, 4, facts).unwrap().proposed();
        assert_eq!(
            (
                out[0].state,
                out[1].state,
                out[0].authority_generation,
                out[1].write_epoch
            ),
            (KeyState::ReadOnly, KeyState::ActiveWrite, 8, 5)
        );
        assert_eq!(
            activate_plan(a, KeyRecord { key: k, ..b }, 7, 4, facts),
            Err(KeyPlanError::Stale)
        );
        for i in 0..7 {
            let mut classes = [DependencyProof::CompleteZero; 7];
            classes[i] = DependencyProof::Unknown;
            let proof = DependencyClosure {
                key: k,
                generation: 8,
                classes,
            };
            assert_eq!(retire_plan(out[0], 8, proof), Err(KeyPlanError::Unresolved));
            classes[i] = DependencyProof::Present;
            assert_eq!(
                retire_plan(out[0], 8, DependencyClosure { classes, ..proof }),
                Err(KeyPlanError::DependenciesOpen)
            );
        }
        let proof = DependencyClosure {
            key: k,
            generation: 8,
            classes: [DependencyProof::CompleteZero; 7],
        };
        assert_eq!(
            retire_plan(out[0], 8, proof).unwrap().proposed().state,
            KeyState::Retired
        );
    }
}
