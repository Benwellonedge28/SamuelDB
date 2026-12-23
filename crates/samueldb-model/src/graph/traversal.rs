//! Iterative exact simple directed paths; two-pass count/collect, no partial list.
use super::{check, path, units, Fixture, Id, Path};
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
pub struct Paths<'a>(ChargedBuffer<'a, Vec<Path<'a>>>);
impl<'a> Paths<'a> {
    pub fn paths(&self) -> &[Path<'a>] {
        self.0.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        release(self.0)
    }
}
fn release(mut paths: ChargedBuffer<'_, Vec<Path<'_>>>) -> Result<()> {
    let mut result = Ok(());
    while let Some(p) = paths.swap_remove_owned(0) {
        let r = p.release_checked();
        if result.is_ok() {
            result = r;
        }
    }
    result.and(paths.release_checked())
}
struct Stack<'a> {
    nodes: ChargedBuffer<'a, Vec<Id>>,
    edges: ChargedBuffer<'a, Vec<Id>>,
    next: ChargedBuffer<'a, Vec<usize>>,
}
impl Stack<'_> {
    fn release(self) -> Result<()> {
        self.nodes
            .release_checked()
            .and(self.edges.release_checked())
            .and(self.next.release_checked())
    }
}
fn stack<'a>(depth: u64, g: &mut RequestGrant<'a>) -> Result<Stack<'a>> {
    let slots = depth.checked_add(1).ok_or_else(crate::exhausted)?;
    let nodes = g.try_retained_vector(slots)?;
    let edges = match g.try_retained_vector(depth) {
        Ok(v) => v,
        Err(e) => {
            nodes.release_checked()?;
            return Err(e);
        }
    };
    let next = match g.try_retained_vector(slots) {
        Ok(v) => v,
        Err(e) => {
            nodes.release_checked().and(edges.release_checked())?;
            return Err(e);
        }
    };
    Ok(Stack { nodes, edges, next })
}
#[allow(clippy::too_many_arguments)]
fn walk<'a>(
    f: &Fixture<'_, 'a>,
    order: &[usize],
    start: Id,
    target: Id,
    min: u64,
    max: u64,
    out: Option<&mut ChargedBuffer<'a, Vec<Path<'a>>>>,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<u64> {
    let mut out = out;
    let mut s = stack(max, g)?;
    let result = (|| -> Result<u64> {
        let mut count = 0u64;
        s.nodes.try_push(start)?;
        s.next.try_push(0)?;
        while !s.nodes.as_slice().is_empty() {
            check(cancel, g)?;
            let depth = units(s.edges.as_slice().len())?;
            let i = s.nodes.as_slice().len() - 1;
            let at = s.nodes.as_slice()[i];
            if at == target {
                if depth >= min {
                    count = count.checked_add(1).ok_or_else(crate::exhausted)?;
                    if let Some(output) = out.as_deref_mut() {
                        let p = path::copy(s.nodes.as_slice(), s.edges.as_slice(), g, cancel)?;
                        if let Err(p) = output.try_push_owned(p) {
                            p.release_checked()?;
                            return Err(crate::exhausted());
                        }
                    }
                }
                s.next.as_mut_slice()[i] = order.len();
            }
            let next = s.next.as_slice()[i];
            if depth == max || next == order.len() {
                s.nodes.swap_remove_owned(i);
                s.next.swap_remove_owned(i);
                if i > 0 {
                    s.edges.swap_remove_owned(i - 1);
                }
                continue;
            }
            s.next.as_mut_slice()[i] = next.checked_add(1).ok_or_else(crate::exhausted)?;
            let e = f.edges.get(order[next]).ok_or_else(crate::invalid)?;
            if e.from != at {
                continue;
            }
            let mut seen = false;
            for n in s.nodes.as_slice() {
                check(cancel, g)?;
                seen |= *n == e.to;
            }
            if seen {
                continue;
            }
            s.nodes.try_push(e.to)?;
            s.edges.try_push(e.id)?;
            s.next.try_push(0)?;
        }
        check(cancel, g)?;
        Ok(count)
    })();
    let dispose = s.release();
    result.and_then(|n| dispose.map(|()| n))
}
pub fn enumerate<'a>(
    f: &Fixture<'_, 'a>,
    start: Id,
    target: Id,
    min: u64,
    max: u64,
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<Paths<'a>> {
    f.validate(g, cancel)?;
    if min > max || !f.node(start, g, cancel)? || !f.node(target, g, cancel)? {
        return Err(crate::invalid());
    }
    let cap = max.min(
        units(f.nodes.len())?
            .checked_sub(1)
            .ok_or_else(crate::invalid)?,
    );
    let mut order = g.try_retained_vector::<usize>(units(f.edges.len())?)?;
    let result = (|| -> Result<Paths<'a>> {
        for i in 0..f.edges.len() {
            check(cancel, g)?;
            order.try_push(i)?;
            let mut j = i;
            while j > 0 {
                check(cancel, g)?;
                let a = f.edges[order.as_slice()[j - 1]];
                let b = f.edges[order.as_slice()[j]];
                if (a.id, a.to) <= (b.id, b.to) {
                    break;
                }
                g.consume_work(1)?;
                order.as_mut_slice().swap(j - 1, j);
                j -= 1;
            }
        }
        let count = walk(
            f,
            order.as_slice(),
            start,
            target,
            min,
            cap,
            None,
            g,
            cancel,
        )?;
        let mut out = g.try_retained_vector(count)?;
        let fill = walk(
            f,
            order.as_slice(),
            start,
            target,
            min,
            cap,
            Some(&mut out),
            g,
            cancel,
        )
        .and_then(|n| {
            if n == count && units(out.as_slice().len())? == count {
                check(cancel, g)
            } else {
                Err(crate::invalid())
            }
        });
        match fill {
            Ok(()) => Ok(Paths(out)),
            Err(e) => {
                release(out)?;
                Err(e)
            }
        }
    })();
    let dispose = order.release_checked();
    match result {
        Ok(v) => {
            if let Err(e) = dispose.and_then(|()| check(cancel, g)) {
                v.release_checked()?;
                return Err(e);
            }
            Ok(v)
        }
        Err(e) => {
            dispose?;
            Err(e)
        }
    }
}

#[cfg(all(
    test,
    feature = "model-fixture-verification",
    feature = "model-graph1-path-pure"
))]
#[path = "../../../../tests/integration/document_graph_authority.rs"]
mod verification;
