//! Exact synthetic retention decision. No physical deletion, refund, erasure,
//! visibility publication, or provider/transaction authority.
use crate::{check_plan_cancel, plan_error, plan_step};
use samueldb_error::{ErrorCode, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordIdentity {
    pub key: u64,
    pub version: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordEffect {
    Put(u64),
    Tombstone,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureRecord {
    pub identity: RecordIdentity,
    pub effect: RecordEffect,
}
/// Synthetic exact retention evidence. Independent observations must agree;
/// real protection evidence remains the responsibility of its actual owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetentionObservation {
    pub scope: [u8; 16],
    pub generation: u64,
    pub floor: u64,
    pub reader_floor: Option<u64>,
    pub history_floor: Option<u64>,
    pub backup_floor: Option<u64>,
    pub complete_records: bool,
    pub complete_readers_history_backup: bool,
    pub overlap_known: bool,
}
/// Synthetic disposition only; neither actual deletion nor unchecked mutation.
/// ```compile_fail
/// use samueldb_mvcc::VacuumPlan;
/// fn invalid(plan: VacuumPlan<'_>) { plan.remove(); }
/// ```
/// ```compile_fail
/// use samueldb_mvcc::VacuumPlan;
/// fn invalid(plan: &VacuumPlan<'_>) { let _ = &plan.observation; }
/// ```
pub struct VacuumPlan<'a> {
    observation: RetentionObservation,
    original: ChargedBuffer<'a, Vec<FixtureRecord>>,
    kept: ChargedBuffer<'a, Vec<RecordIdentity>>,
    eligible_only: ChargedBuffer<'a, Vec<RecordIdentity>>,
}
impl VacuumPlan<'_> {
    pub fn kept(&self) -> &[RecordIdentity] {
        self.kept.as_slice()
    }
    pub fn eligible_only(&self) -> &[RecordIdentity] {
        self.eligible_only.as_slice()
    }
    /// Retention metadata only; this does not compare the original record
    /// inventory and MUST NOT be used as inventory revalidation or removal authority.
    pub fn revalidate(
        &self,
        current: RetentionObservation,
        independent: RetentionObservation,
    ) -> Result<()> {
        qualify(current, independent)?;
        if self.observation != current {
            return Err(plan_error(ErrorCode::Serialization));
        }
        Ok(())
    }
    /// Revalidate the exact complete independently observed roster, including
    /// original values and tombstones, not merely its generation/count or
    /// the identities of proposed omissions. No physical removal authority.
    pub fn revalidate_inventory(
        &self,
        current: RetentionObservation,
        independent: RetentionObservation,
        records: &[FixtureRecord],
        independent_records: &[FixtureRecord],
        grant: &mut RequestGrant<'_>,
        cancelled: &AtomicBool,
    ) -> Result<()> {
        plan_step(grant, cancelled)?;
        self.revalidate(current, independent)?;
        let original = self.original.as_slice();
        if original.len() != records.len() || original.len() != independent_records.len() {
            return Err(plan_error(ErrorCode::Serialization));
        }
        for ((expected, observed), separately_observed) in
            original.iter().zip(records).zip(independent_records)
        {
            plan_step(grant, cancelled)?;
            if expected != observed || expected != separately_observed {
                return Err(plan_error(ErrorCode::Serialization));
            }
        }
        check_plan_cancel(cancelled)
    }
    pub fn release_checked(self) -> Result<()> {
        let first = self.kept.release_checked();
        let second = self.eligible_only.release_checked();
        let third = self.original.release_checked();
        first.and(second).and(third)
    }
}
fn qualify(observation: RetentionObservation, independent: RetentionObservation) -> Result<()> {
    if observation.scope == [0; 16] || observation != independent {
        return Err(plan_error(ErrorCode::Denied));
    }
    if !(observation.complete_records
        && observation.complete_readers_history_backup
        && observation.overlap_known)
    {
        return Err(plan_error(ErrorCode::Unavailable));
    }
    let independently_minimal = [
        observation.reader_floor,
        observation.history_floor,
        observation.backup_floor,
    ]
    .into_iter()
    .flatten()
    .min()
    .unwrap_or(0);
    if observation.floor != independently_minimal {
        return Err(plan_error(ErrorCode::InvalidValue));
    }
    Ok(())
}
/// One bounded linear visit per pass; single key scratch state.
fn classify(
    records: &[FixtureRecord],
    floor: u64,
    grant: &mut RequestGrant<'_>,
    cancelled: &AtomicBool,
    mut visit: impl FnMut(FixtureRecord, bool) -> Result<()>,
) -> Result<()> {
    let mut previous: Option<RecordIdentity> = None;
    let mut predecessor = false;
    for record in records {
        plan_step(grant, cancelled)?;
        let id = record.identity;
        if id.version == 0
            || previous.is_some_and(|prior| {
                id.key < prior.key || (id.key == prior.key && id.version >= prior.version)
            })
        {
            return Err(plan_error(ErrorCode::InvalidValue));
        }
        if previous.is_none_or(|prior| prior.key != id.key) {
            predecessor = false;
        }
        let keep = if id.version >= floor {
            true
        } else if !predecessor {
            predecessor = true;
            true
        } else {
            false
        };
        visit(*record, keep)?;
        previous = Some(id);
    }
    Ok(())
}
pub fn plan_vacuum<'a>(
    records: &[FixtureRecord],
    observation: RetentionObservation,
    independent: RetentionObservation,
    grant: &mut RequestGrant<'a>,
    cancelled: &AtomicBool,
) -> Result<VacuumPlan<'a>> {
    plan_step(grant, cancelled)?;
    qualify(observation, independent)?;
    let (mut keep_count, mut omit_count) = (0_u64, 0_u64);
    classify(records, observation.floor, grant, cancelled, |_, keep| {
        let count = if keep {
            &mut keep_count
        } else {
            &mut omit_count
        };
        *count = count
            .checked_add(1)
            .ok_or_else(|| plan_error(ErrorCode::ResourceExhausted))?;
        Ok(())
    })?;
    let total_count = keep_count
        .checked_add(omit_count)
        .ok_or_else(|| plan_error(ErrorCode::ResourceExhausted))?;
    let mut kept = grant.try_retained_vector(keep_count)?;
    let mut eligible_only = grant.try_retained_vector(omit_count)?;
    let mut original = grant.try_retained_vector(total_count)?;
    classify(
        records,
        observation.floor,
        grant,
        cancelled,
        |record, keep| {
            original
                .try_push_owned(record)
                .map_err(|_| plan_error(ErrorCode::ResourceExhausted))?;
            let dst = if keep { &mut kept } else { &mut eligible_only };
            dst.try_push_owned(record.identity)
                .map_err(|_| plan_error(ErrorCode::ResourceExhausted))
        },
    )?;
    check_plan_cancel(cancelled)?;
    Ok(VacuumPlan {
        observation,
        original,
        kept,
        eligible_only,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn budget(work: u64, memory: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::WorkUnits, work)
            .with(Dimension::MemoryBytes, memory)
            .with(Dimension::RetainedBytes, memory)
    }
    const fn record(key: u64, version: u64, effect: RecordEffect) -> FixtureRecord {
        FixtureRecord {
            identity: RecordIdentity { key, version },
            effect,
        }
    }
    const R: [FixtureRecord; 6] = [
        record(1, 10, RecordEffect::Put(55)),
        record(1, 8, RecordEffect::Tombstone),
        record(1, 4, RecordEffect::Put(9)),
        record(1, 2, RecordEffect::Put(3)),
        record(2, 4, RecordEffect::Tombstone),
        record(2, 1, RecordEffect::Put(1)),
    ];
    fn obs(floor: u64) -> RetentionObservation {
        RetentionObservation {
            scope: [1; 16],
            generation: 6,
            floor,
            reader_floor: Some(floor),
            history_floor: None,
            backup_floor: None,
            complete_records: true,
            complete_readers_history_backup: true,
            overlap_known: true,
        }
    }
    fn visible(records: impl Iterator<Item = FixtureRecord>, key: u64, h: u64) -> Option<u64> {
        records
            .filter(|r| r.identity.key == key && r.identity.version <= h)
            .max_by_key(|r| r.identity.version)
            .and_then(|r| match r.effect {
                RecordEffect::Put(v) => Some(v),
                RecordEffect::Tombstone => None,
            })
    }
    #[test]
    fn mv03_preserves_independent_visibility_all_horizons() {
        let q = budget(1000, 4096);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        for floor in 0..=12 {
            let o = obs(floor);
            let p = plan_vacuum(&R, o, o, &mut grant, &c).unwrap();
            if floor == 5 {
                assert_eq!(
                    p.kept(),
                    &[R[0].identity, R[1].identity, R[2].identity, R[4].identity]
                );
                assert_eq!(p.eligible_only(), &[R[3].identity, R[5].identity]);
            }
            if floor == 0 {
                assert!(p.eligible_only().is_empty());
            }
            for k in 1..=2 {
                for h in floor..=13 {
                    assert_eq!(
                        visible(R.into_iter(), k, h),
                        visible(
                            R.into_iter().filter(|r| p.kept().contains(&r.identity)),
                            k,
                            h
                        )
                    );
                }
            }
            assert!(p.revalidate(o, o).is_ok());
            let newer = RetentionObservation { generation: 7, ..o };
            assert_eq!(
                p.revalidate(newer, newer).err().unwrap().code(),
                ErrorCode::Serialization
            );
            p.release_checked().unwrap();
        }
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn mv03_unknown_overlap_and_bad_order_and_refusal() {
        let q = budget(100, 2048);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let o = obs(5);
        let understated_protection = RetentionObservation {
            backup_floor: Some(3),
            ..o
        };
        assert_eq!(
            plan_vacuum(
                &R,
                understated_protection,
                understated_protection,
                &mut grant,
                &c
            )
            .err()
            .unwrap()
            .code(),
            ErrorCode::InvalidValue
        );
        let unknown = RetentionObservation {
            overlap_known: false,
            ..o
        };
        assert_eq!(
            plan_vacuum(&R, unknown, unknown, &mut grant, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Unavailable
        );
        assert_eq!(
            plan_vacuum(&R, o, unknown, &mut grant, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Denied
        );
        for bad in [
            [R[0], R[0]],
            [R[1], R[0]],
            [record(1, 0, RecordEffect::Tombstone), R[1]],
            [R[4], R[0]],
        ] {
            assert_eq!(
                plan_vacuum(&bad, o, o, &mut grant, &c)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::InvalidValue
            );
        }
        assert!(plan_vacuum(&[], o, o, &mut grant, &c)
            .unwrap()
            .kept()
            .is_empty());
        c.store(true, std::sync::atomic::Ordering::Release);
        assert_eq!(
            plan_vacuum(&R, o, o, &mut grant, &c).err().unwrap().code(),
            ErrorCode::Cancelled
        );
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mv03_exact_revalidation_rejects_same_generation_changed_roster() {
        let q = budget(1000, 4096);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let o = obs(5);
        let p = plan_vacuum(&R, o, o, &mut grant, &c).unwrap();
        p.revalidate_inventory(o, o, &R, &R, &mut grant, &c)
            .unwrap();
        let altered = |i: usize, effect: RecordEffect| {
            let mut r = R;
            r[i].effect = effect;
            r
        };
        let omitted_value_changed = altered(3, RecordEffect::Put(7));
        let kept_value_changed = altered(0, RecordEffect::Put(0));
        let predecessor_changed = altered(2, RecordEffect::Tombstone);
        let tombstone_changed = altered(1, RecordEffect::Put(55));
        let mut different_identity = R;
        different_identity[3].identity.version = 1;
        let mut reordered = R;
        reordered.swap(0, 1);
        for changed in [
            omitted_value_changed,
            kept_value_changed,
            predecessor_changed,
            tombstone_changed,
            different_identity,
            reordered,
        ] {
            assert!(p.revalidate(o, o).is_ok()); // metadata alone proves nothing about inventory
            for (actual, independent) in [(&R, &changed), (&changed, &R), (&changed, &changed)] {
                assert_eq!(
                    p.revalidate_inventory(o, o, actual, independent, &mut grant, &c)
                        .unwrap_err()
                        .code(),
                    ErrorCode::Serialization
                );
            }
        }
        assert_eq!(
            p.revalidate_inventory(o, o, &R[0..5], &R[0..5], &mut grant, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Serialization
        );
        let changed_pin = RetentionObservation { generation: 7, ..o };
        assert_eq!(
            p.revalidate_inventory(changed_pin, changed_pin, &R, &R, &mut grant, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Serialization
        );
        c.store(true, std::sync::atomic::Ordering::Release);
        assert_eq!(
            p.revalidate_inventory(o, o, &R, &R, &mut grant, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Cancelled
        );
        p.release_checked().unwrap();
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mv03_exact_revalidation_work_refusal_preserves_plan_and_charges() {
        let q = budget(15, 4096);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let o = obs(5);
        let p = plan_vacuum(&R, o, o, &mut grant, &c).unwrap();
        let held = owner.snapshot().unwrap().held();
        assert_eq!(
            p.revalidate_inventory(o, o, &R, &R, &mut grant, &c)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
        // Work allowance was consumed, but the original retained plan stays
        // accounted and unchanged until its owner explicitly settles it.
        assert_eq!(p.eligible_only(), &[R[3].identity, R[5].identity]);
        let now = owner.snapshot().unwrap().held();
        assert_eq!(
            held.get(Dimension::RetainedBytes),
            now.get(Dimension::RetainedBytes)
        );
        p.release_checked().unwrap();
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mv03_exact_roster_many_keys_preserves_sparse_horizons() {
        let q = budget(100_000, 1_000_000);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let mut original = Vec::new();
        for key in 1..=2048 {
            original.extend([
                record(key, 100, RecordEffect::Put(key)),
                record(key, 70, RecordEffect::Tombstone),
                record(key, 25, RecordEffect::Put(key + 20)),
                record(key, 2, RecordEffect::Put(0)),
            ]);
        }
        let independently_read = original.clone();
        let o = obs(50);
        let p = plan_vacuum(&original, o, o, &mut grant, &c).unwrap();
        assert_eq!(p.kept().len(), 6144);
        assert_eq!(p.eligible_only().len(), 2048);
        for (key_index, group) in original.chunks_exact(4).enumerate() {
            let kept = &p.kept()[key_index * 3..key_index * 3 + 3];
            let key = group[0].identity.key;
            for horizon in [50, 69, 70, 99, 100, u64::MAX] {
                assert_eq!(
                    visible(group.iter().copied(), key, horizon),
                    visible(
                        group.iter().copied().filter(|r| kept.contains(&r.identity)),
                        key,
                        horizon
                    )
                );
            }
            assert_eq!(p.eligible_only()[key_index], group[3].identity);
        }
        p.revalidate_inventory(o, o, &original, &independently_read, &mut grant, &c)
            .unwrap();
        p.release_checked().unwrap();
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mv03_budget_refusal_settles_partial_plan() {
        for (work, memory) in [(12, 2048), (100, 64), (100, 128)] {
            let q = budget(work, memory);
            let owner = ResourceLedger::new(q);
            let mut grant = owner.admit(Estimate::known(q)).unwrap();
            let o = obs(5);
            assert_eq!(
                plan_vacuum(&R, o, o, &mut grant, &AtomicBool::new(false))
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::ResourceExhausted
            );
            grant.release_checked().unwrap();
            assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }
}
