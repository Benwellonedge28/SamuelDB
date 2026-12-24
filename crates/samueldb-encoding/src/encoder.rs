//! Complete selected CV1 typed output; no unqualified profile or partial frame.
//! Caller supplies an already authorized immutable view, exact inert route and
//! original Resource grant. Encoding does not authorize I/O or publication.

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::canonical::frame_len;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::composite_encoding::{row_payload_len, write_row};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::format_version::{CodecRequest, Direction};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::type_encoding::{scalar_frame_len, write_scalar};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use crate::validation::AdmittedCodec;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_error::{G1vError, OperationPhase, Result};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_platform::VolatileMemoryProvider;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_resource::{ChargedBuffer, Dimension, RequestGrant};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_types::{validate_value, Record, RecordLayout, TypeDescriptor, Value};

/// Exact checked CV1 scalar/key and descriptor-bound complete row encoder.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub struct G1vTypedEncoder;

/// Host-injected exact encoder allocation route. This preserves the actual
/// Platform provider borrow without exposing a Platform dependency to the
/// Storage API's typed codec consumer. No permission or new quota is minted.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub struct BoundG1vEncoder<'h> {
    provider: VolatileMemoryProvider<'h>,
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn value_depth(v: &Value<'_>) -> u64 {
    match v {
        Value::Decimal(_) | Value::Rational(_) => 2,
        _ => 1,
    }
}

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn check_depth(grant: &RequestGrant<'_>, depth: u64) -> Result<()> {
    if depth > grant.held().get(Dimension::NestingDepth) {
        return Err(G1vError::budget_exceeded(OperationPhase::Admission));
    }
    Ok(())
}

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn allocate_output<'a>(
    provider: &VolatileMemoryProvider<'_>,
    n: usize,
    grant: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let extent = u64::try_from(n).map_err(|_| overflow())?;
    Ok(provider.allocate_output(grant, extent)?.into_charged())
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn finish(out: ChargedBuffer<'_, Vec<u8>>, expected: usize) -> Result<ChargedBuffer<'_, Vec<u8>>> {
    if out.as_slice().len() != expected {
        return Err(invalid());
    }
    Ok(out)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(
        samueldb_error::ErrorCode::InvalidValue,
        OperationPhase::Validation,
    )
}

#[cfg(test)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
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

#[cfg(feature = "cv1-hello-map0-reference")]
mod hello_writer {
    use crate::{
        canonical::{frame_len, prechecked_frame_len},
        numeric_encoding::metadata_uint_bytes,
        validation::{hello_add, hello_key_order, hello_units},
    };
    use samueldb_error::{G1vError, OperationPhase, Result};
    use samueldb_resource::{Dimension, RequestGrant};
    #[derive(Clone, Copy)]
    pub enum MetadataWriteValue<'b> {
        UInt(u32),
        Text(&'b str),
        UInts(&'b [u32]),
        Texts(&'b [&'b str]),
    }
    pub struct MetadataWriteField<'b> {
        pub key: &'b str,
        pub value: MetadataWriteValue<'b>,
    }
    pub struct PreparedMetadataMap<'b> {
        fields: &'b [MetadataWriteField<'b>],
        payload: usize,
        length: usize,
    }
    fn payload(v: MetadataWriteValue<'_>, g: &mut RequestGrant<'_>) -> Result<(u8, usize)> {
        g.consume_work(1)?;
        match v {
            MetadataWriteValue::UInt(u) => Ok((3, metadata_uint_bytes(u).1)),
            MetadataWriteValue::Text(t) => Ok((6, t.len())),
            MetadataWriteValue::UInts(seq) => {
                let mut n = 0;
                for &u in seq {
                    g.consume_work(1)?;
                    n = hello_add(n, frame_len(metadata_uint_bytes(u).1)?)?
                }
                Ok((8, n))
            }
            MetadataWriteValue::Texts(seq) => {
                let mut n = 0;
                for t in seq {
                    g.consume_work(1)?;
                    n = hello_add(n, frame_len(t.len())?)?
                }
                Ok((8, n))
            }
        }
    }
    pub fn prepare_hello_map<'b>(
        fields: &'b [MetadataWriteField<'b>],
        g: &mut RequestGrant<'_>,
    ) -> Result<PreparedMetadataMap<'b>> {
        let mut n = 0;
        let mut prior = None;
        for field in fields {
            g.consume_work(1)?;
            hello_key_order(prior, field.key, g)?;
            prior = Some(field.key);
            let (_, v) = payload(field.value, g)?;
            n = hello_add(hello_add(n, frame_len(field.key.len())?)?, frame_len(v)?)?;
        }
        let length = frame_len(n)?;
        Ok(PreparedMetadataMap {
            fields,
            payload: n,
            length,
        })
    }
    // Pure checked preconditions establish the entire destination and work
    // before mutation. Writer uses only the same immutable descriptors;
    // no allocations, callbacks, fallible resource calls or new validation
    // after beginning the fill.
    struct Writer<'b> {
        out: &'b mut [u8],
        pos: usize,
    }
    impl Writer<'_> {
        fn header(&mut self, tag: u8, mut n: usize) {
            self.bytes(&[tag]);
            loop {
                let b = (n % 128) as u8;
                n /= 128;
                self.bytes(&[if n == 0 { b } else { b | 128 }]);
                if n == 0 {
                    break;
                }
            }
        }
        fn bytes(&mut self, b: &[u8]) {
            let end = self.pos + b.len();
            self.out[self.pos..end].copy_from_slice(b);
            self.pos = end
        }
        fn atom(&mut self, tag: u8, b: &[u8]) {
            self.header(tag, b.len());
            self.bytes(b)
        }
        fn uint(&mut self, u: u32) {
            let (buf, n) = metadata_uint_bytes(u);
            self.atom(3, &buf[..n])
        }
    }
    impl PreparedMetadataMap<'_> {
        pub fn len(&self) -> usize {
            self.length
        }
        pub fn is_empty(&self) -> bool {
            self.length == 0
        }
        pub fn fill(&self, out: &mut [u8], g: &mut RequestGrant<'_>) -> Result<()> {
            if out.len() != self.length
                || hello_units(out.len())? > g.held().get(Dimension::OutputBytes)
            {
                return Err(G1vError::budget_exceeded(OperationPhase::Admission));
            }
            // Reprove all scanned descriptor extents, then charge complete
            // bytes; prepared fields are immutable and cannot race this.
            for f in self.fields {
                let _ = payload(f.value, g)?;
                let _ = payload(f.value, g)?;
            }
            g.consume_work(hello_units(self.length)?)?;
            let mut w = Writer { out, pos: 0 };
            w.header(9, self.payload);
            for f in self.fields {
                w.atom(6, f.key.as_bytes());
                match f.value {
                    MetadataWriteValue::UInt(u) => w.uint(u),
                    MetadataWriteValue::Text(t) => w.atom(6, t.as_bytes()),
                    MetadataWriteValue::UInts(seq) => {
                        let n = seq
                            .iter()
                            .map(|u| prechecked_frame_len(metadata_uint_bytes(*u).1))
                            .sum();
                        w.header(8, n);
                        for &u in seq {
                            w.uint(u)
                        }
                    }
                    MetadataWriteValue::Texts(seq) => {
                        let n = seq.iter().map(|t| prechecked_frame_len(t.len())).sum();
                        w.header(8, n);
                        for t in seq {
                            w.atom(6, t.as_bytes())
                        }
                    }
                }
            }
            debug_assert_eq!(w.pos, self.length);
            Ok(())
        }
    }
}
#[cfg(feature = "cv1-hello-map0-reference")]
pub use hello_writer::{
    prepare_hello_map, MetadataWriteField, MetadataWriteValue, PreparedMetadataMap,
};

