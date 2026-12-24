//! Immutable original owned capture, no host adapter or implied EOF.
use crate::{
    error, invalid, n, push, step, AtomicBool, ChargedBuffer, ErrorCode, RequestGrant, Result,
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceIdentity {
    pub capture: [u8; 16],
    pub generation: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceMode {
    RowsTsvV1,
    OpaqueMediaV1,
    Unsupported,
}
pub struct Source<'a> {
    identity: SourceIdentity,
    mode: SourceMode,
    bytes: ChargedBuffer<'a, Vec<u8>>,
    metadata: RequestGrant<'a>,
}
impl<'a> Source<'a> {
    pub fn identity(&self) -> SourceIdentity {
        self.identity
    }
    pub fn mode(&self) -> SourceMode {
        self.mode
    }
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.bytes.same_ledger(g)
    }
    pub fn release_checked(self) -> Result<()> {
        self.bytes
            .release_checked()
            .and(self.metadata.release_checked())
    }
}
pub fn seal_source<'a>(
    identity: SourceIdentity,
    mode: SourceMode,
    expected: u64,
    bytes: &[u8],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Source<'a>> {
    step(g, c, 0)?;
    if identity.capture == [0; 16] || identity.generation == 0 {
        return Err(invalid());
    }
    if mode == SourceMode::Unsupported {
        return Err(error(ErrorCode::Unsupported));
    }
    if n(bytes.len())? != expected {
        return Err(invalid());
    }
    g.check_input_bytes(expected)?;
    use samueldb_resource::{Dimension, Quantities};
    let size = n(core::mem::size_of::<Source<'a>>())?;
    let metadata = g.split(
        Quantities::ZERO
            .with(Dimension::MemoryBytes, size)
            .with(Dimension::RetainedBytes, size),
    )?;
    let mut out = match g.try_retained_vector(expected) {
        Ok(out) => out,
        Err(e) => {
            metadata.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| {
        for chunk in bytes.chunks(64) {
            step(g, c, n(chunk.len())?)?;
            for &b in chunk {
                push(&mut out, b)?;
            }
        }
        step(g, c, 0)
    })();
    if let Err(e) = result {
        out.release_checked().and(metadata.release_checked())?;
        return Err(e);
    }
    Ok(Source {
        identity,
        mode,
        bytes: out,
        metadata,
    })
}
