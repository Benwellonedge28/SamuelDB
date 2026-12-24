//! Exact static root path syntax, one document scope only.
use super::{begin_syntax, resource, Parser, Result};
use crate::{lexer::Kind, ParsedSyntax};
use samueldb_language_api::{DocumentExtra, DocumentPath, DocumentRead, PathStep, PathStepKind};
use samueldb_resource::RequestGrant;
impl<'s, 'g> Parser<'s, '_, 'g> {
    pub(super) fn document_path(&mut self) -> Result<'s, DocumentPath<'s>> {
        let root = self.id()?;
        let expected = self.doc_root.ok_or_else(|| self.syntax())?;
        if !self.names_equal(root, expected)? {
            return Err(self.syntax());
        }
        let first = self
            .doc_extra
            .as_ref()
            .ok_or_else(|| self.syntax())?
            .as_slice()
            .len();
        let mut count = 0usize;
        let end = loop {
            self.expect(Kind::BracketOpen)?;
            let (span, kind) = if self.at(Kind::String) {
                (self.advance()?.span, PathStepKind::Member)
            } else {
                (self.unsigned(true, false)?, PathStepKind::Index)
            };
            let end = self.expect(Kind::BracketClose)?.span;
            self.doc_extra
                .as_mut()
                .expect("initialized by selected parser")
                .try_push(DocumentExtra::Step(PathStep { kind, span }))
                .map_err(resource)?;
            count = count.checked_add(1).ok_or_else(super::overflow)?;
            if !self.at(Kind::BracketOpen) {
                break end;
            }
        };
        Ok(DocumentPath {
            root,
            span: root.span.through(end).ok_or_else(|| self.syntax())?,
            first,
            count,
        })
    }
}
pub fn parse_d1_syntax<'s, 'g>(
    src: &'s str,
    g: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, DocumentRead<'s>, DocumentExtra<'s>>> {
    let (mut p, count) = begin_syntax(src, g)?;
    p.keyword("FROM")?;
    p.keyword("DOCUMENT")?;
    let collection = p.id()?;
    p.keyword("AS")?;
    let root = p.id()?;
    p.doc_root = Some(root);
    p.doc_extra = Some(p.grant.try_retained_vector(count).map_err(resource)?);
    let predicate = p.where_predicate(count)?;
    p.keyword("SELECT")?;
    let mut projection = p.grant.try_retained_vector(count).map_err(resource)?;
    loop {
        let path = p.document_path()?;
        p.keyword("AS")?;
        let alias = p.id()?;
        for &prior in projection.as_slice() {
            if p.names_equal(prior, alias)? {
                return Err(p.syntax());
            }
        }
        projection.try_push(alias).map_err(resource)?;
        p.doc_extra
            .as_mut()
            .expect("initialized")
            .try_push(DocumentExtra::Projection { path, alias })
            .map_err(resource)?;
        if p.take(Kind::Comma)?.is_none() {
            break;
        }
    }
    let limit = if p.take(Kind::Limit)?.is_some() {
        Some(p.unsigned(false, false)?)
    } else {
        None
    };
    let extra = p.doc_extra.take().expect("initialized");
    p.finish(
        DocumentRead {
            collection,
            root,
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
    fn static_path_exact() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000000)
            .with(Dimension::RetainedBytes, 1000000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::NestingDepth, 100);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let src="FROM DOCUMENT orders AS o WHERE o[\"price\"] >= DEC \"12.30\" SELECT o[\"0\"] AS m,o[0] AS i";
        let p = parse_d1_syntax(src, &mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert!(matches!(
            v.extra()[1],
            DocumentExtra::Step(PathStep {
                kind: PathStepKind::Member,
                ..
            })
        ));
        assert!(matches!(
            v.extra()[3],
            DocumentExtra::Step(PathStep {
                kind: PathStepKind::Index,
                ..
            })
        ));
        p.release_checked().unwrap();
        for bad in [
            "FROM DOCUMENT orders AS o SELECT o[*] AS x",
            "FROM DOCUMENT orders AS o SELECT x[1] AS x",
            "FROM DOCUMENT orders AS o SELECT o[01] AS x",
            "FROM DOCUMENT orders AS o SELECT o[0] AS x,o[1] AS X",
        ] {
            assert!(parse_d1_syntax(bad, &mut g).is_err());
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
