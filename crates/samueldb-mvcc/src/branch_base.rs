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
impl CopiedBase<'_> {
    pub fn parent(&self) -> ParentCut {
        self.parent
    }
    pub fn branch(&self) -> [u8; 16] {
        self.branch
    }
    pub fn rows(&self) -> &[BaseRow] {
        self.rows.as_slice()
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
    pub fn release_checked(self) -> Result<()> {
        match self.backing {
            Backing::Retained(_) => Ok(()),
            Backing::Copied(rows) => rows.release_checked(),
        }
    }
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
        || request.parent != obs.parent
        || request.branch != obs.branch
        || !obs.authorized_isolation
    {
        return Err(plan_error(ErrorCode::Denied));
    }
    if !obs.complete_retained_immutable {
        return Err(plan_error(ErrorCode::Unavailable));
    }
    if fixture.rows.len() != obs.rows.len() {
        return Err(plan_error(ErrorCode::InvalidValue));
    }
    let mut previous = None;
    for (row, independent) in fixture.rows.iter().zip(obs.rows) {
        plan_step(grant, cancelled)?;
        if row != independent || previous.is_some_and(|n| n >= row.stable_id) {
            return Err(plan_error(ErrorCode::InvalidValue));
        }
        previous = Some(row.stable_id);
    }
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
            for (row, original) in copied.as_slice().iter().zip(fixture.rows) {
                plan_step(grant, cancelled)?;
                if row != original {
                    return Err(plan_error(ErrorCode::InvalidValue));
                }
            }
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
