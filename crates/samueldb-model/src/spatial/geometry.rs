//! Inclusive exact planar rectangle intersection and containment; no transform/provider.
use super::{coordinate::check, Point, Space};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{compare_keys, Value};
pub struct Rectangle<'v, 'a> {
    pub lower: Point<'v, 'a>,
    pub upper: Point<'v, 'a>,
}
pub enum Geometry<'v, 'a> {
    Point(&'v Point<'v, 'a>),
    Rectangle(&'v Rectangle<'v, 'a>),
}
impl<'a> Rectangle<'_, 'a> {
    fn validate(
        &self,
        space: Space,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<()> {
        self.lower.validate(space, g, cancel)?;
        self.upper.validate(space, g, cancel)?;
        if !compare_keys(space.descriptor, self.lower.x, self.upper.x, g)?.is_lt()
            || !compare_keys(space.descriptor, self.lower.y, self.upper.y, g)?.is_lt()
        {
            return Err(crate::invalid());
        }
        check(cancel, g)
    }
}
fn le<'a>(
    space: Space,
    a: &Value<'a>,
    b: &Value<'a>,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<bool> {
    check(cancel, g)?;
    Ok(!compare_keys(space.descriptor, a, b, g)?.is_gt())
}
fn contains_point<'a>(
    q: &Rectangle<'_, 'a>,
    p: &Point<'_, 'a>,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<bool> {
    let s = q.lower.space;
    let a = le(s, q.lower.x, p.x, g, cancel)?;
    let b = le(s, p.x, q.upper.x, g, cancel)?;
    let c = le(s, q.lower.y, p.y, g, cancel)?;
    let d = le(s, p.y, q.upper.y, g, cancel)?;
    check(cancel, g)?;
    Ok(a && b && c && d)
}
pub fn intersects<'a>(
    geometry: &Geometry<'_, 'a>,
    query: &Rectangle<'_, 'a>,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<bool> {
    let s = query.lower.space;
    query.validate(s, g, cancel)?;
    let result = match geometry {
        Geometry::Point(p) => {
            p.validate(s, g, cancel)?;
            contains_point(query, p, g, cancel)?
        }
        Geometry::Rectangle(r) => {
            r.validate(s, g, cancel)?;
            let a = le(s, r.lower.x, query.upper.x, g, cancel)?;
            let b = le(s, query.lower.x, r.upper.x, g, cancel)?;
            let c = le(s, r.lower.y, query.upper.y, g, cancel)?;
            let d = le(s, query.lower.y, r.upper.y, g, cancel)?;
            a && b && c && d
        }
    };
    check(cancel, g)?;
    Ok(result)
}
pub fn contained<'a>(
    geometry: &Geometry<'_, 'a>,
    query: &Rectangle<'_, 'a>,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<bool> {
    let s = query.lower.space;
    query.validate(s, g, cancel)?;
    let result = match geometry {
        Geometry::Point(p) => {
            p.validate(s, g, cancel)?;
            contains_point(query, p, g, cancel)?
        }
        Geometry::Rectangle(r) => {
            r.validate(s, g, cancel)?;
            let a = contains_point(query, &r.lower, g, cancel)?;
            let b = contains_point(query, &r.upper, g, cancel)?;
            a && b
        }
    };
    check(cancel, g)?;
    Ok(result)
}

/// Validate a supplied shape even when no pairwise match will be attempted.
pub fn validate_geometry<'a>(
    geometry: &Geometry<'_, 'a>,
    space: Space,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    match geometry {
        Geometry::Point(p) => p.validate(space, g, cancel),
        Geometry::Rectangle(r) => r.validate(space, g, cancel),
    }
}
/// Exact closed-boundary pair intersection in one explicit reviewed space.
pub fn intersects_pair<'a>(
    a: &Geometry<'_, 'a>,
    b: &Geometry<'_, 'a>,
    space: Space,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<bool> {
    validate_geometry(a, space, g, cancel)?;
    validate_geometry(b, space, g, cancel)?;
    let hit = match (a, b) {
        (Geometry::Point(p), Geometry::Point(q)) => {
            let x = compare_keys(space.descriptor, p.x, q.x, g)?.is_eq();
            let y = compare_keys(space.descriptor, p.y, q.y, g)?.is_eq();
            x && y
        }
        (_, Geometry::Rectangle(q)) => intersects(a, q, g, cancel)?,
        (Geometry::Rectangle(p), Geometry::Point(_)) => intersects(b, p, g, cancel)?,
    };
    check(cancel, g)?;
    Ok(hit)
}

#[cfg(all(
    test,
    feature = "model-fixture-verification",
    feature = "model-sp1-box-pure"
))]
#[path = "../../../../tests/integration/temporal_and_spatial_profiles.rs"]
mod verification;
