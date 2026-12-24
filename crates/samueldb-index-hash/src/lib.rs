//! Immutable collision-prone fixture routing; exact full Text comparison.
#![forbid(unsafe_code)]
#[cfg(feature = "ix-hash-f1")]
mod selected {
    use core::sync::atomic::AtomicBool;
    use samueldb_encoding::{AdmittedCodec, BoundG1vEncoder};
    use samueldb_error::Result;
    use samueldb_index_api::*;
    use samueldb_resource::{ChargedBuffer, RequestGrant};
    use samueldb_types::{compare_keys, DeclaredType, TypeDescriptor, TypeRole, Value};
    pub struct Codec<'h, 'r> {
        pub encoder: &'r BoundG1vEncoder<'h>,
        pub admission: &'r AdmittedCodec,
        pub key: TypeDescriptor,
    }
    #[derive(Clone, Copy)]
    struct Entry {
        bucket: usize,
        digest: u64,
        index: usize,
    }
    pub struct Stage<'b, 'a> {
        base: BoundFixture<'b, 'a, Value<'a>>,
        entries: ChargedBuffer<'a, Vec<Entry>>,
        buckets: ChargedBuffer<'a, Vec<(usize, usize)>>,
        key: TypeDescriptor,
    }
    fn digest<'a>(
        codec: &Codec<'_, '_>,
        v: &Value<'a>,
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<u64> {
        text(v, g, stop)?;
        let bytes = codec
            .encoder
            .encode_scalar(codec.admission, codec.key, v, g)?;
        let out = (|| {
            let mut d = 0u64;
            for octet in bytes.as_slice() {
                step(g, stop, 1)?;
                d = d.wrapping_add(u64::from(*octet))
            }
            Ok(d)
        })();
        bytes.release_checked()?;
        out
    }
    pub fn build<'b, 'a>(
        expected: Descriptor,
        actual: Descriptor,
        ids: &[RowId],
        rows: &'b [FixtureRow<Value<'a>>],
        configuration: (usize, Codec<'_, '_>),
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Stage<'b, 'a>> {
        let (bucket_count, codec) = configuration;
        if expected.domain != Domain::HashText {
            return Err(unsupported());
        }
        if bucket_count == 0
            || codec.key.role() != TypeRole::Key
            || codec.key.declared() != DeclaredType::Text
        {
            return Err(invalid());
        }
        let count = units(bucket_count)?;
        let base = admit_fixture(expected, actual, ids, rows, g, stop)?;
        let stage = (|| {
            let mut entries = g.try_retained_vector::<Entry>(units(rows.len())?)?;
            let result = (|| {
                for &i in base.ordered_indices() {
                    let d = digest(&codec, &rows[i].value, g, stop)?;
                    entries.try_push(Entry {
                        bucket: usize::try_from(d % count).map_err(|_| exhausted())?,
                        digest: d,
                        index: i,
                    })?;
                    let mut j = entries.as_slice().len() - 1;
                    // Stable bucket partition of already row-ID ordered entries.
                    while j > 0 {
                        step(g, stop, 1)?;
                        if entries.as_slice()[j - 1].bucket <= entries.as_slice()[j].bucket {
                            break;
                        }
                        entries.as_mut_slice().swap(j - 1, j);
                        j -= 1;
                    }
                }
                Ok(())
            })();
            if let Err(e) = result {
                entries.release_checked()?;
                return Err(e);
            }
            let spans = (|| {
                let mut buckets = g.try_retained_vector::<(usize, usize)>(count)?;
                let checked = (|| {
                    let mut i = 0;
                    for bucket in 0..bucket_count {
                        step(g, stop, 1)?;
                        let first = i;
                        while i < entries.as_slice().len() {
                            step(g, stop, 1)?;
                            if entries.as_slice()[i].bucket != bucket {
                                break;
                            }
                            i += 1
                        }
                        buckets.try_push((first, i))?;
                    }
                    if i != rows.len() {
                        return Err(invalid());
                    }
                    base.current(actual, g, stop)
                })();
                if let Err(e) = checked {
                    buckets.release_checked()?;
                    return Err(e);
                }
                Ok(buckets)
            })();
            match spans {
                Ok(buckets) => Ok((entries, buckets)),
                Err(e) => {
                    entries.release_checked()?;
                    Err(e)
                }
            }
        })();
        match stage {
            Ok((entries, buckets)) => Ok(Stage {
                base,
                entries,
                buckets,
                key: codec.key,
            }),
            Err(e) => {
                base.release_checked()?;
                Err(e)
            }
        }
    }
    impl<'b, 'a> Stage<'b, 'a> {
        pub fn equal<'s>(
            &'s self,
            current: Descriptor,
            q: &Value<'a>,
            codec: Codec<'_, '_>,
            g: &mut RequestGrant<'a>,
            stop: &AtomicBool,
        ) -> Result<Candidate<'s, 'a, RowId>> {
            self.base.current(current, g, stop)?;
            if codec.key != self.key {
                return Err(denied());
            }
            let d = digest(&codec, q, g, stop)?;
            let n = units(self.buckets.as_slice().len())?;
            let i = usize::try_from(d % n).map_err(|_| exhausted())?;
            let (first, last) = self.buckets.as_slice()[i];
            let mut out = g.try_retained_vector(units(last - first)?)?;
            let checked = (|| {
                for e in &self.entries.as_slice()[first..last] {
                    step(g, stop, 1)?;
                    if e.digest == d {
                        let r = &self.base.rows()[e.index];
                        if compare_keys(self.key, &r.value, q, g)?.is_eq() {
                            out.try_push(r.id)?
                        }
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
            self.buckets
                .release_checked()
                .and(self.entries.release_checked())
                .and(self.base.release_checked())
        }
    }
}
#[cfg(feature = "ix-hash-f1")]
pub use selected::*;