#[cfg(all(test, feature = "cv1-hello-map0-reference"))]
mod hello_tests {
    use crate::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn bounds(work: u64, output: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::WorkUnits, work)
            .with(Dimension::OutputBytes, output)
    }
    #[test]
    fn hc01_05_exact_raw_map_and_refused_fill() {
        let q = bounds(100000, 1000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let fields = [
            MetadataWriteField {
                key: "aa",
                value: MetadataWriteValue::UInts(&[0, 256, u32::MAX]),
            },
            MetadataWriteField {
                key: "z",
                value: MetadataWriteValue::Text("é"),
            },
        ];
        let map = prepare_hello_map(&fields, &mut g).unwrap();
        let mut bytes = vec![0xff; map.len()];
        map.fill(&mut bytes, &mut g).unwrap();
        let expected = [
            9, 28, 6, 2, b'a', b'a', 8, 15, 3, 1, 0, 3, 3, 1, 1, 0, 3, 5, 1, 255, 255, 255, 255, 6,
            1, b'z', 6, 2, 0xc3, 0xa9,
        ];
        // map payload is exact extents; assert independently enumerated bytes.
        assert_eq!(bytes, expected);
        let v = decode_hello_map(&bytes, &mut g).unwrap();
        for _ in 0..2 {
            let mut it = v.fields();
            let first = it.next(&mut g).unwrap().unwrap();
            assert_eq!(first.key, "aa");
            let MetadataValue::Sequence(seq) = first.value else {
                panic!("sequence")
            };
            assert_eq!(seq.kind(), Some(MetadataKind::UInt));
            let mut items = seq.items();
            for value in [0, 256, u32::MAX] {
                assert_eq!(items.next(&mut g).unwrap(), Some(MetadataAtom::UInt(value)))
            }
            assert_eq!(items.next(&mut g).unwrap(), None);
            assert!(matches!(
                it.next(&mut g).unwrap().unwrap().value,
                MetadataValue::Text("é")
            ));
            assert!(it.next(&mut g).unwrap().is_none());
        }
        let mut short = vec![0xa5; map.len() - 1];
        assert!(map.fill(&mut short, &mut g).is_err());
        assert!(short.iter().all(|v| *v == 0xa5));
        let tiny = bounds(1, 1000);
        let poor = ResourceLedger::new(tiny);
        let mut limited = poor.admit(Estimate::known(tiny)).unwrap();
        let mut untouched = vec![0xa5; map.len()];
        assert_eq!(
            map.fill(&mut untouched, &mut limited).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert!(untouched.iter().all(|&b| b == 0xa5));
        limited.release_checked().unwrap();
        for n in 0..bytes.len() {
            assert!(decode_hello_map(&bytes[..n], &mut g).is_err())
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn hc03_04_malformed_complete_or_unobserved_tail() {
        let q = bounds(100000, 1000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let bad: &[&[u8]] = &[
            &[9, 6, 6, 1, b'a', 6, 1, 0xff], // invalid UTF8
            &[9, 6, 6, 1, b'a', 3, 1, 2],    // negative sign
            &[9, 7, 6, 1, b'a', 3, 2, 1, 0], // nonminimal UInt
            &[9, 3, 6, 1, b'a'],             // odd key
            &[9, 12, 6, 1, b'a', 6, 1, b'x', 6, 1, b'a', 6, 1, b'y'], // duplicate
            &[9, 12, 6, 1, b'z', 6, 1, b'x', 6, 1, b'a', 6, 1, b'y'], // reversed
            &[9, 12, 6, 1, b'a', 8, 7, 3, 2, 1, 1, 6, 1, b'x'], // mixed
            &[9, 7, 6, 1, b'a', 8, 2, 8, 0], // nested
            &[9, 0, 0],                      // trailing
            &[9, 128, 0],                    // overlong
            &[9, 11, 6, 1, b'a', 3, 6, 1, 1, 0, 0, 0, 0], // >u32
        ];
        for raw in bad {
            assert_eq!(
                decode_hello_map(raw, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
        }
        let q2 = bounds(4, 0);
        let small = ResourceLedger::new(q2);
        let mut w = small.admit(Estimate::known(q2)).unwrap();
        assert_eq!(
            decode_hello_map(bad[0], &mut w).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        w.release_checked().unwrap();
        let good = [
            MetadataWriteField {
                key: "é",
                value: MetadataWriteValue::Texts(&[]),
            },
            MetadataWriteField {
                key: "é",
                value: MetadataWriteValue::UInt(0),
            },
        ];
        assert!(prepare_hello_map(&good, &mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
