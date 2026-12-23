//! All-or-none oriented split proposal over previously checked exact fixture.
use crate::spatial::topology::{
    check_work, closed, orientation, units, DirectedEdge, FaceBasis, Orientation, Witness,
};
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
pub struct ProposedFace<'a> {
    basis: FaceBasis,
    edges: ChargedBuffer<'a, Vec<DirectedEdge>>,
}
impl ProposedFace<'_> {
    pub fn basis(&self) -> FaceBasis {
        self.basis
    }
    pub fn edges(&self) -> &[DirectedEdge] {
        self.edges.as_slice()
    }
}
pub struct Proposal<'a> {
    faces: ChargedBuffer<'a, Vec<ProposedFace<'a>>>,
}
impl<'a> Proposal<'a> {
    pub fn faces(&self) -> &[ProposedFace<'a>] {
        self.faces.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        release(self.faces)
    }
}
fn release(mut faces: ChargedBuffer<'_, Vec<ProposedFace<'_>>>) -> Result<()> {
    let mut result = Ok(());
    while let Some(f) = faces.swap_remove_owned(0) {
        let r = f.edges.release_checked();
        if result.is_ok() {
            result = r;
        }
    }
    result.and(faces.release_checked())
}
pub fn propose<'a>(
    witness: Witness<'_, 'a>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Proposal<'a>> {
    check_work(c, g)?;
    let split = witness.split;
    for p in [&split.a.point, &split.b.point, &split.c.point] {
        check_work(c, g)?;
        if !p.x.same_ledger(g) || !p.y.same_ledger(g) {
            return Err(crate::denied());
        }
    }
    let mut staged = g.try_retained_vector::<ProposedFace<'a>>(units(split.faces.len())?)?;
    let result = (|| -> Result<()> {
        for (expected, f) in split.expected_faces.iter().zip(split.faces) {
            check_work(c, g)?;
            if *expected != f.basis {
                return Err(crate::invalid());
            }
            let direction = orientation(f, split.edge, g, c)?;
            let n = units(f.edges.len())?
                .checked_add(1)
                .ok_or_else(crate::exhausted)?;
            let mut edges = g.try_retained_vector(n)?;
            let built = (|| -> Result<()> {
                for e in f.edges {
                    check_work(c, g)?;
                    if e.id == split.edge.id {
                        let a = DirectedEdge {
                            id: split.new_edges[0],
                            from: split.a.id,
                            to: split.b.id,
                        };
                        let b = DirectedEdge {
                            id: split.new_edges[1],
                            from: split.b.id,
                            to: split.c.id,
                        };
                        match direction {
                            Orientation::Forward => {
                                edges.try_push(a)?;
                                edges.try_push(b)?;
                            }
                            Orientation::Reverse => {
                                edges.try_push(DirectedEdge {
                                    from: b.to,
                                    to: b.from,
                                    ..b
                                })?;
                                edges.try_push(DirectedEdge {
                                    from: a.to,
                                    to: a.from,
                                    ..a
                                })?;
                            }
                        }
                    } else {
                        edges.try_push(*e)?;
                    }
                }
                closed(edges.as_slice(), g, c)
            })();
            if let Err(e) = built {
                edges.release_checked()?;
                return Err(e);
            }
            if let Err(f) = staged.try_push_owned(ProposedFace {
                basis: f.basis,
                edges,
            }) {
                f.edges.release_checked()?;
                return Err(crate::exhausted());
            }
        }
        check_work(c, g)
    })();
    match result {
        Ok(()) => Ok(Proposal { faces: staged }),
        Err(e) => {
            release(staged)?;
            Err(e)
        }
    }
}
