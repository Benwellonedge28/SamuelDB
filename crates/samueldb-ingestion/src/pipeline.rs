//! Two complete passes over exact source; private charged parsed rows.
use crate::{
    invalid, push, shortage, step, unavailable, validation::parse_one, AtomicBool, ChargedBuffer,
    RequestGrant, Result, Source, SourceIdentity, SourceMode,
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Row {
    pub id: u64,
    pub value: Option<i128>,
}
pub struct ParsedRows<'s, 'a> {
    pub(crate) source: &'s Source<'a>,
    rows: ChargedBuffer<'a, Vec<Row>>,
}
impl<'a> ParsedRows<'_, 'a> {
    pub fn identity(&self) -> SourceIdentity {
        self.source.identity()
    }
    pub fn rows(&self) -> &[Row] {
        self.rows.as_slice()
    }
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.source.same_ledger(g) && self.rows.same_ledger(g)
    }
    pub fn release_checked(self) -> Result<()> {
        self.rows.release_checked()
    }
}
fn pass(
    source: &Source<'_>,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
    mut row: impl FnMut(Row) -> Result<()>,
) -> Result<u64> {
    let mut bytes = source.bytes();
    let mut prior = 0;
    let mut count = 0u64;
    while !bytes.is_empty() {
        let (r, n) = parse_one(bytes, g, c)?;
        if r.id <= prior {
            return Err(invalid());
        }
        prior = r.id;
        count = count.checked_add(1).ok_or_else(shortage)?;
        row(r)?;
        bytes = bytes.get(n..).ok_or_else(invalid)?;
    }
    step(g, c, 0)?;
    Ok(count)
}
pub fn parse_rows<'s, 'a>(
    source: &'s Source<'a>,
    expected: SourceIdentity,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ParsedRows<'s, 'a>> {
    if !source.same_ledger(g)
        || source.identity() != expected
        || source.mode() != SourceMode::RowsTsvV1
    {
        return Err(unavailable());
    }
    let count = pass(source, g, c, |_| Ok(()))?;
    let mut rows = g.try_retained_vector(count)?;
    let result = pass(source, g, c, |r| push(&mut rows, r));
    match result {
        Ok(n) if n == count => Ok(ParsedRows { source, rows }),
        Ok(_) => {
            rows.release_checked()?;
            Err(invalid())
        }
        Err(e) => {
            rows.release_checked()?;
            Err(e)
        }
    }
}
