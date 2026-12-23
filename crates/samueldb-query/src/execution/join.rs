//! One same-parent SQL-J1 role-bound nested-loop reference. Query owns
//! exact predicates and private result staging; Transaction supplies the
//! authoritative role rows and exact per-outer EOF/drain observations.
use crate::{
    expression::{and, bool_value, compare, invalid, is_null, or, CompareOp, Truth},
    language::sql::{
        validation::{literal, name_matches, same_spelling, slot},
        Atom, AtomKind, ExprKind, Identifier, JoinKind, QualifiedField, Span,
    },
    parameter::{count, Domain},
    statement::SqlJ1Statement,
    validation::language_values::text_literal,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::ModelDescriptor;
use samueldb_resource::{AttemptLineage, ChargedBuffer, Dimension, Quantities, RequestGrant};
use samueldb_security::{JoinRole, Q0JoinFieldRequest};
use samueldb_transaction::{release_q0_row, Q0JoinScanRow, Q0JoinScanner, Q0Row};
use samueldb_types::{CheckedText, DeclaredType, RecordLayout, Value};

fn denied() -> G1vError {
    G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope)
}
fn corrupt() -> G1vError {
    G1vError::refusal(ErrorCode::Corrupt, OperationPhase::Validation)
}
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Purpose {
    Projection,
    Residual,
    Predicate,
}
#[derive(Clone, Copy)]
struct Field {
    id: [u8; 16],
    domain: Option<Domain>,
}
#[derive(Clone, Copy)]
struct Named {
    syntax: QualifiedField,
    role: JoinRole,
    purpose: Purpose,
    index: usize,
    field: Field,
}
type Ids<'a> = ChargedBuffer<'a, Vec<[u8; 16]>>;
struct RoleFields<'a> {
    equality: Field,
    projection: Ids<'a>,
    residual: Ids<'a>,
    predicate: Ids<'a>,
}
impl<'a> RoleFields<'a> {
    fn new(p: u64, o: u64, w: u64, g: &mut RequestGrant<'a>) -> Result<Self> {
        let projection = g.try_retained_vector(p)?;
        let residual = match g.try_retained_vector(o) {
            Ok(v) => v,
            Err(e) => return projection.release_checked().and(Err(e)),
        };
        let predicate = match g.try_retained_vector(w) {
            Ok(v) => v,
            Err(e) => {
                return projection
                    .release_checked()
                    .and(residual.release_checked())
                    .and(Err(e))
            }
        };
        Ok(Self {
            equality: Field {
                id: [0; 16],
                domain: None,
            },
            projection,
            residual,
            predicate,
        })
    }
    fn get(&self, p: Purpose) -> &Ids<'a> {
        match p {
            Purpose::Projection => &self.projection,
            Purpose::Residual => &self.residual,
            Purpose::Predicate => &self.predicate,
        }
    }
    fn get_mut(&mut self, p: Purpose) -> &mut Ids<'a> {
        match p {
            Purpose::Projection => &mut self.projection,
            Purpose::Residual => &mut self.residual,
            Purpose::Predicate => &mut self.predicate,
        }
    }
    fn release_checked(self) -> Result<()> {
        self.projection
            .release_checked()
            .and(self.residual.release_checked())
            .and(self.predicate.release_checked())
    }
}
/// Operation-local inert binding to two pinned descriptors. No new read,
/// source capability, policy decision or way to synthesize a transfer token.
pub struct JoinResolved<'a> {
    left: RoleFields<'a>,
    right: RoleFields<'a>,
    names: ChargedBuffer<'a, Vec<Named>>,
    projection_len: usize,
    left_join: bool,
    left_id: [u8; 16],
    right_id: [u8; 16],
}
impl<'a> JoinResolved<'a> {
    fn role(&self, r: JoinRole) -> &RoleFields<'a> {
        match r {
            JoinRole::Left => &self.left,
            JoinRole::Right => &self.right,
        }
    }
    fn role_mut(&mut self, r: JoinRole) -> &mut RoleFields<'a> {
        match r {
            JoinRole::Left => &mut self.left,
            JoinRole::Right => &mut self.right,
        }
    }
    pub(super) fn fields(&self, r: JoinRole) -> Q0JoinFieldRequest<'_> {
        let f = self.role(r);
        Q0JoinFieldRequest {
            role: r,
            equality: f.equality.id,
            residual: f.residual.as_slice(),
            predicate: f.predicate.as_slice(),
            projection: f.projection.as_slice(),
            left_join: self.left_join,
        }
    }
    pub(super) fn release_checked(self) -> Result<()> {
        self.left
            .release_checked()
            .and(self.right.release_checked())
            .and(self.names.release_checked())
    }
    fn resolve_id(&self, span: Span, purpose: Purpose, g: &mut RequestGrant<'_>) -> Result<Named> {
        for n in self.names.as_slice() {
            g.consume_work(1)?;
            if n.syntax.span == span && n.purpose == purpose {
                return Ok(*n);
            }
        }
        Err(denied())
    }
    fn projection(&self) -> Result<&[Named]> {
        self.names
            .as_slice()
            .get(..self.projection_len)
            .ok_or_else(corrupt)
    }
}
fn role_of(
    q: QualifiedField,
    req: &SqlJ1Statement<'_, '_, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<JoinRole> {
    let text = req.parsed.source();
    let l = same_spelling(q.role, req.parsed.left().alias, text, g)?;
    let r = same_spelling(q.role, req.parsed.right().alias, text, g)?;
    match (l, r) {
        (true, false) => Ok(JoinRole::Left),
        (false, true) => Ok(JoinRole::Right),
        _ => Err(denied()),
    }
}
fn owner_field(
    q: QualifiedField,
    desc: &ModelDescriptor<'_, '_, '_>,
    source: &str,
    g: &mut RequestGrant<'_>,
) -> Result<Field> {
    let layout = desc.relation().ok_or_else(denied)?.layout();
    let mut found = None;
    for (i, f) in layout.fields().iter().enumerate() {
        g.consume_work(1)?;
        if name_matches(
            q.field,
            source,
            desc.view().field_name(i).ok_or_else(denied)?,
            g,
        )? {
            if found.is_some() {
                return Err(denied());
            }
            found = Some(Field {
                id: f.field_id(),
                domain: Some(Domain {
                    declared: f.declared(),
                    nullable: f.nullable(),
                }),
            });
        }
    }
    // Do not substitute a different field or leak absent vs ungranted. The
    // Security owner rejects this reserved non-field in its original roles.
    Ok(found.unwrap_or(Field {
        id: [0; 16],
        domain: None,
    }))
}
fn resolve_field(
    q: QualifiedField,
    req: &SqlJ1Statement<'_, '_, '_>,
    left: &ModelDescriptor<'_, '_, '_>,
    right: &ModelDescriptor<'_, '_, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<(JoinRole, Field)> {
    let role = role_of(q, req, g)?;
    let field = match role {
        JoinRole::Left => owner_field(q, left, req.parsed.source(), g)?,
        JoinRole::Right => owner_field(q, right, req.parsed.source(), g)?,
    };
    Ok((role, field))
}
fn insert_name(
    resolved: &mut JoinResolved<'_>,
    syntax: QualifiedField,
    role: JoinRole,
    field: Field,
    purpose: Purpose,
    source: &str,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    // Before Security authorizes field use, dedup only by public canonical
    // syntax within the same role/purpose. Distinct absent field spellings
    // must not collapse through the zero sentinel and reveal metadata via
    // a different work/budget/refusal path.
    let mut prior = None;
    if purpose != Purpose::Projection {
        for named in resolved.names.as_slice() {
            g.consume_work(1)?;
            if named.role == role
                && named.purpose == purpose
                && same_spelling(named.syntax.field, syntax.field, source, g)?
            {
                prior = Some(named.index);
            }
        }
    }
    let set = resolved.role_mut(role).get_mut(purpose);
    let index = match prior {
        Some(i) => i,
        None => {
            let i = set.as_slice().len();
            set.try_push(field.id)?;
            i
        }
    };
    resolved.names.try_push(Named {
        syntax,
        role,
        purpose,
        index,
        field,
    })
}
fn atoms(k: ExprKind) -> [Option<Atom>; 2] {
    match k {
        ExprKind::Bool(a) | ExprKind::IsNull(a, _) => [Some(a), None],
        ExprKind::Compare(_, a, b) => [Some(a), Some(b)],
        _ => [None, None],
    }
}
pub(super) fn preflight<'a>(
    req: &SqlJ1Statement<'_, '_, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    req.parsed.eligible_local().map_err(G1vError::from)?;
    if !req.parsed.same_ledger(g) {
        return Err(denied());
    }
    g.check_input_bytes(count(req.parsed.source().len())?)?;
    if same_spelling(
        req.parsed.left().alias,
        req.parsed.right().alias,
        req.parsed.source(),
        g,
    )? {
        return Err(invalid());
    }
    Ok(())
}
pub(super) fn resolve<'a>(
    req: &SqlJ1Statement<'_, '_, 'a>,
    left: &ModelDescriptor<'_, '_, 'a>,
    right: &ModelDescriptor<'_, '_, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<JoinResolved<'a>> {
    preflight(req, g)?;
    if left.view().id().bytes() != req.left_expected
        || right.view().id().bytes() != req.right_expected
        || !name_matches(
            req.parsed.left().relation,
            req.parsed.source(),
            left.view().name_bytes(),
            g,
        )?
        || !name_matches(
            req.parsed.right().relation,
            req.parsed.source(),
            right.view().name_bytes(),
            g,
        )?
    {
        return Err(denied());
    }
    let p = count(req.parsed.projection().len())?;
    let o = count(req.parsed.residual().len())?
        .checked_mul(2)
        .ok_or_else(overflow)?;
    let w = count(req.parsed.predicates().len())?
        .checked_mul(2)
        .ok_or_else(overflow)?;
    let max = p
        .checked_add(o)
        .and_then(|v| v.checked_add(w))
        .ok_or_else(overflow)?;
    let l = RoleFields::new(p, o, w, g)?;
    let r = match RoleFields::new(p, o, w, g) {
        Ok(v) => v,
        Err(e) => return l.release_checked().and(Err(e)),
    };
    let names = match g.try_retained_vector(max) {
        Ok(v) => v,
        Err(e) => return l.release_checked().and(r.release_checked()).and(Err(e)),
    };
    let mut result = JoinResolved {
        left: l,
        right: r,
        names,
        projection_len: req.parsed.projection().len(),
        left_join: req.parsed.kind() == JoinKind::Left,
        left_id: req.left_expected,
        right_id: req.right_expected,
    };
    let resolved = (|| {
        let (a, b) = req.parsed.equality();
        let (ar, af) = resolve_field(a, req, left, right, g)?;
        let (br, bf) = resolve_field(b, req, left, right, g)?;
        if ar == br {
            return Err(invalid());
        }
        result.role_mut(ar).equality = af;
        result.role_mut(br).equality = bf;
        for syntax in req.parsed.projection() {
            let (r, f) = resolve_field(*syntax, req, left, right, g)?;
            insert_name(
                &mut result,
                *syntax,
                r,
                f,
                Purpose::Projection,
                req.parsed.source(),
                g,
            )?;
        }
        for (nodes, purpose) in [
            (req.parsed.residual(), Purpose::Residual),
            (req.parsed.predicates(), Purpose::Predicate),
        ] {
            for node in nodes {
                g.consume_work(1)?;
                for atom in atoms(node.kind).into_iter().flatten() {
                    if let AtomKind::Qualified(q) = atom.kind {
                        let (r, f) = resolve_field(q, req, left, right, g)?;
                        insert_name(&mut result, q, r, f, purpose, req.parsed.source(), g)?;
                    }
                }
            }
        }
        Ok(())
    })();
    match resolved {
        Ok(()) => Ok(result),
        Err(e) => result.release_checked().and(Err(e)),
    }
}
fn layout_check(
    field: Field,
    layout: &RecordLayout<'_, '_, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    for spec in layout.fields() {
        g.consume_work(1)?;
        if spec.field_id() == field.id {
            if field.domain
                == Some(Domain {
                    declared: spec.declared(),
                    nullable: spec.nullable(),
                })
            {
                return Ok(());
            }
            return Err(denied());
        }
    }
    Err(denied())
}
fn check_layouts(
    res: &JoinResolved<'_>,
    left: &RecordLayout<'_, '_, '_>,
    right: &RecordLayout<'_, '_, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    layout_check(res.left.equality, left, g)?;
    layout_check(res.right.equality, right, g)?;
    if res.left.equality.domain.ok_or_else(denied)?.declared
        != res.right.equality.domain.ok_or_else(denied)?.declared
    {
        return Err(invalid());
    }
    for n in res.names.as_slice() {
        match n.role {
            JoinRole::Left => layout_check(n.field, left, g)?,
            JoinRole::Right => layout_check(n.field, right, g)?,
        }
    }
    // Security checks duplicates in the normalized role-projection arrays;
    // repeat the structural prohibition before source for exact same role ID.
    for role in [&res.left, &res.right] {
        for (i, id) in role.projection.as_slice().iter().enumerate() {
            for prior in &role.projection.as_slice()[..i] {
                g.consume_work(1)?;
                if id == prior {
                    return Err(invalid());
                }
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Source {
    Field(JoinRole, usize),
    Argument(usize),
    Literal(usize),
}
#[derive(Clone, Copy)]
struct Term {
    source: Source,
    ty: Option<DeclaredType>,
}
#[derive(Clone, Copy)]
enum Node {
    Bool(Term),
    IsNull(Term, bool),
    Compare(CompareOp, DeclaredType, Term, Term),
    Not(usize),
    And(usize, usize),
    Or(usize, usize),
}
struct Program<'a> {
    on: ChargedBuffer<'a, Vec<Node>>,
    predicate: ChargedBuffer<'a, Vec<Node>>,
    literals: ChargedBuffer<'a, Vec<Value<'a>>>,
    on_depth: u64,
    predicate_depth: u64,
}
#[derive(Clone, Copy)]
struct Subtree {
    root: usize,
    depth: u64,
}
impl<'a> Program<'a> {
    fn release_checked(self) -> Result<()> {
        self.on
            .release_checked()
            .and(self.predicate.release_checked())
            .and(release_q0_row(self.literals))
    }
    fn new(
        req: &SqlJ1Statement<'_, '_, 'a>,
        res: &JoinResolved<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let on_n = count(req.parsed.residual().len())?;
        let w_n = count(req.parsed.predicates().len())?;
        let literals_n = on_n
            .checked_add(w_n)
            .and_then(|v| v.checked_mul(2))
            .ok_or_else(overflow)?;
        let on = g.try_retained_vector(on_n)?;
        let predicate = match g.try_retained_vector(w_n) {
            Ok(v) => v,
            Err(e) => return on.release_checked().and(Err(e)),
        };
        let literals = match g.try_retained_vector(literals_n) {
            Ok(v) => v,
            Err(e) => {
                return on
                    .release_checked()
                    .and(predicate.release_checked())
                    .and(Err(e))
            }
        };
        let mut result = Self {
            on,
            predicate,
            literals,
            on_depth: 0,
            predicate_depth: 0,
        };
        let mut seen = match count(req.arguments.len()).and_then(|n| g.try_retained_vector(n)) {
            Ok(v) => v,
            Err(e) => return result.release_checked().and(Err(e)),
        };
        let built = (|| {
            for (i, a) in req.arguments.iter().enumerate() {
                g.consume_work(1)?;
                if a.slot != count(i)?.checked_add(1).ok_or_else(overflow)? {
                    return Err(invalid());
                }
                if !a.value.same_ledger(g) {
                    return Err(denied());
                }
                a.domain.validate(a.value)?;
                seen.try_push(false)?;
            }
            result.on_depth = build_nodes(
                req.parsed.residual(),
                Purpose::Residual,
                req,
                res,
                &mut result.on,
                &mut result.literals,
                &mut seen,
                g,
            )?;
            result.predicate_depth = build_nodes(
                req.parsed.predicates(),
                Purpose::Predicate,
                req,
                res,
                &mut result.predicate,
                &mut result.literals,
                &mut seen,
                g,
            )?;
            for used in seen.as_slice() {
                g.consume_work(1)?;
                if !used {
                    return Err(invalid());
                }
            }
            Ok(())
        })();
        let status = seen.release_checked().and(built);
        match status {
            Ok(()) => Ok(result),
            Err(e) => result.release_checked().and(Err(e)),
        }
    }
}
#[allow(clippy::too_many_arguments)] // all charged original bindings and slots explicit
fn term<'a>(
    a: Atom,
    p: Purpose,
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    literals: &mut ChargedBuffer<'a, Vec<Value<'a>>>,
    seen: &mut ChargedBuffer<'a, Vec<bool>>,
    g: &mut RequestGrant<'a>,
) -> Result<Term> {
    g.consume_work(1)?;
    match a.kind {
        AtomKind::Qualified(q) => {
            let n = res.resolve_id(q.span, p, g)?;
            Ok(Term {
                source: Source::Field(n.role, n.index),
                ty: Some(n.field.domain.ok_or_else(denied)?.declared),
            })
        }
        AtomKind::Identifier(_) => Err(invalid()),
        AtomKind::Parameter => {
            let s = slot(a.span.raw(req.parsed.source()).ok_or_else(invalid)?, g)?;
            let i =
                usize::try_from(s.checked_sub(1).ok_or_else(invalid)?).map_err(|_| invalid())?;
            let argument = req.arguments.get(i).ok_or_else(invalid)?;
            *seen.as_mut_slice().get_mut(i).ok_or_else(invalid)? = true;
            Ok(Term {
                source: Source::Argument(i),
                ty: Some(argument.domain.declared),
            })
        }
        _ => {
            let v = literal(a, req.parsed.source(), g)?;
            let i = literals.as_slice().len();
            let ty = v.declared_type();
            if let Err(v) = literals.try_push_owned(v) {
                return v.release_checked().and(Err(corrupt()));
            }
            Ok(Term {
                source: Source::Literal(i),
                ty,
            })
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn build_nodes<'a>(
    input: &[crate::language::sql::Expr],
    purpose: Purpose,
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    output: &mut ChargedBuffer<'a, Vec<Node>>,
    literals: &mut ChargedBuffer<'a, Vec<Value<'a>>>,
    seen: &mut ChargedBuffer<'a, Vec<bool>>,
    g: &mut RequestGrant<'a>,
) -> Result<u64> {
    if input.is_empty() {
        return Ok(0);
    }
    let mut stack = g.try_retained_vector::<Subtree>(count(input.len())?)?;
    let built = (|| {
        for (i, n) in input.iter().enumerate() {
            g.consume_work(1)?;
            let (node, depth) = match n.kind {
                ExprKind::Bool(a) => {
                    let a = term(a, purpose, req, res, literals, seen, g)?;
                    if a.ty.is_some_and(|ty| ty != DeclaredType::Boolean) {
                        return Err(invalid());
                    }
                    (Node::Bool(a), 1)
                }
                ExprKind::IsNull(a, v) => (
                    Node::IsNull(term(a, purpose, req, res, literals, seen, g)?, v),
                    1,
                ),
                ExprKind::Compare(op, a, b) => {
                    let a = term(a, purpose, req, res, literals, seen, g)?;
                    let b = term(b, purpose, req, res, literals, seen, g)?;
                    let ty = a.ty.or(b.ty).ok_or_else(invalid)?;
                    if a.ty.is_some_and(|t| t != ty)
                        || b.ty.is_some_and(|t| t != ty)
                        || (ty == DeclaredType::Boolean
                            && !matches!(op, CompareOp::Eq | CompareOp::Ne))
                    {
                        return Err(invalid());
                    }
                    (Node::Compare(op, ty, a, b), 1)
                }
                ExprKind::Not(a) => {
                    let child = stack.as_slice().last().ok_or_else(invalid)?;
                    if child.root != a {
                        return Err(invalid());
                    }
                    let d = child.depth.checked_add(1).ok_or_else(overflow)?;
                    stack.truncate(stack.as_slice().len() - 1);
                    (Node::Not(a), d)
                }
                ExprKind::And(a, b) | ExprKind::Or(a, b) => {
                    let len = stack.as_slice().len();
                    if len < 2 {
                        return Err(invalid());
                    }
                    let l = stack.as_slice()[len - 2];
                    let r = stack.as_slice()[len - 1];
                    if l.root != a || r.root != b {
                        return Err(invalid());
                    }
                    let d = l.depth.max(r.depth).checked_add(1).ok_or_else(overflow)?;
                    stack.truncate(len - 2);
                    (
                        if matches!(n.kind, ExprKind::And(..)) {
                            Node::And(a, b)
                        } else {
                            Node::Or(a, b)
                        },
                        d,
                    )
                }
            };
            if depth > g.held().get(Dimension::NestingDepth) {
                return Err(exhausted());
            }
            stack.try_push(Subtree { root: i, depth })?;
            output.try_push(node)?;
        }
        if stack.as_slice().len() != 1 {
            return Err(invalid());
        }
        Ok(stack.as_slice()[0].depth)
    })();
    stack.release_checked().and(built)
}
pub(super) fn validate<'a>(
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    left: &RecordLayout<'_, 'a, '_>,
    right: &RecordLayout<'_, 'a, '_>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    check_layouts(res, left, right, g)?;
    Program::new(req, res, g)?.release_checked()
}

struct Pair<'r, 'a> {
    left: &'r Q0JoinScanRow<'a>,
    right: Option<&'r Q0JoinScanRow<'a>>,
    null: Value<'a>,
}
fn row_values<'r, 'a>(row: &'r Q0JoinScanRow<'a>, purpose: Purpose) -> &'r [Value<'a>] {
    match purpose {
        Purpose::Projection => row.projection(),
        Purpose::Residual => row.residual(),
        Purpose::Predicate => row.predicate(),
    }
}
impl<'a> Pair<'_, 'a> {
    fn field(&self, role: JoinRole, purpose: Purpose, index: usize) -> Result<&Value<'a>> {
        let row = match role {
            JoinRole::Left => Some(self.left),
            JoinRole::Right => self.right,
        };
        match row {
            Some(row) => row_values(row, purpose).get(index).ok_or_else(corrupt),
            None => Ok(&self.null),
        }
    }
}
fn row_valid<'a>(
    row: &Q0JoinScanRow<'a>,
    role: JoinRole,
    res: &JoinResolved<'a>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    g.consume_work(1)?;
    let fields = res.role(role);
    fields
        .equality
        .domain
        .ok_or_else(denied)?
        .validate(row.equality())?;
    if !row.equality().matches_attempt(lineage) {
        return Err(denied());
    }
    for purpose in [Purpose::Projection, Purpose::Residual, Purpose::Predicate] {
        if row_values(row, purpose).len() != fields.get(purpose).as_slice().len() {
            return Err(corrupt());
        }
    }
    for n in res.names.as_slice() {
        g.consume_work(1)?;
        if n.role == role {
            let value = row_values(row, n.purpose)
                .get(n.index)
                .ok_or_else(corrupt)?;
            n.field.domain.ok_or_else(denied)?.validate(value)?;
            if !value.matches_attempt(lineage) {
                return Err(denied());
            }
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn evaluate<'a>(
    nodes: &[Node],
    depth: u64,
    purpose: Purpose,
    program: &Program<'a>,
    pair: &Pair<'_, 'a>,
    req: &SqlJ1Statement<'_, '_, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<Truth> {
    if nodes.is_empty() {
        return Ok(Truth::True);
    }
    if depth > g.held().get(Dimension::NestingDepth) {
        return Err(exhausted());
    }
    #[derive(Clone, Copy)]
    enum Frame {
        Enter(usize),
        Not,
        LeftAnd(usize),
        LeftOr(usize),
        RightAnd(Truth),
        RightOr(Truth),
    }
    let mut stack = g.try_retained_vector::<Frame>(depth)?;
    let outcome = (|| {
        stack.try_push(Frame::Enter(nodes.len() - 1))?;
        let mut value = Truth::Unknown;
        let resolve = |term: Term| -> Result<&Value<'a>> {
            match term.source {
                Source::Field(role, i) => pair.field(role, purpose, i),
                Source::Argument(i) => Ok(req.arguments.get(i).ok_or_else(invalid)?.value),
                Source::Literal(i) => program.literals.as_slice().get(i).ok_or_else(corrupt),
            }
        };
        while let Some(frame) = stack.as_slice().last().copied() {
            g.consume_work(1)?;
            stack.truncate(stack.as_slice().len() - 1);
            match frame {
                Frame::Enter(i) => match *nodes.get(i).ok_or_else(corrupt)? {
                    Node::Bool(a) => value = bool_value(resolve(a)?, g)?,
                    Node::IsNull(a, n) => value = is_null(resolve(a)?, n, g)?,
                    Node::Compare(op, ty, a, b) => {
                        value = compare(ty, op, resolve(a)?, resolve(b)?, g)?
                    }
                    Node::Not(a) => {
                        stack.try_push(Frame::Not)?;
                        stack.try_push(Frame::Enter(a))?;
                    }
                    Node::And(a, b) => {
                        stack.try_push(Frame::LeftAnd(b))?;
                        stack.try_push(Frame::Enter(a))?;
                    }
                    Node::Or(a, b) => {
                        stack.try_push(Frame::LeftOr(b))?;
                        stack.try_push(Frame::Enter(a))?;
                    }
                },
                Frame::Not => value = value.not(),
                Frame::LeftAnd(b) if value != Truth::False => {
                    stack.try_push(Frame::RightAnd(value))?;
                    stack.try_push(Frame::Enter(b))?;
                }
                Frame::LeftOr(b) if value != Truth::True => {
                    stack.try_push(Frame::RightOr(value))?;
                    stack.try_push(Frame::Enter(b))?;
                }
                Frame::RightAnd(a) => value = and(a, || Ok(value))?,
                Frame::RightOr(a) => value = or(a, || Ok(value))?,
                _ => (),
            }
        }
        Ok(value)
    })();
    stack.release_checked().and(outcome)
}
fn matches_on<'a>(
    left: &Q0JoinScanRow<'a>,
    right: &Q0JoinScanRow<'a>,
    res: &JoinResolved<'a>,
    program: &Program<'a>,
    req: &SqlJ1Statement<'_, '_, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<bool> {
    // Exact typed equality first; NULL Unknown never matches, and only True
    // reaches residual. A true ON pair marks matched before any WHERE test.
    g.consume_work(1)?;
    if compare(
        res.left.equality.domain.ok_or_else(denied)?.declared,
        CompareOp::Eq,
        left.equality(),
        right.equality(),
        g,
    )? != Truth::True
    {
        return Ok(false);
    }
    let pair = Pair {
        left,
        right: Some(right),
        null: Value::Null,
    };
    Ok(evaluate(
        program.on.as_slice(),
        program.on_depth,
        Purpose::Residual,
        program,
        &pair,
        req,
        g,
    )? == Truth::True)
}

/// Column label remains qualified and exact, including unquoted ASCII fold.
/// Each alias/label and result row has its original charged owner.
pub struct JoinColumn<'a> {
    role: JoinRole,
    field: [u8; 16],
    domain: Domain,
    alias: CheckedText<'a>,
    name: CheckedText<'a>,
}
impl JoinColumn<'_> {
    pub const fn role(&self) -> JoinRole {
        self.role
    }
    pub const fn field_id(&self) -> [u8; 16] {
        self.field
    }
    pub const fn declared_type(&self) -> DeclaredType {
        self.domain.declared
    }
    pub const fn nullable(&self) -> bool {
        self.domain.nullable
    }
    pub fn alias(&self) -> &[u8] {
        self.alias.as_bytes()
    }
    pub fn field_name(&self) -> &[u8] {
        self.name.as_bytes()
    }
    fn release_checked(self) -> Result<()> {
        self.alias
            .release_checked()
            .and(self.name.release_checked())
    }
}
/// No public construction or clone and no implicit source-row projection.
///
/// ```compile_fail
/// fn clone_row(row:&samueldb_query::JoinOutputRow<'_>){
///     let _:samueldb_query::JoinOutputRow<'_>=row.clone();
/// }
/// ```
pub struct JoinOutputRow<'a> {
    values: Q0Row<'a>,
}
impl<'a> JoinOutputRow<'a> {
    pub fn values(&self) -> &[Value<'a>] {
        self.values.as_slice()
    }
}
pub struct JoinOutput<'a> {
    descriptors: ChargedBuffer<'a, Vec<JoinColumn<'a>>>,
    rows: ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>,
}
impl<'a> JoinOutput<'a> {
    pub fn descriptors(&self) -> &[JoinColumn<'a>] {
        self.descriptors.as_slice()
    }
    pub fn rows(&self) -> &[JoinOutputRow<'a>] {
        self.rows.as_slice()
    }
    fn release_checked(self) -> Result<()> {
        release_columns(self.descriptors).and(release_rows(self.rows))
    }
}
/// Exactly one metadata envelope disjoint from ordinary projection or
/// aggregate backing. Empty join still has complete typed role columns.
pub type CompleteJoin<'a> = Vec<JoinOutput<'a>>;
fn release_rows(mut rows: ChargedBuffer<'_, Vec<JoinOutputRow<'_>>>) -> Result<()> {
    let mut clean = Ok(());
    while let Some(i) = rows.as_slice().len().checked_sub(1) {
        clean = clean.and(release_q0_row(
            rows.swap_remove_owned(i).ok_or_else(corrupt)?.values,
        ));
    }
    clean.and(rows.release_checked())
}
fn release_columns(mut cols: ChargedBuffer<'_, Vec<JoinColumn<'_>>>) -> Result<()> {
    let mut clean = Ok(());
    while let Some(i) = cols.as_slice().len().checked_sub(1) {
        clean = clean.and(
            cols.swap_remove_owned(i)
                .ok_or_else(corrupt)?
                .release_checked(),
        );
    }
    clean.and(cols.release_checked())
}
pub fn release_join(mut result: ChargedBuffer<'_, CompleteJoin<'_>>) -> Result<()> {
    let mut clean = Ok(());
    while let Some(i) = result.as_slice().len().checked_sub(1) {
        clean = clean.and(
            result
                .swap_remove_owned(i)
                .ok_or_else(corrupt)?
                .release_checked(),
        );
    }
    clean.and(result.release_checked())
}
fn canonical_label<'a>(
    id: Identifier,
    source: &str,
    g: &mut RequestGrant<'a>,
) -> Result<CheckedText<'a>> {
    let raw = id.span.raw(source).ok_or_else(invalid)?;
    if id.quoted {
        return text_literal(raw, b'"', true, g);
    }
    let mut bytes = g.try_retained_vector(count(raw.len())?)?;
    let made = (|| {
        for byte in raw.bytes() {
            g.consume_work(1)?;
            bytes.try_push(byte.to_ascii_lowercase())?;
        }
        CheckedText::from_utf8(bytes.as_slice(), g)
    })();
    match (made, bytes.release_checked()) {
        (Ok(v), Ok(())) => Ok(v),
        (Err(e), Ok(())) => Err(e),
        (Ok(v), Err(e)) => v.release_checked().and(Err(e)),
        (_, Err(e)) => Err(e),
    }
}
fn project<'a>(
    pair: &Pair<'_, 'a>,
    res: &JoinResolved<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<JoinOutputRow<'a>> {
    let projection = res.projection()?;
    let mut values = g.try_retained_vector(count(projection.len())?)?;
    let projected = (|| {
        for n in projection {
            g.consume_work(1)?;
            let value = pair
                .field(n.role, Purpose::Projection, n.index)?
                .copy_charged(g)?;
            if let Err(v) = values.try_push_owned(value) {
                return v.release_checked().and(Err(corrupt()));
            }
        }
        Ok(())
    })();
    match projected {
        Ok(()) => Ok(JoinOutputRow { values }),
        Err(e) => release_q0_row(values).and(Err(e)),
    }
}
fn reserve_rows<'a>(
    n: u64,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>> {
    let bytes = n
        .checked_mul(count(core::mem::size_of::<JoinOutputRow<'a>>())?)
        .ok_or_else(overflow)?;
    let retained = bytes
        .checked_add(count(core::mem::size_of::<Vec<JoinOutputRow<'a>>>())?)
        .ok_or_else(overflow)?;
    g.split(
        Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, retained)
            .with(Dimension::BufferedRows, n),
    )?
    .try_vector(n)
}
/// Grow only on a qualifying row, by exact checked actual demand. No
/// Cartesian product/count estimate, semantic ceiling or allocator growth
/// outside original Resource custody. Move existing rows, never clone them.
fn append<'a>(
    mut rows: ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>,
    row: JoinOutputRow<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>> {
    if rows.as_slice().len() == rows.capacity() {
        let n = count(rows.as_slice().len()).and_then(|n| n.checked_add(1).ok_or_else(overflow));
        let next = n.and_then(|n| reserve_rows(n, g));
        let mut next = match next {
            Ok(v) => v,
            Err(e) => {
                return release_q0_row(row.values)
                    .and(release_rows(rows))
                    .and(Err(e))
            }
        };
        if let Err(e) = rows.move_all_into(&mut next, g) {
            return release_q0_row(row.values)
                .and(release_rows(rows))
                .and(release_rows(next))
                .and(Err(e));
        }
        if let Err(e) = rows.release_checked() {
            return release_q0_row(row.values)
                .and(release_rows(next))
                .and(Err(e));
        }
        rows = next;
    }
    if let Err(row) = rows.try_push_owned(row) {
        return release_q0_row(row.values)
            .and(release_rows(rows))
            .and(Err(corrupt()));
    }
    Ok(rows)
}
fn maybe_emit<'a>(
    rows: ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>,
    pair: &Pair<'_, 'a>,
    program: &Program<'a>,
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>> {
    let keep = match evaluate(
        program.predicate.as_slice(),
        program.predicate_depth,
        Purpose::Predicate,
        program,
        pair,
        req,
        g,
    ) {
        Ok(v) => v == Truth::True,
        Err(e) => return release_rows(rows).and(Err(e)),
    };
    if !keep {
        return Ok(rows);
    }
    let row = match project(pair, res, g) {
        Ok(v) => v,
        Err(e) => return release_rows(rows).and(Err(e)),
    };
    append(rows, row, g)
}
#[allow(clippy::too_many_arguments)]
fn one_left<'a>(
    mut rows: ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>,
    left: &Q0JoinScanRow<'a>,
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    program: &Program<'a>,
    scan: &mut dyn Q0JoinScanner<'a>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>> {
    if let Err(e) = row_valid(left, JoinRole::Left, res, lineage, g) {
        return release_rows(rows).and(Err(e));
    }
    let mut had_on = false;
    loop {
        let right = match scan.next_right(g) {
            Ok(Some(v)) => v,
            Ok(None) => break,
            Err(e) => return release_rows(rows).and(Err(e)),
        };
        let matched = row_valid(&right, JoinRole::Right, res, lineage, g)
            .and_then(|()| matches_on(left, &right, res, program, req, g));
        let next = match matched {
            Ok(true) => {
                had_on = true;
                maybe_emit(
                    rows,
                    &Pair {
                        left,
                        right: Some(&right),
                        null: Value::Null,
                    },
                    program,
                    req,
                    res,
                    g,
                )
            }
            Ok(false) => Ok(rows),
            Err(e) => release_rows(rows).and(Err(e)),
        };
        let drained = right.release_checked();
        rows = match next {
            Ok(v) => {
                if let Err(e) = drained {
                    return release_rows(v).and(Err(e));
                }
                v
            }
            Err(e) => return drained.and(Err(e)),
        };
        if let Err(e) = scan.checkpoint() {
            return release_rows(rows).and(Err(e));
        }
    }
    // EOF alone cannot imply unmatched: the exact original right replay
    // must have positively drained and its ordinal settled by Transaction.
    if let Err(e) = scan.finish_outer(g) {
        return release_rows(rows).and(Err(e));
    }
    if let Err(e) = scan.checkpoint() {
        return release_rows(rows).and(Err(e));
    }
    if res.left_join && !had_on {
        rows = maybe_emit(
            rows,
            &Pair {
                left,
                right: None,
                null: Value::Null,
            },
            program,
            req,
            res,
            g,
        )?;
    }
    Ok(rows)
}
fn scan_all<'a>(
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    program: &Program<'a>,
    scan: &mut dyn Q0JoinScanner<'a>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<JoinOutputRow<'a>>>> {
    scan.checkpoint()?;
    let mut rows = reserve_rows(0, g)?;
    loop {
        let left = match scan.next_left(g) {
            Ok(Some(v)) => v,
            Ok(None) => break,
            Err(e) => return release_rows(rows).and(Err(e)),
        };
        let next = one_left(rows, &left, req, res, program, scan, lineage, g);
        let drained = left.release_checked();
        rows = match next {
            Ok(v) => {
                if let Err(e) = drained {
                    return release_rows(v).and(Err(e));
                }
                v
            }
            Err(e) => return drained.and(Err(e)),
        };
        if let Err(e) = scan.checkpoint() {
            return release_rows(rows).and(Err(e));
        }
    }
    if let Err(e) = scan.checkpoint() {
        return release_rows(rows).and(Err(e));
    }
    Ok(rows)
}
fn schema<'a>(
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<JoinColumn<'a>>>> {
    let projection = res.projection()?;
    let mut cols = g.try_retained_vector(count(projection.len())?)?;
    let made = (|| {
        for n in projection {
            let mut domain = n.field.domain.ok_or_else(denied)?;
            if res.left_join && n.role == JoinRole::Right {
                domain.nullable = true;
            }
            let alias = canonical_label(n.syntax.role, req.parsed.source(), g)?;
            let name = match canonical_label(n.syntax.field, req.parsed.source(), g) {
                Ok(v) => v,
                Err(e) => return alias.release_checked().and(Err(e)),
            };
            if let Err(col) = cols.try_push_owned(JoinColumn {
                role: n.role,
                field: n.field.id,
                domain,
                alias,
                name,
            }) {
                return col.release_checked().and(Err(corrupt()));
            }
        }
        Ok(())
    })();
    match made {
        Ok(()) => Ok(cols),
        Err(e) => release_columns(cols).and(Err(e)),
    }
}
pub(super) fn execute<'a>(
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    scan: &mut dyn Q0JoinScanner<'a>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, CompleteJoin<'a>>> {
    scan.checkpoint()?;
    if !lineage.matches_grant(g)
        || !lineage.matches_buffer(&res.names)
        || res.left_id != req.left_expected
        || res.right_id != req.right_expected
    {
        return Err(denied());
    }
    let program = Program::new(req, res, g)?;
    let rows = scan_all(req, res, &program, scan, lineage, g);
    let clean = program.release_checked();
    let rows = match rows {
        Ok(v) => {
            if let Err(e) = clean {
                return release_rows(v).and(Err(e));
            }
            v
        }
        Err(e) => return clean.and(Err(e)),
    };
    let descriptors = match schema(req, res, g) {
        Ok(v) => v,
        Err(e) => return release_rows(rows).and(Err(e)),
    };
    let envelope = JoinOutput { descriptors, rows };
    let reserved = (|| {
        let bytes = count(core::mem::size_of::<JoinOutput<'a>>())?;
        let retained = bytes
            .checked_add(count(core::mem::size_of::<CompleteJoin<'a>>())?)
            .ok_or_else(overflow)?;
        g.split(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, bytes)
                .with(Dimension::RetainedBytes, retained),
        )?
        .try_vector(1)
    })();
    let mut result = match reserved {
        Ok(v) => v,
        Err(e) => return envelope.release_checked().and(Err(e)),
    };
    if let Err(v) = result.try_push_owned(envelope) {
        return v
            .release_checked()
            .and(result.release_checked())
            .and(Err(corrupt()));
    }
    if let Err(e) = scan.checkpoint() {
        return release_join(result).and(Err(e));
    }
    Ok(result)
}
pub(super) fn validate_output<'a>(
    req: &SqlJ1Statement<'_, '_, 'a>,
    res: &JoinResolved<'a>,
    result: &ChargedBuffer<'a, CompleteJoin<'a>>,
    lineage: AttemptLineage<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    g.consume_work(1)?;
    if !lineage.matches_grant(g) || !lineage.matches_buffer(result) || result.as_slice().len() != 1
    {
        return Err(denied());
    }
    let envelope = result.as_slice().first().ok_or_else(corrupt)?;
    let fields = res.projection()?;
    if !lineage.matches_buffer(&envelope.descriptors)
        || !lineage.matches_buffer(&envelope.rows)
        || envelope.descriptors().len() != fields.len()
    {
        return Err(denied());
    }
    for (column, field) in envelope.descriptors().iter().zip(fields) {
        g.consume_work(1)?;
        let mut domain = field.field.domain.ok_or_else(denied)?;
        if res.left_join && field.role == JoinRole::Right {
            domain.nullable = true;
        }
        if column.role != field.role
            || column.field != field.field.id
            || column.domain != domain
            || !column.alias.matches_attempt(lineage)
            || !column.name.matches_attempt(lineage)
            || !name_matches(field.syntax.role, req.parsed.source(), column.alias(), g)?
            || !name_matches(
                field.syntax.field,
                req.parsed.source(),
                column.field_name(),
                g,
            )?
        {
            return Err(denied());
        }
    }
    for row in envelope.rows() {
        g.consume_work(1)?;
        if !lineage.matches_buffer(&row.values) || row.values().len() != fields.len() {
            return Err(denied());
        }
        for (value, col) in row.values().iter().zip(envelope.descriptors()) {
            g.consume_work(1)?;
            if !value.matches_attempt(lineage) {
                return Err(denied());
            }
            col.domain.validate(value)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{language::sql::parse_sqlj1, parameter::Argument};
    use samueldb_model::ObjectRef;
    use samueldb_numeric::BigInt;
    use samueldb_resource::{Estimate, ResourceLedger};

    fn bounds() -> (Quantities, Quantities) {
        let total = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_500_000)
            .with(Dimension::RetainedBytes, 1_500_000)
            .with(Dimension::WorkUnits, 1_500_000)
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::NestingDepth, 128)
            .with(Dimension::BufferedRows, 100);
        let attempt = Quantities::ZERO
            .with(Dimension::MemoryBytes, 300_000)
            .with(Dimension::RetainedBytes, 300_000)
            .with(Dimension::WorkUnits, 300_000)
            .with(Dimension::InputBytes, 1000)
            .with(Dimension::NestingDepth, 32)
            .with(Dimension::BufferedRows, 20);
        (total, attempt)
    }
    fn object<'a>(g: &mut RequestGrant<'a>) -> ObjectRef<'a, 'a> {
        ObjectRef::ExactName(CheckedText::from_str("t", g).unwrap())
    }
    fn clean(object: ObjectRef<'_, '_>) {
        match object {
            ObjectRef::ExactName(v) => v.release_checked().unwrap(),
            _ => unreachable!(),
        }
    }
    const INTEGER: Domain = Domain {
        declared: DeclaredType::Integer,
        nullable: false,
    };
    fn inert_resolved<'a>(
        req: &SqlJ1Statement<'_, '_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> JoinResolved<'a> {
        let n = count(req.parsed.projection().len()).unwrap();
        let left = RoleFields::new(n, 0, 0, g).unwrap();
        let right = RoleFields::new(n, 0, 0, g).unwrap();
        let names = g.try_retained_vector(n).unwrap();
        let mut r = JoinResolved {
            left,
            right,
            names,
            projection_len: req.parsed.projection().len(),
            left_join: req.parsed.kind() == JoinKind::Left,
            left_id: req.left_expected,
            right_id: req.right_expected,
        };
        // Inert structural test input only, not a Security or scanner proof.
        for q in req.parsed.projection() {
            let role = role_of(*q, req, g).unwrap();
            insert_name(
                &mut r,
                *q,
                role,
                Field {
                    id: [7; 16],
                    domain: Some(INTEGER),
                },
                Purpose::Projection,
                req.parsed.source(),
                g,
            )
            .unwrap();
        }
        r
    }
    #[test]
    fn join_both_predicates_share_exact_parameter_inventory_and_validate_unreachable_branch() {
        let (total, q) = bounds();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let l = object(&mut root);
        let r = object(&mut root);
        let parsed = parse_sqlj1(
            "SELECT l.id FROM t AS l LEFT JOIN t AS r ON l.k=r.k AND ($1=1) WHERE $2",
            &mut root,
        )
        .unwrap();
        let i = Value::Integer(BigInt::from_u64(1, &mut root).unwrap());
        let truth = Value::Boolean(true);
        let args = [
            Argument {
                slot: 1,
                domain: INTEGER,
                value: &i,
            },
            Argument {
                slot: 2,
                domain: Domain {
                    declared: DeclaredType::Boolean,
                    nullable: false,
                },
                value: &truth,
            },
        ];
        let req = SqlJ1Statement::new(&l, [1; 16], &r, [2; 16], &parsed, &args).unwrap();
        let (mut g, _) = root.split_attempt(q).unwrap();
        let res = inert_resolved(&req, &mut g);
        Program::new(&req, &res, &mut g)
            .unwrap()
            .release_checked()
            .unwrap();
        let unused = [
            Argument {
                slot: 1,
                domain: INTEGER,
                value: &i,
            },
            Argument {
                slot: 2,
                domain: Domain {
                    declared: DeclaredType::Boolean,
                    nullable: false,
                },
                value: &truth,
            },
            Argument {
                slot: 3,
                domain: INTEGER,
                value: &i,
            },
        ];
        let extra = SqlJ1Statement::new(&l, [1; 16], &r, [2; 16], &parsed, &unused).unwrap();
        assert!(
            matches!(Program::new(&extra,&res,&mut g),Err(e) if e.code()==ErrorCode::InvalidValue)
        );
        let wrong = [
            Argument {
                slot: 1,
                domain: Domain {
                    declared: DeclaredType::Boolean,
                    nullable: false,
                },
                value: &truth,
            },
            Argument {
                slot: 2,
                domain: Domain {
                    declared: DeclaredType::Boolean,
                    nullable: false,
                },
                value: &truth,
            },
        ];
        let bad = SqlJ1Statement::new(&l, [1; 16], &r, [2; 16], &parsed, &wrong).unwrap();
        assert!(
            matches!(Program::new(&bad,&res,&mut g),Err(e) if e.code()==ErrorCode::InvalidValue)
        );
        res.release_checked().unwrap();
        parsed.release_checked().unwrap();
        i.release_checked().unwrap();
        clean(l);
        clean(r);
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn join_same_field_bytes_in_distinct_roles_and_left_output_schema() {
        let (total, q) = bounds();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let l = object(&mut root);
        let r = object(&mut root);
        let parsed = parse_sqlj1(
            "SELECT L.ID, \"R\".\"ID\" FROM t AS l LEFT JOIN t AS \"R\" ON l.k=\"R\".k",
            &mut root,
        )
        .unwrap();
        let req = SqlJ1Statement::new(&l, [1; 16], &r, [1; 16], &parsed, &[]).unwrap();
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        let res = inert_resolved(&req, &mut g);
        assert_eq!(res.fields(JoinRole::Left).projection, &[[7; 16]]);
        assert_eq!(res.fields(JoinRole::Right).projection, &[[7; 16]]);
        let cols = schema(&req, &res, &mut g).unwrap();
        assert!(lineage.matches_buffer(&cols));
        let c = cols.as_slice();
        assert_eq!(c[0].role(), JoinRole::Left);
        assert_eq!(c[1].role(), JoinRole::Right);
        assert_eq!(c[0].field_id(), c[1].field_id());
        assert_eq!(c[0].alias(), b"l");
        assert_eq!(c[1].alias(), b"R");
        assert_eq!(c[0].field_name(), b"id");
        assert_eq!(c[1].field_name(), b"ID");
        assert!(!c[0].nullable());
        assert!(c[1].nullable());
        release_columns(cols).unwrap();
        res.release_checked().unwrap();
        parsed.release_checked().unwrap();
        clean(l);
        clean(r);
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    fn staged_row<'a>(n: u64, g: &mut RequestGrant<'a>) -> JoinOutputRow<'a> {
        let mut values = g.try_retained_vector(1).unwrap();
        let value = Value::Integer(BigInt::from_u64(n, g).unwrap());
        assert!(values.try_push_owned(value).is_ok());
        JoinOutputRow { values }
    }
    #[test]
    fn join_incremental_exact_demand_preserves_duplicate_rows_and_drops_prefix_on_budget_refusal() {
        let (total, q) = bounds();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let (mut g, lineage) = root.split_attempt(q).unwrap();
        let mut rows = reserve_rows(0, &mut g).unwrap();
        assert_eq!(rows.capacity(), 0);
        for n in [2, 2, 1] {
            let row = staged_row(n, &mut g);
            rows = append(rows, row, &mut g).unwrap();
        }
        assert_eq!(rows.capacity(), 3);
        assert!(lineage.matches_buffer(&rows));
        for (row, n) in rows.as_slice().iter().zip([2, 2, 1]) {
            assert!(matches!(&row.values()[0],Value::Integer(i) if i.limbs()==[n]));
        }
        release_rows(rows).unwrap();
        let mut short = g
            .split(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 10000)
                    .with(Dimension::RetainedBytes, 10000)
                    .with(Dimension::WorkUnits, 10000)
                    .with(Dimension::BufferedRows, 1),
            )
            .unwrap();
        let rows = reserve_rows(0, &mut short).unwrap();
        let first = staged_row(5, &mut short);
        let rows = append(rows, first, &mut short).unwrap();
        let second = staged_row(6, &mut short);
        assert!(
            matches!(append(rows,second,&mut short),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        short.release_checked().unwrap();
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn join_pre_authorization_name_inventory_is_spelling_based_not_discovered_ids() {
        let (total, q) = bounds();
        let owner = ResourceLedger::new(total);
        let mut root = owner.admit(Estimate::known(total)).unwrap();
        let l = object(&mut root);
        let r = object(&mut root);
        let parsed=parse_sqlj1("SELECT l.id FROM t AS l INNER JOIN t AS r ON l.k=r.k AND (l.aa=1 AND l.bb=1 AND l.AA=2)",&mut root).unwrap();
        let req = SqlJ1Statement::new(&l, [1; 16], &r, [2; 16], &parsed, &[]).unwrap();
        let (mut g, _) = root.split_attempt(q).unwrap();
        let mut previous = None;
        for absent in [false, true] {
            let left = RoleFields::new(1, 3, 0, &mut g).unwrap();
            let right = RoleFields::new(1, 3, 0, &mut g).unwrap();
            let names = g.try_retained_vector(3).unwrap();
            let mut resolved = JoinResolved {
                left,
                right,
                names,
                projection_len: 0,
                left_join: false,
                left_id: [1; 16],
                right_id: [2; 16],
            };
            let work = g.held().get(Dimension::WorkUnits);
            for node in parsed.residual() {
                for atom in atoms(node.kind).into_iter().flatten() {
                    if let AtomKind::Qualified(q) = atom.kind {
                        let aa = same_spelling(
                            q.field,
                            match parsed.residual()[0].kind {
                                ExprKind::Compare(_, a, _) => match a.kind {
                                    AtomKind::Qualified(x) => x.field,
                                    _ => unreachable!(),
                                },
                                _ => unreachable!(),
                            },
                            parsed.source(),
                            &mut g,
                        )
                        .unwrap();
                        let field = if absent {
                            Field {
                                id: [0; 16],
                                domain: None,
                            }
                        } else if aa {
                            Field {
                                id: [7; 16],
                                domain: Some(INTEGER),
                            }
                        } else {
                            Field {
                                id: [8; 16],
                                domain: Some(INTEGER),
                            }
                        };
                        insert_name(
                            &mut resolved,
                            q,
                            JoinRole::Left,
                            field,
                            Purpose::Residual,
                            req.parsed.source(),
                            &mut g,
                        )
                        .unwrap();
                    }
                }
            }
            let consumed = work - g.held().get(Dimension::WorkUnits);
            assert_eq!(resolved.left.residual.as_slice().len(), 2);
            assert_eq!(
                resolved
                    .names
                    .as_slice()
                    .iter()
                    .map(|n| n.index)
                    .collect::<Vec<_>>(),
                vec![0, 1, 0]
            );
            if let Some(prev) = previous {
                assert_eq!(prev, consumed);
            }
            previous = Some(consumed);
            resolved.release_checked().unwrap();
        }
        parsed.release_checked().unwrap();
        clean(l);
        clean(r);
        g.release_checked().unwrap();
        root.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
