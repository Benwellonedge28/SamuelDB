//! Exact selected syntax grammar using original SDL lexer and parser.
use super::{begin_syntax, resource, Result};
use crate::ParsedSyntax;
use samueldb_language_api::MediaSearch;
use samueldb_resource::RequestGrant;
pub fn parse_mediaq1_syntax<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, MediaSearch<'s>, samueldb_language_api::NoExtra>> {
    let (mut p, _count) = begin_syntax(source, grant)?;
    p.keyword("SEARCH")?;
    p.keyword("MEDIA")?;
    let collection = p.id()?;
    let text = if p.opt_keyword("TEXT")? {
        p.keyword("MATCH")?;
        Some(p.parameter()?)
    } else {
        None
    };
    let vector = if p.opt_keyword("VECTOR")? {
        p.keyword("NEAREST")?;
        p.keyword("TO")?;
        Some(p.parameter()?)
    } else {
        None
    };
    if text.is_none() && vector.is_none() {
        return Err(p.syntax());
    }
    p.keyword("TOP")?;
    let top = p.unsigned(false, false)?;
    p.keyword("RETURN")?;
    p.keyword("REVISIONS")?;
    let shape = MediaSearch {
        collection,
        text,
        vector,
        top,
    };
    let projection = p.grant.try_retained_vector(0).map_err(resource)?;
    let predicate = p.grant.try_retained_vector(0).map_err(resource)?;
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
        let src = "SEARCH MEDIA corpus VECTOR NEAREST TO $q TOP 0 RETURN REVISIONS";
        let p = parse_mediaq1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.source().text(), src);
        assert_eq!(v.shape().vector.unwrap().raw(), "$q");
        assert!(v.shape().text.is_none());
        assert_eq!(v.shape().top.raw(), "0");
        p.release_checked().unwrap();
        let p = parse_mediaq1_syntax(
            "SEARCH MEDIA corpus TEXT MATCH $text VECTOR NEAREST TO $vector TOP 2 RETURN REVISIONS",
            &mut g,
        )
        .unwrap();
        assert!(p.lower(&mut g).is_ok());
        p.release_checked().unwrap();
        assert!(
            parse_mediaq1_syntax("SEARCH MEDIA corpus TOP 2 RETURN REVISIONS", &mut g).is_err()
        );
        let trailing = format!("{src}; {src}");
        assert!(parse_mediaq1_syntax(&trailing, &mut g).is_err());

        let foreign = ResourceLedger::new(q);
        let mut f = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_mediaq1_syntax(src, &mut g).unwrap();
        assert!(p.lower(&mut f).is_err());
        p.release_checked().unwrap();
        f.release_checked().unwrap();
        let low = Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(low);
        let mut small = ledger.admit(Estimate::known(low)).unwrap();
        assert!(parse_mediaq1_syntax(src, &mut small).is_err());
        small.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
