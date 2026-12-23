//! Entire W1 create or transaction syntax; never dispatches a mutation.
use super::{begin_syntax, resource, Parser, Result};
use crate::{lexer::Kind, ParsedWrite};
use samueldb_language_api::{
    Arithmetic, Assignment, Atom, AtomKind, FieldConstraint, FieldDeclaration, FieldType, PointKey,
    WriteExtra, WriteShape,
};
use samueldb_resource::{ChargedBuffer, RequestGrant};
impl<'s, 'g> Parser<'s, '_, 'g> {
    fn value(&mut self) -> Result<'s, Atom<'s>> {
        let a = self.atom()?;
        if matches!(a.kind, AtomKind::Field(_)) {
            Err(self.syntax())
        } else {
            Ok(a)
        }
    }
    fn field_type(&mut self) -> Result<'s, FieldType> {
        for (word, t) in [
            ("INTEGER", FieldType::Integer),
            ("DECIMAL", FieldType::Decimal),
            ("RATIONAL", FieldType::Rational),
            ("TEXT", FieldType::Text),
            ("BYTES", FieldType::Bytes),
            ("BOOLEAN", FieldType::Boolean),
        ] {
            if self.opt_keyword(word)? {
                return Ok(t);
            }
        }
        Err(self.syntax())
    }
    fn field(&mut self) -> Result<'s, FieldDeclaration<'s>> {
        let name = self.id()?;
        let field_type = self.field_type()?;
        let constraint = if self.opt_keyword("PRIMARY")? {
            self.keyword("KEY")?;
            FieldConstraint::PrimaryKey
        } else if self.take(Kind::Not)?.is_some() {
            self.expect(Kind::Null)?;
            FieldConstraint::NotNull
        } else if self.take(Kind::Null)?.is_some() {
            FieldConstraint::Null
        } else {
            FieldConstraint::Default
        };
        Ok(FieldDeclaration {
            name,
            field_type,
            constraint,
        })
    }
    fn point(&mut self) -> Result<'s, PointKey<'s>> {
        self.expect(Kind::Where)?;
        let field = self.id()?;
        self.expect(Kind::Eq)?;
        let value = self.value()?;
        Ok(PointKey { field, value })
    }
    fn guard(
        &mut self,
        count: u64,
        extra: &mut ChargedBuffer<'g, Vec<WriteExtra<'s>>>,
    ) -> Result<'s, (usize, usize)> {
        let first = extra.as_slice().len();
        if self.take(Kind::And)?.is_some() {
            self.expect(Kind::Open)?;
            let mut tree = self.grant.try_retained_vector(count).map_err(resource)?;
            self.predicate_until_close(&mut tree, count)?;
            self.expect(Kind::Close)?;
            for e in tree.as_slice() {
                extra.try_push(WriteExtra::Guard(*e)).map_err(resource)?;
            }
            tree.release_checked().map_err(resource)?;
        }
        Ok((first, extra.as_slice().len() - first))
    }
    fn mutation(
        &mut self,
        count: u64,
        e: &mut ChargedBuffer<'g, Vec<WriteExtra<'s>>>,
    ) -> Result<'s, ()> {
        let start = self.token.span;
        if self.opt_keyword("INSERT")? {
            self.keyword("INTO")?;
            let collection = self.id()?;
            self.keyword("VALUES")?;
            self.expect(Kind::Open)?;
            let first = e.as_slice().len();
            loop {
                let a = self.value()?;
                e.try_push(WriteExtra::Value(a)).map_err(resource)?;
                if self.take(Kind::Comma)?.is_none() {
                    break;
                }
            }
            self.expect(Kind::Close)?;
            let end = self.expect(Kind::Semi)?.span;
            let count = e.as_slice().len() - first;
            e.try_push(WriteExtra::Insert {
                collection,
                first,
                count,
                span: start.through(end).ok_or_else(|| self.syntax())?,
            })
            .map_err(resource)?;
        } else if self.opt_keyword("UPDATE")? {
            let collection = self.id()?;
            self.keyword("SET")?;
            let first = e.as_slice().len();
            loop {
                let field = self.id()?;
                for x in &e.as_slice()[first..] {
                    if let WriteExtra::Assignment(a) = x {
                        if self.names_equal(a.field, field)? {
                            return Err(self.syntax());
                        }
                    }
                }
                self.expect(Kind::Eq)?;
                let left = self.atom()?;
                let op = if self.take(Kind::Plus)?.is_some() {
                    Some(Arithmetic::Add)
                } else if self.take(Kind::Minus)?.is_some() {
                    Some(Arithmetic::Subtract)
                } else {
                    None
                };
                let right = if let Some(op) = op {
                    Some((op, self.atom()?))
                } else {
                    None
                };
                e.try_push(WriteExtra::Assignment(Assignment { field, left, right }))
                    .map_err(resource)?;
                if self.take(Kind::Comma)?.is_none() {
                    break;
                }
            }
            let assignments = e.as_slice().len() - first;
            let key = self.point()?;
            let (guard_first, guard_count) = self.guard(count, e)?;
            let end = self.expect(Kind::Semi)?.span;
            e.try_push(WriteExtra::Update {
                collection,
                first,
                count: assignments,
                key,
                guard_first,
                guard_count,
                span: start.through(end).ok_or_else(|| self.syntax())?,
            })
            .map_err(resource)?;
        } else {
            self.keyword("DELETE")?;
            self.expect(Kind::From)?;
            let collection = self.id()?;
            let key = self.point()?;
            let (guard_first, guard_count) = self.guard(count, e)?;
            let end = self.expect(Kind::Semi)?.span;
            e.try_push(WriteExtra::Delete {
                collection,
                key,
                guard_first,
                guard_count,
                span: start.through(end).ok_or_else(|| self.syntax())?,
            })
            .map_err(resource)?;
        }
        Ok(())
    }
}
pub fn parse_w1_syntax<'s, 'g>(
    src: &'s str,
    g: &mut RequestGrant<'g>,
) -> Result<'s, ParsedWrite<'s, 'g>> {
    let (mut p, count) = begin_syntax(src, g)?;
    let mut extra = p.grant.try_retained_vector(count).map_err(resource)?;
    let shape = if p.opt_keyword("CREATE")? {
        p.keyword("COLLECTION")?;
        let collection = p.id()?;
        p.keyword("AS")?;
        p.keyword("RELATION")?;
        p.expect(Kind::BraceOpen)?;
        let mut pk = 0usize;
        loop {
            let f = p.field()?;
            for x in extra.as_slice() {
                if let WriteExtra::Field(prior) = x {
                    if p.names_equal(prior.name, f.name)? {
                        return Err(p.syntax());
                    }
                }
            }
            if f.constraint == FieldConstraint::PrimaryKey {
                if !matches!(
                    f.field_type,
                    FieldType::Integer | FieldType::Text | FieldType::Bytes
                ) {
                    return Err(p.syntax());
                }
                pk = pk.checked_add(1).ok_or_else(super::overflow)?;
            }
            extra.try_push(WriteExtra::Field(f)).map_err(resource)?;
            if p.take(Kind::Comma)?.is_none() {
                break;
            }
        }
        if pk != 1 {
            return Err(p.syntax());
        }
        p.expect(Kind::BraceClose)?;
        WriteShape::Create { collection }
    } else {
        let start = p.keyword("TRANSACTION")?;
        p.expect(Kind::BraceOpen)?;
        p.mutation(count, &mut extra)?;
        while !p.at(Kind::BraceClose) {
            p.mutation(count, &mut extra)?;
        }
        let end = p.expect(Kind::BraceClose)?.span;
        WriteShape::Transaction {
            span: start.through(end).ok_or_else(|| p.syntax())?,
        }
    };
    let projection = p.grant.try_retained_vector(0).map_err(resource)?;
    let predicate = p.grant.try_retained_vector(0).map_err(resource)?;
    Ok(ParsedWrite {
        syntax: p.finish(shape, projection, predicate, extra)?,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn exact_write_block_and_ddl() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 1000000)
            .with(Dimension::RetainedBytes, 1000000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::NestingDepth, 100);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let p=parse_w1_syntax("TRANSACTION { INSERT INTO items VALUES (INT \"1\", \"a\"); UPDATE items SET n = n + INT \"1\" WHERE id = INT \"1\" AND (n > INT \"0\"); DELETE FROM items WHERE id = INT \"2\"; }",&mut g).unwrap();
        let v = p.lower(&mut g).unwrap();
        assert!(matches!(v.shape(), WriteShape::Transaction { .. }));
        assert!(v
            .extra()
            .iter()
            .any(|x| matches!(x, WriteExtra::Update { guard_count: 1, .. })));
        p.release_checked().unwrap();
        let p = parse_w1_syntax(
            "CREATE COLLECTION items AS RELATION { id INTEGER PRIMARY KEY,label TEXT NOT NULL }",
            &mut g,
        )
        .unwrap();
        assert!(matches!(
            p.lower(&mut g).unwrap().shape(),
            WriteShape::Create { .. }
        ));
        p.release_checked().unwrap();
        for bad in [
            "DELETE FROM items WHERE id=INT \"1\"",
            "TRANSACTION { DELETE FROM items WHERE id = INT \"1\" OR id = INT \"2\"; }",
            "CREATE COLLECTION items AS RELATION { id INTEGER, label TEXT }",
            "TRANSACTION { DELETE FROM items WHERE id = INT \"1\";",
        ] {
            assert!(parse_w1_syntax(bad, &mut g).is_err());
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
