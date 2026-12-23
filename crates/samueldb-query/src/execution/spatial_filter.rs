//! Exact complete supplied planar fixture; geometry truth belongs to Model.
use crate::fixture::*;
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_model::spatial::{
    contained, intersects, validate_geometry, Geometry, Rectangle, Space,
};
use samueldb_numeric::{integer_cmp, BigInt};
use samueldb_resource::RequestGrant;
pub struct Item<'v, 'a> {
    pub row: Row<'v, 'a>,
    pub geometry: Geometry<'v, 'a>,
}
#[derive(Clone, Copy)]
pub enum SpatialPredicate {
    Intersects,
    ContainedClosed,
}
#[allow(clippy::too_many_arguments)]
pub fn filter<'a>(
    space: Space,
    query: &Rectangle<'_, 'a>,
    kind: SpatialPredicate,
    rows: &[Item<'_, 'a>],
    keys: &[&BigInt<'a>],
    decl: &[Field],
    projection: &[usize],
    residual: Option<Predicate<'_, 'a>>,
    cap: usize,
    allowed: bool,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ResultRows<'a>> {
    step(g, c)?;
    if !allowed || rows.len() != keys.len() {
        return Err(denied());
    }
    fields(decl, projection, residual, g, c)?;
    validate_geometry(&Geometry::Rectangle(query), space, g, c)?;
    let mut out = ResultRows(g.try_retained_vector(n(cap.min(rows.len()))?)?);
    for (i, r) in rows.iter().enumerate() {
        validate_row(&r.row, decl, g, c)?;
        if !keys[i].same_ledger(g)
            || !integer_cmp(r.row.key, keys[i], g)?.is_eq()
            || i > 0 && !integer_cmp(rows[i - 1].row.key, r.row.key, g)?.is_lt()
        {
            return Err(invalid());
        }
        validate_geometry(&r.geometry, space, g, c)?;
        let hit = match kind {
            SpatialPredicate::Intersects => intersects(&r.geometry, query, g, c)?,
            SpatialPredicate::ContainedClosed => contained(&r.geometry, query, g, c)?,
        };
        if hit && pass(&r.row, decl, residual, g, c)? && out.rows().len() < cap {
            append(&mut out, &r.row, projection, space.id, space.version, g, c)?;
        }
    }
    step(g, c)?;
    Ok(out)
}
