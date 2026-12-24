//! Mode3 local synthetic coherent checkpoint evidence. No real provider
//! publication, receipt authority, deletion, C1 CDC or encryption.
#![forbid(unsafe_code)]
#[cfg(feature = "d1c-id1")]
mod checkpoint;
#[cfg(feature = "d1c-id1")]
mod coordinator;
#[cfg(feature = "d1c-id1")]
mod metadata;
#[cfg(feature = "d1c-id1")]
mod validation;
#[cfg(feature = "d1c-id1")]
pub use checkpoint::{
    encode_outcome, parse_outcome, AllocationEntry, Fence, OutcomeDraft, OutcomeEntry,
    OutcomeSnapshot, Terminal, WalCoordinate,
};
#[cfg(feature = "d1c-id1")]
pub use coordinator::{
    prepare_checkpoint, prepare_mixed_checkpoint, verify_selected_archive_readonly, CoherentCut,
    CutObservation, MaterializedCutProof, ObjectBytes, ObservedMaterialization, PreparedCheckpoint,
    PublicationDisposition, PublicationObservation,
};
#[cfg(feature = "d1c-id1")]
pub use metadata::{
    encode_manifest, parse_manifest, ActiveDescriptor, Manifest, ManifestDraft, ObjectDescriptor,
    ObjectPair, SealedEntry,
};

#[cfg(feature = "d1c-id1")]
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[cfg(feature = "d1c-id1")]
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[cfg(feature = "d1c-id1")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "d1c-id1")]
pub use validation::{
    HistoricalCatalog, HistoricalDescriptor, HistoricalInventory, HistoricalRow, MixedOperation,
    MixedOutcome, SelectedAllocation, SelectedAllocationOutcome, SelectedCreateHistory,
    SelectedMixedHistory,
};
#[cfg(feature = "d1c-id1")]
fn refusal(code: ErrorCode) -> G1vError {
    G1vError::refusal(
        code,
        match code {
            ErrorCode::Cancelled | ErrorCode::ResourceExhausted => OperationPhase::Admission,
            _ => OperationPhase::Validation,
        },
    )
}
#[cfg(feature = "d1c-id1")]
fn invalid() -> G1vError {
    refusal(ErrorCode::InvalidValue)
}
#[cfg(feature = "d1c-id1")]
fn shortage() -> G1vError {
    refusal(ErrorCode::ResourceExhausted)
}
#[cfg(feature = "d1c-id1")]
fn n64(v: usize) -> Result<u64> {
    u64::try_from(v).map_err(|_| shortage())
}
#[cfg(feature = "d1c-id1")]
fn step(g: &mut RequestGrant<'_>, cancel: &AtomicBool, n: u64) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(refusal(ErrorCode::Cancelled));
    }
    g.consume_work(n)
}
#[cfg(feature = "d1c-id1")]
fn push<T>(b: &mut ChargedBuffer<'_, Vec<T>>, x: T) -> Result<()> {
    b.try_push_owned(x).map_err(|_| shortage())
}
#[cfg(feature = "d1c-id1")]
struct Cursor<'b> {
    bytes: &'b [u8],
    offset: usize,
}
#[cfg(feature = "d1c-id1")]
impl<'b> Cursor<'b> {
    fn new(bytes: &'b [u8]) -> Self {
        Self { bytes, offset: 0 }
    }
    fn take(&mut self, n: usize, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<&'b [u8]> {
        let end = self.offset.checked_add(n).ok_or_else(shortage)?;
        let bytes = self.bytes.get(self.offset..end).ok_or_else(invalid)?;
        step(g, c, n64(n)?)?;
        self.offset = end;
        Ok(bytes)
    }
    fn array<const N: usize>(
        &mut self,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<[u8; N]> {
        self.take(N, g, c)?.try_into().map_err(|_| invalid())
    }
    fn u8(&mut self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<u8> {
        Ok(self.array::<1>(g, c)?[0])
    }
    fn u16(&mut self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<u16> {
        Ok(u16::from_le_bytes(self.array(g, c)?))
    }
    fn u32(&mut self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<u32> {
        Ok(u32::from_le_bytes(self.array(g, c)?))
    }
    fn u64(&mut self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<u64> {
        Ok(u64::from_le_bytes(self.array(g, c)?))
    }
    fn id(&mut self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<[u8; 16]> {
        let x = self.array(g, c)?;
        if x == [0; 16] {
            return Err(invalid());
        }
        Ok(x)
    }
    fn lp(&mut self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<&'b [u8]> {
        let n = usize::try_from(self.u32(g, c)?).map_err(|_| shortage())?;
        self.take(n, g, c)
    }
    fn remaining(&self) -> usize {
        self.bytes.len() - self.offset
    }
    fn end(&self) -> Result<()> {
        if self.remaining() != 0 {
            Err(invalid())
        } else {
            Ok(())
        }
    }
}

#[cfg(feature = "d1c-id1")]
struct ByteWriter<'a> {
    bytes: ChargedBuffer<'a, Vec<u8>>,
    expected: u64,
}
#[cfg(feature = "d1c-id1")]
impl<'a> ByteWriter<'a> {
    fn new(n: u64, grant: &mut RequestGrant<'a>) -> Result<Self> {
        // Each owned candidate is charged; complete outputs additionally
        // require their independent declared OutputBytes envelope.
        Ok(Self {
            bytes: grant.try_retained_vector(n)?,
            expected: n,
        })
    }
    fn write(
        &mut self,
        bytes: &[u8],
        grant: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<()> {
        step(grant, cancel, n64(bytes.len())?)?;
        for piece in bytes.chunks(64) {
            step(grant, cancel, 0)?;
            for byte in piece {
                push(&mut self.bytes, *byte)?;
            }
        }
        Ok(())
    }
    fn u32(&mut self, n: u32, grant: &mut RequestGrant<'a>, cancel: &AtomicBool) -> Result<()> {
        self.write(&n.to_le_bytes(), grant, cancel)
    }
    fn u64(&mut self, n: u64, grant: &mut RequestGrant<'a>, cancel: &AtomicBool) -> Result<()> {
        self.write(&n.to_le_bytes(), grant, cancel)
    }
    fn lp(
        &mut self,
        bytes: &[u8],
        grant: &mut RequestGrant<'a>,
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.u32(
            u32::try_from(bytes.len()).map_err(|_| invalid())?,
            grant,
            cancel,
        )?;
        self.write(bytes, grant, cancel)
    }
    fn finish(self) -> Result<ChargedBuffer<'a, Vec<u8>>> {
        if n64(self.bytes.as_slice().len())? != self.expected {
            return Err(invalid());
        }
        Ok(self.bytes)
    }
}
#[cfg(feature = "d1c-id1")]
fn add_len(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(shortage)
}
#[cfg(feature = "d1c-id1")]
fn output_allowed(n: u64, grant: &RequestGrant<'_>) -> Result<()> {
    if grant.held().get(samueldb_resource::Dimension::OutputBytes) < n {
        return Err(shortage());
    }
    Ok(())
}

#[cfg(feature = "archive-typed-fixture")]
pub use validation::{verify_sealed_genesis_fixture, SealedGenesisFixtureHistory};

#[cfg(feature = "archive-typed-fixture")]
pub use validation::verify_genesis_active_fixture;
