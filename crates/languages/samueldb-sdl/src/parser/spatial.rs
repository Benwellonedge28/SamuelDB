//! Exact selected syntax grammar using original SDL lexer and parser.
use super::{begin_syntax, resource, Result};
use crate::lexer::Kind;
use crate::ParsedSyntax;
use samueldb_language_api::{SpatialPredicate, SpatialRead};
use samueldb_resource::RequestGrant;
pub fn parse_sp1_syntax<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, SpatialRead<'s>, samueldb_language_api::NoExtra>> {
    let (mut p, count) = begin_syntax(source, grant)?;
    p.keyword("FROM")?;
    p.keyword("SPATIAL")?;
    let relation = p.id()?;
    p.keyword("WHERE")?;
    let field = p.id()?;
    let test = if p.opt_keyword("INTERSECTS")? {
        SpatialPredicate::Intersects
    } else {
        p.keyword("CONTAINED_CLOSED")?;
        SpatialPredicate::ContainedClosed
    };
    let rectangle = p.parameter()?;
    let has = p.opt_keyword("AND")?;
    let mut predicate = p
        .grant
        .try_retained_vector(if has { count } else { 0 })
        .map_err(resource)?;
    if has {
        p.expect(Kind::Open)?;
        p.predicate_until_close(&mut predicate, count)?;
        p.expect(Kind::Close)?;
    }
    p.keyword("SELECT")?;
    let projection = p.fields(count)?;
    let limit = if p.opt_keyword("LIMIT")? {
        Some(p.unsigned(false, false)?)
    } else {
        None
    };
    let shape = SpatialRead {
        relation,
        field,
        rectangle,
        test,
        limit,
    };
    let extra = p.grant.try_retained_vector(0).map_err(resource)?;
    p.finish(shape, projection, predicate, extra)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn q() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::InputBytes, 100_000)
            .with(Dimension::WorkUnits, 100_000)
            .with(Dimension::NestingDepth, 100)
    }
    #[test]
    fn exact_approved_grammar_and_neutral_identity() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let src = "FROM SPATIAL parcels WHERE footprint CONTAINED_CLOSED $box SELECT id LIMIT 0";
        let p = parse_sp1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.source().text(), src);
        assert_eq!(v.shape().rectangle.raw(), "$box");
        assert_eq!(v.shape().test, SpatialPredicate::ContainedClosed);
        assert_eq!(v.shape().limit.unwrap().raw(), "0");
        p.release_checked().unwrap();
        let p=parse_sp1_syntax("FROM SPATIAL parcels WHERE footprint INTERSECTS $box AND (enabled) SELECT id,label LIMIT 20",&mut g).unwrap();
        assert!(p.lower(&mut g).is_ok());
        p.release_checked().unwrap();
        assert!(parse_sp1_syntax("FROM SPATIAL parcels WHERE footprint INTERSECTS $box AND footprint INTERSECTS $other SELECT id",&mut g).is_err());
        let trailing = format!("{src}; {src}");
        assert!(parse_sp1_syntax(&trailing, &mut g).is_err());
        assert!(parse_sp1_syntax(
            "FROM SPATIAL parcels WHERE footprint INTERSECTS $box AND (a) OR b SELECT id",
            &mut g
        )
        .is_err());
        let foreign = ResourceLedger::new(q);
        let mut f = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_sp1_syntax(src, &mut g).unwrap();
        assert!(p.lower(&mut f).is_err());
        p.release_checked().unwrap();
        f.release_checked().unwrap();
        let low = Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(low);
        let mut small = ledger.admit(Estimate::known(low)).unwrap();
        assert!(parse_sp1_syntax(src, &mut small).is_err());
        small.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
