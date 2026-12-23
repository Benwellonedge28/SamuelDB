//! Exact selected syntax grammar using original SDL lexer and parser.
use super::{begin_syntax, resource, Result};
use crate::lexer::Kind;
use crate::ParsedSyntax;
use samueldb_language_api::{Aggregate, Reducer, TimeSeries};
use samueldb_resource::RequestGrant;
pub fn parse_ts1_syntax<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, TimeSeries<'s>, Aggregate<'s>>> {
    let (mut p, count) = begin_syntax(source, grant)?;
    p.keyword("FROM")?;
    p.keyword("SERIES")?;
    let relation = p.id()?;
    p.keyword("TIME")?;
    let axis = p.id()?;
    p.keyword("RANGE")?;
    p.expect(Kind::BracketOpen)?;
    let start = p.parameter()?;
    p.expect(Kind::Comma)?;
    let end = p.parameter()?;
    p.expect(Kind::Close)?;
    p.keyword("BUCKET")?;
    p.keyword("EVERY")?;
    let width = p.parameter()?;
    p.keyword("ORIGIN")?;
    let origin = p.parameter()?;
    let predicate = p.where_predicate(count)?;
    p.keyword("SELECT")?;
    let mut extra = p
        .grant
        .try_retained_vector::<Aggregate<'s>>(count)
        .map_err(resource)?;
    loop {
        let (kind, field) = if p.opt_keyword("COUNT_ROWS")? {
            (Reducer::CountRows, None)
        } else {
            let kind = if p.opt_keyword("COUNT_VALUES")? {
                Reducer::CountValues
            } else if p.opt_keyword("SUM")? {
                Reducer::Sum
            } else if p.opt_keyword("MIN")? {
                Reducer::Min
            } else {
                p.keyword("MAX")?;
                Reducer::Max
            };
            p.expect(Kind::Open)?;
            let field = p.id()?;
            p.expect(Kind::Close)?;
            (kind, Some(field))
        };
        for prior in extra.as_slice() {
            p.grant.consume_work(1).map_err(resource)?;
            if prior.kind == kind {
                let same = match (prior.field, field) {
                    (None, None) => true,
                    (Some(a), Some(b)) => {
                        p.grant
                            .consume_work(
                                u64::try_from(a.span.raw().len().min(b.span.raw().len()))
                                    .map_err(|_| super::overflow())?,
                            )
                            .map_err(resource)?;
                        if a.quoted || b.quoted {
                            a.quoted == b.quoted && a.span.raw() == b.span.raw()
                        } else {
                            a.span.raw().eq_ignore_ascii_case(b.span.raw())
                        }
                    }
                    _ => false,
                };
                if same {
                    return Err(p.syntax());
                }
            }
        }
        extra
            .try_push(Aggregate { kind, field })
            .map_err(resource)?;
        if p.take(Kind::Comma)?.is_none() {
            break;
        }
    }
    let include_empty = if p.opt_keyword("INCLUDE")? {
        p.keyword("EMPTY")?;
        true
    } else {
        false
    };
    let shape = TimeSeries {
        relation,
        axis,
        start,
        end,
        width,
        origin,
        include_empty,
    };
    let projection = p.grant.try_retained_vector(0).map_err(resource)?;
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
        let src="FROM SERIES sensor TIME observed RANGE [$start,$end) BUCKET EVERY $width ORIGIN $origin SELECT COUNT_ROWS, SUM(reading) INCLUDE EMPTY";
        let p = parse_ts1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.source().text(), src);
        assert_eq!(v.shape().width.raw(), "$width");
        assert_eq!(v.extra().len(), 2);
        assert_eq!(v.extra()[1].kind, Reducer::Sum);
        assert!(v.shape().include_empty);
        p.release_checked().unwrap();
        let p=parse_ts1_syntax("FROM SERIES sensor TIME observed RANGE [$a,$b) BUCKET EVERY $w ORIGIN $o WHERE enabled SELECT COUNT_VALUES(reading), MIN(reading)",&mut g).unwrap();
        assert!(p.lower(&mut g).is_ok());
        p.release_checked().unwrap();
        assert!(parse_ts1_syntax("FROM SERIES sensor TIME observed RANGE [$a,$b) BUCKET EVERY $w ORIGIN $o SELECT SUM(reading), SUM(READING)",&mut g).is_err());
        let trailing = format!("{src}; {src}");
        assert!(parse_ts1_syntax(&trailing, &mut g).is_err());

        let foreign = ResourceLedger::new(q);
        let mut f = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_ts1_syntax(src, &mut g).unwrap();
        assert!(p.lower(&mut f).is_err());
        p.release_checked().unwrap();
        f.release_checked().unwrap();
        let low = Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(low);
        let mut small = ledger.admit(Estimate::known(low)).unwrap();
        assert!(parse_ts1_syntax(src, &mut small).is_err());
        small.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
