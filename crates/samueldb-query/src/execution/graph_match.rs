//! Exact one-directed-edge synthetic occurrence evaluation.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::graph::{Fixture, Id, Scope};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::{validate_value, Presence, TypeDescriptor, Value};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    From,
    Edge,
    To,
}
#[derive(Clone, Copy)]
pub struct Field {
    pub role: Role,
    pub index: usize,
    pub ty: TypeDescriptor,
    pub permitted: bool,
    pub optional: bool,
}
#[derive(Clone, Copy)]
pub struct Pattern {
    pub scope: Scope,
    pub from: Id,
    pub edge: Id,
    pub to: Id,
}
pub struct EdgeProperties<'v, 'a> {
    pub id: Id,
    pub values: &'v [Presence<&'v Value<'a>>],
}
pub struct Cell<'a> {
    pub ty: TypeDescriptor,
    pub value: Presence<Value<'a>>,
}
pub struct Match<'a> {
    pub edge: Id,
    pub fields: ChargedBuffer<'a, Vec<Cell<'a>>>,
}
pub struct Matches<'a>(ChargedBuffer<'a, Vec<Match<'a>>>);
impl Matches<'_> {
    pub fn rows(&self) -> &[Match<'_>] {
        self.0.as_slice()
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut result = Ok(());
        while let Some(mut row) = self.0.swap_remove_owned(0) {
            while let Some(v) = row.fields.swap_remove_owned(0) {
                if let Presence::Present(v) = v.value {
                    result = result.and(v.release_checked())
                }
            }
            result = result.and(row.fields.release_checked())
        }
        result.and(self.0.release_checked())
    }
}
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn check(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(G1vError::refusal(
            ErrorCode::Cancelled,
            OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
fn valid(v: &Presence<&Value<'_>>, field: Field, g: &RequestGrant<'_>) -> Result<()> {
    match v {
        Presence::Missing if field.optional => Ok(()),
        Presence::Null if field.ty.allows_null() => Ok(()),
        Presence::Present(v) if !matches!(v, Value::Null) && v.same_ledger(g) => {
            validate_value(field.ty, v)
        }
        _ => Err(invalid()),
    }
}
fn read<'v, 'a>(
    f: Field,
    from: &'v [Value<'a>],
    edge: &'v [Presence<&'v Value<'a>>],
    to: &'v [Value<'a>],
) -> Result<Presence<&'v Value<'a>>> {
    if f.role == Role::Edge {
        return Ok(match edge.get(f.index).ok_or_else(invalid)? {
            Presence::Missing => Presence::Missing,
            Presence::Null => Presence::Null,
            Presence::Present(v) => Presence::Present(*v),
        });
    }
    let v = if f.role == Role::From { from } else { to }
        .get(f.index)
        .ok_or_else(invalid)?;
    Ok(if matches!(v, Value::Null) {
        Presence::Null
    } else {
        Presence::Present(v)
    })
}
#[allow(clippy::too_many_arguments)]
pub fn evaluate<'a>(
    fixture: &Fixture<'_, 'a>,
    pattern: Pattern,
    expected_nodes: &[Id],
    expected_edges: &[Id],
    edge_values: &[EdgeProperties<'_, 'a>],
    edge_decl: &[Field],
    project: &[Field],
    predicate: Option<(Field, &Value<'a>)>,
    cap: usize,
    allowed: bool,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Matches<'a>> {
    check(g, c)?;
    if !allowed
        || pattern.scope != fixture.scope
        || fixture.nodes.len() != expected_nodes.len()
        || fixture.edges.len() != expected_edges.len()
        || fixture.edges.len() != edge_values.len()
        || project.is_empty()
    {
        return Err(invalid());
    }
    let kind = |id| {
        fixture
            .kinds
            .iter()
            .find(|k| k.id == id)
            .ok_or_else(invalid)
    };
    let from = kind(pattern.from)?;
    let to = kind(pattern.to)?;
    if !fixture.edge_kinds.contains(&pattern.edge) {
        return Err(invalid());
    }
    for (i, f) in edge_decl.iter().enumerate() {
        check(g, c)?;
        if f.role != Role::Edge || f.index != i {
            return Err(invalid());
        }
    }
    let bind = |f: Field| -> Result<()> {
        let declared = match f.role {
            Role::From => from.fields.get(f.index).copied(),
            Role::To => to.fields.get(f.index).copied(),
            Role::Edge => edge_decl
                .get(f.index)
                .filter(|x| x.optional == f.optional && x.permitted)
                .map(|x| x.ty),
        };
        if !f.permitted || declared != Some(f.ty) {
            return Err(invalid());
        }
        Ok(())
    };
    for p in project {
        check(g, c)?;
        bind(*p)?
    }
    if let Some((f, v)) = predicate {
        bind(f)?;
        if !v.same_ledger(g) {
            return Err(invalid());
        }
        validate_value(f.ty, v)?;
    }
    fixture.validate(g, c)?;
    for (i, n) in fixture.nodes.iter().enumerate() {
        check(g, c)?;
        if expected_nodes[i] != n.id {
            return Err(invalid());
        }
    }
    let mut order =
        g.try_retained_vector(u64::try_from(fixture.edges.len()).map_err(|_| invalid())?)?;
    for (i, e) in fixture.edges.iter().enumerate() {
        check(g, c)?;
        if e.id != expected_edges[i]
            || edge_values[i].id != e.id
            || edge_values[i].values.len() != edge_decl.len()
        {
            return Err(invalid());
        }
        for (v, f) in edge_values[i].values.iter().zip(edge_decl) {
            check(g, c)?;
            valid(v, *f, g)?;
        }
        order.try_push(i)?;
        let mut k = order.as_slice().len() - 1;
        while k > 0 && fixture.edges[order.as_slice()[k - 1]].id > e.id {
            check(g, c)?;
            order.as_mut_slice().swap(k - 1, k);
            k -= 1;
        }
    }
    let mut out = Matches(g.try_retained_vector(
        u64::try_from(cap.min(fixture.edges.len())).map_err(|_| invalid())?,
    )?);
    for i in order.as_slice() {
        if out.rows().len() == cap {
            break;
        }
        check(g, c)?;
        let e = &fixture.edges[*i];
        if e.kind != pattern.edge {
            continue;
        }
        let a = fixture
            .nodes
            .iter()
            .find(|n| n.id == e.from)
            .ok_or_else(invalid)?;
        let b = fixture
            .nodes
            .iter()
            .find(|n| n.id == e.to)
            .ok_or_else(invalid)?;
        g.consume_work(u64::try_from(fixture.nodes.len()).map_err(|_| invalid())?)?;
        if a.kind != pattern.from || b.kind != pattern.to {
            continue;
        }
        let ev = edge_values[*i].values;
        if let Some((f, target)) = predicate {
            let v = read(f, a.properties, ev, b.properties)?;
            if !matches!(v,Presence::Present(v) if crate::expression::compare(f.ty.declared(),crate::expression::CompareOp::Eq,v,target,g)?==crate::expression::Truth::True)
            {
                continue;
            }
        }
        let mut values =
            g.try_retained_vector(u64::try_from(project.len()).map_err(|_| invalid())?)?;
        for f in project {
            check(g, c)?;
            let v = read(*f, a.properties, ev, b.properties)?;
            valid(&v, *f, g)?;
            values
                .try_push_owned(Cell {
                    ty: f.ty,
                    value: match v {
                        Presence::Missing => Presence::Missing,
                        Presence::Null => Presence::Null,
                        Presence::Present(v) => Presence::Present(v.copy_charged(g)?),
                    },
                })
                .map_err(|_| invalid())?;
        }
        out.0
            .try_push_owned(Match {
                edge: e.id,
                fields: values,
            })
            .map_err(|_| invalid())?;
    }
    order.release_checked()?;
    check(g, c)?;
    Ok(out)
}
