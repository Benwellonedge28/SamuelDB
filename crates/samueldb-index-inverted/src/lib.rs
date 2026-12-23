//! Exact ASCII-delimited positional fixture only.
#![forbid(unsafe_code)]
#[cfg(feature = "ix-inverted-f1")]
mod selected {
    use core::sync::atomic::AtomicBool;
    use samueldb_error::Result;
    use samueldb_index_api::*;
    use samueldb_resource::{ChargedBuffer, RequestGrant};
    use samueldb_types::Value;
    #[derive(Clone, Copy)]
    struct Posting<'b> {
        token: &'b [u8],
        row: RowId,
        ordinal: u64,
    }
    pub struct Stage<'b, 'a> {
        base: BoundFixture<'b, 'a, Value<'a>>,
        postings: ChargedBuffer<'a, Vec<Posting<'b>>>,
    }
    fn tokens(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
        bytes.split(|b| delimiter(*b)).filter(|x| !x.is_empty())
    }
    pub fn build<'b, 'a>(
        expected: Descriptor,
        actual: Descriptor,
        ids: &[RowId],
        rows: &'b [FixtureRow<Value<'a>>],
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Stage<'b, 'a>> {
        if !matches!(expected.domain, Domain::Inverted { .. }) {
            return Err(unsupported());
        }
        let base = admit_fixture(expected, actual, ids, rows, g, stop)?;
        let backing = (|| {
            let mut count = 0u64;
            for row in base.rows() {
                let bytes = text(&row.value, g, stop)?.as_bytes();
                step(g, stop, units(bytes.len())?)?;
                for _ in tokens(bytes) {
                    count = count.checked_add(1).ok_or_else(exhausted)?
                }
            }
            let mut p = g.try_retained_vector::<Posting<'b>>(count)?;
            let result = (|| {
                for row in base.rows() {
                    let bytes = text(&row.value, g, stop)?.as_bytes();
                    step(g, stop, units(bytes.len())?)?;
                    for (i, token) in tokens(bytes).enumerate() {
                        p.try_push(Posting {
                            token,
                            row: row.id,
                            ordinal: units(i)?,
                        })?;
                        let mut j = p.as_slice().len() - 1;
                        while j > 0 {
                            let a = p.as_slice()[j - 1];
                            let b = p.as_slice()[j];
                            let order = compare_text(a.token, b.token, g, stop)?;
                            step(g, stop, 1)?;
                            if order
                                .then(a.row.cmp(&b.row))
                                .then(a.ordinal.cmp(&b.ordinal))
                                .is_le()
                            {
                                break;
                            }
                            p.as_mut_slice().swap(j - 1, j);
                            j -= 1;
                        }
                    }
                }
                base.current(actual, g, stop)
            })();
            if let Err(e) = result {
                p.release_checked()?;
                return Err(e);
            }
            Ok(p)
        })();
        match backing {
            Ok(postings) => Ok(Stage { base, postings }),
            Err(e) => {
                base.release_checked()?;
                Err(e)
            }
        }
    }
    impl<'b, 'a> Stage<'b, 'a> {
        pub fn seek<'s>(
            &'s self,
            current: Descriptor,
            query: &Value<'a>,
            g: &mut RequestGrant<'a>,
            stop: &AtomicBool,
        ) -> Result<Candidate<'s, 'a, (RowId, u64)>> {
            self.base.current(current, g, stop)?;
            let key = term(query, g, stop)?;
            let mut out = g.try_retained_vector(units(self.postings.as_slice().len())?)?;
            let checked = (|| {
                for p in self.postings.as_slice() {
                    if compare_text(p.token, key, g, stop)?.is_eq() {
                        out.try_push((p.row, p.ordinal))?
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
            self.postings
                .release_checked()
                .and(self.base.release_checked())
        }
    }
}
#[cfg(feature = "ix-inverted-f1")]
pub use selected::*;

#[cfg(all(test, feature = "ix-inverted-f1"))]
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

    use samueldb_types::{CheckedText, Value};
    #[test]
    fn ii01_complete_exact_postings() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let d = desc(Domain::Inverted {
            analyzer: [9; 16],
            edition: 1,
        });
        let id = [1; 16];
        let rows = [FixtureRow {
            id,
            value: Value::Text(CheckedText::from_str("a b a A", &mut g).unwrap()),
        }];
        let s = build(d, d, &[id], &rows, &mut g, &c).unwrap();
        for (term, ordinals) in [
            ("a", &[0u64, 2][..]),
            ("b", &[1][..]),
            ("A", &[3][..]),
            ("z", &[][..]),
        ] {
            let v = Value::Text(CheckedText::from_str(term, &mut g).unwrap());
            let out = s.seek(d, &v, &mut g, &c).unwrap();
            assert_eq!(
                out.entries().iter().map(|x| x.1).collect::<Vec<_>>(),
                ordinals
            );
            out.release_checked().unwrap();
            v.release_checked().unwrap();
        }
        let v = Value::Text(CheckedText::from_str("a", &mut g).unwrap());
        let stale = Descriptor {
            domain: Domain::Inverted {
                analyzer: [8; 16],
                edition: 1,
            },
            ..d
        };
        assert!(s.seek(stale, &v, &mut g, &c).is_err());
        c.store(true, core::sync::atomic::Ordering::Release);
        assert!(s.seek(d, &v, &mut g, &c).is_err());
        c.store(false, core::sync::atomic::Ordering::Release);
        v.release_checked().unwrap();
        s.release_checked().unwrap();
        for r in rows {
            r.value.release_checked().unwrap()
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
