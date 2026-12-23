//! Exact independently expected BASE-only inert typed fixture.
#[cfg(feature = "query-t1-base-fixture")]
use crate::fixture::*;
#[cfg(feature = "query-t1-base-fixture")]
use core::sync::atomic::AtomicBool;
#[cfg(feature = "query-t1-base-fixture")]
use samueldb_error::Result;
#[cfg(feature = "query-t1-base-fixture")]
use samueldb_numeric::BigInt;
#[cfg(feature = "query-t1-base-fixture")]
use samueldb_resource::RequestGrant;
#[cfg(feature = "query-t1-base-fixture")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Base {
    pub id: [u8; 16],
    pub source: [u8; 16],
    pub incarnation: u64,
    pub cut: u64,
    pub catalog: u64,
    pub object: [u8; 16],
    pub descriptor: [u8; 32],
}
#[cfg(feature = "query-t1-base-fixture")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Selector {
    Base,
    Commit,
    Terminal,
}
#[cfg(feature = "query-t1-base-fixture")]
pub struct Revision<'v, 'a> {
    pub base: Base,
    pub rows: &'v [Row<'v, 'a>],
    pub complete: bool,
}
#[cfg(feature = "query-t1-base-fixture")]
pub struct HistoricalResult<'a> {
    pub base: Base,
    pub result: ResultRows<'a>,
}
#[cfg(feature = "query-t1-base-fixture")]
#[allow(clippy::too_many_arguments)]
pub fn select<'a>(
    selector: Selector,
    expected: Base,
    inventory: &[&BigInt<'a>],
    revisions: &[Revision<'_, 'a>],
    decl: &[Field],
    projection: &[usize],
    predicate: Option<Predicate<'_, 'a>>,
    current_allowed: bool,
    order_allowed: bool,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<HistoricalResult<'a>> {
    step(g, s)?;
    if selector != Selector::Base || !current_allowed || !order_allowed {
        return Err(denied());
    }
    let mut selected = None;
    for revision in revisions {
        step(g, s)?;
        if revision.base.id == expected.id {
            if selected.is_some() || revision.base != expected || !revision.complete {
                return Err(invalid());
            }
            selected = Some(revision);
        }
    }
    let base = selected.ok_or_else(denied)?;
    fields(decl, projection, predicate, g, s)?;
    keys(base.rows, inventory, decl, g, s)?;
    let mut count = 0u64;
    for row in base.rows {
        if pass(row, decl, predicate, g, s)? {
            count = count.checked_add(1).ok_or_else(invalid)?;
        }
    }
    let mut out = ResultRows(g.try_retained_vector(count)?);
    for row in base.rows {
        if pass(row, decl, predicate, g, s)? {
            append(&mut out, row, projection, expected.id, expected.cut, g, s)?;
        }
    }
    if n(out.rows().len())? != count {
        return Err(invalid());
    }
    step(g, s)?;
    Ok(HistoricalResult {
        base: expected,
        result: out,
    })
}
#[cfg(all(test, feature = "query-t1-base-fixture"))]
mod tests {
    use super::*;
    use samueldb_numeric::Sign;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{DeclaredType, Value};
    #[test]
    fn exact_old_base_not_latest() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::InputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let k1 = BigInt::from_limbs(Sign::Positive, &[1], &mut g).unwrap();
        let k2 = BigInt::from_limbs(Sign::Positive, &[2], &mut g).unwrap();
        let a = [Value::Integer(
            BigInt::from_limbs(Sign::Positive, &[10], &mut g).unwrap(),
        )];
        let b = [Value::Integer(
            BigInt::from_limbs(Sign::Positive, &[20], &mut g).unwrap(),
        )];
        let later = [Value::Integer(
            BigInt::from_limbs(Sign::Positive, &[99], &mut g).unwrap(),
        )];
        let base = Base {
            id: [1; 16],
            source: [2; 16],
            incarnation: 1,
            cut: 2,
            catalog: 3,
            object: [3; 16],
            descriptor: [4; 32],
        };
        let rows = [
            Row {
                key: &k1,
                values: &a,
            },
            Row {
                key: &k2,
                values: &b,
            },
        ];
        let newer = [Row {
            key: &k1,
            values: &later,
        }];
        let revisions = [
            Revision {
                base: Base {
                    id: [2; 16],
                    object: [9; 16],
                    cut: 3,
                    ..base
                },
                rows: &newer,
                complete: true,
            },
            Revision {
                base,
                rows: &rows,
                complete: true,
            },
        ];
        let decl = [Field {
            id: [1; 16],
            ty: DeclaredType::Integer,
            nullable: false,
            readable: true,
        }];
        let out = select(
            Selector::Base,
            base,
            &[&k1, &k2],
            &revisions,
            &decl,
            &[0],
            Some(Predicate {
                field: 0,
                value: &b[0],
            }),
            true,
            true,
            &mut g,
            &s,
        )
        .unwrap();
        assert_eq!(out.base.catalog, 3);
        assert_eq!(out.result.rows().len(), 1);
        let Value::Integer(v) = &out.result.rows()[0].values.as_slice()[0] else {
            panic!()
        };
        assert_eq!(v.limbs(), [20]);
        out.result.release_checked().unwrap();
        assert!(select(
            Selector::Terminal,
            base,
            &[&k1],
            &revisions,
            &decl,
            &[0],
            None,
            true,
            true,
            &mut g,
            &s
        )
        .is_err());
        assert!(select(
            Selector::Base,
            base,
            &[&k1],
            &revisions,
            &decl,
            &[0],
            None,
            true,
            true,
            &mut g,
            &s
        )
        .is_err());
        for v in [a, b, later].into_iter().flatten() {
            v.release_checked().unwrap();
        }
        k1.release_checked().unwrap();
        k2.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

/// Isolated typed point projection diagnostics only, never authorization or
/// release. This test-private kernel consumes an exact StorageApi fact and
/// retains only its selected owned fields until checked private disposal.
#[cfg(all(test, feature = "history-point-projection-fixture"))]
mod typed_point_projection {
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
    use samueldb_resource::{AttemptLineage, ChargedBuffer, RequestGrant};
    use samueldb_storage_api::{
        decode_d1c_row, encode_d1c_key, D1cDecodedField, D1cDecodedShape, D1cDescriptorView,
        HistoricalFixtureBinding, HistoricalFixtureCompletion, HistoricalPointFactFixture,
        HistoryPointKind,
    };
    use samueldb_types::Value;
    type Projected<'a> = ChargedBuffer<'a, Vec<D1cDecodedField<'a>>>;

