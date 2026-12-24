//! Exact selected syntax grammar using original SDL lexer and parser.
use super::{begin_syntax, resource, Result};
use crate::ParsedSyntax;
use samueldb_language_api::{StreamStart, Subscription};
use samueldb_resource::RequestGrant;
pub fn parse_stream1_syntax<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, Subscription<'s>, samueldb_language_api::NoExtra>> {
    let (mut p, count) = begin_syntax(source, grant)?;
    p.keyword("SUBSCRIBE")?;
    let relation = p.id()?;
    let predicate = p.where_predicate(count)?;
    p.keyword("EMIT")?;
    p.keyword("CHANGES")?;
    let project = p.opt_keyword("PROJECT")?;
    let projection = if project {
        p.fields(count)?
    } else {
        p.grant.try_retained_vector(0).map_err(resource)?
    };
    let start = if p.opt_keyword("FROM")? {
        StreamStart::Now(p.keyword("NOW")?)
    } else {
        p.keyword("AFTER")?;
        StreamStart::After(p.parameter()?)
    };
    let shape = Subscription {
        relation,
        project,
        start,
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
        let src = "SUBSCRIBE items EMIT CHANGES AFTER $cursor";
        let p = parse_stream1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.source().text(), src);
        assert!(matches!(v.shape().start,StreamStart::After(x) if x.raw()=="$cursor"));
        assert!(!v.shape().project);
        p.release_checked().unwrap();
        let p = parse_stream1_syntax(
            "SUBSCRIBE items WHERE enabled EMIT CHANGES PROJECT id FROM NOW",
            &mut g,
        )
        .unwrap();
        assert!(p.lower(&mut g).is_ok());
        p.release_checked().unwrap();
        assert!(parse_stream1_syntax("SUBSCRIBE items EMIT CHANGES AFTER", &mut g).is_err());
        let trailing = format!("{src}; {src}");
        assert!(parse_stream1_syntax(&trailing, &mut g).is_err());

        let foreign = ResourceLedger::new(q);
        let mut f = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_stream1_syntax(src, &mut g).unwrap();
        assert!(p.lower(&mut f).is_err());
        p.release_checked().unwrap();
        f.release_checked().unwrap();
        let low = Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(low);
        let mut small = ledger.admit(Estimate::known(low)).unwrap();
        assert!(parse_stream1_syntax(src, &mut small).is_err());
        small.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
