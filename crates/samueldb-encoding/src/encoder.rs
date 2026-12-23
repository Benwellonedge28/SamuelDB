//! Complete selected CV1 typed output; no unqualified profile or partial frame.
//! Caller supplies an already authorized immutable view, exact inert route and
//! original Resource grant. Encoding does not authorize I/O or publication.

use crate::canonical::frame_len;
use crate::composite_encoding::{row_payload_len, write_row};
use crate::format_version::{CodecRequest, Direction};
use crate::type_encoding::{scalar_frame_len, write_scalar};
use crate::validation::AdmittedCodec;
use samueldb_error::{G1vError, OperationPhase, Result};
use samueldb_platform::VolatileMemoryProvider;
use samueldb_resource::{ChargedBuffer, Dimension, RequestGrant};
use samueldb_types::{validate_value, Record, RecordLayout, TypeDescriptor, Value};

/// Exact checked CV1 scalar/key and descriptor-bound complete row encoder.
pub struct G1vTypedEncoder;

/// Host-injected exact encoder allocation route. This preserves the actual
/// Platform provider borrow without exposing a Platform dependency to the
/// Storage API's typed codec consumer. No permission or new quota is minted.
pub struct BoundG1vEncoder<'h> {
    provider: VolatileMemoryProvider<'h>,
}
impl<'h> BoundG1vEncoder<'h> {
    pub const fn new(provider: VolatileMemoryProvider<'h>) -> Self {
        Self { provider }
    }
    pub fn encode_scalar<'a>(
        &self,
        admission: &AdmittedCodec,
        descriptor: TypeDescriptor,
        value: &Value<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<u8>>> {
        G1vTypedEncoder::encode_scalar(admission, &self.provider, descriptor, value, grant)
    }
    pub fn encode_row<'p, 'a>(
        &self,
        admission: &AdmittedCodec,
        layout: &RecordLayout<'p, 'a, '_>,
        record: &Record<'p, 'a>,
        key: &Value<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<u8>>> {
        G1vTypedEncoder::encode_row(admission, &self.provider, layout, record, key, grant)
    }
}

impl G1vTypedEncoder {
    pub fn encode_scalar<'a>(
        admission: &AdmittedCodec,
        provider: &VolatileMemoryProvider<'_>,
        descriptor: TypeDescriptor,
        value: &Value<'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<u8>>> {
        admission.require(CodecRequest::G1vScalar, Direction::Encode)?;
        validate_value(descriptor, value)?;
        if !value.same_ledger(grant) {
            return Err(invalid());
        }
        check_depth(grant, value_depth(value))?;
        let n = scalar_frame_len(value, grant)?;
        let mut out = allocate_output(provider, n, grant)?;
        write_scalar(value, &mut out, grant)?;
        finish(out, n)
    }

    pub fn encode_row<'p, 'a>(
        admission: &AdmittedCodec,
        provider: &VolatileMemoryProvider<'_>,
        layout: &RecordLayout<'p, 'a, '_>,
        record: &Record<'p, 'a>,
        key: &Value<'_>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<u8>>> {
        admission.require(CodecRequest::G1vDescriptorRow, Direction::Encode)?;
        check_depth(grant, 1)?;
        record.validate_against(layout, key, grant)?;
        let payload = row_payload_len(record, grant)?;
        let n = frame_len(payload)?;
        let mut out = allocate_output(provider, n, grant)?;
        write_row(record, payload, &mut out, grant)?;
        finish(out, n)
    }
}

pub(crate) fn value_depth(v: &Value<'_>) -> u64 {
    match v {
        Value::Decimal(_) | Value::Rational(_) => 2,
        _ => 1,
    }
}

pub(crate) fn check_depth(grant: &RequestGrant<'_>, depth: u64) -> Result<()> {
    if depth > grant.held().get(Dimension::NestingDepth) {
        return Err(G1vError::budget_exceeded(OperationPhase::Admission));
    }
    Ok(())
}

fn allocate_output<'a>(
    provider: &VolatileMemoryProvider<'_>,
    n: usize,
    grant: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let extent = u64::try_from(n).map_err(|_| overflow())?;
    Ok(provider.allocate_output(grant, extent)?.into_charged())
}
fn finish(out: ChargedBuffer<'_, Vec<u8>>, expected: usize) -> Result<ChargedBuffer<'_, Vec<u8>>> {
    if out.as_slice().len() != expected {
        return Err(invalid());
    }
    Ok(out)
}
pub(crate) fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(
        samueldb_error::ErrorCode::InvalidValue,
        OperationPhase::Validation,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_platform::{Capability, HostDescriptor, HostIdentity, VolatileHost};
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    #[test]
    fn output_preflight_transfers_full_original_ticket() {
        let d = HostDescriptor::local_volatile(HostIdentity::new([1; 16], 1, [2; 32]).unwrap());
        let host = VolatileHost::qualify(d, d, &[Capability::VolatileMemory]).unwrap();
        let provider = host.memory_provider();
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 3)
            .with(Dimension::RetainedBytes, 3)
            .with(Dimension::OutputBytes, 3);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        assert_eq!(
            allocate_output(&provider, 4, &mut g).err().unwrap().code(),
            samueldb_error::ErrorCode::ResourceExhausted
        );
        assert_eq!(g.held(), q);
        let out = allocate_output(&provider, 3, &mut g).unwrap();
        assert_eq!(out.held(), q);
        assert!(finish(out, 3).is_err()); // no unwritten capacity returned
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
