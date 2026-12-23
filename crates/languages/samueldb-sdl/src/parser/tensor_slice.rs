//! Exact selected syntax grammar using original SDL lexer and parser.
use super::{begin_syntax, resource, Result};
use crate::lexer::Kind;
use crate::ParsedSyntax;
use samueldb_language_api::{AxisSlice, TensorResult, TensorSlice};
use samueldb_resource::RequestGrant;
pub fn parse_tensor1_syntax<'s, 'g>(
    source: &'s str,
    grant: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, TensorSlice<'s>, AxisSlice<'s>>> {
    let (mut p, count) = begin_syntax(source, grant)?;
    p.keyword("FROM")?;
    p.keyword("TENSOR")?;
    let collection = p.id()?;
    p.keyword("SLICE")?;
    p.expect(Kind::BracketOpen)?;
    let mut extra = p.grant.try_retained_vector(count).map_err(resource)?;
    let result = (|| {
        loop {
            let start = p.unsigned(true, false)?;
            p.expect(Kind::Colon)?;
            let end = p.unsigned(true, false)?;
            p.grant
                .consume_work(
                    u64::try_from(start.raw().len().min(end.raw().len()))
                        .map_err(|_| super::overflow())?,
                )
                .map_err(resource)?;
            if start.raw().len() > end.raw().len()
                || start.raw().len() == end.raw().len() && start.raw() > end.raw()
            {
                return Err(p.syntax());
            }
            let stride = if p.take(Kind::Colon)?.is_some() {
                Some(p.unsigned(true, true)?)
            } else {
                None
            };
            extra
                .try_push(AxisSlice { start, end, stride })
                .map_err(resource)?;
            if p.take(Kind::Comma)?.is_none() {
                break;
            }
        }
        p.expect(Kind::BracketClose)?;
        let result = if p.opt_keyword("RETURN")? {
            p.keyword("VALUES")?;
            TensorResult::Values
        } else {
            p.keyword("REDUCE")?;
            if p.opt_keyword("COUNT")? {
                TensorResult::Count
            } else if p.opt_keyword("SUM")? {
                TensorResult::Sum
            } else if p.opt_keyword("MIN")? {
                TensorResult::Min
            } else {
                p.keyword("MAX")?;
                TensorResult::Max
            }
        };
        Ok(result)
    })();
    let result = match result {
        Ok(x) => x,
        Err(e) => {
            extra.release_checked().map_err(resource)?;
            return Err(e);
        }
    };
    let shape = TensorSlice { collection, result };
    let projection = p.grant.try_retained_vector(0).map_err(resource)?;
    let predicate = p.grant.try_retained_vector(0).map_err(resource)?;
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
        let src = "FROM TENSOR samples SLICE [0:0,0:6:2] RETURN VALUES";
        let p = parse_tensor1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.source().text(), src);
        assert_eq!(v.extra().len(), 2);
        assert_eq!(v.extra()[0].end.raw(), "0");
        assert_eq!(v.extra()[1].stride.unwrap().raw(), "2");
        assert_eq!(v.shape().result, TensorResult::Values);
        p.release_checked().unwrap();
        let p = parse_tensor1_syntax("FROM TENSOR samples SLICE [1:4,0:6:2] REDUCE SUM", &mut g)
            .unwrap();
        assert!(p.lower(&mut g).is_ok());
        p.release_checked().unwrap();
        assert!(
            parse_tensor1_syntax("FROM TENSOR samples SLICE [1:4:0] RETURN VALUES", &mut g)
                .is_err()
        );
        let trailing = format!("{src}; {src}");
        assert!(parse_tensor1_syntax(&trailing, &mut g).is_err());

        let foreign = ResourceLedger::new(q);
        let mut f = foreign.admit(Estimate::known(q)).unwrap();
        let p = parse_tensor1_syntax(src, &mut g).unwrap();
        assert!(p.lower(&mut f).is_err());
        p.release_checked().unwrap();
        f.release_checked().unwrap();
        let low = Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000);
        let ledger = ResourceLedger::new(low);
        let mut small = ledger.admit(Estimate::known(low)).unwrap();
        assert!(parse_tensor1_syntax(src, &mut small).is_err());
        small.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
