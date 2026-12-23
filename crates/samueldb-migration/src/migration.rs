//! One complete private verified fixture or refusal, no writer.
use crate::{
    error, executor::fill, shortage, verify_equivalence, Context, Equivalence, ErrorCode, Fixture,
    PreparedPlan, Result, Work,
};
pub struct VerifiedFixture<'o> {
    rows: &'o mut [u64],
    values: &'o mut [Option<i128>],
}
impl VerifiedFixture<'_> {
    pub fn rows(&self) -> &[u64] {
        self.rows
    }
    pub fn values(&self) -> &[Option<i128>] {
        self.values
    }
}
pub fn execute_verified<'o>(
    plan: PreparedPlan<'_, '_, '_>,
    fixture: &Fixture<'_>,
    expected: Context,
    row_buffer: &'o mut [u64],
    value_buffer: &'o mut [Option<i128>],
    w: &mut Work<'_>,
) -> Result<VerifiedFixture<'o>> {
    let rows = row_buffer.get_mut(..plan.rows()).ok_or_else(shortage)?;
    let values = value_buffer.get_mut(..plan.slots()).ok_or_else(shortage)?;
    let result = (|| {
        fill(&plan, fixture, expected, rows, values, w)?;
        if verify_equivalence(fixture, expected, rows, values, w)? != Equivalence::Exact {
            return Err(error(ErrorCode::Corrupt));
        }
        Ok(())
    })();
    if let Err(e) = result {
        rows.fill(0);
        values.fill(None);
        return Err(e);
    }
    Ok(VerifiedFixture { rows, values })
}

#[cfg(test)]
mod tests {
    use crate::*;
    use core::sync::atomic::{AtomicBool, Ordering};
    const S: [Field; 2] = [
        Field {
            id: 7,
            domain: FieldDomain::NullableI128,
        },
        Field {
            id: 3,
            domain: FieldDomain::NullableI128,
        },
    ];
    const T: [Field; 2] = [
        Field {
            id: 8,
            domain: FieldDomain::NullableI128,
        },
        Field {
            id: 9,
            domain: FieldDomain::NullableI128,
        },
    ];
    const M: [MappingEntry; 2] = [
        MappingEntry {
            source: 7,
            target: 9,
        },
        MappingEntry {
            source: 3,
            target: 8,
        },
    ];
    const C: Context = Context {
        fixture: 1,
        source: SchemaIdentity {
            id: 2,
            generation: 1,
        },
        target: SchemaIdentity {
            id: 3,
            generation: 2,
        },
        authorized: true,
        complete: true,
    };
    fn fixture() -> Fixture<'static> {
        Fixture {
            observed: C,
            source_fields: &S,
            target_fields: &T,
            expected_source_ids: &[7, 3],
            expected_target_ids: &[8, 9],
            mapping: &M,
            rows: &[10, 20],
            values: &[Some(9_007_199_254_740_993), None, Some(0), Some(-1)],
        }
    }
    #[test]
    fn exact_nullable_transform_and_independent_equivalence() {
        let f = fixture();
        let c = AtomicBool::new(false);
        let mut w = Work::new(1000, &c);
        let mut m = [usize::MAX; 2];
        let p = prepare_plan(&f, C, &mut m, &mut w).unwrap();
        assert_eq!(p.indices(), [1, 0]);
        assert_eq!(p.slots(), 4);
        let mut rows = [0; 2];
        let mut values = [None; 4];
        let v = execute_verified(p, &f, C, &mut rows, &mut values, &mut w).unwrap();
        assert_eq!(v.rows(), [10, 20]);
        assert_eq!(
            v.values(),
            [None, Some(9_007_199_254_740_993), Some(-1), Some(0)]
        );
        assert_eq!(
            verify_equivalence(&f, C, v.rows(), v.values(), &mut w).unwrap(),
            Equivalence::Exact
        );
        assert_eq!(
            verify_equivalence(
                &f,
                C,
                &[10, 20],
                &[Some(0), Some(9_007_199_254_740_993), Some(-1), Some(0)],
                &mut w
            )
            .unwrap(),
            Equivalence::Mismatch
        );
        assert_eq!(
            verify_equivalence(&f, C, &[10, 21], v.values(), &mut w).unwrap(),
            Equivalence::Mismatch
        );
        assert_eq!(
            verify_equivalence(
                &f,
                C,
                v.rows(),
                &[None, Some(9_007_199_254_740_992), Some(-1), Some(0)],
                &mut w
            )
            .unwrap(),
            Equivalence::Mismatch
        );
    }
    #[test]
    fn invalid_shape_type_mapping_and_foreign_plan() {
        let c = AtomicBool::new(false);
        let mut w = Work::new(1000, &c);
        let mut m = [usize::MAX; 2];
        assert!(prepare_plan(
            &Fixture {
                values: &[None],
                ..fixture()
            },
            C,
            &mut m,
            &mut w
        )
        .is_err());
        assert!(prepare_plan(
            &Fixture {
                source_fields: &[S[0], S[0]],
                expected_source_ids: &[7, 7],
                ..fixture()
            },
            C,
            &mut m,
            &mut w
        )
        .is_err());
        assert!(prepare_plan(
            &Fixture {
                source_fields: &[
                    Field {
                        id: 7,
                        domain: FieldDomain::Unsupported
                    },
                    S[1]
                ],
                ..fixture()
            },
            C,
            &mut m,
            &mut w
        )
        .is_err());
        assert!(prepare_plan(
            &Fixture {
                mapping: &[M[0], M[0]],
                ..fixture()
            },
            C,
            &mut m,
            &mut w
        )
        .is_err());
        let f = fixture();
        let later = fixture();
        let p = prepare_plan(&f, C, &mut m, &mut w).unwrap();
        let mut rows = [55; 2];
        let mut values = [Some(9); 4];
        assert!(execute_verified(p, &later, C, &mut rows, &mut values, &mut w).is_err());
        assert_eq!(rows, [0; 2]);
        assert_eq!(values, [None; 4]);
    }
    #[test]
    fn short_capacity_cancel_and_midfill_cleanup() {
        let f = fixture();
        let c = AtomicBool::new(false);
        let mut w = Work::new(1000, &c);
        let mut m = [0; 2];
        let p = prepare_plan(&f, C, &mut m, &mut w).unwrap();
        let mut rows = [8; 2];
        let mut values = [Some(8); 3];
        assert!(execute_verified(p, &f, C, &mut rows, &mut values, &mut w).is_err());
        assert_eq!(rows, [8; 2]);
        let p = prepare_plan(&f, C, &mut m, &mut w).unwrap();
        let mut values = [Some(8); 4];
        let mut tiny = Work::new(2, &c);
        assert!(execute_verified(p, &f, C, &mut rows, &mut values, &mut tiny).is_err());
        assert_eq!(rows, [0; 2]);
        assert_eq!(values, [None; 4]);
        c.store(true, Ordering::Release);
        assert!(prepare_plan(&f, C, &mut m, &mut w).is_err());
        assert_eq!(
            f.values,
            [Some(9_007_199_254_740_993), None, Some(0), Some(-1)]
        );
    }
}
