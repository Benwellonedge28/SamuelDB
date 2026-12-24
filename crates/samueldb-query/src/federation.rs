//! Exact complete supplied per-source page transcript and local residual filtering.
use crate::fixture::*;
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_numeric::BigInt;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub id: [u8; 16],
    pub observation: [u8; 16],
    pub cut: u64,
    pub epoch: u64,
    pub descriptor: [u8; 32],
    pub allowed: bool,
}
pub struct Expected<'v, 'a> {
    pub source: Source,
    pub keys: &'v [&'v BigInt<'a>],
}
pub struct Page<'v, 'a> {
    pub source: Source,
    pub ordinal: u64,
    pub predecessor: Option<[u8; 16]>,
    pub next: Option<[u8; 16]>,
    pub terminal: bool,
    pub drained: bool,
    pub rows: &'v [Row<'v, 'a>],
}
fn same<'a>(
    a: &Page<'_, 'a>,
    b: &Page<'_, 'a>,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<bool> {
    if a.source != b.source
        || a.ordinal != b.ordinal
        || a.predecessor != b.predecessor
        || a.next != b.next
        || a.terminal != b.terminal
        || a.drained != b.drained
        || a.rows.len() != b.rows.len()
    {
        return Ok(false);
    }
    for (x, y) in a.rows.iter().zip(b.rows) {
        step(g, s)?;
        if samueldb_numeric::integer_cmp(x.key, y.key, g)? != core::cmp::Ordering::Equal
            || x.values.len() != y.values.len()
        {
            return Ok(false);
        }
        for (v, w) in x.values.iter().zip(y.values) {
            step(g, s)?;
            if matches!(v, samueldb_types::Value::Null) && matches!(w, samueldb_types::Value::Null)
            {
                continue;
            }
            let Some(ty) = v.declared_type() else {
                return Ok(false);
            };
            if crate::expression::compare(ty, crate::expression::CompareOp::Eq, v, w, g)?
                != crate::expression::Truth::True
            {
                return Ok(false);
            }
        }
    }
    Ok(true)
}
pub struct FederatedResult<'a> {
    pub result: ResultRows<'a>,
    sources: samueldb_resource::ChargedBuffer<'a, Vec<Source>>,
}
impl FederatedResult<'_> {
    pub fn sources(&self) -> &[Source] {
        self.sources.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.result
            .release_checked()
            .and(self.sources.release_checked())
    }
}
#[allow(clippy::too_many_arguments)]
pub fn assemble<'a>(
    expected: &[Expected<'_, 'a>],
    pages: &[Page<'_, 'a>],
    decl: &[Field],
    project: &[usize],
    predicate: Option<Predicate<'_, 'a>>,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<FederatedResult<'a>> {
    step(g, s)?;
    if expected.is_empty() {
        return Err(invalid());
    }
    fields(decl, project, predicate, g, s)?;
    for d in decl {
        if !matches!(
            d.ty,
            samueldb_types::DeclaredType::Integer
                | samueldb_types::DeclaredType::Text
                | samueldb_types::DeclaredType::Bytes
        ) {
            return Err(invalid());
        }
    }
    let mut total = 0u64;
    let mut order = g.try_retained_vector(n(pages.len())?)?;
    for (i, e) in expected.iter().enumerate() {
        step(g, s)?;
        if !e.source.allowed || expected[..i].iter().any(|p| p.source.id == e.source.id) {
            return Err(denied());
        }
        // Exact source expected inventory must be ascending independent input.
        for (j, k) in e.keys.iter().enumerate() {
            step(g, s)?;
            if !k.same_ledger(g)
                || j > 0
                    && samueldb_numeric::integer_cmp(e.keys[j - 1], k, g)?
                        != core::cmp::Ordering::Less
            {
                return Err(invalid());
            }
        }
        let mut ordinal = 0u64;
        let mut predecessor = None;
        let mut consumed = 0usize;
        let mut terminal = false;
        for (j, page) in pages.iter().enumerate() {
            step(g, s)?;
            if page.source.id != e.source.id {
                continue;
            }
            if page.source != e.source || !page.drained {
                return Err(denied());
            }
            if page.ordinal < ordinal {
                let mut prior = None;
                for p in &pages[..j] {
                    step(g, s)?;
                    if p.source.id == e.source.id && p.ordinal == page.ordinal {
                        prior = Some(p);
                        break;
                    }
                }
                if !same(prior.ok_or_else(invalid)?, page, g, s)? {
                    return Err(invalid());
                }
                continue;
            }
            if terminal
                || page.ordinal != ordinal
                || page.predecessor != predecessor
                || page.terminal != page.next.is_none()
            {
                return Err(invalid());
            }
            let end = consumed.checked_add(page.rows.len()).ok_or_else(invalid)?;
            keys(
                page.rows,
                e.keys.get(consumed..end).ok_or_else(invalid)?,
                decl,
                g,
                s,
            )?;
            for row in page.rows {
                if pass(row, decl, predicate, g, s)? {
                    total = total.checked_add(1).ok_or_else(invalid)?;
                }
            }
            consumed = end;
            terminal = page.terminal;
            predecessor = page.next;
            ordinal = ordinal.checked_add(1).ok_or_else(invalid)?;
            order.try_push(j)?;
        }
        if !terminal || consumed != e.keys.len() {
            return Err(denied());
        }
    }
    for page in pages {
        step(g, s)?;
        if !expected.iter().any(|e| e.source.id == page.source.id) {
            return Err(invalid());
        }
    }
    let mut out = ResultRows(g.try_retained_vector(total)?);
    for &i in order.as_slice() {
        let p = &pages[i];
        for row in p.rows {
            if pass(row, decl, predicate, g, s)? {
                append(&mut out, row, project, p.source.id, p.source.cut, g, s)?;
            }
        }
    }
    if n(out.rows().len())? != total {
        return Err(invalid());
    }
    order.release_checked()?;
    step(g, s)?;
    let mut sources = g.try_retained_vector(n(expected.len())?)?;
    for e in expected {
        step(g, s)?;
        sources.try_push(e.source)?;
    }
    Ok(FederatedResult {
        result: out,
        sources,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_numeric::{BigInt, Sign};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{CheckedText, DeclaredType, Value};
    #[test]
    fn exact_page_chain_empty_and_occurrences() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::OutputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let k1 = BigInt::from_limbs(Sign::Positive, &[1], &mut g).unwrap();
        let k2 = BigInt::from_limbs(Sign::Positive, &[2], &mut g).unwrap();
        let a = [Value::Text(CheckedText::from_str("A", &mut g).unwrap())];
        let b = [Value::Text(CheckedText::from_str("a", &mut g).unwrap())];
        let rows = [
            Row {
                key: &k1,
                values: &a,
            },
            Row {
                key: &k2,
                values: &b,
            },
        ];
        let source = Source {
            id: [1; 16],
            observation: [2; 16],
            cut: 10,
            epoch: 1,
            descriptor: [3; 32],
            allowed: true,
        };
        let other = Source {
            id: [2; 16],
            cut: 20,
            ..source
        };
        let keys = [&k1, &k2];
        let e = [
            Expected {
                source,
                keys: &keys,
            },
            Expected {
                source: other,
                keys: &[],
            },
        ];
        let p = || Page {
            source,
            ordinal: 0,
            predecessor: None,
            next: None,
            terminal: true,
            drained: true,
            rows: &rows,
        };
        let empty = Page {
            source: other,
            ordinal: 0,
            predecessor: None,
            next: None,
            terminal: true,
            drained: true,
            rows: &[],
        };
        let decl = [Field {
            id: [1; 16],
            ty: DeclaredType::Text,
            nullable: false,
            readable: true,
        }];
        let out = assemble(
            &e,
            &[p(), p(), empty],
            &decl,
            &[0],
            Some(Predicate {
                field: 0,
                value: &a[0],
            }),
            &mut g,
            &s,
        )
        .unwrap();
        assert_eq!(out.sources().len(), 2);
        assert_eq!(out.result.rows().len(), 1);
        assert_eq!(out.result.rows()[0].cut, 10);
        out.release_checked().unwrap();
        assert!(assemble(&e, &[p()], &decl, &[0], None, &mut g, &s).is_err());
        for v in [a, b].into_iter().flatten() {
            v.release_checked().unwrap();
        }
        k1.release_checked().unwrap();
        k2.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
