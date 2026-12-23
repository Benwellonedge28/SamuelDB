//! Exact selected syntax grammar using original SDL lexer and parser.
use super::{begin_syntax, resource, Result};
use crate::ParsedSyntax;
use samueldb_language_api::{TemporalRead, TemporalTarget};
use samueldb_resource::RequestGrant;
pub fn parse_t1_syntax<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, TemporalRead<'s>, samueldb_language_api::NoExtra>> {
    let (mut p, count) = begin_syntax(source, grant)?;
    p.keyword("FROM")?;
    let relation = p.id()?;
    p.keyword("AS")?;
    p.keyword("OF")?;
    let target = if p.keyword_is("BASE")? {
        TemporalTarget::Base(p.keyword("BASE")?)
    } else if p.opt_keyword("COMMIT")? {
        TemporalTarget::Commit(p.unsigned(true, true)?)
    } else {
        p.keyword("TERMINAL")?;
        TemporalTarget::Terminal(p.parameter()?)
    };
    let predicate = p.where_predicate(count)?;
    p.keyword("SELECT")?;
    let projection = p.fields(count)?;
    let order = if p.opt_keyword("ORDER")? {
        p.keyword("BY")?;
        Some((p.id()?, p.opt_keyword("ASC")?))
    } else {
        None
    };
    let limit = if p.opt_keyword("LIMIT")? {
        Some(p.unsigned(false, false)?)
    } else {
        None
    };
    let shape = TemporalRead {
        relation,
        target,
        order,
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
        let src = "FROM items AS OF TERMINAL $cut SELECT id";
        let p = parse_t1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.source().text(), src);
        assert!(matches!(v.shape().target,TemporalTarget::Terminal(x) if x.raw()=="$cut"));
        assert_eq!(v.projection()[0].span.raw(), "id");
        p.release_checked().unwrap();
        let p = parse_t1_syntax(
            "FROM items AS OF COMMIT 2 WHERE enabled SELECT id ORDER BY id ASC LIMIT 3",
            &mut g,
        )
        .unwrap();
        assert!(p.lower(&mut g).is_ok());
        p.release_checked().unwrap();
        assert!(parse_t1_syntax("FROM items AS OF COMMIT 0 SELECT id", &mut g).is_err());
        let trailing = format!("{src}; {src}");
        assert!(parse_t1_syntax(&trailing, &mut g).is_err());

        let foreign = ResourceLedger::new(q);
        let mut f = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_t1_syntax(src, &mut g).unwrap();
        assert!(p.lower(&mut f).is_err());
        p.release_checked().unwrap();
        f.release_checked().unwrap();
        let low = Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(low);
        let mut small = ledger.admit(Estimate::known(low)).unwrap();
        assert!(parse_t1_syntax(src, &mut small).is_err());
        small.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
