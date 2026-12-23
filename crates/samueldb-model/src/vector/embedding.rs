//! Explicit provenance association, not embedding generation.
use super::{check, compatible, Space, Vector};
use crate::embedding_space::Id;
use core::sync::atomic::AtomicBool;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EmbeddingSource {
    pub scope: Id,
    pub identity: Id,
    pub version: u64,
    pub model: Id,
    pub model_version: u64,
}
pub struct Embedding<'s, 'v, 'a> {
    vector: &'s Vector<'v, 'a>,
    source: EmbeddingSource,
}
impl<'s, 'v, 'a> Embedding<'s, 'v, 'a> {
    pub fn source(&self) -> EmbeddingSource {
        self.source
    }
    pub fn vector(&self) -> &'s Vector<'v, 'a> {
        self.vector
    }
}
pub fn attach<'s, 'v, 'a>(
    expected_space: &Space<'_>,
    expected: EmbeddingSource,
    actual: EmbeddingSource,
    v: &'s Vector<'v, 'a>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Embedding<'s, 'v, 'a>> {
    compatible(expected_space, &v.space(), g, c)?;
    check(g, c)?;
    if expected != actual
        || expected.scope != expected_space.scope
        || [expected.identity, expected.model].contains(&[0; 16])
    {
        return Err(crate::invalid());
    }
    for x in v.values() {
        check(g, c)?;
        if !x.same_ledger(g) {
            return Err(crate::denied());
        }
    }
    Ok(Embedding {
        vector: v,
        source: actual,
    })
}
