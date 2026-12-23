//! Complete exact canonical COO fixture validation then binary search; never dense allocation.
use super::{check, extent, integer, shape::ExactShape};
use core::cmp::Ordering;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{compare_keys, Value};
pub struct Entry<'v, 'a> {
    pub coordinate: &'v [Value<'a>],
    pub value: &'v Value<'a>,
}
pub struct CooFixture<'v, 'a> {
    pub provenance: [u8; 16],
    pub shape: ExactShape<'v, 'a>,
    pub fill: &'v Value<'a>,
    pub entries: &'v [Entry<'v, 'a>],
    pub complete: bool,
}
impl<'v, 'a> CooFixture<'v, 'a> {
    fn compare(
        &self,
        a: &[Value<'a>],
        b: &[Value<'a>],
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<Ordering> {
        if a.len() != b.len() {
            return Err(crate::invalid());
        }
        for (x, y) in a.iter().zip(b) {
            check(cancel, g)?;
            let ord = compare_keys(self.shape.descriptor, x, y, g)?;
            if ord != Ordering::Equal {
                return Ok(ord);
            }
        }
        Ok(Ordering::Equal)
    }
    pub(super) fn lookup(
        &self,
        coordinate: &[Value<'a>],
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<&'v Value<'a>> {
        check(cancel, g)?;
        if !self.complete || self.provenance == [0; 16] {
            return Err(crate::invalid());
        }
        self.shape.validate(g, cancel)?;
        self.shape.coordinate(coordinate, g, cancel)?;
        integer(self.shape.descriptor, self.fill, g, cancel)?;
        extent::<Entry<'_, '_>>(self.entries.len(), g)?;
        let mut prior = None;
        for entry in self.entries {
            self.shape.coordinate(entry.coordinate, g, cancel)?;
            integer(self.shape.descriptor, entry.value, g, cancel)?;
            if compare_keys(self.shape.descriptor, entry.value, self.fill, g)? == Ordering::Equal {
                return Err(crate::invalid());
            }
            if let Some(p) = prior {
                if self.compare(p, entry.coordinate, g, cancel)? != Ordering::Less {
                    return Err(crate::invalid());
                }
            }
            prior = Some(entry.coordinate);
        }
        let mut low = 0;
        let mut high = self.entries.len();
        while low < high {
            check(cancel, g)?;
            let m = low + (high - low) / 2;
            match self.compare(self.entries[m].coordinate, coordinate, g, cancel)? {
                Ordering::Less => low = m + 1,
                Ordering::Greater => high = m,
                Ordering::Equal => {
                    check(cancel, g)?;
                    return Ok(self.entries[m].value);
                }
            }
        }
        check(cancel, g)?;
        Ok(self.fill)
    }
}

#[cfg(all(
    test,
    feature = "model-fixture-verification",
    feature = "model-coo1-lookup-pure"
))]
#[path = "../../../../tests/integration/sparse_views_and_ocr_exports.rs"]
mod verification;
