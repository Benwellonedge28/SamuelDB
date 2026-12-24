//! Exact ordered policy grammar, retaining predicates without authorization.
use super::{begin_syntax, resource, Parser, Result};
use crate::{lexer::Kind, ParsedSyntax};
use samueldb_language_api::{
    ContextKind, ContextRef, PolicyAction, PolicyCandidate, PolicyEffect, PolicyExtra, PolicyRule,
    PolicySubject, SourceRange,
};
use samueldb_resource::RequestGrant;
impl<'s, 'g> Parser<'s, '_, 'g> {
    pub(super) fn context_ref(&mut self) -> Result<'s, ContextRef<'s>> {
        let kind = if self.keyword_is("SUBJECT")? {
            ContextKind::Subject
        } else if self.keyword_is("RESOURCE")? {
            ContextKind::Resource
        } else if self.keyword_is("REQUEST")? {
            ContextKind::Request
        } else if self.keyword_is("OLD")? {
            ContextKind::Old
        } else if self.keyword_is("NEW")? {
            ContextKind::New
        } else {
            return Err(self.syntax());
        };
        let first = self.advance()?.span;
        self.expect(Kind::Dot)?;
        let name = self.id()?;
        Ok(ContextRef {
            kind,
            name,
            span: first.through(name.span).ok_or_else(|| self.syntax())?,
        })
    }
    fn qualified(&mut self) -> Result<'s, SourceRange<'s>> {
        let start = self.id()?.span;
        let mut end = start;
        while self.take(Kind::Dot)?.is_some() {
            end = self.id()?.span;
        }
        start.through(end).ok_or_else(|| self.syntax())
    }
    fn policy_action(&mut self) -> Result<'s, PolicyAction> {
        for (word, a) in [
            ("DISCOVER", PolicyAction::Discover),
            ("ROW_READ", PolicyAction::RowRead),
            ("FIELD_PROJECT", PolicyAction::FieldProject),
            ("FIELD_FILTER", PolicyAction::FieldFilter),
            ("INSERT_NEW", PolicyAction::InsertNew),
            ("UPDATE_OLD", PolicyAction::UpdateOld),
            ("UPDATE_NEW", PolicyAction::UpdateNew),
            ("DELETE_OLD", PolicyAction::DeleteOld),
        ] {
            if self.opt_keyword(word)? {
                return Ok(a);
            }
        }
        Err(self.syntax())
    }
}
pub fn parse_pol1_syntax<'s, 'g>(
    src: &'s str,
    g: &mut RequestGrant<'g>,
) -> Result<'s, ParsedSyntax<'s, 'g, PolicyCandidate<'s>, PolicyExtra<'s>>> {
    let (mut p, count) = begin_syntax(src, g)?;
    p.keyword("POLICY")?;
    let name = p.id()?;
    p.keyword("ON")?;
    let target = p.qualified()?;
    p.expect(Kind::BraceOpen)?;
    let mut extra = p.grant.try_retained_vector(count).map_err(resource)?;
    let mut field_class = None;
    while !p.at(Kind::BraceClose) {
        let start = p.token.span;
        let effect = if p.opt_keyword("ALLOW")? {
            PolicyEffect::Allow
        } else {
            p.keyword("DENY")?;
            PolicyEffect::Deny
        };
        let action = p.policy_action()?;
        let is_field = matches!(
            action,
            PolicyAction::FieldProject | PolicyAction::FieldFilter
        );
        if field_class.is_some_and(|x| x != is_field) {
            return Err(p.syntax());
        }
        field_class = Some(is_field);
        p.keyword("TO")?;
        let subject = if p.opt_keyword("ROLE")? {
            PolicySubject::Role(p.qualified()?)
        } else {
            p.keyword("PRINCIPAL")?;
            PolicySubject::Principal(p.parameter()?)
        };
        let predicate_first = extra.as_slice().len();
        if p.opt_keyword("WHEN")? {
            let mut tree = p.grant.try_retained_vector(count).map_err(resource)?;
            p.predicate(&mut tree, count)?;
            for e in tree.as_slice() {
                extra
                    .try_push(PolicyExtra::Predicate(*e))
                    .map_err(resource)?;
            }
            tree.release_checked().map_err(resource)?;
        }
        let predicate_count = extra.as_slice().len() - predicate_first;
        let end = p.expect(Kind::Semi)?.span;
        extra
            .try_push(PolicyExtra::Rule(PolicyRule {
                action,
                effect,
                subject,
                predicate_first,
                predicate_count,
                span: start.through(end).ok_or_else(|| p.syntax())?,
            }))
            .map_err(resource)?;
    }
    p.expect(Kind::BraceClose)?;
    let projection = p.grant.try_retained_vector(0).map_err(resource)?;
    let predicate = p.grant.try_retained_vector(0).map_err(resource)?;
    p.finish(
        PolicyCandidate { name, target },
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
    fn policy_exact() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000000)
            .with(Dimension::RetainedBytes, 1000000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::NestingDepth, 100);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let p=parse_pol1_syntax("POLICY p ON main.items { DENY ROW_READ TO PRINCIPAL $who WHEN FALSE; ALLOW ROW_READ TO ROLE main.reader WHEN EXISTS(RESOURCE.id) AND IS_NULL(OLD.closed); }",&mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert_eq!(v.shape().name.span.raw(), "p");
        assert!(matches!(v.extra()[1],PolicyExtra::Rule(r) if r.predicate_count==1));
        p.release_checked().unwrap();
        for bad in ["POLICY p ON main.items { ALLOW EXECUTE TO ROLE main.r; }","POLICY p ON main.items { ALLOW ROW_READ TO ROLE main.r WHEN a=TRUE; }","POLICY p ON main.items { ALLOW ROW_READ TO ROLE main.r WHEN OLD.x; }","POLICY p ON main.items { ALLOW ROW_READ TO ROLE main.r; ALLOW FIELD_PROJECT TO ROLE main.r; }"]{assert!(parse_pol1_syntax(bad,&mut g).is_err());}
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
