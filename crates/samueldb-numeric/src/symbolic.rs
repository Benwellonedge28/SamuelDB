//! DAG-AD-LOCAL1 exact private graph validation and structural normalization.
//! No public symbolic parser, wire codec, registry, hash identity or evaluation.
use crate::{precision, BigInt, BigRational, Sign};
use core::cmp::Ordering;
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub(super) type Rat<'a> = BigRational<'a>;
type Buf<'a, T> = ChargedBuffer<'a, Vec<T>>;
pub(super) type Symbol = [u8; 16];
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Op {
    Add,
    Subtract,
    Multiply,
    Divide,
}
impl Op {
    fn tag(self) -> u8 {
        match self {
            Self::Add => 2,
            Self::Subtract => 3,
            Self::Multiply => 4,
            Self::Divide => 5,
        }
    }
    fn commutative(self) -> bool {
        matches!(self, Self::Add | Self::Multiply)
    }
}
pub(super) enum Node<'s, 'a> {
    Literal(&'s Rat<'a>),
    Symbol(Symbol),
    Operator(Op, &'s [usize]),
}
pub(super) struct Graph<'s, 'a> {
    pub source: Symbol,
    pub edition: u64,
    pub nodes: &'s [Node<'s, 'a>],
    pub root: usize,
}
pub(super) struct Binding<'s, 'a> {
    pub source: Symbol,
    pub edition: u64,
    pub id: Symbol,
    pub value: &'s Rat<'a>,
}
pub(super) fn copy_rat<'a>(v: &Rat<'_>, g: &mut RequestGrant<'a>, negate: bool) -> Result<Rat<'a>> {
    let mut n = v.numerator().copy_charged(g)?;
    if negate {
        let s = n.sign().negated();
        n = n.with_sign(s)?
    }
    let d = match v.denominator().copy_charged(g) {
        Ok(d) => d,
        Err(e) => {
            n.release_checked()?;
            return Err(e);
        }
    };
    Rat::from_canonical_parts(n, d, g)
}
pub(super) fn apply<'a>(
    op: Op,
    a: &Rat<'_>,
    b: &Rat<'_>,
    g: &mut RequestGrant<'a>,
) -> Result<Rat<'a>> {
    match op {
        Op::Add => a.add(b, g),
        Op::Multiply => a.mul(b, g),
        Op::Divide => a.div(b, g),
        Op::Subtract => {
            let neg = copy_rat(b, g, true)?;
            let out = a.add(&neg, g);
            neg.release_checked()?;
            out
        }
    }
}
fn children<'s>(n: &Node<'s, '_>) -> &'s [usize] {
    match n {
        Node::Operator(_, ch) => ch,
        _ => &[],
    }
}
pub(super) fn filled<'a, T: Copy>(
    len: usize,
    value: T,
    g: &mut RequestGrant<'a>,
) -> Result<Buf<'a, T>> {
    let mut out = g.try_retained_vector(precision::units(len)?)?;
    precision::work(g, len)?;
    for _ in 0..len {
        out.try_push(value)?
    }
    Ok(out)
}
fn push<'a, T>(out: &mut Buf<'a, T>, v: T) -> Result<()> {
    out.try_push_owned(v).map_err(|_| precision::exhausted())
}
// Deterministic DFS: stack frame advances only after charged edge inspection;
// no recursion or native-stack depth assumption.
pub(super) fn validate<'a>(
    graph: &Graph<'_, '_>,
    env: &[Binding<'_, '_>],
    binary: bool,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<Buf<'a, usize>> {
    ck()?;
    let n = graph.nodes.len();
    if graph.source == [0; 16] || graph.edition == 0 || graph.root >= n {
        return Err(precision::invalid());
    }
    for (i, b) in env.iter().enumerate() {
        ck()?;
        g.consume_work(1)?;
        if b.id == [0; 16] || b.source != graph.source || b.edition != graph.edition {
            return Err(precision::invalid());
        }
        for previous in &env[..i] {
            g.consume_work(1)?;
            if previous.id == b.id {
                return Err(precision::invalid());
            }
        }
    }
    let mut used = filled(env.len(), false, g)?;
    for node in graph.nodes {
        ck()?;
        g.consume_work(1)?;
        match node {
            Node::Literal(_) => {}
            Node::Symbol(id) => {
                let mut found = None;
                for (i, b) in env.iter().enumerate() {
                    g.consume_work(1)?;
                    if b.id == *id {
                        found = Some(i)
                    }
                }
                let i = found.ok_or_else(precision::invalid)?;
                used.as_mut_slice()[i] = true;
            }
            Node::Operator(op, ch) => {
                if (binary || !op.commutative()) && ch.len() != 2
                    || op.commutative() && ch.len() < 2
                {
                    return Err(precision::invalid());
                }
                for &i in *ch {
                    g.consume_work(1)?;
                    if i >= n {
                        return Err(precision::invalid());
                    }
                }
            }
        }
    }
    for &v in used.as_slice() {
        g.consume_work(1)?;
        if !v {
            return Err(precision::invalid());
        }
    }
    used.release_checked()?;
    let mut colour = filled(n, 0u8, g)?;
    let mut stack = g.try_retained_vector(precision::units(n)?)?;
    let mut order = g.try_retained_vector(precision::units(n)?)?;
    colour.as_mut_slice()[graph.root] = 1;
    push(&mut stack, (graph.root, 0usize))?;
    while let Some((index, next)) = stack.as_slice().last().copied() {
        ck()?;
        g.consume_work(1)?;
        let ch = children(&graph.nodes[index]);
        if next == ch.len() {
            let len = stack.as_slice().len();
            stack.truncate(len - 1);
            colour.as_mut_slice()[index] = 2;
            push(&mut order, index)?;
            continue;
        }
        let i = ch[next];
        let len = stack.as_slice().len();
        stack.as_mut_slice()[len - 1].1 = next.checked_add(1).ok_or_else(precision::overflow)?;
        match colour.as_slice()[i] {
            0 => {
                colour.as_mut_slice()[i] = 1;
                push(&mut stack, (i, 0))?
            }
            1 => return Err(precision::invalid()),
            2 => {}
            _ => return Err(precision::corrupt()),
        }
    }
    if order.as_slice().len() != n {
        return Err(precision::invalid());
    }
    colour.release_checked()?;
    stack.release_checked()?;
    ck()?;
    Ok(order)
}
// Fixed inline carrier; variable buffers remain Resource-owned.
#[allow(clippy::large_enum_variant)]
enum Kind<'a> {
    Literal(Rat<'a>),
    Symbol(Symbol),
    Operator(Op, Buf<'a, usize>),
}
struct Staged<'a> {
    kind: Kind<'a>,
    key: Buf<'a, u8>,
    total: bool,
}
impl Staged<'_> {
    fn release_checked(self) -> Result<()> {
        let k = match self.kind {
            Kind::Literal(v) => v.release_checked(),
            Kind::Symbol(_) => Ok(()),
            Kind::Operator(_, ch) => ch.release_checked(),
        };
        k.and(self.key.release_checked())
    }
}
pub(super) struct Canonical<'a> {
    nodes: Buf<'a, Staged<'a>>,
}
impl Canonical<'_> {
    pub(super) fn root_key(&self) -> &[u8] {
        self.nodes
            .as_slice()
            .last()
            .map_or(&[], |n| n.key.as_slice())
    }
    pub(super) fn recanonicalize<'a>(
        &self,
        source: Symbol,
        edition: u64,
        env: &[Binding<'_, '_>],
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Canonical<'a>> {
        let mut nodes = g.try_retained_vector(precision::units(self.nodes.as_slice().len())?)?;
        for item in self.nodes.as_slice() {
            ck()?;
            g.consume_work(1)?;
            let node = match &item.kind {
                Kind::Literal(v) => Node::Literal(v),
                Kind::Symbol(id) => Node::Symbol(*id),
                Kind::Operator(op, ch) => Node::Operator(*op, ch.as_slice()),
            };
            push(&mut nodes, node)?
        }
        let root = nodes
            .as_slice()
            .len()
            .checked_sub(1)
            .ok_or_else(precision::corrupt)?;
        let graph = Graph {
            source,
            edition,
            nodes: nodes.as_slice(),
            root,
        };
        let result = canonicalize(&graph, env, g, ck);
        nodes.release_checked()?;
        result
    }
    pub(super) fn release_checked(mut self) -> Result<()> {
        let mut r = Ok(());
        while let Some(node) = self.nodes.swap_remove_owned(0) {
            r = r.and(node.release_checked())
        }
        r.and(self.nodes.release_checked())
    }
}
fn add(a: usize, b: usize) -> Result<usize> {
    a.checked_add(b).ok_or_else(precision::overflow)
}
fn uleb_len(mut n: usize) -> usize {
    let mut size = 1;
    while n >= 128 {
        n >>= 7;
        size += 1
    }
    size
}
fn uleb(mut n: usize, out: &mut Buf<'_, u8>, g: &mut RequestGrant<'_>) -> Result<()> {
    loop {
        g.consume_work(1)?;
        let b = (n & 127) as u8;
        n >>= 7;
        out.try_push(b | if n != 0 { 128 } else { 0 })?;
        if n == 0 {
            return Ok(());
        }
    }
}
fn magnitude(v: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<usize> {
    g.consume_work(1)?;
    match v.limbs().last() {
        None => Ok(0),
        Some(top) => v
            .limbs()
            .len()
            .checked_sub(1)
            .and_then(|n| n.checked_mul(4))
            .and_then(|n| n.checked_add((32 - top.leading_zeros()).div_ceil(8) as usize))
            .ok_or_else(precision::overflow),
    }
}
fn int_len(v: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<usize> {
    let n = magnitude(v, g)?;
    add(add(1, uleb_len(n))?, n)
}
fn put_byte(out: &mut Buf<'_, u8>, v: u8, g: &mut RequestGrant<'_>) -> Result<()> {
    g.consume_work(1)?;
    out.try_push(v)
}
fn int_key(v: &BigInt<'_>, out: &mut Buf<'_, u8>, g: &mut RequestGrant<'_>) -> Result<()> {
    let n = magnitude(v, g)?;
    put_byte(
        out,
        match v.sign() {
            Sign::Zero => 0,
            Sign::Positive => 1,
            Sign::Negative => 2,
        },
        g,
    )?;
    uleb(n, out, g)?;
    let mut skip = (4 - n % 4) % 4;
    for limb in v.limbs().iter().rev() {
        for &b in &limb.to_be_bytes()[skip..] {
            put_byte(out, b, g)?
        }
        skip = 0
    }
    Ok(())
}
fn at<'s, 'a>(stage: &'s [Option<Staged<'a>>], i: usize) -> Result<&'s Staged<'a>> {
    stage
        .get(i)
        .and_then(Option::as_ref)
        .ok_or_else(precision::corrupt)
}
fn key<'a>(
    kind: &Kind<'a>,
    stage: &[Option<Staged<'a>>],
    g: &mut RequestGrant<'a>,
) -> Result<Buf<'a, u8>> {
    let size = match kind {
        Kind::Literal(v) => add(
            add(1, int_len(v.numerator(), g)?)?,
            int_len(v.denominator(), g)?,
        )?,
        Kind::Symbol(_) => 17,
        Kind::Operator(_, ch) => {
            let mut n = add(1, uleb_len(ch.as_slice().len()))?;
            for &i in ch.as_slice() {
                let len = at(stage, i)?.key.as_slice().len();
                n = add(n, add(uleb_len(len), len)?)?
            }
            n
        }
    };
    let mut out = g.try_retained_vector(precision::units(size)?)?;
    match kind {
        Kind::Literal(v) => {
            put_byte(&mut out, 0, g)?;
            int_key(v.numerator(), &mut out, g)?;
            int_key(v.denominator(), &mut out, g)?
        }
        Kind::Symbol(id) => {
            put_byte(&mut out, 1, g)?;
            for &b in id {
                put_byte(&mut out, b, g)?
            }
        }
        Kind::Operator(op, ch) => {
            put_byte(&mut out, op.tag(), g)?;
            uleb(ch.as_slice().len(), &mut out, g)?;
            for &i in ch.as_slice() {
                let k = at(stage, i)?.key.as_slice();
                uleb(k.len(), &mut out, g)?;
                for &b in k {
                    put_byte(&mut out, b, g)?
                }
            }
        }
    }
    if out.as_slice().len() != size {
        return Err(precision::corrupt());
    }
    Ok(out)
}
fn compare(a: &[u8], b: &[u8], g: &mut RequestGrant<'_>) -> Result<Ordering> {
    precision::work(g, a.len().min(b.len()))?;
    Ok(a.cmp(b))
}
fn normalized<'a>(
    node: &Node<'_, '_>,
    stage: &[Option<Staged<'a>>],
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<Staged<'a>> {
    ck()?;
    let (kind, total) = match node {
        Node::Literal(v) => (Kind::Literal(copy_rat(v, g, false)?), true),
        Node::Symbol(id) => (Kind::Symbol(*id), true),
        Node::Operator(op, children) => {
            let mut all_literals = true;
            let mut total = *op != Op::Divide;
            for &i in *children {
                g.consume_work(1)?;
                let child = at(stage, i)?;
                total &= child.total;
                all_literals &= matches!(child.kind, Kind::Literal(_));
            }
            // Literal-only division by zero is deliberately inert; all other
            // literal folds must succeed exactly or refuse the whole normalization.
            if all_literals {
                let valid_div = if *op == Op::Divide {
                    let Kind::Literal(v) = &at(stage, children[1])?.kind else {
                        return Err(precision::corrupt());
                    };
                    !v.numerator().is_zero()
                } else {
                    true
                };
                if valid_div {
                    let Kind::Literal(first) = &at(stage, children[0])?.kind else {
                        return Err(precision::corrupt());
                    };
                    let mut v = copy_rat(first, g, false)?;
                    for &i in &children[1..] {
                        ck()?;
                        let Kind::Literal(b) = &at(stage, i)?.kind else {
                            return Err(precision::corrupt());
                        };
                        let next = apply(*op, &v, b, g);
                        v.release_checked()?;
                        v = next?;
                    }
                    let kind = Kind::Literal(v);
                    let k = key(&kind, stage, g)?;
                    return Ok(Staged {
                        kind,
                        key: k,
                        total: true,
                    });
                }
            }
            let flatten = total && op.commutative();
            let mut count = 0usize;
            for &i in *children {
                let n = at(stage, i)?;
                count = add(
                    count,
                    if flatten {
                        match &n.kind {
                            Kind::Operator(o, ch) if o == op => ch.as_slice().len(),
                            _ => 1,
                        }
                    } else {
                        1
                    },
                )?
            }
            let mut out = g.try_retained_vector(precision::units(count)?)?;
            for &i in *children {
                let n = at(stage, i)?;
                if flatten {
                    if let Kind::Operator(o, ch) = &n.kind {
                        if o == op {
                            for &index in ch.as_slice() {
                                g.consume_work(1)?;
                                push(&mut out, index)?
                            }
                            continue;
                        }
                    }
                }
                g.consume_work(1)?;
                push(&mut out, i)?;
            }
            if flatten {
                for i in 1..out.as_slice().len() {
                    let mut j = i;
                    while j > 0 {
                        ck()?;
                        let a = at(stage, out.as_slice()[j - 1])?;
                        let b = at(stage, out.as_slice()[j])?;
                        if compare(a.key.as_slice(), b.key.as_slice(), g)? != Ordering::Greater {
                            break;
                        }
                        out.as_mut_slice().swap(j - 1, j);
                        j -= 1;
                    }
                }
            }
            (Kind::Operator(*op, out), total)
        }
    };
    let k = key(&kind, stage, g)?;
    Ok(Staged {
        kind,
        key: k,
        total,
    })
}
pub(super) fn canonicalize<'a>(
    graph: &Graph<'_, '_>,
    env: &[Binding<'_, '_>],
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<Canonical<'a>> {
    let order = validate(graph, env, false, g, ck)?;
    let n = graph.nodes.len();
    let mut stage = g.try_retained_vector(precision::units(n)?)?;
    for _ in 0..n {
        push(&mut stage, None)?
    }
    for &i in order.as_slice() {
        let node = normalized(&graph.nodes[i], stage.as_slice(), g, ck)?;
        stage.as_mut_slice()[i] = Some(node)
    }
    order.release_checked()?;
    // Rebuild unique postorder from normalized root. Equal full key records
    // share one index; retained child edge multiplicity is never removed.
    let mut mapping = filled(n, None::<usize>, g)?;
    let mut stack = g.try_retained_vector(precision::units(n)?)?;
    let mut out = g.try_retained_vector(precision::units(n)?)?;
    push(&mut stack, (graph.root, 0usize))?;
    while let Some((index, next)) = stack.as_slice().last().copied() {
        ck()?;
        g.consume_work(1)?;
        if mapping.as_slice()[index].is_some() {
            let len = stack.as_slice().len();
            stack.truncate(len - 1);
            continue;
        }
        let node = at(stage.as_slice(), index)?;
        let children = match &node.kind {
            Kind::Operator(_, ch) => ch.as_slice(),
            _ => &[],
        };
        if next < children.len() {
            let child = children[next];
            let len = stack.as_slice().len();
            stack.as_mut_slice()[len - 1].1 =
                next.checked_add(1).ok_or_else(precision::overflow)?;
            if mapping.as_slice()[child].is_none() {
                push(&mut stack, (child, 0))?
            }
            continue;
        }
        let mut same = None;
        for (i, other) in out.as_slice().iter().enumerate() {
            let other: &Staged<'_> = other;
            if compare(node.key.as_slice(), other.key.as_slice(), g)? == Ordering::Equal {
                same = Some(i);
                break;
            }
        }
        let pos = if let Some(i) = same {
            i
        } else {
            let mut item = stage.as_mut_slice()[index]
                .take()
                .ok_or_else(precision::corrupt)?;
            if let Kind::Operator(_, ch) = &mut item.kind {
                for child in ch.as_mut_slice() {
                    g.consume_work(1)?;
                    *child = mapping.as_slice()[*child].ok_or_else(precision::corrupt)?
                }
            }
            let pos = out.as_slice().len();
            push(&mut out, item)?;
            pos
        };
        mapping.as_mut_slice()[index] = Some(pos);
        let len = stack.as_slice().len();
        stack.truncate(len - 1);
    }
    for s in stage.as_mut_slice() {
        if let Some(v) = s.take() {
            v.release_checked()?
        }
    }
    stage.release_checked()?;
    mapping.release_checked()?;
    stack.release_checked()?;
    ck()?;
    Ok(Canonical { nodes: out })
}
