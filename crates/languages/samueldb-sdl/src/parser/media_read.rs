//! Exact selected syntax grammar using original SDL lexer and parser.
use super::{begin_syntax, resource, Result};
use crate::lexer::Kind;
use crate::ParsedSyntax;
use samueldb_language_api::{MediaRead, MediaSelection};
use samueldb_resource::RequestGrant;
pub fn parse_media1_syntax<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, MediaRead<'s>, samueldb_language_api::NoExtra>> {
    let (mut p, _count) = begin_syntax(source, grant)?;
    p.keyword("READ")?;
    p.keyword("MEDIA")?;
    let asset = p.parameter()?;
    p.keyword("AT")?;
    p.keyword("REVISION")?;
    let revision = p.parameter()?;
    p.keyword("RETURN")?;
    let selection = if p.keyword_is("METADATA")? {
        MediaSelection::Metadata(p.keyword("METADATA")?)
    } else if p.opt_keyword("BYTES")? {
        p.keyword("RANGE")?;
        p.expect(Kind::BracketOpen)?;
        let from = p.parameter()?;
        p.expect(Kind::Comma)?;
        let to = p.parameter()?;
        p.expect(Kind::Close)?;
        MediaSelection::Bytes { from, to }
    } else {
        p.keyword("ANNOTATIONS")?;
        p.keyword("KIND")?;
        MediaSelection::Annotations(p.id()?)
    };
    let shape = MediaRead {
        asset,
        revision,
        selection,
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
        let src = "READ MEDIA $asset AT REVISION $rev RETURN ANNOTATIONS KIND note";
        let p = parse_media1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.source().text(), src);
        assert_eq!(v.shape().asset.raw(), "$asset");
        assert!(
            matches!(v.shape().selection,MediaSelection::Annotations(n) if n.span.raw()=="note")
        );
        assert_eq!(v.projection().len(), 0);
        p.release_checked().unwrap();
        let p = parse_media1_syntax(
            "READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$from,$to)",
            &mut g,
        )
        .unwrap();
        assert!(p.lower(&mut g).is_ok());
        p.release_checked().unwrap();
        assert!(parse_media1_syntax("READ MEDIA $asset RETURN METADATA", &mut g).is_err());
        let trailing = format!("{src}; {src}");
        assert!(parse_media1_syntax(&trailing, &mut g).is_err());

        let foreign = ResourceLedger::new(q);
        let mut f = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_media1_syntax(src, &mut g).unwrap();
        assert!(p.lower(&mut f).is_err());
        p.release_checked().unwrap();
        f.release_checked().unwrap();
        let low = Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(low);
        let mut small = ledger.admit(Estimate::known(low)).unwrap();
        assert!(parse_media1_syntax(src, &mut small).is_err());
        small.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
