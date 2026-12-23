//! Fully supplied ordered observation set. Charged retained candidate, no source access.
use super::{
    check, valid, validate_measurement, validate_provenance, Id, Measurement, Provenance,
    ProvenanceInput, QuantityContext, QuantityInput, Source,
};
use core::sync::atomic::AtomicBool;
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DatasetDescriptor {
    pub scope: Id,
    pub identity: Id,
    pub version: u64,
    pub quantity: QuantityContext,
    pub count: u64,
}
pub struct Observation<'v, 'a> {
    pub identity: Id,
    pub sequence: u64,
    pub quantity: QuantityInput<'v, 'a>,
    pub provenance: ProvenanceInput,
}
pub struct ValidatedObservation<'v, 'a> {
    pub identity: Id,
    pub sequence: u64,
    pub quantity: Measurement<'v, 'a>,
    pub provenance: Provenance,
}
pub struct Dataset<'v, 'a> {
    descriptor: DatasetDescriptor,
    rows: ChargedBuffer<'a, Vec<ValidatedObservation<'v, 'a>>>,
}
impl<'v, 'a> Dataset<'v, 'a> {
    pub fn descriptor(&self) -> DatasetDescriptor {
        self.descriptor
    }
    pub fn rows(&self) -> &[ValidatedObservation<'v, 'a>] {
        self.rows.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows.release_checked()
    }
}
pub fn assemble<'v, 'a>(
    expected: DatasetDescriptor,
    actual: DatasetDescriptor,
    sources: &[Source],
    rows: &'v [Observation<'v, 'a>],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Dataset<'v, 'a>> {
    check(c, g)?;
    if expected != actual
        || !valid(expected.scope)
        || !valid(expected.identity)
        || u64::try_from(rows.len()).map_err(|_| crate::exhausted())? != expected.count
    {
        return Err(crate::invalid());
    }
    for (i, s) in sources.iter().enumerate() {
        check(c, g)?;
        if s.scope != expected.scope || !valid(s.identity) || !valid(s.artifact) {
            return Err(crate::invalid());
        }
        for p in &sources[..i] {
            check(c, g)?;
            if p.identity == s.identity && p.epoch == s.epoch {
                return Err(crate::invalid());
            }
        }
    }
    let mut out = g.try_retained_vector(expected.count)?;
    let result = (|| {
        let mut previous = None;
        for row in rows {
            check(c, g)?;
            if previous.is_some_and(|v| v >= row.sequence) || !valid(row.identity) {
                return Err(crate::invalid());
            }
            previous = Some(row.sequence);
            for old in out.as_slice() {
                check(c, g)?;
                let old: &ValidatedObservation<'_, '_> = old;
                if old.identity == row.identity {
                    return Err(crate::invalid());
                }
            }
            let mut source = None;
            for s in sources {
                check(c, g)?;
                if *s == row.provenance.source {
                    source = Some(*s)
                }
            }
            let provenance = validate_provenance(
                source.ok_or_else(crate::invalid)?,
                row.identity,
                row.sequence,
                row.provenance,
                g,
                c,
            )?;
            let quantity = validate_measurement(
                expected.quantity,
                QuantityInput {
                    context: row.quantity.context,
                    magnitude: row.quantity.magnitude,
                    lower: row.quantity.lower,
                    upper: row.quantity.upper,
                },
                g,
                c,
            )?;
            out.try_push_owned(ValidatedObservation {
                identity: row.identity,
                sequence: row.sequence,
                quantity,
                provenance,
            })
            .map_err(|_| crate::exhausted())?;
        }
        check(c, g)
    })();
    if let Err(e) = result {
        out.release_checked()?;
        return Err(e);
    }
    Ok(Dataset {
        descriptor: expected,
        rows: out,
    })
}

#[cfg(all(
    test,
    feature = "model-fixture-verification",
    feature = "model-sci1-observation-pure"
))]
#[path = "../../../../tests/integration/scientific_descriptors.rs"]
mod verification;
