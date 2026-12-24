//! Exact one-edge forward graph grammar.
use super::{begin_syntax, resource, Parser, Result};
use crate::{lexer::Kind, ParsedSyntax};
use samueldb_language_api::{Atom, AtomKind, ExprKind, GraphField, GraphRead, GraphRole};
use samueldb_resource::RequestGrant;
impl<'s, 'g> Parser<'s, '_, 'g> {
    pub(super) fn graph_field(&mut self) -> Result<'s, GraphField<'s>> {
        let role = self.id()?;
        self.expect(Kind::Dot)?;
        let property = self.id()?;
        Ok(GraphField {
            role,
            property,
            span: role
                .span
                .through(property.span)
                .ok_or_else(|| self.syntax())?,
        })
    }
    fn graph_role(&mut self) -> Result<'s, GraphRole<'s>> {
        let alias = self.id()?;
        self.expect(Kind::Colon)?;
        let label = self.id()?;
        Ok(GraphRole { alias, label })
    }
    fn graph_access(&mut self, f: GraphField<'s>, roles: [GraphRole<'s>; 3]) -> Result<'s, ()> {
        for r in roles {
            if self.names_equal(f.role, r.alias)? {
                return Ok(());
            }
        }
        Err(self.syntax())
    }
}
pub fn parse_g1_syntax<'s, 'g>(
    src: &'s str,
    g: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, GraphRead<'s>, GraphField<'s>>> {
    let (mut p, count) = begin_syntax(src, g)?;
    p.keyword("IN")?;
    p.keyword("GRAPH")?;
    let graph = p.id()?;
    p.keyword("MATCH")?;
    p.expect(Kind::Open)?;
    let from = p.graph_role()?;
    p.expect(Kind::Close)?;
    p.expect(Kind::EdgeOpen)?;
    let edge = p.graph_role()?;
    p.expect(Kind::EdgeClose)?;
    p.expect(Kind::Open)?;
    let to = p.graph_role()?;
    p.expect(Kind::Close)?;
    if p.names_equal(from.alias, edge.alias)?
        || p.names_equal(from.alias, to.alias)?
        || p.names_equal(edge.alias, to.alias)?
    {
        return Err(p.syntax());
    }
    let roles = [from, edge, to];
    let predicate = p.where_predicate(count)?;
    let mut check = |a: Atom<'s>| -> Result<'s, ()> {
        if let AtomKind::GraphField(f) = a.kind {
            p.graph_access(f, roles)?;
        }
        Ok(())
    };
    for e in predicate.as_slice() {
        match e.kind {
            ExprKind::Bool(a) | ExprKind::IsNull(a, _) | ExprKind::IsMissing(a, _) => check(a)?,
            ExprKind::Compare(_, a, b) => {
                check(a)?;
                check(b)?;
            }
            _ => {}
        }
    }
    p.keyword("RETURN")?;
    let mut extra = p.grant.try_retained_vector(count).map_err(resource)?;
    loop {
        let f = p.graph_field()?;
        p.graph_access(f, roles)?;
        extra.try_push(f).map_err(resource)?;
        if p.take(Kind::Comma)?.is_none() {
            break;
        }
    }
    let limit = if p.take(Kind::Limit)?.is_some() {
        Some(p.unsigned(false, false)?)
    } else {
        None
    };
    let projection = p.grant.try_retained_vector(0).map_err(resource)?;
    p.finish(
        GraphRead {
            graph,
            from,
            edge,
            to,
            limit,
        },
        projection,
        predicate,
        extra,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn graph_exact() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000000)
            .with(Dimension::RetainedBytes, 1000000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::NestingDepth, 100);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let src="IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) WHERE b.age IS NOT MISSING RETURN a.name,b.name LIMIT 2";
        let p = parse_g1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.shape().from.alias.span.raw(), "a");
        assert_eq!(v.extra()[1].property.span.raw(), "name");
        assert!(matches!(
            v.predicates()[0].kind,
            ExprKind::IsMissing(_, true)
        ));
        p.release_checked().unwrap();
        for bad in ["IN GRAPH social MATCH (a:Person)-[a:Knows]->(b:Person) RETURN b.name","IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) RETURN x.name","IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) WHERE age IS NULL RETURN b.name"]{assert!(parse_g1_syntax(bad,&mut g).is_err());}
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
