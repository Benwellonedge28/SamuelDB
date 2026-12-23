//! Exact complete squared-L2 rational fixture, not ANN or public ranked result.
#![forbid(unsafe_code)]
#[cfg(feature = "ix-vector-f1")]
mod selected {
    use core::sync::atomic::AtomicBool;
    use samueldb_error::Result;
    use samueldb_index_api::*;
    use samueldb_numeric::{rational_cmp, BigInt, BigRational, Sign};
    use samueldb_resource::{ChargedBuffer, RequestGrant};
    pub struct Stage<'b, 'a> {
        base: BoundFixture<'b, 'a, &'b [BigRational<'a>]>,
        n: usize,
    }
    fn validate<'a>(
        v: &[BigRational<'a>],
        n: usize,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<()> {
        step(g, stop, 1)?;
        if v.len() != n {
            return Err(invalid());
        }
        for x in v {
            step(g, stop, 1)?;
            if !x.same_ledger(g) {
                return Err(denied());
            }
        }
        Ok(())
    }
    pub fn build<'b, 'a>(
        expected: Descriptor,
        actual: Descriptor,
        ids: &[RowId],
        rows: &'b [FixtureRow<&'b [BigRational<'a>]>],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Stage<'b, 'a>> {
        let Domain::Vector { dimensions: n, .. } = expected.domain else {
            return Err(unsupported());
        };
        let base = admit_fixture(expected, actual, ids, rows, g, stop)?;
        let checked = (|| {
            for r in base.rows() {
                validate(r.value, n, g, stop)?
            }
            base.current(actual, g, stop)
        })();
        if let Err(e) = checked {
            base.release_checked()?;
            return Err(e);
        }
        Ok(Stage { base, n })
    }
    pub struct Score<'a> {
        row: RowId,
        distance: BigRational<'a>,
    }
    impl<'a> Score<'a> {
        pub fn row(&self) -> RowId {
            self.row
        }
        pub fn distance(&self) -> &BigRational<'a> {
            &self.distance
        }
    }
    pub struct Ranked<'s, 'a> {
        descriptor: Descriptor,
        entries: ChargedBuffer<'a, Vec<Score<'a>>>,
        visible: usize,
        _origin: core::marker::PhantomData<&'s ()>,
    }
    impl<'s, 'a> Ranked<'s, 'a> {
        pub fn entries(&self) -> &[Score<'a>] {
            &self.entries.as_slice()[..self.visible]
        }
        pub fn descriptor(&self) -> Descriptor {
            self.descriptor
        }
        pub fn release_checked(self) -> Result<()> {
            settle(self.entries)
        }
    }
    fn settle(mut b: ChargedBuffer<'_, Vec<Score<'_>>>) -> Result<()> {
        let mut result = Ok(());
        while let Some(s) = b.swap_remove_owned(0) {
            let r = s.distance.release_checked();
            result = result.and(r)
        }
        result.and(b.release_checked())
    }
    fn distance<'a>(
        a: &[BigRational<'a>],
        b: &[BigRational<'a>],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<BigRational<'a>> {
        let one = BigInt::from_u64(1, g)?;
        let mut sum = BigRational::new(&BigInt::zero(), &one, g)?;
        one.release_checked()?;
        for (x, y) in a.iter().zip(b) {
            let next = (|| {
                step(g, stop, 1)?;
                let sign = match y.numerator().sign() {
                    Sign::Positive => Sign::Negative,
                    Sign::Negative => Sign::Positive,
                    Sign::Zero => Sign::Zero,
                };
                let neg = BigInt::from_limbs(sign, y.numerator().limbs(), g)?;
                let neg_r = BigRational::new(&neg, y.denominator(), g);
                neg.release_checked()?;
                let neg_r = neg_r?;
                let delta = x.add(&neg_r, g);
                neg_r.release_checked()?;
                let delta = delta?;
                let sq = delta.mul(&delta, g);
                delta.release_checked()?;
                let sq = sq?;
                let result = sum.add(&sq, g);
                sq.release_checked()?;
                result
            })();
            match next {
                Ok(v) => {
                    sum.release_checked()?;
                    sum = v
                }
                Err(e) => {
                    sum.release_checked()?;
                    return Err(e);
                }
            }
        }
        Ok(sum)
    }
    impl<'b, 'a> Stage<'b, 'a> {
        pub fn nearest<'s>(
            &'s self,
            current: Descriptor,
            q: &[BigRational<'a>],
            k: usize,
            g: &mut RequestGrant<'a>,
            stop: &AtomicBool,
        ) -> Result<Ranked<'s, 'a>> {
            self.base.current(current, g, stop)?;
            validate(q, self.n, g, stop)?;
            let mut out = g.try_retained_vector::<Score<'a>>(units(self.base.rows().len())?)?;
            let checked = (|| {
                for &i in self.base.ordered_indices() {
                    step(g, stop, 1)?;
                    let r = &self.base.rows()[i];
                    let score = Score {
                        row: r.id,
                        distance: distance(r.value, q, g, stop)?,
                    };
                    if let Err(v) = out.try_push_owned(score) {
                        v.distance.release_checked()?;
                        return Err(exhausted());
                    }
                    let mut j = out.as_slice().len() - 1;
                    while j > 0 {
                        step(g, stop, 1)?;
                        let a = &out.as_slice()[j - 1];
                        let b = &out.as_slice()[j];
                        let order = rational_cmp(&a.distance, &b.distance, g)?;
                        if order.then(a.row.cmp(&b.row)).is_le() {
                            break;
                        }
                        out.as_mut_slice().swap(j - 1, j);
                        j -= 1;
                    }
                }
                for x in out.as_slice() {
                    self.base.verify_id(x.row, g, stop)?
                }
                self.base.current(current, g, stop)
            })();
            if let Err(e) = checked {
                settle(out)?;
                return Err(e);
            }
            let visible = k.min(out.as_slice().len());
            Ok(Ranked {
                descriptor: current,
                entries: out,
                visible,
                _origin: core::marker::PhantomData,
            })
        }
        pub fn release_checked(self) -> Result<()> {
            self.base.release_checked()
        }
    }
}
#[cfg(feature = "ix-vector-f1")]
pub use selected::*;

#[cfg(all(test, feature = "ix-vector-f1"))]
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

    #[test]
    fn iv01_exact_ties_and_zero_k_full_validation() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let d = desc(Domain::Vector {
            model: [9; 16],
            edition: 1,
            dimensions: 2,
        });
        let ids = [[1; 16], [2; 16], [3; 16]];
        let a = [rat(1, &mut g), rat(0, &mut g)];
        let b = [rat(0, &mut g), rat(1, &mut g)];
        let z = [rat(2, &mut g), rat(0, &mut g)];
        let query = [rat(0, &mut g), rat(0, &mut g)];
        let rows = [
            FixtureRow {
                id: ids[2],
                value: &z[..],
            },
            FixtureRow {
                id: ids[1],
                value: &b[..],
            },
            FixtureRow {
                id: ids[0],
                value: &a[..],
            },
        ];
        let s = build(d, d, &ids, &rows, &mut g, &c).unwrap();
        let out = s.nearest(d, &query, 2, &mut g, &c).unwrap();
        assert_eq!(
            out.entries().iter().map(|x| x.row()).collect::<Vec<_>>(),
            &ids[..2]
        );
        for x in out.entries() {
            assert_eq!(x.distance().numerator().limbs(), &[1]);
            assert_eq!(x.distance().denominator().limbs(), &[1])
        }
        out.release_checked().unwrap();
        let empty = s.nearest(d, &query, 0, &mut g, &c).unwrap();
        assert!(empty.entries().is_empty());
        empty.release_checked().unwrap();
        assert!(s.nearest(d, &query[..1], 0, &mut g, &c).is_err());
        let wrong = Descriptor {
            domain: Domain::Vector {
                model: [8; 16],
                edition: 1,
                dimensions: 2,
            },
            ..d
        };
        assert!(s.nearest(wrong, &query, 2, &mut g, &c).is_err());
        c.store(true, core::sync::atomic::Ordering::Release);
        assert!(s.nearest(d, &query, 2, &mut g, &c).is_err());
        c.store(false, core::sync::atomic::Ordering::Release);
        s.release_checked().unwrap();
        for v in a.into_iter().chain(b).chain(z).chain(query) {
            v.release_checked().unwrap()
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
