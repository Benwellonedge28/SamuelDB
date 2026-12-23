//! Exact map from each target field to original source position.
use crate::{invalid, Fixture, Result, Work};
pub(crate) fn source_index(f: &Fixture<'_>, target: u64, w: &mut Work<'_>) -> Result<usize> {
    let mut source = None;
    for m in f.mapping {
        w.step()?;
        if m.target == target && source.replace(m.source).is_some() {
            return Err(invalid());
        }
    }
    let source = source.ok_or_else(invalid)?;
    let mut idx = None;
    for (i, field) in f.source_fields.iter().enumerate() {
        w.step()?;
        if field.id == source && idx.replace(i).is_some() {
            return Err(invalid());
        }
    }
    idx.ok_or_else(invalid)
}
pub(crate) fn map(f: &Fixture<'_>, out: &mut [usize], w: &mut Work<'_>) -> Result<()> {
    for (j, t) in f.target_fields.iter().enumerate() {
        let idx = source_index(f, t.id, w)?;
        for p in out.get(..j).ok_or_else(invalid)? {
            w.step()?;
            if *p == idx {
                return Err(invalid());
            }
        }
        *out.get_mut(j).ok_or_else(invalid)? = idx;
    }
    Ok(())
}
