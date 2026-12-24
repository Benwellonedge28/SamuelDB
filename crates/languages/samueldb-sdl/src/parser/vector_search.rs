//! Exact selected syntax grammar using original SDL lexer and parser.
use super::{begin_syntax, resource, Result};
use crate::ParsedSyntax;
use samueldb_language_api::VectorSearch;
use samueldb_resource::RequestGrant;
pub fn parse_v1_syntax<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, VectorSearch<'s>, samueldb_language_api::NoExtra>> {
    let (mut p, count) = begin_syntax(source, grant)?;
    p.keyword("SEARCH")?;
    let relation = p.id()?;
    p.keyword("NEAREST")?;
    p.keyword("ON")?;
    let field = p.id()?;
    p.keyword("TO")?;
    let target = p.parameter()?;
    p.keyword("USING")?;
    p.keyword("L2_SQUARED")?;
    let predicate = p.where_predicate(count)?;
    use samueldb_language_api::{Atom, AtomKind, ExprKind};
    let mut check_param = |a: Atom<'s>| -> Result<'s, ()> {
        if matches!(a.kind, AtomKind::Parameter) {
            p.grant
                .consume_work(
                    u64::try_from(a.span.raw().len().min(target.raw().len()))
                        .map_err(|_| super::overflow())?,
                )
                .map_err(resource)?;
            if a.span.raw() == target.raw() {
                return Err(samueldb_language_api::Diagnostic::syntax(a.span));
            }
        }
        Ok(())
    };
    for expr in predicate.as_slice() {
        match expr.kind {
            ExprKind::Bool(a) | ExprKind::IsNull(a, _) => check_param(a)?,
            ExprKind::Compare(_, a, b) => {
                check_param(a)?;
                check_param(b)?
            }
            _ => {}
        }
    }
    p.keyword("TOP")?;
    let top = p.unsigned(false, false)?;
    p.keyword("RETURN")?;
    let projection = p.fields(count)?;
    let with_distance = if p.opt_keyword("WITH")? {
        p.keyword("DISTANCE")?;
        true
    } else {
        false
    };
    let shape = VectorSearch {
        relation,
        field,
        target,
        top,
        with_distance,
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
        let src =
            "SEARCH items NEAREST ON features TO $q USING L2_SQUARED TOP 0 RETURN id WITH DISTANCE";
        let p = parse_v1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.source().text(), src);
        assert_eq!(v.shape().target.raw(), "$q");
        assert_eq!(v.shape().top.raw(), "0");
        assert!(v.shape().with_distance);
        assert_eq!(v.projection()[0].span.raw(), "id");
        p.release_checked().unwrap();
        let p=parse_v1_syntax("SEARCH items NEAREST ON features TO $q USING L2_SQUARED WHERE enabled TOP 10 RETURN id,label WITH DISTANCE",&mut g).unwrap();
        assert!(p.lower(&mut g).is_ok());
        p.release_checked().unwrap();
        assert!(parse_v1_syntax(
            "SEARCH items NEAREST ON features TO $q USING COSINE TOP 1 RETURN id",
            &mut g
        )
        .is_err());
        let trailing = format!("{src}; {src}");
        assert!(parse_v1_syntax(&trailing, &mut g).is_err());
        assert!(parse_v1_syntax(
            "SEARCH items NEAREST ON features TO $q USING L2_SQUARED WHERE a=$q TOP 1 RETURN id",
            &mut g
        )
        .is_err());
        let foreign = ResourceLedger::new(q);
        let mut f = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_v1_syntax(src, &mut g).unwrap();
        assert!(p.lower(&mut f).is_err());
        p.release_checked().unwrap();
        f.release_checked().unwrap();
        let low = Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(low);
        let mut small = ledger.admit(Estimate::known(low)).unwrap();
        assert!(parse_v1_syntax(src, &mut small).is_err());
        small.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
