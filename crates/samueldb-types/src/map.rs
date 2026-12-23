//! COLLECTION-LOCAL1 immutable raw UTF-8 Text-key scalar map. No generic map
//! wire tag, hash identity, normalization or implicit duplicate replacement.
#[cfg(feature = "types-collection-local1")]
use crate::{array::scalar, CheckedText, Presence, TypeDescriptor, TypeRole, Value};
#[cfg(feature = "types-collection-local1")]
use core::cmp::Ordering;
#[cfg(feature = "types-collection-local1")]
use samueldb_core::{ChargedBuffer, RequestGrant};
#[cfg(feature = "types-collection-local1")]
use samueldb_error::Result;
#[cfg(feature = "types-collection-local1")]
struct Entry<'a> {
    key: CheckedText<'a>,
    value: Value<'a>,
}
#[cfg(feature = "types-collection-local1")]
impl Entry<'_> {
    fn release_checked(self) -> Result<()> {
        self.key.release_checked().and(self.value.release_checked())
    }
}
#[cfg(feature = "types-collection-local1")]
struct MapText<'a> {
    descriptor: TypeDescriptor,
    entries: ChargedBuffer<'a, Vec<Entry<'a>>>,
}
#[cfg(feature = "types-collection-local1")]
fn search(
    entries: &[Entry<'_>],
    key: &CheckedText<'_>,
    g: &mut RequestGrant<'_>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<core::result::Result<usize, usize>> {
    let mut lo = 0;
    let mut hi = entries.len();
    while lo < hi {
        ck()?;
        g.consume_work(1)?;
        let mid = lo + (hi - lo) / 2;
        let a = entries[mid].key.as_bytes();
        let b = key.as_bytes();
        g.consume_work(crate::units(a.len().min(b.len()))?)?;
        match a.cmp(b) {
            Ordering::Equal => return Ok(Ok(mid)),
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
        }
    }
    Ok(Err(lo))
}
#[cfg(feature = "types-collection-local1")]
fn dispose(mut entries: ChargedBuffer<'_, Vec<Entry<'_>>>) -> Result<()> {
    let mut r = Ok(());
    while let Some(e) = entries.swap_remove_owned(0) {
        r = r.and(e.release_checked())
    }
    r.and(entries.release_checked())
}
#[cfg(feature = "types-collection-local1")]
impl<'a> MapText<'a> {
    fn new(
        desc: TypeDescriptor,
        input: &[(&CheckedText<'_>, &Value<'_>)],
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        if desc.role() == TypeRole::Key {
            return Err(crate::unsupported());
        }
        for (_, v) in input {
            ck()?;
            scalar(desc, v, g)?
        }
        let mut entries = g.try_retained_vector(crate::units(input.len())?)?;
        let staged = (|| {
            for (k, v) in input {
                let i = search(entries.as_slice(), k, g, ck)?
                    .err()
                    .ok_or_else(crate::invalid)?;
                g.consume_work(crate::units(entries.as_slice().len() - i)?)?;
                let key = k.copy_charged(g)?;
                let value = match v.copy_charged(g) {
                    Ok(v) => v,
                    Err(e) => {
                        key.release_checked()?;
                        return Err(e);
                    }
                };
                if let Err(e) = entries.try_push_owned(Entry { key, value }) {
                    e.release_checked()?;
                    return Err(crate::exhausted());
                }
                entries.as_mut_slice()[i..].rotate_right(1);
            }
            ck()
        })();
        if let Err(e) = staged {
            dispose(entries)?;
            return Err(e);
        }
        Ok(Self {
            descriptor: desc,
            entries,
        })
    }
    fn get(
        &self,
        key: &CheckedText<'_>,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Presence<&Value<'a>>> {
        ck()?;
        let result = match search(self.entries.as_slice(), key, g, ck)? {
            Ok(i) => {
                let value = &self.entries.as_slice()[i].value;
                scalar(self.descriptor, value, g)?;
                Presence::Present(value)
            }
            Err(_) => Presence::Missing,
        };
        ck()?;
        Ok(result)
    }
    fn release_checked(self) -> Result<()> {
        dispose(self.entries)
    }
}

/// Deterministic binary search of already checked exact raw UTF-8 names.
#[cfg(feature = "doc1-typed")]
pub(super) fn doc_find<T>(
    entries: &[T],
    key: &crate::CheckedText<'_>,
    name: impl Fn(&T) -> &crate::CheckedText<'_>,
    g: &mut samueldb_core::RequestGrant<'_>,
) -> samueldb_error::Result<core::result::Result<usize, usize>> {
    let mut lo = 0;
    let mut hi = entries.len();
    while lo < hi {
        g.consume_work(1)?;
        let mid = lo + (hi - lo) / 2;
        let a = name(&entries[mid]).as_bytes();
        let b = key.as_bytes();
        g.consume_work(crate::units(a.len().min(b.len()))?)?;
        match a.cmp(b) {
            core::cmp::Ordering::Less => lo = mid + 1,
            core::cmp::Ordering::Greater => hi = mid,
            core::cmp::Ordering::Equal => return Ok(Ok(mid)),
        }
    }
    Ok(Err(lo))
}
