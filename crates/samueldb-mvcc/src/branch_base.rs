//! Pure synthetic branch-base fixture. A fixture observation cannot authorize
//! any actual pin, branch, writer, provider action or tenant change.
use crate::{check_plan_cancel, plan_error, plan_step};
use samueldb_error::{ErrorCode, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParentCut {
    pub scope: [u8; 16],
    pub parent: [u8; 16],
    pub generation: u64,
    pub cut: u64,
    pub catalog_epoch: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaseRow {
    pub stable_id: u64,
    pub value: Option<i128>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseMode {
    Retained,
    Copy,
}
#[derive(Clone, Copy)]
pub struct BaseRequest {
    pub parent: ParentCut,
    pub branch: [u8; 16],
    pub mode: BaseMode,
}
/// Independent synthetic fixture evidence; not a provider proof.
pub struct BaseObservation<'a> {
    pub parent: ParentCut,
    pub branch: [u8; 16],
    pub complete_retained_immutable: bool,
    pub authorized_isolation: bool,
    pub rows: &'a [BaseRow],
}
/// Original immutable backing and its independently supplied observation.
pub struct BaseFixture<'a> {
    pub parent: ParentCut,
    pub rows: &'a [BaseRow],
    pub observation: &'a BaseObservation<'a>,
}
enum Backing<'f, 'a> {
    Retained(&'f BaseFixture<'f>),
    Copied(ChargedBuffer<'a, Vec<BaseRow>>),
}
/// Neither case owns an actual pin. The retained case borrows the original
/// fixture/proof; the copied case owns separate charged backing.
///
/// No writer seam:
/// ```compile_fail
/// use samueldb_mvcc::BasePlan;
/// fn invalid(plan: BasePlan<'_, '_>) { plan.open_writer(); }
/// ```
/// No caller-minted checked plan:
/// ```compile_fail
/// use samueldb_mvcc::BasePlan;
/// fn invalid(plan: &BasePlan<'_, '_>) { let _ = &plan.backing; }
/// ```
pub struct BasePlan<'f, 'a> {
    parent: ParentCut,
    branch: [u8; 16],
    backing: Backing<'f, 'a>,
}
/// Detached fixture copy has no original borrower lifetime.
pub struct CopiedBase<'a> {
    parent: ParentCut,
    branch: [u8; 16],
    rows: ChargedBuffer<'a, Vec<BaseRow>>,
}
impl<'a> CopiedBase<'a> {
    pub fn parent(&self) -> ParentCut {
        self.parent
    }
    pub fn branch(&self) -> [u8; 16] {
        self.branch
    }
    pub fn rows(&self) -> &[BaseRow] {
        self.rows.as_slice()
    }
    /// Compare two independently supplied complete logical observations of
    /// this detached original copy after the parent borrow is gone. Exact
    /// copied parent and branch identities remain immutable; no replacement
    /// parent or copied roster can qualify. Nonempty observations cannot
    /// alias one another or the plan itself. This is not physical proof.
    pub fn verify_detached_inventory(
        &self,
        first: &BaseObservation<'_>,
        independent: &BaseObservation<'_>,
        grant: &mut RequestGrant<'a>,
        cancelled: &AtomicBool,
    ) -> Result<()> {
        if !self.rows.same_ledger(grant) {
            return Err(plan_error(ErrorCode::Denied));
        }
        plan_step(grant, cancelled)?;
        let rows = self.rows.as_slice();
        if core::ptr::eq(first, independent)
            || (!rows.is_empty()
                && (core::ptr::eq(first.rows, independent.rows)
                    || core::ptr::eq(rows, first.rows)
                    || core::ptr::eq(rows, independent.rows)))
        {
            return Err(plan_error(ErrorCode::Denied));
        }
        qualify_observation(self.parent, self.branch, first)?;
        qualify_observation(self.parent, self.branch, independent)?;
        compare_rows(rows, first.rows, grant, cancelled)?;
        compare_rows(rows, independent.rows, grant, cancelled)?;
        check_plan_cancel(cancelled)
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows.release_checked()
    }
}
impl<'f, 'a> BasePlan<'f, 'a> {
    /// A successful copy can leave its original fixture lifetime; a retained
    /// plan cannot convert into copied ownership without the copy algorithm.
    pub fn into_copied(self) -> Result<CopiedBase<'a>> {
        match self.backing {
            Backing::Retained(_) => Err(plan_error(ErrorCode::Unsupported)),
            Backing::Copied(rows) => Ok(CopiedBase {
                parent: self.parent,
                branch: self.branch,
                rows,
            }),
        }
    }
    pub fn parent(&self) -> ParentCut {
        self.parent
    }
    pub fn branch(&self) -> [u8; 16] {
        self.branch
    }
    pub fn mode(&self) -> BaseMode {
        match self.backing {
            Backing::Retained(_) => BaseMode::Retained,
            Backing::Copied(_) => BaseMode::Copy,
        }
    }
    pub fn rows(&self) -> &[BaseRow] {
        match &self.backing {
            Backing::Retained(fixture) => fixture.rows,
            Backing::Copied(rows) => rows.as_slice(),
        }
    }
    /// Revalidate only the exact original retained fixture borrow and a
    /// separate current observation at the original parent cut. Equal
    /// labels/rows on a separately constructed fixture cannot substitute.
    /// This does not renew or own the actual provider pin or grant access.
    pub fn revalidate_retained(
        &self,
        current: &BaseFixture<'_>,
        independent: &BaseObservation<'_>,
        grant: &mut RequestGrant<'a>,
        cancelled: &AtomicBool,
    ) -> Result<()> {
        let Backing::Retained(original) = &self.backing else {
            return Err(plan_error(ErrorCode::Unsupported));
        };
        plan_step(grant, cancelled)?;
        if !core::ptr::eq(*original, current)
            || core::ptr::eq(original.observation, independent)
            || current.parent != self.parent
        {
            return Err(plan_error(ErrorCode::Denied));
        }
        qualify_observation(self.parent, self.branch, original.observation)?;
        qualify_observation(self.parent, self.branch, independent)?;
        compare_rows(original.rows, independent.rows, grant, cancelled)?;
        check_plan_cancel(cancelled)
    }
    pub fn release_checked(self) -> Result<()> {
        match self.backing {
            Backing::Retained(_) => Ok(()),
            Backing::Copied(rows) => rows.release_checked(),
        }
    }
}

