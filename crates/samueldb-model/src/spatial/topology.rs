//! Exact axis-aligned shared-edge split incidence witness, not a topology mutation.
use super::{coordinate::check, Point, Space};
use core::cmp::Ordering;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::compare_keys;
pub type Id = [u8; 16];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectedEdge {
    pub id: Id,
    pub from: Id,
    pub to: Id,
}
pub struct Vertex<'v, 'a> {
    pub id: Id,
    pub point: Point<'v, 'a>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaceBasis {
    pub id: Id,
    pub generation: u64,
}
pub struct Face<'v> {
    pub basis: FaceBasis,
    pub edges: &'v [DirectedEdge],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Forward,
    Reverse,
}
pub struct Split<'v, 'a> {
    pub space: Space,
    pub edge: DirectedEdge,
    pub a: Vertex<'v, 'a>,
    pub b: Vertex<'v, 'a>,
    pub c: Vertex<'v, 'a>,
    pub new_edges: [Id; 2],
    pub expected_faces: &'v [FaceBasis],
    pub faces: &'v [Face<'v>],
    pub complete: bool,
}
pub struct Witness<'v, 'a> {
    pub(crate) split: Split<'v, 'a>,
}
pub(crate) fn check_work(
    c: &core::sync::atomic::AtomicBool,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    check(c, g)
}
pub(crate) fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| crate::exhausted())
}
pub(crate) fn closed(
    edges: &[DirectedEdge],
    g: &mut RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    if edges.is_empty() {
        return Err(crate::invalid());
    }
    for (i, e) in edges.iter().enumerate() {
        check(c, g)?;
        if [e.id, e.from, e.to].contains(&[0; 16]) || e.to != edges[(i + 1) % edges.len()].from {
            return Err(crate::invalid());
        }
    }
    Ok(())
}
pub(crate) fn orientation(
    face: &Face<'_>,
    target: DirectedEdge,
    g: &mut RequestGrant<'_>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Orientation> {
    closed(face.edges, g, c)?;
    let mut found = None;
    for e in face.edges {
        check(c, g)?;
        if e.id == target.id {
            if found.is_some() {
                return Err(crate::invalid());
            }
            found = Some(if e.from == target.from && e.to == target.to {
                Orientation::Forward
            } else if e.from == target.to && e.to == target.from {
                Orientation::Reverse
            } else {
                return Err(crate::invalid());
            });
        }
    }
    found.ok_or_else(crate::invalid)
}
pub fn validate_split<'v, 'a>(
    split: Split<'v, 'a>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Witness<'v, 'a>> {
    check(c, g)?;
    if !split.complete
        || split.faces.is_empty()
        || split.expected_faces.len() != split.faces.len()
        || [
            split.edge.id,
            split.a.id,
            split.b.id,
            split.c.id,
            split.new_edges[0],
            split.new_edges[1],
        ]
        .contains(&[0; 16])
        || split.edge.from != split.a.id
        || split.edge.to != split.c.id
        || split.a.id == split.b.id
        || split.b.id == split.c.id
        || split.a.id == split.c.id
        || split.new_edges[0] == split.new_edges[1]
        || split.new_edges.contains(&split.edge.id)
        || [split.a.id, split.b.id, split.c.id]
            .iter()
            .any(|id| split.new_edges.contains(id))
    {
        return Err(crate::invalid());
    }
    let fixed = units(split.expected_faces.len())?
        .checked_mul(units(core::mem::size_of::<FaceBasis>())?)
        .and_then(|v| {
            v.checked_add(
                units(split.faces.len())
                    .ok()?
                    .checked_mul(units(core::mem::size_of::<Face<'_>>()).ok()?)?,
            )
        })
        .ok_or_else(crate::exhausted)?;
    let mut bytes = fixed;
    for f in split.faces {
        check(c, g)?;
        bytes = bytes
            .checked_add(
                units(f.edges.len())?
                    .checked_mul(units(core::mem::size_of::<DirectedEdge>())?)
                    .ok_or_else(crate::exhausted)?,
            )
            .ok_or_else(crate::exhausted)?;
    }
    g.check_input_bytes(bytes)?;
    for p in [&split.a.point, &split.b.point, &split.c.point] {
        p.validate(split.space, g, c)?;
    }
    let d = split.space.descriptor;
    let a = &split.a.point;
    let b = &split.b.point;
    let z = &split.c.point;
    let x = compare_keys(d, a.x, z.x, g)?;
    let y = compare_keys(d, a.y, z.y, g)?;
    let strictly =
        |ab: Ordering, bc: Ordering, az: Ordering| ab == az && bc == az && az != Ordering::Equal;
    let valid = if y == Ordering::Equal && x != Ordering::Equal {
        compare_keys(d, a.y, b.y, g)? == Ordering::Equal
            && strictly(
                compare_keys(d, a.x, b.x, g)?,
                compare_keys(d, b.x, z.x, g)?,
                x,
            )
    } else if x == Ordering::Equal && y != Ordering::Equal {
        compare_keys(d, a.x, b.x, g)? == Ordering::Equal
            && strictly(
                compare_keys(d, a.y, b.y, g)?,
                compare_keys(d, b.y, z.y, g)?,
                y,
            )
    } else {
        false
    };
    if !valid {
        return Err(crate::invalid());
    }
    for (i, (expected, f)) in split.expected_faces.iter().zip(split.faces).enumerate() {
        check(c, g)?;
        if *expected != f.basis || f.basis.id == [0; 16] {
            return Err(crate::invalid());
        }
        for old in &split.expected_faces[..i] {
            check(c, g)?;
            if old.id == expected.id {
                return Err(crate::invalid());
            }
        }
        let _ = orientation(f, split.edge, g, c)?;
        for e in f.edges {
            check(c, g)?;
            if split.new_edges.contains(&e.id)
                || split.new_edges.contains(&e.from)
                || split.new_edges.contains(&e.to)
                || e.from == split.b.id
                || e.to == split.b.id
            {
                return Err(crate::invalid());
            }
        }
    }
    check(c, g)?;
    Ok(Witness { split })
}