    fn err(code: ErrorCode) -> G1vError {
        G1vError::refusal(code, OperationPhase::Validation)
    }
    fn step(g: &mut RequestGrant<'_>, c: &AtomicBool, work: u64) -> Result<()> {
        if c.load(Ordering::Acquire) {
            return Err(err(ErrorCode::Cancelled));
        }
        g.consume_work(work)
    }
    fn n(x: usize) -> Result<u64> {
        u64::try_from(x).map_err(|_| err(ErrorCode::ResourceExhausted))
    }
    fn settle(mut fields: Projected<'_>) -> Result<()> {
        let mut result = Ok(());
        while let Some(f) = fields.swap_remove_owned(0) {
            result = result.and(f.into_parts().1.release_checked());
        }
        result.and(fields.release_checked())
    }
    enum PendingPoint<'a> {
        Projected(Projected<'a>),
        ReportedAbsent,
    }
    impl PendingPoint<'_> {
        fn release_checked(self) -> Result<()> {
            match self {
                Self::Projected(v) => settle(v),
                Self::ReportedAbsent => Ok(()),
            }
        }
    }
    fn validate_projection(
        view: &D1cDescriptorView<'_>,
        projection: &[[u8; 16]],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        step(g, c, 1)?;
        if projection.is_empty() {
            return Err(err(ErrorCode::InvalidValue));
        }
        g.check_input_bytes(
            n(projection.len())?
                .checked_mul(16)
                .ok_or_else(|| err(ErrorCode::ResourceExhausted))?,
        )?;
        for (i, id) in projection.iter().enumerate() {
            for prior in &projection[..i] {
                step(g, c, 1)?;
                if prior == id {
                    return Err(err(ErrorCode::InvalidValue));
                }
            }
            let D1cDecodedShape::Relation { mut fields, .. } = view.shape() else {
                return Err(err(ErrorCode::Unsupported));
            };
            let mut found = false;
            while let Some(field) = fields.next(g, c)? {
                step(g, c, 1)?;
                found |= field.id == *id;
            }
            fields.finish()?;
            if !found {
                return Err(err(ErrorCode::InvalidValue));
            }
        }
        Ok(())
    }
    /// Private structural kernel. Detached literal cases test typed codec
    /// behavior; the linked entry below additionally requires exact fact.
    fn project_fixture<'a>(
        view: &D1cDescriptorView<'_>,
        requested_key: &Value<'a>,
        observed_key: &[u8],
        fact: HistoryPointKind<'_>,
        projection: &[[u8; 16]],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<PendingPoint<'a>> {
        step(g, c, 1)?;
        if !requested_key.same_ledger(g) {
            return Err(err(ErrorCode::Denied));
        }
        validate_projection(view, projection, g, c)?;
        let key = encode_d1c_key(view, requested_key, g, c)?;
        let checked = (|| {
            g.check_input_bytes(
                n(key.as_slice().len())?
                    .checked_add(n(observed_key.len())?)
                    .ok_or_else(|| err(ErrorCode::ResourceExhausted))?,
            )?;
            if key.as_slice().len() != observed_key.len() {
                return Err(err(ErrorCode::InvalidValue));
            }
            let mut equal = true;
            for (a, b) in key.as_slice().chunks(64).zip(observed_key.chunks(64)) {
                step(g, c, n(a.len())?)?;
                equal &= a == b;
            }
            if !equal {
                return Err(err(ErrorCode::InvalidValue));
            }
            Ok(())
        })();
        key.release_checked()?;
        checked?;
        let HistoryPointKind::Live { row, .. } = fact else {
            step(g, c, 1)?;
            return Ok(PendingPoint::ReportedAbsent);
        };
        let mut output = g.try_retained_vector::<D1cDecodedField>(n(projection.len())?)?;
        let mut input = match decode_d1c_row(view, observed_key, row, g, c) {
            Ok(value) => value.into_fields(),
            Err(e) => {
                settle(output)?;
                return Err(e);
            }
        };
        let selected = (|| {
            for id in projection {
                let mut found = None;
                for (i, f) in input.as_slice().iter().enumerate() {
                    step(g, c, 1)?;
                    if f.id() == *id {
                        found = Some(i);
                        break;
                    }
                }
                let field = input
                    .swap_remove_owned(found.ok_or_else(|| err(ErrorCode::InvalidValue))?)
                    .ok_or_else(|| err(ErrorCode::InvalidValue))?;
                if let Err(field) = output.try_push_owned(field) {
                    field.into_parts().1.release_checked()?;
                    return Err(err(ErrorCode::ResourceExhausted));
                }
            }
            step(g, c, 1)
        })();
        if let Err(e) = settle(input) {
            settle(output)?;
            return Err(e);
        }
        if let Err(e) = selected {
            settle(output)?;
            return Err(e);
        }
        if let Err(e) = step(g, c, 1) {
            settle(output)?;
            return Err(e);
        }
        Ok(PendingPoint::Projected(output))
    }
    struct ProjectionObservation<'b, 'a> {
        pending: PendingPoint<'a>,
        completion: HistoricalFixtureCompletion<'b, 'a>,
    }
    #[allow(clippy::too_many_arguments)]
    fn project_bound_fixture<'b, 'a>(
        fact: HistoricalPointFactFixture<'b, 'a>,
        expected: HistoricalFixtureBinding,
        object: [u8; 16],
        lineage: AttemptLineage<'a>,
        requested_key: &Value<'a>,
        projection: &[[u8; 16]],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<ProjectionObservation<'b, 'a>> {
        fact.check_original(g, c)?;
        if !lineage.matches_grant(g)
            || !requested_key.matches_attempt(lineage)
            || fact.descriptor().binding() != expected
            || fact.descriptor().object() != object
        {
            return Err(err(ErrorCode::Denied));
        }
        let pending = project_fixture(
            fact.descriptor().descriptor(),
            requested_key,
            fact.key(),
            fact.kind(),
            projection,
            g,
            c,
        )?;
        let completion = match fact.finish(g, c) {
            Ok(v) => v,
            Err(e) => {
                pending.release_checked()?;
                return Err(e);
            }
        };
        Ok(ProjectionObservation {
            pending,
            completion,
        })
    }
    #[cfg(feature = "history-point-comparison-fixture")]
    #[allow(dead_code)] // exercised by the independently linked owner fixture
    struct ComparisonObservation<'l, 'r, 'a> {
        equal: bool,
        earlier: HistoricalFixtureCompletion<'l, 'a>,
        later: HistoricalFixtureCompletion<'r, 'a>,
    }
    /// Narrow diagnostic comparison: both sides remain original independently
    /// qualified point observations; no row or comparison-public authority.
    #[cfg(feature = "history-point-comparison-fixture")]
    #[allow(dead_code, clippy::too_many_arguments)] // exercised by the owner-linked fixture
    fn compare_bound_fixture<'l, 'r, 'a>(
        left: HistoricalPointFactFixture<'l, 'a>,
        right: HistoricalPointFactFixture<'r, 'a>,
        expected_left: HistoricalFixtureBinding,
        expected_right: HistoricalFixtureBinding,
        object: [u8; 16],
        projection: &[[u8; 16]],
        left_lineage: AttemptLineage<'a>,
        right_lineage: AttemptLineage<'a>,
        left_key: &Value<'a>,
        right_key: &Value<'a>,
        left_types: &[samueldb_types::HistoricalFixtureTypeDescriptor<'_, '_, 'a>],
        right_types: &[samueldb_types::HistoricalFixtureTypeDescriptor<'_, '_, 'a>],
        lg: &mut RequestGrant<'a>,
        rg: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<ComparisonObservation<'l, 'r, 'a>> {
        use samueldb_types::{equal_historical_fixture_values, DeclaredType};
        left.check_original(lg, c)?;
        right.check_original(rg, c)?;
        if !left_lineage.matches_grant(lg)
            || !right_lineage.matches_grant(rg)
            || left_lineage.matches_grant(rg)
            || right_lineage.matches_grant(lg)
            || expected_left.store != expected_right.store
            || expected_left.source_digest != expected_right.source_digest
            || expected_left.extent_digest != expected_right.extent_digest
            || expected_left.base_frontier != expected_right.base_frontier
            || expected_left.commit >= expected_right.commit
            || left.descriptor().binding() != expected_left
            || right.descriptor().binding() != expected_right
            || left.descriptor().object() != object
            || right.descriptor().object() != object
            || left.descriptor().created_at() != right.descriptor().created_at()
            || left_types.len() != projection.len()
            || right_types.len() != projection.len()
        {
            return Err(err(ErrorCode::Denied));
        }
        // Complete exact original descriptor and key equality; hash/label
        // similarity is not schema compatibility. Budget both full extents.
        for (a, b) in [
            (left.descriptor().bytes(), right.descriptor().bytes()),
            (left.key(), right.key()),
        ] {
            lg.check_input_bytes(n(a.len())?)?;
            rg.check_input_bytes(n(b.len())?)?;
            if a.len() != b.len() {
                return Err(err(ErrorCode::InvalidValue));
            }
            let mut same = true;
            for (x, y) in a.chunks(64).zip(b.chunks(64)) {
                step(lg, c, n(x.len())?)?;
                step(rg, c, n(y.len())?)?;
                same &= x == y;
            }
            if !same {
                return Err(err(ErrorCode::InvalidValue));
            }
        }
        validate_projection(left.descriptor().descriptor(), projection, lg, c)?;
        validate_projection(right.descriptor().descriptor(), projection, rg, c)?;
        for (i, id) in projection.iter().enumerate() {
            let D1cDecodedShape::Relation {
                fields: mut scan, ..
            } = left.descriptor().descriptor().shape()
            else {
                return Err(err(ErrorCode::Unsupported));
            };
            let mut found = None;
            while let Some(f) = scan.next(lg, c)? {
                step(rg, c, 1)?;
                if f.id == *id {
                    found = Some(f);
                }
            }
            scan.finish()?;
            let f = found.ok_or_else(|| err(ErrorCode::InvalidValue))?;
            let declared = DeclaredType::decode_d1c_code(
                u8::try_from(f.type_code).map_err(|_| err(ErrorCode::InvalidValue))?,
            )?;
            left_types[i].check(*id, declared, f.nullable, left_lineage, lg)?;
            right_types[i].check(*id, declared, f.nullable, right_lineage, rg)?;
        }
        // The first narrow scope is live/live only; absent/tombstone/unknown
        // never become equality or a fabricated comparison result.
        if !matches!(left.kind(), HistoryPointKind::Live { .. })
            || !matches!(right.kind(), HistoryPointKind::Live { .. })
        {
            return Err(err(ErrorCode::Denied));
        }
        let left = project_bound_fixture(
            left,
            expected_left,
            object,
            left_lineage,
            left_key,
            projection,
            lg,
            c,
        )?;
        let right = match project_bound_fixture(
            right,
            expected_right,
            object,
            right_lineage,
            right_key,
            projection,
            rg,
            c,
        ) {
            Ok(r) => r,
            Err(e) => {
                left.pending.release_checked()?;
                return Err(e);
            }
        };
        let result = (|| {
            let (PendingPoint::Projected(a), PendingPoint::Projected(b)) =
                (&left.pending, &right.pending)
            else {
                return Err(err(ErrorCode::InvalidValue));
            };
            if a.as_slice().len() != projection.len() || b.as_slice().len() != projection.len() {
                return Err(err(ErrorCode::InvalidValue));
            }
            let mut equal = true;
            for (i, (x, y)) in a.as_slice().iter().zip(b.as_slice()).enumerate() {
                step(lg, c, 1)?;
                step(rg, c, 1)?;
                if x.id() != projection[i] || y.id() != projection[i] {
                    return Err(err(ErrorCode::InvalidValue));
                }
                equal &= equal_historical_fixture_values(
                    &left_types[i],
                    x.value(),
                    lg,
                    &right_types[i],
                    y.value(),
                    rg,
                )?;
            }
            step(lg, c, 1)?;
            step(rg, c, 1)?;
            Ok(equal)
        })();
        let clean_left = left.pending.release_checked();
        let clean_right = right.pending.release_checked();
        clean_left.and(clean_right)?;
        Ok(ComparisonObservation {
            equal: result?,
            earlier: left.completion,
            later: right.completion,
        })
    }

    mod tests {
        use super::*;
        use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
        use samueldb_storage_api::{
            decode_d1c_descriptor, decode_d1c_key, encode_d1c_descriptor, D1cDescriptorShape,
            D1cField, HistoricalReadFixture, HistoryDescriptorInput, HistoryPointInput,
            HistoryReportedPoint,
        };
        const KEY: &[u8] = &[3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1];
        const ROW: &[u8] = &[
            8, 43, 3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1, 4, 8, 3, 2, 1, 123, 3, 2, 2, 1, 5, 8, 3, 2, 1,
            1, 3, 2, 1, 3, 6, 2, b'a', b'b', 7, 5, 0, 255, 1, 2, 3, 0, 0,
        ];
        const OBJECT: [u8; 16] = 2u128.to_be_bytes();
        const BIND: HistoricalFixtureBinding = HistoricalFixtureBinding {
            store: [1; 16],
            source_digest: [2; 32],
            extent_digest: [3; 32],
            base_frontier: 0,
            commit: 3,
            catalog_epoch: 1,
        };
        fn q(work: u64) -> Quantities {
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 1000000)
                .with(Dimension::RetainedBytes, 1000000)
                .with(Dimension::InputBytes, 1000000)
                .with(Dimension::OutputBytes, 1000000)
                .with(Dimension::NestingDepth, 16)
                .with(Dimension::WorkUnits, work)
        }
        fn id(n: u128) -> [u8; 16] {
            n.to_be_bytes()
        }
        fn descriptor<'a>(g: &mut RequestGrant<'a>, c: &AtomicBool) -> ChargedBuffer<'a, Vec<u8>> {
            let fields = [
                D1cField {
                    id: id(1),
                    name: "id",
                    type_code: 1,
                    nullable: false,
                },
                D1cField {
                    id: id(2),
                    name: "d",
                    type_code: 2,
                    nullable: false,
                },
                D1cField {
                    id: id(3),
                    name: "r",
                    type_code: 3,
                    nullable: false,
                },
                D1cField {
                    id: id(4),
                    name: "t",
                    type_code: 4,
                    nullable: false,
                },
                D1cField {
                    id: id(5),
                    name: "b",
                    type_code: 5,
                    nullable: false,
                },
                D1cField {
                    id: id(6),
                    name: "n",
                    type_code: 6,
                    nullable: true,
                },
            ];
            encode_d1c_descriptor(
                1,
                "items",
                D1cDescriptorShape::Relation {
                    primary: id(1),
                    fields: &fields,
                },
                g,
                c,
            )
            .unwrap()
        }
        fn fact<'b, 'a>(
            desc: &'b [u8],
            point: HistoryReportedPoint<'b>,
            lineage: AttemptLineage<'a>,
            g: &mut RequestGrant<'a>,
            c: &AtomicBool,
        ) -> Result<HistoricalPointFactFixture<'b, 'a>> {
            HistoricalReadFixture::begin(
                BIND,
                OBJECT,
                KEY,
                HistoryDescriptorInput {
                    binding: BIND,
                    object: OBJECT,
                    created_at: 1,
                    bytes: desc,
                },
                lineage,
                g,
                c,
            )?
            .observe(
                HistoryPointInput {
                    binding: BIND,
                    object: OBJECT,
                    descriptor_created_at: 1,
                    descriptor_bytes: desc,
                    key: KEY,
                    point,
                },
                g,
                c,
            )
        }
        fn live() -> HistoryPointKind<'static> {
            HistoryPointKind::Live {
                position: 2,
                row: ROW,
            }
        }
        #[test]
        fn wide_key_exact_projection_order_and_inert_absence() {
            let bounds = q(1000000);
            let ledger = ResourceLedger::new(bounds);
            let mut g = ledger.admit(Estimate::known(bounds)).unwrap();
            let c = AtomicBool::new(false);
            let bytes = descriptor(&mut g, &c);
            let view = decode_d1c_descriptor(bytes.as_slice(), &mut g, &c).unwrap();
            let key = decode_d1c_key(&view, KEY, &mut g, &c).unwrap();
            assert!(matches!(&key,Value::Integer(v) if v.limbs()==[1,0x200000]));
            let request = [id(6), id(3), id(2), id(5), id(4)];
            let value = project_fixture(&view, &key, KEY, live(), &request, &mut g, &c).unwrap();
            let PendingPoint::Projected(ref fields) = value else {
                panic!("expect projected fixture")
            };
            let fs = fields.as_slice();
            assert_eq!(fs.len(), request.len());
            assert!(fs.iter().zip(request).all(|(f, id)| f.id() == id));
            assert!(matches!(fs[0].value(), Value::Null));
            assert!(
                matches!(fs[1].value(),Value::Rational(r) if r.numerator().limbs()==[1]&&r.denominator().limbs()==[3])
            );
            assert!(
                matches!(fs[2].value(),Value::Decimal(d) if d.coefficient().limbs()==[123]&&d.exponent().limbs()==[1])
            );
            assert!(matches!(fs[3].value(),Value::Bytes(b) if b.as_bytes()==[0,255,1,2,3]));
            assert!(matches!(fs[4].value(),Value::Text(t) if t.as_bytes()==b"ab"));
            value.release_checked().unwrap();
            for f in [
                HistoryPointKind::ReportedAbsent,
                HistoryPointKind::Tombstone { position: 2 },
            ] {
                let v = project_fixture(&view, &key, KEY, f, &request, &mut g, &c).unwrap();
                assert!(matches!(v, PendingPoint::ReportedAbsent));
                v.release_checked().unwrap();
            }
            key.release_checked().unwrap();
            bytes.release_checked().unwrap();
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        #[test]
        fn malformed_key_projection_partial_and_cancel_refuse() {
            let bounds = q(1000000);
            let ledger = ResourceLedger::new(bounds);
            let mut g = ledger.admit(Estimate::known(bounds)).unwrap();
            let c = AtomicBool::new(false);
            let bytes = descriptor(&mut g, &c);
            let view = decode_d1c_descriptor(bytes.as_slice(), &mut g, &c).unwrap();
            let key = decode_d1c_key(&view, KEY, &mut g, &c).unwrap();
            let request = [id(5), id(2)];
            for fields in [&[][..], &[id(2), id(2)], &[id(7)]] {
                assert!(project_fixture(&view, &key, KEY, live(), fields, &mut g, &c).is_err());
            }
            let mut wrong_key = KEY.to_vec();
            wrong_key[9] = 2;
            let mut wrong_row = ROW.to_vec();
            wrong_row[11] = 2;
            assert!(
                project_fixture(&view, &key, &wrong_key, live(), &request, &mut g, &c).is_err()
            );
            for bad in [&wrong_row[..], &ROW[..ROW.len() - 1]] {
                let hold = ledger.snapshot().unwrap().held();
                assert!(project_fixture(
                    &view,
                    &key,
                    KEY,
                    HistoryPointKind::Live {
                        position: 2,
                        row: bad
                    },
                    &request,
                    &mut g,
                    &c
                )
                .is_err());
                assert!(
                    ledger
                        .snapshot()
                        .unwrap()
                        .held()
                        .get(Dimension::RetainedBytes)
                        <= hold.get(Dimension::RetainedBytes)
                );
            }
            let foreign = ResourceLedger::new(bounds);
            let mut fg = foreign.admit(Estimate::known(bounds)).unwrap();
            assert_eq!(
                project_fixture(
                    &view,
                    &key,
                    KEY,
                    HistoryPointKind::ReportedAbsent,
                    &request,
                    &mut fg,
                    &c
                )
                .err()
                .unwrap()
                .code(),
                ErrorCode::Denied
            );
            fg.release_checked().unwrap();
            c.store(true, Ordering::Release);
            assert_eq!(
                project_fixture(&view, &key, KEY, live(), &request, &mut g, &c)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::Cancelled
            );
            key.release_checked().unwrap();
            bytes.release_checked().unwrap();
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        #[test]
        fn linked_original_fact_exact_projection_and_lineage_refusal() {
            let bounds = q(1000000);
            let ledger = ResourceLedger::new(bounds);
            let mut root = ledger.admit(Estimate::known(bounds)).unwrap();
            let part = q(400000)
                .with(Dimension::MemoryBytes, 200000)
                .with(Dimension::RetainedBytes, 200000)
                .with(Dimension::InputBytes, 200000)
                .with(Dimension::OutputBytes, 200000)
                .with(Dimension::NestingDepth, 4);
            let (mut g, l) = root.split_attempt(part).unwrap();
            let (mut foreign, fl) = root.split_attempt(part).unwrap();
            let c = AtomicBool::new(false);
            let desc = descriptor(&mut g, &c);
            let view = decode_d1c_descriptor(desc.as_slice(), &mut g, &c).unwrap();
            let key = decode_d1c_key(&view, KEY, &mut g, &c).unwrap();
            let expected = [id(6), id(2), id(3)];
            let f = fact(
                desc.as_slice(),
                HistoryReportedPoint::Live {
                    position: 2,
                    row: ROW,
                },
                l,
                &mut g,
                &c,
            )
            .unwrap();
            let result =
                project_bound_fixture(f, BIND, OBJECT, l, &key, &expected, &mut g, &c).unwrap();
            assert_eq!(result.completion.binding(), BIND);
            let PendingPoint::Projected(ref fields) = result.pending else {
                panic!("expect candidate")
            };
            assert_eq!(fields.as_slice().len(), expected.len());
            assert!(fields
                .as_slice()
                .iter()
                .zip(expected)
                .all(|(f, id)| f.id() == id));
            result.pending.release_checked().unwrap();
            for point in [
                HistoryReportedPoint::Absent,
                HistoryReportedPoint::Tombstone { position: 2 },
            ] {
                let f = fact(desc.as_slice(), point, l, &mut g, &c).unwrap();
                let observation =
                    project_bound_fixture(f, BIND, OBJECT, l, &key, &expected, &mut g, &c).unwrap();
                assert!(matches!(observation.pending, PendingPoint::ReportedAbsent));
                assert_eq!(observation.completion.binding(), BIND);
                observation.pending.release_checked().unwrap();
            }
            let f = fact(desc.as_slice(), HistoryReportedPoint::Absent, l, &mut g, &c).unwrap();
            assert_eq!(
                project_bound_fixture(f, BIND, OBJECT, fl, &key, &expected, &mut foreign, &c)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::Denied
            );
            let foreign_key = decode_d1c_key(&view, KEY, &mut foreign, &c).unwrap();
            let f = fact(desc.as_slice(), HistoryReportedPoint::Absent, l, &mut g, &c).unwrap();
            assert_eq!(
                project_bound_fixture(f, BIND, OBJECT, l, &foreign_key, &expected, &mut g, &c)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::Denied
            );
            foreign_key.release_checked().unwrap();
            let f = fact(desc.as_slice(), HistoryReportedPoint::Absent, l, &mut g, &c).unwrap();
            assert_eq!(
                project_bound_fixture(f, BIND, id(3), l, &key, &expected, &mut g, &c)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::Denied
            );
            assert!(fact(
                desc.as_slice(),
                HistoryReportedPoint::Unavailable,
                l,
                &mut g,
                &c
            )
            .is_err());
            key.release_checked().unwrap();
            desc.release_checked().unwrap();
            g.release_checked().unwrap();
            foreign.release_checked().unwrap();
            root.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        #[test]
        fn bound_candidate_late_completion_work_refusal_settles_private_output() {
            let bounds = q(1000000);
            let ledger = ResourceLedger::new(bounds);
            let mut root = ledger.admit(Estimate::known(bounds)).unwrap();
            let c = AtomicBool::new(false);
            let part = q(800000)
                .with(Dimension::MemoryBytes, 800000)
                .with(Dimension::RetainedBytes, 800000)
                .with(Dimension::InputBytes, 800000)
                .with(Dimension::OutputBytes, 800000)
                .with(Dimension::NestingDepth, 12);
            let (mut g, l) = root.split_attempt(part).unwrap();
            let desc = descriptor(&mut g, &c);
            let view = decode_d1c_descriptor(desc.as_slice(), &mut g, &c).unwrap();
            let key = decode_d1c_key(&view, KEY, &mut g, &c).unwrap();
            let fields = [id(5), id(3), id(2)];
            let f = fact(
                desc.as_slice(),
                HistoryReportedPoint::Live {
                    position: 2,
                    row: ROW,
                },
                l,
                &mut g,
                &c,
            )
            .unwrap();
            let before = g.held().get(Dimension::WorkUnits);
            let result =
                project_bound_fixture(f, BIND, OBJECT, l, &key, &fields, &mut g, &c).unwrap();
            let used = before - g.held().get(Dimension::WorkUnits);
            result.pending.release_checked().unwrap();
            let f = fact(
                desc.as_slice(),
                HistoryReportedPoint::Live {
                    position: 2,
                    row: ROW,
                },
                l,
                &mut g,
                &c,
            )
            .unwrap();
            let bound = q(used - 1)
                .with(Dimension::MemoryBytes, 20000)
                .with(Dimension::RetainedBytes, 20000)
                .with(Dimension::InputBytes, 20000)
                .with(Dimension::OutputBytes, 20000)
                .with(Dimension::NestingDepth, 4);
            let mut short = g.split(bound).unwrap();
            assert_eq!(
                project_bound_fixture(f, BIND, OBJECT, l, &key, &fields, &mut short, &c)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::ResourceExhausted
            );
            assert!(
                short.held().get(Dimension::RetainedBytes) < bound.get(Dimension::RetainedBytes)
            );
            short.release_checked().unwrap();
            key.release_checked().unwrap();
            desc.release_checked().unwrap();
            g.release_checked().unwrap();
            root.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }
}