fn qualify_observation(
    parent: ParentCut,
    branch: [u8; 16],
    observation: &BaseObservation<'_>,
) -> Result<()> {
    if parent != observation.parent
        || branch != observation.branch
        || !observation.authorized_isolation
    {
        return Err(plan_error(ErrorCode::Denied));
    }
    if !observation.complete_retained_immutable {
        return Err(plan_error(ErrorCode::Unavailable));
    }
    Ok(())
}

fn compare_rows(
    original: &[BaseRow],
    other: &[BaseRow],
    grant: &mut RequestGrant<'_>,
    cancelled: &AtomicBool,
) -> Result<()> {
    if original.len() != other.len() {
        return Err(plan_error(ErrorCode::InvalidValue));
    }
    let mut previous = None;
    for (row, independent) in original.iter().zip(other) {
        plan_step(grant, cancelled)?;
        if row != independent || previous.is_some_and(|n| n >= row.stable_id) {
            return Err(plan_error(ErrorCode::InvalidValue));
        }
        previous = Some(row.stable_id);
    }
    Ok(())
}

/// Validate exact original identity and an independently ordered inventory;
/// then either borrow that proof or prehold and independently verify a copy.
pub fn admit_branch_base<'f, 'a>(
    request: BaseRequest,
    fixture: &'f BaseFixture<'f>,
    grant: &mut RequestGrant<'a>,
    cancelled: &AtomicBool,
) -> Result<BasePlan<'f, 'a>> {
    plan_step(grant, cancelled)?;
    let obs = fixture.observation;
    if request.parent.scope == [0; 16]
        || request.parent.parent == [0; 16]
        || request.branch == [0; 16]
        || request.branch == request.parent.parent
        || request.parent != fixture.parent
    {
        return Err(plan_error(ErrorCode::Denied));
    }
    qualify_observation(request.parent, request.branch, obs)?;
    compare_rows(fixture.rows, obs.rows, grant, cancelled)?;
    let backing = match request.mode {
        BaseMode::Retained => Backing::Retained(fixture),
        BaseMode::Copy => {
            let n = u64::try_from(fixture.rows.len())
                .map_err(|_| plan_error(ErrorCode::ResourceExhausted))?;
            let mut copied = grant.try_retained_rows(n)?;
            for row in fixture.rows {
                plan_step(grant, cancelled)?;
                copied
                    .try_push_owned(*row)
                    .map_err(|_| plan_error(ErrorCode::ResourceExhausted))?;
            }
            // Separate complete comparison after copying.
            compare_rows(fixture.rows, copied.as_slice(), grant, cancelled)?;
            Backing::Copied(copied)
        }
    };
    check_plan_cancel(cancelled)?;
    Ok(BasePlan {
        parent: request.parent,
        branch: request.branch,
        backing,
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
            .with(Dimension::BufferedRows, 100)
    }
    const P: ParentCut = ParentCut {
        scope: [1; 16],
        parent: [2; 16],
        generation: 1,
        cut: 4,
        catalog_epoch: 5,
    };
    const R: [BaseRow; 2] = [
        BaseRow {
            stable_id: 1,
            value: Some(i128::MIN),
        },
        BaseRow {
            stable_id: 2,
            value: None,
        },
    ];
    fn obs(rows: &[BaseRow]) -> BaseObservation<'_> {
        BaseObservation {
            parent: P,
            branch: [3; 16],
            complete_retained_immutable: true,
            authorized_isolation: true,
            rows,
        }
    }
    fn request(mode: BaseMode) -> BaseRequest {
        BaseRequest {
            parent: P,
            branch: [3; 16],
            mode,
        }
    }
    #[test]
    fn mv02_exact_retained_and_detached_copy() {
        let q = budget(100, 1024);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let copied = {
            let original = R;
            let independent = R;
            let o = obs(&independent);
            let f = BaseFixture {
                parent: P,
                rows: &original,
                observation: &o,
            };
            let b = admit_branch_base(request(BaseMode::Retained), &f, &mut grant, &c).unwrap();
            assert_eq!(b.rows(), &R);
            assert!(core::ptr::eq(b.rows(), original.as_slice()));
            assert_eq!(b.mode(), BaseMode::Retained);
            assert_eq!(
                b.into_copied().err().unwrap().code(),
                ErrorCode::Unsupported
            );
            let b = admit_branch_base(request(BaseMode::Copy), &f, &mut grant, &c).unwrap();
            assert!(!core::ptr::eq(b.rows(), original.as_slice()));
            b.into_copied().ok().unwrap()
        };
        assert_eq!(copied.rows(), &R);
        assert_eq!(copied.parent(), P);
        assert_eq!(copied.branch(), [3; 16]);
        copied.release_checked().unwrap();
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn mv02_refuses_stale_duplicate_incomplete_and_cancel() {
        let q = budget(100, 1024);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let mut o = obs(&R);
        o.parent.catalog_epoch += 1;
        let f = BaseFixture {
            parent: P,
            rows: &R,
            observation: &o,
        };
        assert_eq!(
            admit_branch_base(request(BaseMode::Copy), &f, &mut grant, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Denied
        );
        o.parent = P;
        o.complete_retained_immutable = false;
        let f = BaseFixture {
            parent: P,
            rows: &R,
            observation: &o,
        };
        assert_eq!(
            admit_branch_base(request(BaseMode::Copy), &f, &mut grant, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Unavailable
        );
        let duplicate = [R[0], R[0]];
        let o = obs(&duplicate);
        let f = BaseFixture {
            parent: P,
            rows: &duplicate,
            observation: &o,
        };
        assert_eq!(
            admit_branch_base(request(BaseMode::Copy), &f, &mut grant, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::InvalidValue
        );
        let o = obs(&[]);
        let f = BaseFixture {
            parent: P,
            rows: &[],
            observation: &o,
        };
        assert!(
            admit_branch_base(request(BaseMode::Retained), &f, &mut grant, &c)
                .unwrap()
                .rows()
                .is_empty()
        );
        c.store(true, std::sync::atomic::Ordering::Release);
        assert_eq!(
            admit_branch_base(request(BaseMode::Copy), &f, &mut grant, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Cancelled
        );
        grant.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn mv02_retained_current_must_be_original_borrow_and_exact_cut() {
        let q = budget(200, 1024);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let source = R;
        let initial_rows = R;
        let o = obs(&initial_rows);
        let original = BaseFixture {
            parent: P,
            rows: &source,
            observation: &o,
        };
        let plan = admit_branch_base(request(BaseMode::Retained), &original, &mut g, &c).unwrap();
        let current_rows = R;
        let current = obs(&current_rows);
        plan.revalidate_retained(&original, &current, &mut g, &c)
            .unwrap();
        let substitution = BaseFixture {
            parent: P,
            rows: &source,
            observation: &o,
        };
        assert_eq!(
            plan.revalidate_retained(&substitution, &current, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        assert_eq!(
            plan.revalidate_retained(&original, &o, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        let mut changed = obs(&current_rows);
        changed.parent.generation += 1;
        changed.parent.cut += 1;
        assert_eq!(
            plan.revalidate_retained(&original, &changed, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        changed.parent = P;
        changed.branch = [4; 16];
        assert!(plan
            .revalidate_retained(&original, &changed, &mut g, &c)
            .is_err());
        changed.branch = request(BaseMode::Retained).branch;
        changed.complete_retained_immutable = false;
        assert_eq!(
            plan.revalidate_retained(&original, &changed, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Unavailable
        );
        changed.complete_retained_immutable = true;
        changed.authorized_isolation = false;
        assert_eq!(
            plan.revalidate_retained(&original, &changed, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        let replaced = [
            R[0],
            BaseRow {
                stable_id: 2,
                value: Some(0),
            },
        ];
        let replacement = obs(&replaced);
        assert_eq!(
            plan.revalidate_retained(&original, &replacement, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidValue
        );
        c.store(true, std::sync::atomic::Ordering::Release);
        assert_eq!(
            plan.revalidate_retained(&original, &current, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Cancelled
        );
        c.store(false, std::sync::atomic::Ordering::Release);
        plan.revalidate_retained(&original, &current, &mut g, &c)
            .unwrap();
        plan.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mv02_detached_copy_exact_independent_inventory_and_ledger() {
        let q = budget(200, 4096);
        let owner = ResourceLedger::new(q);
        let foreign = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let mut fg = foreign.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let rows = [
            R[0],
            R[1],
            BaseRow {
                stable_id: 3,
                value: Some(0),
            },
            BaseRow {
                stable_id: 4,
                value: Some(i128::MAX),
            },
        ];
        // Parent fixture lifetime ends before any detached verification.
        let copy = {
            let original = rows;
            let initial = rows;
            let o = obs(&initial);
            let f = BaseFixture {
                parent: P,
                rows: &original,
                observation: &o,
            };
            admit_branch_base(request(BaseMode::Copy), &f, &mut g, &c)
                .unwrap()
                .into_copied()
                .unwrap()
        };
        let first_rows = rows;
        let second_rows = rows;
        let a = obs(&first_rows);
        let b = obs(&second_rows);
        copy.verify_detached_inventory(&a, &b, &mut g, &c).unwrap();
        let aliased = obs(&first_rows);
        let self_alias = obs(copy.rows());
        for (first, second) in [(&a, &a), (&a, &aliased), (&self_alias, &b)] {
            assert_eq!(
                copy.verify_detached_inventory(first, second, &mut g, &c)
                    .unwrap_err()
                    .code(),
                ErrorCode::Denied
            );
        }
        let mut stale = obs(&second_rows);
        stale.parent.cut += 1;
        assert!(copy
            .verify_detached_inventory(&a, &stale, &mut g, &c)
            .is_err());
        stale.parent = P;
        stale.branch = [9; 16];
        assert_eq!(
            copy.verify_detached_inventory(&a, &stale, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        stale.branch = request(BaseMode::Copy).branch;
        stale.authorized_isolation = false;
        assert_eq!(
            copy.verify_detached_inventory(&a, &stale, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        stale.authorized_isolation = true;
        stale.complete_retained_immutable = false;
        assert_eq!(
            copy.verify_detached_inventory(&a, &stale, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Unavailable
        );
        let mut changed = rows;
        changed[1].value = Some(0);
        let mut changed2 = changed;
        let first = obs(&changed);
        let second = obs(&changed2);
        assert_eq!(
            copy.verify_detached_inventory(&first, &second, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidValue
        );
        changed2.swap(1, 2);
        let reordered = obs(&changed2);
        assert!(copy
            .verify_detached_inventory(&a, &reordered, &mut g, &c)
            .is_err());
        let added = [
            rows[0],
            rows[1],
            rows[2],
            rows[3],
            BaseRow {
                stable_id: 5,
                value: None,
            },
        ];
        assert!(copy
            .verify_detached_inventory(&a, &obs(&added), &mut g, &c)
            .is_err());
        let missing = obs(&second_rows[..3]);
        assert!(copy
            .verify_detached_inventory(&a, &missing, &mut g, &c)
            .is_err());
        let foreign_hold = fg.held();
        assert_eq!(
            copy.verify_detached_inventory(&a, &b, &mut fg, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Denied
        );
        assert_eq!(fg.held(), foreign_hold);
        c.store(true, std::sync::atomic::Ordering::Release);
        assert_eq!(
            copy.verify_detached_inventory(&a, &b, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::Cancelled
        );
        c.store(false, std::sync::atomic::Ordering::Release);
        copy.verify_detached_inventory(&a, &b, &mut g, &c).unwrap();
        copy.release_checked().unwrap();
        let empty = {
            let o = obs(&[]);
            let f = BaseFixture {
                parent: P,
                rows: &[],
                observation: &o,
            };
            admit_branch_base(request(BaseMode::Copy), &f, &mut g, &c)
                .unwrap()
                .into_copied()
                .unwrap()
        };
        let a = obs(&[]);
        let b = obs(&[]);
        empty.verify_detached_inventory(&a, &b, &mut g, &c).unwrap();
        empty.release_checked().unwrap();
        fg.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mv02_detached_copy_many_rows_checked_exactly() {
        let q = budget(30_000, 500_000).with(Dimension::BufferedRows, 2048);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let expected: Vec<_> = (1..=2048)
            .map(|stable_id| BaseRow {
                stable_id,
                value: match stable_id % 3 {
                    0 => None,
                    1 => Some(0),
                    _ => Some(i128::from(stable_id)),
                },
            })
            .collect();
        let copy = {
            let source = expected.clone();
            let observed = expected.clone();
            let o = obs(&observed);
            let f = BaseFixture {
                parent: P,
                rows: &source,
                observation: &o,
            };
            admit_branch_base(request(BaseMode::Copy), &f, &mut g, &c)
                .unwrap()
                .into_copied()
                .unwrap()
        };
        let first = expected.clone();
        let second = expected.clone();
        copy.verify_detached_inventory(&obs(&first), &obs(&second), &mut g, &c)
            .unwrap();
        let mut substituted = second;
        substituted[2047].value = Some(i128::MIN);
        assert_eq!(
            copy.verify_detached_inventory(&obs(&first), &obs(&substituted), &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::InvalidValue
        );
        assert_eq!(copy.rows(), expected.as_slice());
        copy.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mv02_detached_copy_work_refusal_retains_custody() {
        // Admission performs 7 work. Exact detached checking needs five
        // more, so work=10 fails during the second observed roster.
        let q = budget(10, 4096);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let copy = {
            let original = R;
            let independent = R;
            let o = obs(&independent);
            let f = BaseFixture {
                parent: P,
                rows: &original,
                observation: &o,
            };
            admit_branch_base(request(BaseMode::Copy), &f, &mut g, &c)
                .unwrap()
                .into_copied()
                .unwrap()
        };
        let a_rows = R;
        let b_rows = R;
        let a = obs(&a_rows);
        let b = obs(&b_rows);
        let held = owner
            .snapshot()
            .unwrap()
            .held()
            .get(Dimension::RetainedBytes);
        assert_eq!(
            copy.verify_detached_inventory(&a, &b, &mut g, &c)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            owner
                .snapshot()
                .unwrap()
                .held()
                .get(Dimension::RetainedBytes),
            held
        );
        assert_eq!(copy.rows(), &R);
        copy.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn mv02_copy_one_short_work_and_memory_no_partial() {
        for (work, memory) in [(6, 1024), (100, 0)] {
            let q = budget(work, memory);
            let owner = ResourceLedger::new(q);
            let mut grant = owner.admit(Estimate::known(q)).unwrap();
            let o = obs(&R);
            let f = BaseFixture {
                parent: P,
                rows: &R,
                observation: &o,
            };
            let c = AtomicBool::new(false);
            assert_eq!(
                admit_branch_base(request(BaseMode::Copy), &f, &mut grant, &c)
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
