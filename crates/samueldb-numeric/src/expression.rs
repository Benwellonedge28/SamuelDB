//! Exact original-graph forward AD. No normalized graph evaluation, parser,
//! dynamic callable, public derivative or persistence.
use crate::{
    precision,
    symbolic::{self, Binding, Graph, Node, Op, Rat, Symbol},
    BigInt,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
struct Pair<'a> {
    value: Rat<'a>,
    tangent: Rat<'a>,
}
impl Pair<'_> {
    fn release_checked(self) -> Result<()> {
        self.value
            .release_checked()
            .and(self.tangent.release_checked())
    }
}
struct Derivative<'s, 'a> {
    source: Symbol,
    edition: u64,
    variable: Symbol,
    graph: &'s Graph<'s, 'a>,
    pair: Pair<'a>,
}
impl Derivative<'_, '_> {
    fn release_checked(self) -> Result<()> {
        self.pair.release_checked()
    }
}
fn unit<'a>(n: u64, g: &mut RequestGrant<'a>) -> Result<Rat<'a>> {
    let numerator = BigInt::from_u64(n, g)?;
    let d = match BigInt::from_u64(1, g) {
        Ok(d) => d,
        Err(e) => {
            numerator.release_checked()?;
            return Err(e);
        }
    };
    Rat::from_canonical_parts(numerator, d, g)
}
fn two_products<'a>(
    a: &Pair<'_>,
    b: &Pair<'_>,
    subtract: bool,
    g: &mut RequestGrant<'a>,
) -> Result<Rat<'a>> {
    let x = a.tangent.mul(&b.value, g)?;
    let y = match a.value.mul(&b.tangent, g) {
        Ok(v) => v,
        Err(e) => {
            x.release_checked()?;
            return Err(e);
        }
    };
    let r = symbolic::apply(if subtract { Op::Subtract } else { Op::Add }, &x, &y, g);
    x.release_checked().and(y.release_checked())?;
    r
}
fn tangent<'a>(op: Op, a: &Pair<'_>, b: &Pair<'_>, g: &mut RequestGrant<'a>) -> Result<Rat<'a>> {
    match op {
        Op::Add | Op::Subtract => symbolic::apply(op, &a.tangent, &b.tangent, g),
        Op::Multiply => two_products(a, b, false, g),
        Op::Divide => {
            let n = two_products(a, b, true, g)?;
            let d = match b.value.mul(&b.value, g) {
                Ok(v) => v,
                Err(e) => {
                    n.release_checked()?;
                    return Err(e);
                }
            };
            let r = n.div(&d, g);
            n.release_checked().and(d.release_checked())?;
            r
        }
    }
}
fn evaluate<'s, 'a>(
    graph: &'s Graph<'s, 'a>,
    env: &[Binding<'s, 'a>],
    variable: Symbol,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<Derivative<'s, 'a>> {
    let order = symbolic::validate(graph, env, true, g, ck)?;
    let mut seen = false;
    for b in env {
        g.consume_work(1)?;
        seen |= b.id == variable
    }
    if !seen {
        return Err(precision::invalid());
    }
    let mut refs = symbolic::filled(graph.nodes.len(), 0usize, g)?;
    for node in graph.nodes {
        if let Node::Operator(_, ch) = node {
            for &i in *ch {
                g.consume_work(1)?;
                refs.as_mut_slice()[i] = refs.as_slice()[i]
                    .checked_add(1)
                    .ok_or_else(precision::overflow)?
            }
        }
    }
    let mut pairs =
        g.try_retained_vector::<Option<Pair<'a>>>(precision::units(graph.nodes.len())?)?;
    for _ in graph.nodes {
        pairs
            .try_push_owned(None)
            .map_err(|_| precision::exhausted())?;
    }
    let result = (|| {
        for &i in order.as_slice() {
            ck()?;
            let (value, derivative) = match &graph.nodes[i] {
                Node::Literal(v) => (symbolic::copy_rat(v, g, false)?, unit(0, g)),
                Node::Symbol(id) => {
                    let mut found = None;
                    for b in env {
                        g.consume_work(1)?;
                        if b.id == *id {
                            found = Some(b.value)
                        }
                    }
                    (
                        symbolic::copy_rat(found.ok_or_else(precision::invalid)?, g, false)?,
                        unit(u64::from(*id == variable), g),
                    )
                }
                Node::Operator(op, ch) => {
                    let a = pairs.as_slice()[ch[0]]
                        .as_ref()
                        .ok_or_else(precision::corrupt)?;
                    let b = pairs.as_slice()[ch[1]]
                        .as_ref()
                        .ok_or_else(precision::corrupt)?;
                    if *op == Op::Divide && b.value.numerator().is_zero() {
                        return Err(precision::division_zero());
                    }
                    let v = symbolic::apply(*op, &a.value, &b.value, g)?;
                    (v, ck().and_then(|()| tangent(*op, a, b, g)))
                }
            };
            let derivative = match derivative {
                Ok(v) => v,
                Err(e) => {
                    value.release_checked()?;
                    return Err(e);
                }
            };
            pairs.as_mut_slice()[i] = Some(Pair {
                value,
                tangent: derivative,
            });
            if let Node::Operator(_, ch) = &graph.nodes[i] {
                for &child in *ch {
                    g.consume_work(1)?;
                    let v = &mut refs.as_mut_slice()[child];
                    *v = v.checked_sub(1).ok_or_else(precision::corrupt)?;
                    if *v == 0 {
                        pairs.as_mut_slice()[child]
                            .take()
                            .ok_or_else(precision::corrupt)?
                            .release_checked()?
                    }
                }
            }
        }
        ck()?;
        pairs.as_mut_slice()[graph.root]
            .take()
            .ok_or_else(precision::corrupt)
    })();
    let mut disposal = Ok(());
    for slot in pairs.as_mut_slice() {
        if let Some(p) = slot.take() {
            disposal = disposal.and(p.release_checked());
        }
    }
    disposal
        .and(pairs.release_checked())
        .and(refs.release_checked())
        .and(order.release_checked())?;
    Ok(Derivative {
        source: graph.source,
        edition: graph.edition,
        variable,
        graph,
        pair: result?,
    })
}
#[cfg(all(test, feature = "numeric-dag-ad-local1"))]
#[path = "../../../tests/integration/rounded_symbolic_and_ad.rs"]
mod rounded_symbolic_and_ad;
