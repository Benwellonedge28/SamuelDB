//! Exact closed two-axis rational bounding extent fixture, not geometry truth.
#![forbid(unsafe_code)]
#[cfg(feature = "ix-spatial-f1")]
mod selected {
    use core::sync::atomic::AtomicBool;
    use samueldb_error::Result;
    use samueldb_index_api::*;
    use samueldb_numeric::{rational_cmp, BigRational};
    use samueldb_resource::RequestGrant;
    pub struct Bounds<'a> {
        pub xmin: BigRational<'a>,
        pub xmax: BigRational<'a>,
        pub ymin: BigRational<'a>,
        pub ymax: BigRational<'a>,
    }
    fn validate(b: &Bounds<'_>, g: &mut RequestGrant<'_>, stop: &AtomicBool) -> Result<()> {
        step(g, stop, 1)?;
        if rational_cmp(&b.xmin, &b.xmax, g)?.is_gt() {
            return Err(invalid());
        }
        step(g, stop, 1)?;
        if rational_cmp(&b.ymin, &b.ymax, g)?.is_gt() {
            return Err(invalid());
        }
        Ok(())
    }
    fn ownership<'a>(b: &Bounds<'a>, g: &RequestGrant<'a>) -> Result<()> {
        if [&b.xmin, &b.xmax, &b.ymin, &b.ymax]
            .iter()
            .all(|v| v.same_ledger(g))
        {
            Ok(())
        } else {
            Err(denied())
        }
    }
    pub struct Stage<'b, 'a> {
        base: BoundFixture<'b, 'a, Bounds<'a>>,
    }
    pub fn build<'b, 'a>(
        expected: Descriptor,
        actual: Descriptor,
        ids: &[RowId],
        rows: &'b [FixtureRow<Bounds<'a>>],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Stage<'b, 'a>> {
        if !matches!(expected.domain, Domain::Spatial { .. }) {
            return Err(unsupported());
        }
        let base = admit_fixture(expected, actual, ids, rows, g, stop)?;
        let checked = (|| {
            for r in base.rows() {
                step(g, stop, 1)?;
                ownership(&r.value, g)?;
                validate(&r.value, g, stop)?
            }
            base.current(actual, g, stop)
        })();
        if let Err(e) = checked {
            base.release_checked()?;
            return Err(e);
        }
        Ok(Stage { base })
    }
    impl<'b, 'a> Stage<'b, 'a> {
        pub fn seek<'s>(
            &'s self,
            current: Descriptor,
            q: &Bounds<'a>,
            g: &mut RequestGrant<'a>,
            stop: &AtomicBool,
        ) -> Result<Candidate<'s, 'a, RowId>> {
            self.base.current(current, g, stop)?;
            ownership(q, g)?;
            validate(q, g, stop)?;
            let mut out = g.try_retained_vector(units(self.base.rows().len())?)?;
            let checked = (|| {
                for &i in self.base.ordered_indices() {
                    step(g, stop, 1)?;
                    let r = &self.base.rows()[i];
                    let b = &r.value;
                    let mut hit = true;
                    for (l, h) in [
                        (&b.xmin, &q.xmax),
                        (&q.xmin, &b.xmax),
                        (&b.ymin, &q.ymax),
                        (&q.ymin, &b.ymax),
                    ] {
                        step(g, stop, 1)?;
                        if rational_cmp(l, h, g)?.is_gt() {
                            hit = false;
                            break;
                        }
                    }
                    if hit {
                        out.try_push(r.id)?
                    }
                }
                Ok(())
            })();
            if let Err(e) = checked {
                out.release_checked()?;
                return Err(e);
            }
            self.base.finish_copy(current, out, g, stop)
        }
        pub fn release_checked(self) -> Result<()> {
            self.base.release_checked()
        }
    }
}
#[cfg(feature = "ix-spatial-f1")]
pub use selected::*;

#[cfg(all(test, feature = "ix-spatial-f1"))]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicBool;
    use samueldb_index_api::*;

    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn q() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 10_000_000)
            .with(Dimension::RetainedBytes, 10_000_000)
            .with(Dimension::WorkUnits, 10_000_000)
            .with(Dimension::InputBytes, 10_000_000)
            .with(Dimension::OutputBytes, 10_000_000)
    }
    fn desc(domain: Domain) -> Descriptor {
        Descriptor {
            scope: Scope {
                source: [1; 16],
                tenant: [2; 16],
                relation: [3; 16],
                policy: [4; 16],
                catalog_epoch: 2,
                descriptor_epoch: 1,
                cut: 3,
                generation: 1,
            },
            domain,
        }
    }

    use samueldb_numeric::{BigInt, BigRational};
    use samueldb_resource::RequestGrant;
    fn rat<'a>(n: i64, g: &mut RequestGrant<'a>) -> BigRational<'a> {
        let x = BigInt::from_i64(n, g).unwrap();
        let one = BigInt::from_u64(1, g).unwrap();
        let r = BigRational::new(&x, &one, g).unwrap();
        x.release_checked().unwrap();
        one.release_checked().unwrap();
        r
    }

    fn bounds<'a>(a: i64, b: i64, c: i64, d: i64, g: &mut RequestGrant<'a>) -> Bounds<'a> {
        Bounds {
            xmin: rat(a, g),
            xmax: rat(b, g),
            ymin: rat(c, g),
            ymax: rat(d, g),
        }
    }
    fn drain(b: Bounds<'_>) {
        for v in [b.xmin, b.xmax, b.ymin, b.ymax] {
            v.release_checked().unwrap()
        }
    }
    #[test]
    fn is01_boundary_and_degenerate() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let d = desc(Domain::Spatial {
            crs: [9; 16],
            axis_edition: 1,
        });
        let ids = [[1; 16], [2; 16], [3; 16]];
        let rows = [
            FixtureRow {
                id: ids[1],
                value: bounds(3, 4, 0, 2, &mut g),
            },
            FixtureRow {
                id: ids[0],
                value: bounds(0, 2, 0, 2, &mut g),
            },
            FixtureRow {
                id: ids[2],
                value: bounds(2, 2, 1, 1, &mut g),
            },
        ];
        let s = build(d, d, &ids, &rows, &mut g, &c).unwrap();
        let query = bounds(2, 2, 1, 1, &mut g);
        let out = s.seek(d, &query, &mut g, &c).unwrap();
        assert_eq!(out.entries(), &[ids[0], ids[2]]);
        out.release_checked().unwrap();
        let stale = Descriptor {
            domain: Domain::Spatial {
                crs: [8; 16],
                axis_edition: 1,
            },
            ..d
        };
        assert!(s.seek(stale, &query, &mut g, &c).is_err());
        drain(query);
        s.release_checked().unwrap();
        for r in rows {
            drain(r.value)
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
