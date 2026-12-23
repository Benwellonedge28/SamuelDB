//! Canonical CV1 tag/length grammar, exact enclosing extent, paid prefix
//! observations and bounded writes. Not numeric semantics, authorization,
//! storage or key ordering. R156/R157: scan the observed prefix even after its
//! value exceeds the actual span; never impose a fixed wire digit ceiling.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
use samueldb_resource::{ChargedBuffer, Dimension};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FrameRole {
    #[cfg(feature = "cv1-hello-map0-reference")]
    Hello(Option<u8>),
    #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
    Scalar,
    #[cfg(feature = "d1c-id1")]
    D1cEnvelope(Option<u8>),
    #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
    Row,
    #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
    Integer,
    #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
    Exact(u8),
    #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
    Nullable(u8),
    #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
    Bool { nullable: bool },
}
impl FrameRole {
    fn accepts(self, tag: u8) -> bool {
        match self {
            #[cfg(feature = "cv1-hello-map0-reference")]
            Self::Hello(expected) => {
                matches!(tag, 3 | 6 | 8 | 9) && expected.is_none_or(|e| tag == e)
            }
            #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
            Self::Scalar => tag <= 7,
            #[cfg(feature = "d1c-id1")]
            Self::D1cEnvelope(expected) => tag <= 9 && expected.is_none_or(|e| e == tag),
            #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
            Self::Row => tag == 8,
            #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
            Self::Integer => tag == 3,
            #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
            Self::Exact(expected) => Self::Scalar.accepts(expected) && expected == tag,
            #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
            Self::Nullable(expected) => {
                Self::Scalar.accepts(expected) && (expected == tag || tag == 0)
            }
            #[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
            Self::Bool { nullable } => matches!(tag, 1 | 2) || (nullable && tag == 0),
        }
    }
}
/// Structural framing evidence only; the semantic owner validates the body.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame<'b> {
    pub(crate) tag: u8,
    pub(crate) payload: &'b [u8],
}
pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn bound() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
fn host_u64(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| bound())
}

// Every present byte first checks prefix entitlement and charges work;
// observation of a confirmed enclosing end costs work but no input byte.
fn octet(input: &[u8], pos: usize, grant: &mut RequestGrant<'_>) -> Result<u8> {
    if pos >= input.len() {
        grant.consume_work(1)?;
        return Err(invalid());
    }
    let end = pos.checked_add(1).ok_or_else(bound)?;
    grant.check_input_bytes(host_u64(end)?)?;
    grant.consume_work(1)?;
    input.get(pos).copied().ok_or_else(invalid)
}
fn parse<'b>(
    input: &'b [u8],
    role: FrameRole,
    exact: bool,
    grant: &mut RequestGrant<'_>,
) -> Result<(Frame<'b>, usize)> {
    let tag = octet(input, 0, grant)?;
    if !role.accepts(tag) {
        return Err(invalid());
    }
    // The observed tag proves subtraction is safe. Accumulated value and
    // radix weight remain represented only while bounded by this actual span.
    let b = input.len() - 1;
    if b == 0 {
        return Err(invalid());
    } // tag known, mandatory length absent
    let mut pos = 1usize;
    let mut acc = Some(0usize);
    let mut weight = (b >= 1).then_some(1usize);
    loop {
        let current = octet(input, pos, grant)?;
        let digit = usize::from(current & 0x7f);
        if digit != 0 {
            acc = match (acc, weight) {
                (Some(a), Some(w)) if digit <= (b - a) / w => Some(a + digit * w),
                _ => None,
            };
        }
        let multi = pos > 1;
        pos = pos.checked_add(1).ok_or_else(bound)?;
        if current & 0x80 == 0 {
            if multi && digit == 0 {
                return Err(invalid());
            }
            break;
        }
        if pos == input.len() {
            return Err(invalid());
        } // observed continuation at confirmed end
        weight = match weight {
            Some(w) if w <= b / 128 => Some(w * 128),
            _ => None,
        };
    }
    let remaining = input.len().checked_sub(pos).ok_or_else(invalid)?;
    let length = acc.filter(|a| *a <= remaining).ok_or_else(invalid)?;
    // Confirmed malformed/trailing extent precedes body reservation.
    if exact && length != remaining {
        return Err(invalid());
    }
    // These primitive payload extents are completely determined by the
    // admitted tag and observed shortest length, without touching its body.
    // Do not turn known impossible framing into a later body-budget refusal.
    if (tag <= 2 && length != 0) || (tag == 3 && length == 0) {
        return Err(invalid());
    }
    let end = pos.checked_add(length).ok_or_else(bound)?;
    // Body is available; check input entitlement before handing off a view.
    // No body content was inspected to obtain preceding extent proof.
    grant.check_input_bytes(host_u64(end)?)?;
    let payload = input.get(pos..end).ok_or_else(invalid)?;
    Ok((Frame { tag, payload }, end))
}
/// Nested frame may be a proper prefix of its admitted enclosing payload.
/// Its owner must independently require the exact enclosing end.
pub(crate) fn parse_prefix<'b>(
    input: &'b [u8],
    role: FrameRole,
    grant: &mut RequestGrant<'_>,
) -> Result<(Frame<'b>, usize)> {
    parse(input, role, false, grant)
}
pub(crate) fn parse_exact<'b>(
    input: &'b [u8],
    role: FrameRole,
    grant: &mut RequestGrant<'_>,
) -> Result<Frame<'b>> {
    parse(input, role, true, grant).map(|(frame, _)| frame)
}
fn prefix_len(mut length: usize) -> usize {
    let mut n = 1usize;
    while length >= 128 {
        length /= 128;
        n += 1;
    }
    n
}
pub(crate) fn frame_len(payload: usize) -> Result<usize> {
    payload
        .checked_add(prefix_len(payload))
        .and_then(|n| n.checked_add(1))
        .ok_or_else(bound)
}
// This pure arithmetic is used only after exact checked frame length and
// aggregate destination proofs over the same immutable descriptors.
#[cfg(feature = "cv1-hello-map0-reference")]
pub(crate) fn prechecked_frame_len(payload: usize) -> usize {
    payload + prefix_len(payload) + 1
}
/// The full declared frame, including body, must fit the already measured
/// private output buffer and its own OutputBytes ticket. Work is charged
/// before mutation. Caller charges actual payload copies and transfers only
/// complete owner-validated output.
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub(crate) fn write_header(
    tag: u8,
    length: usize,
    out: &mut ChargedBuffer<'_, Vec<u8>>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    if tag > 8 {
        return Err(invalid());
    }
    let total = frame_len(length)?;
    let end = out.as_slice().len().checked_add(total).ok_or_else(bound)?;
    if end > out.capacity() || host_u64(end)? > out.held().get(Dimension::OutputBytes) {
        return Err(exhausted());
    }
    let overhead = total.checked_sub(length).ok_or_else(bound)?;
    grant.consume_work(host_u64(overhead)?)?;
    out.try_push(tag)?;
    let mut remaining = length;
    loop {
        let digit = u8::try_from(remaining % 128).map_err(|_| bound())?;
        remaining /= 128;
        out.try_push(if remaining == 0 { digit } else { digit | 0x80 })?;
        if remaining == 0 {
            break;
        }
    }
    Ok(())
}

#[cfg(all(test, any(feature = "g1-v", feature = "d1c-id1")))]
mod tests {
    use super::*;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    fn limits() -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, 10_000)
            .with(Dimension::WorkUnits, 100_000)
            .with(Dimension::OutputBytes, 10_000)
            .with(Dimension::MemoryBytes, 10_000)
            .with(Dimension::RetainedBytes, 10_000)
    }
    fn input(l: &ResourceLedger, bytes: u64, work: u64) -> RequestGrant<'_> {
        l.admit(Estimate::known(
            Quantities::ZERO
                .with(Dimension::InputBytes, bytes)
                .with(Dimension::WorkUnits, work),
        ))
        .unwrap()
    }
    fn exact_error(frame: &[u8], bytes: u64, work: u64) -> ErrorCode {
        let l = ResourceLedger::new(limits());
        let mut g = input(&l, bytes, work);
        parse_exact(frame, FrameRole::Scalar, &mut g)
            .unwrap_err()
            .code()
    }
    #[test]
    fn hostile_prefix_precedence() {
        let mut huge = vec![7];
        huge.extend([0x80; 9]);
        huge.push(2);
        assert_eq!(exact_error(&huge, 11, 11), ErrorCode::InvalidValue);
        assert_eq!(exact_error(&huge, 10, 11), ErrorCode::ResourceExhausted);
        assert_eq!(exact_error(&huge, 11, 10), ErrorCode::ResourceExhausted);
        let mut long = vec![7];
        long.extend([0x80; 90]);
        long.push(1);
        assert_eq!(exact_error(&long, 92, 92), ErrorCode::InvalidValue);
        long[91] = 0;
        assert_eq!(exact_error(&long, 92, 92), ErrorCode::InvalidValue);
        assert_eq!(exact_error(&long, 91, 92), ErrorCode::ResourceExhausted);
        assert_eq!(
            exact_error(&[7, 0x81, 0, 0x61], 3, 3),
            ErrorCode::InvalidValue
        );
        assert_eq!(exact_error(&[7, 0x80], 2, 3), ErrorCode::InvalidValue);
        assert_eq!(exact_error(&[7, 0x80], 2, 2), ErrorCode::InvalidValue);
        assert_eq!(
            exact_error(&[7, 0x80, 1], 2, 2),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(exact_error(&[], 0, 1), ErrorCode::InvalidValue);
        assert_eq!(exact_error(&[], 0, 0), ErrorCode::ResourceExhausted);
        assert_eq!(exact_error(&[7], 1, 1), ErrorCode::InvalidValue);
    }
    #[test]
    fn impossible_primitive_length_proved_before_body_access() {
        // Empty payload is the unique Null/Boolean representation; Integer
        // must have at least one sign octet. The prefix alone proves invalidity.
        for tag in [0, 1, 2] {
            assert_eq!(exact_error(&[tag, 1, 0xff], 2, 2), ErrorCode::InvalidValue);
        }
        assert_eq!(exact_error(&[3, 0], 2, 2), ErrorCode::InvalidValue);
        // A valid-shaped integer with the actual sign octet unadmitted is not
        // an observed semantic failure.
        assert_eq!(
            exact_error(&[3, 1, 0xff], 2, 2),
            ErrorCode::ResourceExhausted
        );
    }
    #[test]
    fn roles_and_extent_before_body_entitlement() {
        for tag in [0xff, 8, 9, 10] {
            assert_eq!(exact_error(&[tag, 0], 1, 1), ErrorCode::InvalidValue);
        }
        assert_eq!(exact_error(&[7, 2, 1], 2, 2), ErrorCode::InvalidValue);
        assert_eq!(exact_error(&[7, 1, 1, 2], 2, 2), ErrorCode::InvalidValue);
        assert_eq!(
            exact_error(&[6, 2, 0xc0, 0xaf], 2, 2),
            ErrorCode::ResourceExhausted
        );
        let l = ResourceLedger::new(limits());
        let mut g = input(&l, 4, 10);
        let f = parse_exact(&[6, 2, 0xc0, 0xaf], FrameRole::Scalar, &mut g).unwrap();
        assert_eq!(f.payload, &[0xc0, 0xaf]); // framing is not UTF-8 validity
        let mut g2 = input(&l, 5, 20);
        let (frame, used) = parse_prefix(&[3, 1, 0, 2, 0], FrameRole::Integer, &mut g2).unwrap();
        assert_eq!(used, 3);
        assert_eq!(frame.tag, 3);
        let mut g3 = input(&l, 1, 1);
        assert!(
            matches!(parse_exact(&[3,0],FrameRole::Bool{nullable:true},&mut g3),Err(e) if e.code()==ErrorCode::InvalidValue)
        );
    }
    #[test]
    fn actual_two_to_three_octet_length_boundary_exact_consumption() {
        // Fixed independent byte vectors: 16383 = 7f + 7f*128, and 16384 =
        // 0 + 0*128 + 1*16384. This crosses the actual prefix-width boundary.
        for (n, header) in [
            (16383usize, &[7, 0xff, 0x7f][..]),
            (16384, &[7, 0x80, 0x80, 0x01][..]),
        ] {
            let total = n + header.len();
            let limits = Quantities::ZERO
                .with(Dimension::InputBytes, total as u64)
                .with(Dimension::OutputBytes, total as u64)
                .with(Dimension::MemoryBytes, total as u64)
                .with(Dimension::RetainedBytes, total as u64)
                .with(Dimension::WorkUnits, 100_000);
            let owner = ResourceLedger::new(limits);
            let mut g = owner.admit(Estimate::known(limits)).unwrap();
            let mut out = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, total as u64)
                        .with(Dimension::RetainedBytes, total as u64)
                        .with(Dimension::OutputBytes, total as u64),
                )
                .unwrap()
                .try_vector::<u8>(total as u64)
                .unwrap();
            write_header(7, n, &mut out, &mut g).unwrap();
            assert_eq!(out.as_slice(), header);
            g.consume_work(n as u64).unwrap();
            for i in 0..n {
                out.try_push((i % 251) as u8).unwrap();
            }
            let frame = parse_exact(out.as_slice(), FrameRole::Exact(7), &mut g).unwrap();
            assert_eq!(frame.payload.len(), n);
            assert_eq!(frame.payload[n - 1], ((n - 1) % 251) as u8);
            // The truncated complete span is malformed before materialization.
            assert_eq!(
                parse_exact(&out.as_slice()[..total - 1], FrameRole::Exact(7), &mut g)
                    .unwrap_err()
                    .code(),
                ErrorCode::InvalidValue
            );
            out.release_checked().unwrap();
            drop(g);
            assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }
    #[test]
    fn shortest_writer_and_measured_capacity() {
        let l = ResourceLedger::new(limits());
        for n in [0usize, 127, 128, 16_384] {
            if n > 1000 {
                assert_eq!(frame_len(n).unwrap(), n + 4);
                continue;
            }
            let total = frame_len(n).unwrap();
            let mut g = input(&l, 0, 100);
            let mut out = l
                .admit(Estimate::known(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, total as u64)
                        .with(Dimension::RetainedBytes, total as u64)
                        .with(Dimension::OutputBytes, total as u64),
                ))
                .unwrap()
                .try_vector::<u8>(total as u64)
                .unwrap();
            write_header(7, n, &mut out, &mut g).unwrap();
            let expected: &[u8] = match n {
                0 => &[7, 0],
                127 => &[7, 127],
                _ => &[7, 128, 1],
            };
            assert_eq!(out.as_slice(), expected);
            for _ in 0..n {
                out.try_push(0x61).unwrap();
            }
            let mut d = input(&l, total as u64, 20);
            let frame = parse_exact(out.as_slice(), FrameRole::Exact(7), &mut d).unwrap();
            assert_eq!(frame.payload.len(), n);
        }
        let mut out = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 4)
                    .with(Dimension::OutputBytes, 2),
            ))
            .unwrap()
            .try_vector::<u8>(4)
            .unwrap();
        let mut g = input(&l, 0, 20);
        assert!(write_header(7, 1, &mut out, &mut g).is_err());
        assert!(out.as_slice().is_empty());
    }
}

/// Borrowed complete canonical CV1 operation-key atoms for D1C wire owners.
/// Structural length is owned by Encoding; exact UTF-8 is owned by Types.
/// These views do not authorize or materialize a logical field value.
#[cfg(feature = "d1c-id1")]
pub fn verify_cv1_text<'b>(input: &'b [u8], grant: &mut RequestGrant<'_>) -> Result<&'b str> {
    let frame = parse_exact(input, FrameRole::Exact(6), grant)?;
    samueldb_types::CheckedText::validate_borrowed(frame.payload, grant)
}
#[cfg(feature = "d1c-id1")]
pub fn verify_cv1_bytes<'b>(input: &'b [u8], grant: &mut RequestGrant<'_>) -> Result<&'b [u8]> {
    let frame = parse_exact(input, FrameRole::Exact(7), grant)?;
    // Borrow exact payload without interpreting or allocating its octets.
    Ok(frame.payload)
}
#[cfg(all(test, feature = "d1c-id1"))]
mod durable_atom_tests {
    use super::*;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    #[test]
    fn exact_borrowed_atom_bound_and_utf8() {
        let q = Quantities::ZERO
            .with(Dimension::InputBytes, 100)
            .with(Dimension::WorkUnits, 200);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        assert_eq!(verify_cv1_text(&[6, 2, 0xc3, 0xa9], &mut g).unwrap(), "é");
        assert_eq!(
            verify_cv1_bytes(&[7, 2, 0, 255], &mut g).unwrap(),
            &[0, 255]
        );
        assert!(verify_cv1_text(&[6, 2, 0xc0, 0xaf], &mut g).is_err());
        assert!(verify_cv1_text(&[6, 0x80, 0], &mut g).is_err());
        assert!(verify_cv1_bytes(&[7, 1, 4, 3], &mut g).is_err());
        assert!(verify_cv1_bytes(&[6, 1, 4], &mut g).is_err());
        g.release_checked().unwrap();
    }
}

/// Structural complete CV1 envelope only (including reserved mode3 row/map
/// carriers); never a semantic typed value, canonical map, or mutation proof.
/// The selected WAL owner uses this shared framing grammar for LP fields.
#[cfg(feature = "d1c-id1")]
pub fn verify_cv1_atom<'b>(
    bytes: &'b [u8],
    expected: Option<u8>,
    grant: &mut RequestGrant<'_>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<&'b [u8]> {
    let checkpoint = || {
        if cancel.load(core::sync::atomic::Ordering::Acquire) {
            Err(G1vError::refusal(
                ErrorCode::Cancelled,
                OperationPhase::Validation,
            ))
        } else {
            Ok(())
        }
    };
    checkpoint()?;
    let f = parse_exact(bytes, FrameRole::D1cEnvelope(expected), grant)?;
    if f.tag == 6 {
        let _ = samueldb_types::CheckedText::validate_borrowed(f.payload, grant)?;
    }
    // Uninterpreted numeric/row/map bodies remain owner-validated separately.
    checkpoint()?;
    Ok(f.payload)
}

/// Exact borrowed Text/Bytes source to one independently charged complete CV1
/// atom. Only the two explicit octet domains are accepted, no coercion.
#[cfg(feature = "d1c-id1")]
pub fn encode_cv1_atom<'a>(
    tag: u8,
    raw: &[u8],
    g: &mut RequestGrant<'a>,
    cancel: &core::sync::atomic::AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let checkpoint = || {
        if cancel.load(core::sync::atomic::Ordering::Acquire) {
            Err(G1vError::refusal(
                ErrorCode::Cancelled,
                OperationPhase::Validation,
            ))
        } else {
            Ok(())
        }
    };
    checkpoint()?;
    match tag {
        6 => {
            let _ = samueldb_types::CheckedText::validate_borrowed(raw, g)?;
        }
        7 => g.check_input_bytes(host_u64(raw.len())?)?,
        _ => return Err(invalid()),
    }
    let n = host_u64(frame_len(raw.len())?)?;
    let mut out = g
        .split(
            samueldb_resource::Quantities::ZERO
                .with(Dimension::MemoryBytes, n)
                .with(Dimension::RetainedBytes, n)
                .with(Dimension::OutputBytes, n),
        )?
        .try_vector(n)?;
    let result = (|| {
        write_header(tag, raw.len(), &mut out, g)?;
        g.consume_work(host_u64(raw.len())?)?;
        for b in raw {
            if cancel.load(core::sync::atomic::Ordering::Acquire) {
                return Err(G1vError::refusal(
                    ErrorCode::Cancelled,
                    OperationPhase::Validation,
                ));
            }
            out.try_push(*b)?;
        }
        checkpoint()
    })();
    if let Err(e) = result {
        out.release_checked()?;
        return Err(e);
    }
    Ok(out)
}

#[cfg(all(test, feature = "d1c-id1"))]
mod durable_atom_encoding_tests {
    use super::*;
    use core::sync::atomic::AtomicBool;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    #[test]
    fn exact_leb_boundary_and_refusal_refund() {
        let q = Quantities::ZERO
            .with(Dimension::InputBytes, 1000)
            .with(Dimension::OutputBytes, 1000)
            .with(Dimension::MemoryBytes, 1000)
            .with(Dimension::RetainedBytes, 1000)
            .with(Dimension::WorkUnits, 3000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let stop = AtomicBool::new(false);
        let a = encode_cv1_atom(7, &[8; 127], &mut g, &stop).unwrap();
        assert_eq!(&a.as_slice()[..2], &[7, 127]);
        a.release_checked().unwrap();
        let b = encode_cv1_atom(7, &[8; 128], &mut g, &stop).unwrap();
        assert_eq!(&b.as_slice()[..3], &[7, 128, 1]);
        assert_eq!(
            verify_cv1_atom(b.as_slice(), Some(7), &mut g, &stop)
                .unwrap()
                .len(),
            128
        );
        b.release_checked().unwrap();
        assert!(verify_cv1_atom(&[9, 0], Some(8), &mut g, &stop).is_err());
        assert_eq!(
            verify_cv1_atom(&[9, 0], Some(9), &mut g, &stop).unwrap(),
            &[]
        );
        assert!(encode_cv1_atom(6, &[0xc0, 0xaf], &mut g, &stop).is_err());
        assert!(encode_cv1_atom(3, b"x", &mut g, &stop).is_err());
        stop.store(true, core::sync::atomic::Ordering::Release);
        assert!(encode_cv1_atom(7, b"x", &mut g, &stop).is_err());
        assert!(verify_cv1_atom(&[7, 0], Some(7), &mut g, &stop).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(feature = "d1c-id1")]
mod d1c_structure {
    use super::*;
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_resource::Quantities;

    type Bytes<'a> = ChargedBuffer<'a, Vec<u8>>;
    fn check(c: &AtomicBool) -> Result<()> {
        if c.load(Ordering::Acquire) {
            Err(G1vError::refusal(
                ErrorCode::Cancelled,
                OperationPhase::Validation,
            ))
        } else {
            Ok(())
        }
    }
    fn add(a: usize, b: usize) -> Result<usize> {
        a.checked_add(b).ok_or_else(bound)
    }
    fn reserve<'a>(
        g: &mut RequestGrant<'a>,
        n: usize,
        f: impl FnOnce(&mut Bytes<'a>, &mut RequestGrant<'a>) -> Result<()>,
    ) -> Result<Bytes<'a>> {
        let extent = host_u64(n)?;
        let mut out = g
            .split(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, extent)
                    .with(Dimension::RetainedBytes, extent)
                    .with(Dimension::OutputBytes, extent),
            )?
            .try_vector(extent)?;
        if let Err(e) = f(&mut out, g).and_then(|()| {
            if out.as_slice().len() == n {
                Ok(())
            } else {
                Err(invalid())
            }
        }) {
            out.release_checked()?;
            return Err(e);
        }
        Ok(out)
    }
    fn raw(
        tag: u8,
        b: &[u8],
        out: &mut Bytes<'_>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        check(c)?;
        write_header(tag, b.len(), out, g)?;
        copy(b, out, g, c)
    }
    fn copy(
        data: &[u8],
        out: &mut Bytes<'_>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        g.consume_work(host_u64(data.len())?)?;
        for part in data.chunks(64) {
            check(c)?;
            for byte in part {
                out.try_push(*byte)?;
            }
        }
        check(c)
    }
    fn wide(v: u64) -> ([u8; 9], usize) {
        let mut b = [0; 9];
        if v == 0 {
            return (b, 1);
        }
        b[0] = 1;
        let n = (64 - v.leading_zeros()).div_ceil(8) as usize;
        b[1..1 + n].copy_from_slice(&v.to_be_bytes()[8 - n..]);
        (b, 1 + n)
    }
    fn ilen(v: u64) -> Result<usize> {
        frame_len(wide(v).1)
    }
    fn integer(
        v: u64,
        out: &mut Bytes<'_>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        let (b, n) = wide(v);
        raw(3, &b[..n], out, g, c)
    }
    pub fn encode_cv1_u64<'a>(
        v: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        check(c)?;
        reserve(g, ilen(v)?, |o, g| integer(v, o, g, c))
    }
    pub fn encode_cv1_bool<'a>(
        v: bool,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        check(c)?;
        reserve(g, 2, |o, g| raw(if v { 2 } else { 1 }, &[], o, g, c))
    }
    pub fn encode_cv1_null<'a>(g: &mut RequestGrant<'a>, c: &AtomicBool) -> Result<Bytes<'a>> {
        check(c)?;
        reserve(g, 2, |o, g| raw(0, &[], o, g, c))
    }
    pub fn decode_cv1_u64(bytes: &[u8], g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<u64> {
        let p = verify_cv1_atom(bytes, Some(3), g, c)?;
        g.consume_work(host_u64(p.len())?)?;
        let result = match p {
            [0] => 0,
            [1, first, tail @ ..] if *first != 0 && tail.len() < 8 => {
                let mut n = u64::from(*first);
                for b in tail {
                    n = (n << 8) | u64::from(*b);
                }
                n
            }
            _ => return Err(invalid()),
        };
        check(c)?;
        Ok(result)
    }
    /// Single exact enclosing sequence; only frame boundaries, not typed row semantics.
    pub struct Cv1Sequence<'b> {
        rest: &'b [u8],
    }
    impl<'b> Cv1Sequence<'b> {
        pub fn new(bytes: &'b [u8], g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<Self> {
            Ok(Self {
                rest: verify_cv1_atom(bytes, Some(8), g, c)?,
            })
        }
        #[allow(clippy::should_implement_trait)]
        pub fn next(
            &mut self,
            g: &mut RequestGrant<'_>,
            c: &AtomicBool,
        ) -> Result<Option<&'b [u8]>> {
            check(c)?;
            if self.rest.is_empty() {
                return Ok(None);
            }
            let (f, n) = parse_prefix(self.rest, FrameRole::D1cEnvelope(None), g)?;
            if f.tag == 6 {
                samueldb_types::CheckedText::validate_borrowed(f.payload, g)?;
            }
            check(c)?;
            let (item, rest) = self.rest.split_at(n);
            self.rest = rest;
            Ok(Some(item))
        }
        pub fn finish(self) -> Result<()> {
            if self.rest.is_empty() {
                Ok(())
            } else {
                Err(invalid())
            }
        }
    }
    pub fn encode_cv1_sequence<'a>(
        frames: &[&[u8]],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        check(c)?;
        let mut len = 0;
        for f in frames {
            g.consume_work(1)?;
            verify_cv1_atom(f, None, g, c)?;
            len = add(len, f.len())?;
        }
        reserve(g, frame_len(len)?, |o, g| {
            write_header(8, len, o, g)?;
            for f in frames {
                copy(f, o, g, c)?;
            }
            check(c)
        })
    }

    #[derive(Clone, Copy)]
    pub struct D1cField<'b> {
        pub id: [u8; 16],
        pub name: &'b str,
        pub type_code: u64,
        pub nullable: bool,
    }
    #[derive(Clone, Copy)]
    pub enum D1cDescriptorShape<'b> {
        Relation {
            primary: [u8; 16],
            fields: &'b [D1cField<'b>],
        },
        Kv {
            key_type: u64,
            value_type: u64,
        },
    }
    fn wire_declared(code: u64) -> Result<samueldb_types::DeclaredType> {
        samueldb_types::DeclaredType::decode_d1c_code(u8::try_from(code).map_err(|_| invalid())?)
    }
    fn valid_type(t: u64) -> bool {
        wire_declared(t).is_ok()
    }
    fn key_type(t: u64) -> bool {
        wire_declared(t).is_ok_and(samueldb_types::DeclaredType::supports_key)
    }

    fn name_len(name: &str, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<usize> {
        check(c)?;
        let n = name.as_bytes();
        g.check_input_bytes(host_u64(n.len())?)?;
        g.consume_work(host_u64(n.len())?)?;
        if n.is_empty() {
            return Err(invalid());
        }
        for p in n.chunks(64) {
            check(c)?;
            if p.contains(&0) {
                return Err(invalid());
            }
        }
        frame_len(n.len())
    }
    fn field_len(f: &D1cField<'_>) -> Result<usize> {
        add(
            add(add(18, frame_len(f.name.len())?)?, ilen(f.type_code)?)?,
            2,
        )
    }
    /// Shape bytes from an independently validated owner projection. Verifies
    /// selected wire domain and exact sequence structure; no catalog epoch or ID authority.
    pub fn encode_d1c_descriptor<'a>(
        epoch: u64,
        name: &str,
        shape: D1cDescriptorShape<'_>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        if epoch == 0 {
            return Err(invalid());
        }
        let name_frame = name_len(name, g, c)?;
        let (kind, body, fields_len) = match shape {
            D1cDescriptorShape::Relation { primary, fields } => {
                let mut len = 0;
                let mut primary_found = false;
                if fields.is_empty() {
                    return Err(invalid());
                }
                for (i, f) in fields.iter().enumerate() {
                    check(c)?;
                    g.consume_work(1)?;
                    name_len(f.name, g, c)?;
                    if u128::from_be_bytes(f.id) != (i as u128).checked_add(1).ok_or_else(bound)?
                        || !valid_type(f.type_code)
                    {
                        return Err(invalid());
                    }
                    for old in &fields[..i] {
                        check(c)?;
                        g.consume_work(
                            add(old.name.len(), f.name.len())
                                .and_then(host_u64)?
                                .checked_add(16)
                                .ok_or_else(bound)?,
                        )?;
                        if old.id == f.id || old.name == f.name {
                            return Err(invalid());
                        }
                    }
                    if f.id == primary {
                        if f.nullable || !key_type(f.type_code) {
                            return Err(invalid());
                        }
                        primary_found = true
                    }
                    len = add(len, frame_len(field_len(f)?)?)?;
                }
                if !primary_found {
                    return Err(invalid());
                }
                (1, add(18, frame_len(len)?)?, len)
            }
            D1cDescriptorShape::Kv {
                key_type: k,
                value_type: v,
            } => {
                if !key_type(k) || !valid_type(v) {
                    return Err(invalid());
                }
                (2, add(ilen(k)?, ilen(v)?)?, 0)
            }
        };
        let len = add(
            add(add(add(ilen(1)?, ilen(epoch)?)?, ilen(kind)?)?, name_frame)?,
            frame_len(body)?,
        )?;
        reserve(g, frame_len(len)?, |o, g| {
            write_header(8, len, o, g)?;
            integer(1, o, g, c)?;
            integer(epoch, o, g, c)?;
            integer(kind, o, g, c)?;
            raw(6, name.as_bytes(), o, g, c)?;
            write_header(8, body, o, g)?;
            match shape {
                D1cDescriptorShape::Relation { primary, fields } => {
                    raw(7, &primary, o, g, c)?;
                    write_header(8, fields_len, o, g)?;
                    for f in fields {
                        write_header(8, field_len(f)?, o, g)?;
                        raw(7, &f.id, o, g, c)?;
                        raw(6, f.name.as_bytes(), o, g, c)?;
                        integer(f.type_code, o, g, c)?;
                        raw(if f.nullable { 2 } else { 1 }, &[], o, g, c)?;
                    }
                }
                D1cDescriptorShape::Kv {
                    key_type: k,
                    value_type: v,
                } => {
                    integer(k, o, g, c)?;
                    integer(v, o, g, c)?;
                }
            }
            check(c)
        })
    }

    fn required<'b>(
        seq: &mut Cv1Sequence<'b>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<&'b [u8]> {
        seq.next(g, c)?.ok_or_else(invalid)
    }
    fn field<'b>(
        bytes: &'b [u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<D1cField<'b>> {
        let mut s = Cv1Sequence::new(bytes, g, c)?;
        let id: [u8; 16] = verify_cv1_bytes(required(&mut s, g, c)?, g)?
            .try_into()
            .map_err(|_| invalid())?;
        let name = verify_cv1_text(required(&mut s, g, c)?, g)?;
        name_len(name, g, c)?;
        let t = decode_cv1_u64(required(&mut s, g, c)?, g, c)?;
        let nullable = match required(&mut s, g, c)? {
            [1, 0] => false,
            [2, 0] => true,
            _ => return Err(invalid()),
        };
        s.finish()?;
        if id == [0; 16] || !valid_type(t) {
            return Err(invalid());
        }
        Ok(D1cField {
            id,
            name,
            type_code: t,
            nullable,
        })
    }
    /// Inert, independently decoded original descriptor bytes. Fields are
    /// borrowed; only Catalog/Transaction may adopt materialized descriptors.
    #[derive(Clone, Copy)]
    enum D1cShapeRef<'b> {
        Relation { primary: [u8; 16], fields: &'b [u8] },
        Kv { key_type: u64, value_type: u64 },
    }
    pub struct D1cDescriptorView<'b> {
        epoch: u64,
        name: &'b str,
        shape: D1cShapeRef<'b>,
    }
    pub enum D1cDecodedShape<'b> {
        Relation {
            primary: [u8; 16],
            fields: D1cFields<'b>,
        },
        Kv {
            key_type: u64,
            value_type: u64,
        },
    }
    pub struct D1cFields<'b> {
        cursor: Cv1Sequence<'b>,
    }
    impl<'b> D1cFields<'b> {
        pub fn next(
            &mut self,
            g: &mut RequestGrant<'_>,
            c: &AtomicBool,
        ) -> Result<Option<D1cField<'b>>> {
            // Preserve cursor on refusal rather than silently skip a field.
            let mut trial = Cv1Sequence {
                rest: self.cursor.rest,
            };
            let Some(frame) = trial.next(g, c)? else {
                return Ok(None);
            };
            let result = field(frame, g, c)?;
            self.cursor = trial;
            Ok(Some(result))
        }
        pub fn finish(self) -> Result<()> {
            self.cursor.finish()
        }
    }
    impl<'b> D1cDescriptorView<'b> {
        pub const fn epoch(&self) -> u64 {
            self.epoch
        }
        pub const fn name(&self) -> &'b str {
            self.name
        }
        pub fn shape(&self) -> D1cDecodedShape<'b> {
            match self.shape {
                D1cShapeRef::Relation { primary, fields } => D1cDecodedShape::Relation {
                    primary,
                    fields: D1cFields {
                        cursor: Cv1Sequence { rest: fields },
                    },
                },
                D1cShapeRef::Kv {
                    key_type,
                    value_type,
                } => D1cDecodedShape::Kv {
                    key_type,
                    value_type,
                },
            }
        }
    }
    pub fn verify_d1c_descriptor(
        bytes: &[u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<u64> {
        Ok(decode_d1c_descriptor(bytes, g, c)?.epoch())
    }
    /// Verify exact selected shape and bounded epoch fields, not owner installation.
    pub fn decode_d1c_descriptor<'b>(
        bytes: &'b [u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<D1cDescriptorView<'b>> {
        let mut d = Cv1Sequence::new(bytes, g, c)?;
        let version = decode_cv1_u64(required(&mut d, g, c)?, g, c)?;
        let epoch = decode_cv1_u64(required(&mut d, g, c)?, g, c)?;
        let kind = decode_cv1_u64(required(&mut d, g, c)?, g, c)?;
        let name = verify_cv1_text(required(&mut d, g, c)?, g)?;
        name_len(name, g, c)?;
        let shape = required(&mut d, g, c)?;
        d.finish()?;
        if version != 1 || epoch == 0 {
            return Err(invalid());
        }
        let mut shape = Cv1Sequence::new(shape, g, c)?;
        let shape = match kind {
            1 => {
                let primary: [u8; 16] = verify_cv1_bytes(required(&mut shape, g, c)?, g)?
                    .try_into()
                    .map_err(|_| invalid())?;
                let all = required(&mut shape, g, c)?;
                shape.finish()?;
                let mut fields = Cv1Sequence::new(all, g, c)?;
                let mut found = false;
                let mut seen = 0usize;
                while let Some(b) = fields.next(g, c)? {
                    let f = field(b, g, c)?;
                    if u128::from_be_bytes(f.id)
                        != (seen as u128).checked_add(1).ok_or_else(bound)?
                    {
                        return Err(invalid());
                    }
                    if f.id == primary {
                        if found || f.nullable || !key_type(f.type_code) {
                            return Err(invalid());
                        }
                        found = true;
                    }
                    let mut prior = Cv1Sequence::new(all, g, c)?;
                    for _ in 0..seen {
                        let old = field(required(&mut prior, g, c)?, g, c)?;
                        g.consume_work(
                            add(old.name.len(), f.name.len())
                                .and_then(host_u64)?
                                .checked_add(16)
                                .ok_or_else(bound)?,
                        )?;
                        if old.id == f.id || old.name == f.name {
                            return Err(invalid());
                        }
                    }
                    seen = seen.checked_add(1).ok_or_else(bound)?;
                }
                fields.finish()?;
                if !found {
                    return Err(invalid());
                }
                D1cShapeRef::Relation {
                    primary,
                    fields: verify_cv1_atom(all, Some(8), g, c)?,
                }
            }
            2 => {
                let k = decode_cv1_u64(required(&mut shape, g, c)?, g, c)?;
                let v = decode_cv1_u64(required(&mut shape, g, c)?, g, c)?;
                shape.finish()?;
                if !key_type(k) || !valid_type(v) {
                    return Err(invalid());
                }
                D1cShapeRef::Kv {
                    key_type: k,
                    value_type: v,
                }
            }
            _ => return Err(invalid()),
        };
        check(c)?;
        Ok(D1cDescriptorView { epoch, name, shape })
    }

    fn decode_scalar_owned<'a>(
        bytes: &[u8],
        code: u64,
        nullable: bool,
        outer_depth: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<samueldb_types::Value<'a>> {
        check(c)?;
        let declared = wire_declared(code)?;
        let frame = parse_exact(
            bytes,
            crate::type_encoding::scalar_shape_role(declared, nullable),
            g,
        )?;
        crate::encoder::check_depth(
            g,
            outer_depth
                .checked_add(crate::decoder::tag_depth(frame.tag))
                .ok_or_else(bound)?,
        )?;
        let value = crate::type_encoding::decode_scalar_shape_checked(
            frame,
            declared,
            nullable,
            g,
            &mut || check(c),
        )?;
        if let Err(e) = check(c) {
            value.release_checked()?;
            return Err(e);
        }
        Ok(value)
    }
    fn verify_scalar<'a>(
        bytes: &[u8],
        code: u64,
        nullable: bool,
        outer_depth: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<()> {
        decode_scalar_owned(bytes, code, nullable, outer_depth, g, c)?.release_checked()
    }
    fn key_code(
        view: &D1cDescriptorView<'_>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<u64> {
        let code = match view.shape() {
            D1cDecodedShape::Kv { key_type, .. } => key_type,
            D1cDecodedShape::Relation {
                primary,
                mut fields,
            } => {
                let mut found = None;
                while let Some(f) = fields.next(g, c)? {
                    if f.id == primary {
                        found = Some(f.type_code)
                    }
                }
                fields.finish()?;
                found.ok_or_else(invalid)?
            }
        };
        if !key_type(code) {
            return Err(invalid());
        }
        Ok(code)
    }
    /// Check exact selected primary key domain from immutable descriptor bytes.
    pub fn validate_d1c_key(
        view: &D1cDescriptorView<'_>,
        key: &[u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        decode_d1c_key(view, key, g, c)?.release_checked()
    }
    fn exact_key_bytes(
        key: &[u8],
        primary: &[u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        g.consume_work(host_u64(add(key.len(), primary.len())?)?)?;
        if key.len() != primary.len() {
            return Err(invalid());
        }
        for (a, b) in key.chunks(64).zip(primary.chunks(64)) {
            check(c)?;
            if a != b {
                return Err(invalid());
            }
        }
        Ok(())
    }
    fn visit_relation<'a>(
        primary: [u8; 16],
        mut fields: D1cFields<'_>,
        key: &[u8],
        value: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
        mut visit: impl FnMut(D1cField<'_>, &[u8], &mut RequestGrant<'a>, &AtomicBool) -> Result<()>,
    ) -> Result<()> {
        let mut row = Cv1Sequence::new(value, g, c)?;
        while let Some(f) = fields.next(g, c)? {
            let framed = required(&mut row, g, c)?;
            visit(f, framed, g, c)?;
            if f.id == primary {
                exact_key_bytes(key, framed, g, c)?;
            }
        }
        fields.finish()?;
        row.finish()?;
        check(c)
    }
    /// Complete exact row/key or KV value. No row mutation or scope authority.
    pub fn validate_d1c_record(
        view: &D1cDescriptorView<'_>,
        key: &[u8],
        value: &[u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        // A point record has one admitted aggregate original input extent,
        // not one reusable maximum for each constituent canonical frame.
        check(c)?;
        g.check_input_bytes(host_u64(add(key.len(), value.len())?)?)?;
        validate_d1c_key(view, key, g, c)?;
        match view.shape() {
            D1cDecodedShape::Kv { value_type, .. } => {
                verify_scalar(value, value_type, false, 0, g, c)?
            }
            D1cDecodedShape::Relation { primary, fields } => {
                visit_relation(primary, fields, key, value, g, c, |f, framed, g, c| {
                    verify_scalar(framed, f.type_code, f.nullable, 1, g, c)
                })?
            }
        }
        check(c)
    }

    use samueldb_types::Value;
    /// Borrowed same-ledger value projection; exact logical field identity is
    /// independently selected by Model and checked here against wire layout.
    pub struct D1cTypedField<'b, 'a> {
        pub id: [u8; 16],
        pub value: &'b Value<'a>,
    }
    fn typed_scalar_len<'a>(
        value: &Value<'a>,
        code: u64,
        nullable: bool,
        outer_depth: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<usize> {
        check(c)?;
        g.consume_work(1)?;
        if !value.same_ledger(g) {
            return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
        }
        match value.declared_type() {
            None if nullable => {}
            Some(actual) if actual == wire_declared(code)? => {}
            _ => return Err(invalid()),
        }
        crate::encoder::check_depth(
            g,
            outer_depth
                .checked_add(crate::encoder::value_depth(value))
                .ok_or_else(bound)?,
        )?;
        crate::type_encoding::scalar_frame_len(value, g)
    }
    fn encode_scalar_owned<'a>(
        value: &Value<'a>,
        code: u64,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        let n = typed_scalar_len(value, code, false, 0, g, c)?;
        reserve(g, n, |o, g| {
            crate::type_encoding::write_scalar_checked(value, o, g, &mut || check(c))
        })
    }
    pub fn encode_d1c_key<'a>(
        view: &D1cDescriptorView<'_>,
        key: &Value<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        let code = key_code(view, g, c)?;
        encode_scalar_owned(key, code, g, c)
    }
    /// Standalone typed KV value; no key authority or row/namespace widening.
    pub fn encode_d1c_kv_value<'a>(
        view: &D1cDescriptorView<'_>,
        value: &Value<'a>,
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        let D1cDecodedShape::Kv { value_type, .. } = view.shape() else {
            return Err(invalid());
        };
        encode_scalar_owned(value, value_type, g, c)
    }
    /// Complete relation row in the descriptor's creation order. The exact
    /// separately encoded typed key must match the emitted primary field.
    pub fn encode_d1c_row<'a>(
        view: &D1cDescriptorView<'_>,
        key: &Value<'a>,
        values: &[D1cTypedField<'_, 'a>],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        let D1cDecodedShape::Relation {
            primary,
            mut fields,
        } = view.shape()
        else {
            return Err(invalid());
        };
        let mut current = values.iter();
        let mut len = 0usize;
        while let Some(f) = fields.next(g, c)? {
            let input = current.next().ok_or_else(invalid)?;
            if f.id != input.id {
                return Err(invalid());
            }
            len = add(
                len,
                typed_scalar_len(input.value, f.type_code, f.nullable, 1, g, c)?,
            )?;
        }
        fields.finish()?;
        if current.next().is_some() {
            return Err(invalid());
        }
        let row_extent = frame_len(len)?;
        let key_frame = encode_d1c_key(view, key, g, c)?;
        let candidate = reserve(g, row_extent, |o, g| {
            write_header(8, len, o, g)?;
            for input in values {
                let start = o.as_slice().len();
                crate::type_encoding::write_scalar_checked(input.value, o, g, &mut || check(c))?;
                if input.id == primary {
                    exact_key_bytes(key_frame.as_slice(), &o.as_slice()[start..], g, c)?;
                }
            }
            check(c)
        });
        // The temporary encoded key is independent charged custody. Returning a
        // row requires both exact primary comparison and successful disposal.
        if let Err(e) = key_frame.release_checked() {
            if let Ok(row) = candidate {
                row.release_checked()?
            }
            return Err(e);
        }
        candidate
    }
    pub fn decode_d1c_key<'a>(
        view: &D1cDescriptorView<'_>,
        bytes: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Value<'a>> {
        let code = key_code(view, g, c)?;
        decode_scalar_owned(bytes, code, false, 0, g, c)
    }
    pub fn decode_d1c_kv_value<'a>(
        view: &D1cDescriptorView<'_>,
        bytes: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Value<'a>> {
        let D1cDecodedShape::Kv { value_type, .. } = view.shape() else {
            return Err(invalid());
        };
        decode_scalar_owned(bytes, value_type, false, 0, g, c)
    }
    /// Exact independently decoded scalar plus stable logical field identity;
    /// caller must adopt into its actual pinned/authorized Model separately.
    pub struct D1cDecodedField<'a> {
        id: [u8; 16],
        value: Value<'a>,
    }
    impl<'a> D1cDecodedField<'a> {
        pub const fn id(&self) -> [u8; 16] {
            self.id
        }
        pub const fn value(&self) -> &Value<'a> {
            &self.value
        }
        pub fn into_parts(self) -> ([u8; 16], Value<'a>) {
            (self.id, self.value)
        }
    }
    pub struct D1cDecodedRow<'a> {
        fields: ChargedBuffer<'a, Vec<D1cDecodedField<'a>>>,
    }
    impl<'a> D1cDecodedRow<'a> {
        pub fn fields(&self) -> &[D1cDecodedField<'a>] {
            self.fields.as_slice()
        }
        pub fn into_fields(self) -> ChargedBuffer<'a, Vec<D1cDecodedField<'a>>> {
            self.fields
        }
        pub fn release_checked(mut self) -> Result<()> {
            let mut result = Ok(());
            while let Some(f) = self.fields.swap_remove_owned(0) {
                result = result.and(f.value.release_checked());
            }
            result.and(self.fields.release_checked())
        }
    }
    pub fn decode_d1c_row<'a>(
        view: &D1cDescriptorView<'_>,
        key: &[u8],
        value: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<D1cDecodedRow<'a>> {
        let D1cDecodedShape::Relation {
            primary,
            mut fields,
        } = view.shape()
        else {
            return Err(invalid());
        };
        check(c)?;
        g.check_input_bytes(host_u64(add(key.len(), value.len())?)?)?;
        validate_d1c_key(view, key, g, c)?;
        let mut count = 0u64;
        // Exact known field count from already verified descriptor; no arbitrary
        // semantic cap or untrusted declared row count allocation.
        while fields.next(g, c)?.is_some() {
            count = count.checked_add(1).ok_or_else(bound)?;
        }
        fields.finish()?;
        let D1cDecodedShape::Relation { fields, .. } = view.shape() else {
            return Err(invalid());
        };
        let mut row = D1cDecodedRow {
            fields: g.try_retained_vector(count)?,
        };
        let result = visit_relation(primary, fields, key, value, g, c, |f, framed, g, c| {
            let val = decode_scalar_owned(framed, f.type_code, f.nullable, 1, g, c)?;
            if let Err(record) = row.fields.try_push_owned(D1cDecodedField {
                id: f.id,
                value: val,
            }) {
                record.value.release_checked()?;
                return Err(exhausted());
            }
            Ok(())
        });
        if let Err(e) = result {
            row.release_checked()?;
            return Err(e);
        }
        Ok(row)
    }

    /// Exact one-create request borrowed from original preimage, not from a
    /// regenerated caller-selected snapshot, no logical receipt or reservation.
    pub struct D1cCreateRequest<'b> {
        original: &'b [u8],
        store: [u8; 16],
        tenant: [u8; 16],
        epoch: u64,
        object_id: [u8; 16],
        descriptor: &'b [u8],
    }
    impl<'b> D1cCreateRequest<'b> {
        pub const fn store(&self) -> [u8; 16] {
            self.store
        }
        pub const fn tenant(&self) -> [u8; 16] {
            self.tenant
        }
        pub const fn epoch(&self) -> u64 {
            self.epoch
        }
        pub const fn object_id(&self) -> [u8; 16] {
            self.object_id
        }
        pub const fn descriptor(&self) -> &'b [u8] {
            self.descriptor
        }
        pub fn digest(&self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<[u8; 32]> {
            crate::structural_digest(
                crate::DigestPurpose::Request,
                host_u64(self.original.len())?,
                &[self.original],
                g,
                c,
            )
        }
    }
    fn bytes16(b: &[u8], g: &mut RequestGrant<'_>) -> Result<[u8; 16]> {
        verify_cv1_bytes(b, g)?.try_into().map_err(|_| invalid())
    }
    pub fn decode_d1c_create_request<'b>(
        bytes: &'b [u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<D1cCreateRequest<'b>> {
        let mut outer = Cv1Sequence::new(bytes, g, c)?;
        if verify_cv1_text(required(&mut outer, g, c)?, g)? != "D1C.1" {
            return Err(invalid());
        }
        let store = bytes16(required(&mut outer, g, c)?, g)?;
        let tenant = bytes16(required(&mut outer, g, c)?, g)?;
        let epoch = decode_cv1_u64(required(&mut outer, g, c)?, g, c)?;
        let mut batch = Cv1Sequence::new(required(&mut outer, g, c)?, g, c)?;
        outer.finish()?;
        let mut mutation = Cv1Sequence::new(required(&mut batch, g, c)?, g, c)?;
        batch.finish()?;
        let target = bytes16(required(&mut mutation, g, c)?, g)?;
        let kind = decode_cv1_u64(required(&mut mutation, g, c)?, g, c)?;
        let object_id = bytes16(verify_cv1_bytes(required(&mut mutation, g, c)?, g)?, g)?;
        let present = required(&mut mutation, g, c)?;
        let position = required(&mut mutation, g, c)?;
        let value_kind = decode_cv1_u64(required(&mut mutation, g, c)?, g, c)?;
        let descriptor = verify_cv1_bytes(required(&mut mutation, g, c)?, g)?;
        mutation.finish()?;
        if store == [0; 16]
            || tenant != store
            || target != 1u128.to_be_bytes()
            || u128::from_be_bytes(object_id) < 2
            || kind != 1
            || present != [1, 0]
            || position != [0, 0]
            || value_kind != 1
            || verify_d1c_descriptor(descriptor, g, c)? != epoch.checked_add(1).ok_or_else(bound)?
        {
            return Err(invalid());
        }
        check(c)?;
        Ok(D1cCreateRequest {
            original: bytes,
            store,
            tenant,
            epoch,
            object_id,
            descriptor,
        })
    }

    /// Exact selected one-create logical request preimage. Descriptor is the
    /// catalog's independently checked shape bytes. No request digest authority.
    pub fn encode_d1c_create_request<'a>(
        store: [u8; 16],
        tenant: [u8; 16],
        epoch: u64,
        object_id: [u8; 16],
        descriptor: &[u8],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        if store == [0; 16] || tenant != store || u128::from_be_bytes(object_id) < 2 {
            return Err(invalid());
        }
        if verify_d1c_descriptor(descriptor, g, c)? != epoch.checked_add(1).ok_or_else(bound)? {
            return Err(invalid());
        }
        // Mutation's key is an entire CV1 Bytes[16] inside another Bytes.
        let mutation_len = add(
            add(add(18, ilen(1)?)?, frame_len(18)?)?,
            add(add(4, ilen(1)?)?, frame_len(descriptor.len())?)?,
        )?;
        let mutations_len = frame_len(mutation_len)?;
        let total = add(add(add(7, 36)?, ilen(epoch)?)?, frame_len(mutations_len)?)?;
        reserve(g, frame_len(total)?, |o, g| {
            write_header(8, total, o, g)?;
            raw(6, b"D1C.1", o, g, c)?;
            raw(7, &store, o, g, c)?;
            raw(7, &tenant, o, g, c)?;
            integer(epoch, o, g, c)?;
            write_header(8, mutations_len, o, g)?;
            write_header(8, mutation_len, o, g)?;
            raw(7, &1u128.to_be_bytes(), o, g, c)?;
            integer(1, o, g, c)?;
            write_header(7, 18, o, g)?;
            raw(7, &object_id, o, g, c)?;
            raw(1, &[], o, g, c)?;
            raw(0, &[], o, g, c)?;
            integer(1, o, g, c)?;
            raw(7, descriptor, o, g, c)
        })
    }
    /// Owner-neutral final row mutation. No writer, policy or version proof.
    #[derive(Clone, Copy)]
    pub enum D1cRowEffect<'b> {
        Put(&'b [u8]),
        Delete,
    }
    #[derive(Clone, Copy)]
    pub struct D1cRowMutation<'b> {
        pub object_id: [u8; 16],
        pub key: &'b [u8],
        pub old_position: Option<u64>,
        pub effect: D1cRowEffect<'b>,
    }
    /// Independent caller must bind exact committed descriptors and current
    /// catalog coverage; neither these labels nor byte equality is authority.
    pub struct D1cObjectDescriptor<'b> {
        pub object_id: [u8; 16],
        pub descriptor: &'b D1cDescriptorView<'b>,
    }
    fn shape_checked(m: D1cRowMutation<'_>) -> Result<()> {
        if u128::from_be_bytes(m.object_id) < 2
            || m.old_position == Some(0)
            || (matches!(m.effect, D1cRowEffect::Delete) && m.old_position.is_none())
        {
            return Err(invalid());
        }
        Ok(())
    }
    fn strictly_after(
        m: D1cRowMutation<'_>,
        prior: Option<D1cRowMutation<'_>>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        check(c)?;
        g.consume_work(16)?;
        if let Some(prior) = prior {
            match prior.object_id.cmp(&m.object_id) {
                core::cmp::Ordering::Less => {}
                core::cmp::Ordering::Greater => return Err(invalid()),
                core::cmp::Ordering::Equal => {
                    // Physical complete CV1 key bytes, not numeric/query order.
                    g.consume_work(host_u64(add(prior.key.len(), m.key.len())?)?)?;
                    let mut less = false;
                    for (a, b) in prior.key.chunks(64).zip(m.key.chunks(64)) {
                        check(c)?;
                        let common = a.len().min(b.len());
                        match a[..common].cmp(&b[..common]) {
                            core::cmp::Ordering::Less => {
                                less = true;
                                break;
                            }
                            core::cmp::Ordering::Greater => return Err(invalid()),
                            core::cmp::Ordering::Equal => {}
                        }
                    }
                    if !less && prior.key.len() >= m.key.len() {
                        return Err(invalid());
                    }
                }
            }
        }
        Ok(())
    }
    fn validate_mutation(
        m: D1cRowMutation<'_>,
        prior: Option<D1cRowMutation<'_>>,
        epoch: u64,
        descriptors: &[D1cObjectDescriptor<'_>],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<()> {
        shape_checked(m)?;
        g.check_input_bytes(host_u64(m.key.len())?)?;
        strictly_after(m, prior, g, c)?;
        let mut found = None;
        for d in descriptors {
            check(c)?;
            g.consume_work(16)?;
            if d.object_id == m.object_id {
                if found.is_some() || d.descriptor.epoch() > epoch {
                    return Err(invalid());
                }
                found = Some(d.descriptor);
            }
        }
        let descriptor = found.ok_or_else(invalid)?;
        match m.effect {
            D1cRowEffect::Put(value) => validate_d1c_record(descriptor, m.key, value, g, c),
            D1cRowEffect::Delete => validate_d1c_key(descriptor, m.key, g, c),
        }
    }
    fn row_value(m: D1cRowMutation<'_>) -> (u64, u64, &[u8]) {
        match m.effect {
            D1cRowEffect::Put(value) => (1, 1, value),
            D1cRowEffect::Delete => (2, 0, &[]),
        }
    }
    fn mutation_payload_len(m: D1cRowMutation<'_>) -> Result<usize> {
        let (kind, value_kind, value) = row_value(m);
        let old = match m.old_position {
            Some(p) => ilen(p)?,
            None => 2,
        };
        add(
            add(
                add(
                    add(add(add(18, ilen(kind)?)?, frame_len(m.key.len())?)?, 2)?,
                    old,
                )?,
                ilen(value_kind)?,
            )?,
            frame_len(value.len())?,
        )
    }
    /// Encode one nonempty row-only final batch in the caller's exact admitted
    /// physical order. Do not sort/coalesce, retry, or synthesize old versions.
    #[allow(clippy::too_many_arguments)]
    pub fn encode_d1c_write_request<'a>(
        store: [u8; 16],
        tenant: [u8; 16],
        epoch: u64,
        mutations: &[D1cRowMutation<'_>],
        descriptors: &[D1cObjectDescriptor<'_>],
        g: &mut RequestGrant<'a>,
        c: &AtomicBool,
    ) -> Result<Bytes<'a>> {
        check(c)?;
        if store == [0; 16] || tenant != store || mutations.is_empty() {
            return Err(invalid());
        }
        // One admitted aggregate input extent, not independent per-row quotas.
        let mut payload_extent = 0usize;
        for &m in mutations {
            check(c)?;
            g.consume_work(1)?;
            let (_, _, value) = row_value(m);
            payload_extent = add(payload_extent, add(m.key.len(), value.len())?)?;
            g.check_input_bytes(host_u64(payload_extent)?)?;
        }
        let mut batch_len = 0;
        let mut prior = None;
        for &m in mutations {
            validate_mutation(m, prior, epoch, descriptors, g, c)?;
            batch_len = add(batch_len, frame_len(mutation_payload_len(m)?)?)?;
            prior = Some(m);
        }
        let total = add(add(add(7, 36)?, ilen(epoch)?)?, frame_len(batch_len)?)?;
        reserve(g, frame_len(total)?, |o, g| {
            write_header(8, total, o, g)?;
            raw(6, b"D1C.1", o, g, c)?;
            raw(7, &store, o, g, c)?;
            raw(7, &tenant, o, g, c)?;
            integer(epoch, o, g, c)?;
            write_header(8, batch_len, o, g)?;
            for &m in mutations {
                check(c)?;
                let (kind, value_kind, value) = row_value(m);
                write_header(8, mutation_payload_len(m)?, o, g)?;
                raw(7, &m.object_id, o, g, c)?;
                integer(kind, o, g, c)?;
                raw(7, m.key, o, g, c)?;
                match m.old_position {
                    Some(p) => {
                        raw(2, &[], o, g, c)?;
                        integer(p, o, g, c)?;
                    }
                    None => {
                        raw(1, &[], o, g, c)?;
                        raw(0, &[], o, g, c)?;
                    }
                }
                integer(value_kind, o, g, c)?;
                raw(7, value, o, g, c)?;
            }
            check(c)
        })
    }
    /// Opaque checked original row-only preimage. Borrowed fields remain
    /// inert candidate bytes; no version fact, receipt or write authority.
    pub struct D1cWriteRequest<'b> {
        original: &'b [u8],
        store: [u8; 16],
        tenant: [u8; 16],
        epoch: u64,
        batch_payload: &'b [u8],
    }
    impl<'b> D1cWriteRequest<'b> {
        pub const fn store(&self) -> [u8; 16] {
            self.store
        }
        pub const fn tenant(&self) -> [u8; 16] {
            self.tenant
        }
        pub const fn epoch(&self) -> u64 {
            self.epoch
        }
        pub fn mutations(&self) -> D1cRowMutations<'b> {
            D1cRowMutations {
                cursor: Cv1Sequence {
                    rest: self.batch_payload,
                },
            }
        }
        pub fn digest(&self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<[u8; 32]> {
            crate::structural_digest(
                crate::DigestPurpose::Request,
                host_u64(self.original.len())?,
                &[self.original],
                g,
                c,
            )
        }
    }
    pub struct D1cRowMutations<'b> {
        cursor: Cv1Sequence<'b>,
    }
    fn parse_row_mutation<'b>(
        bytes: &'b [u8],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<D1cRowMutation<'b>> {
        let mut m = Cv1Sequence::new(bytes, g, c)?;
        let object_id = bytes16(required(&mut m, g, c)?, g)?;
        let kind = decode_cv1_u64(required(&mut m, g, c)?, g, c)?;
        let key = verify_cv1_bytes(required(&mut m, g, c)?, g)?;
        let present = required(&mut m, g, c)?;
        let position = required(&mut m, g, c)?;
        let old_position = match present {
            [1, 0] if position == [0, 0] => None,
            [2, 0] => Some(decode_cv1_u64(position, g, c)?),
            _ => return Err(invalid()),
        };
        let value_kind = decode_cv1_u64(required(&mut m, g, c)?, g, c)?;
        let value = verify_cv1_bytes(required(&mut m, g, c)?, g)?;
        m.finish()?;
        let effect = match (kind, value_kind) {
            (1, 1) => D1cRowEffect::Put(value),
            (2, 0) if value.is_empty() => D1cRowEffect::Delete,
            _ => return Err(invalid()),
        };
        let result = D1cRowMutation {
            object_id,
            key,
            old_position,
            effect,
        };
        shape_checked(result)?;
        check(c)?;
        Ok(result)
    }
    impl<'b> D1cRowMutations<'b> {
        pub fn next(
            &mut self,
            g: &mut RequestGrant<'_>,
            c: &AtomicBool,
        ) -> Result<Option<D1cRowMutation<'b>>> {
            let mut trial = Cv1Sequence {
                rest: self.cursor.rest,
            };
            let Some(frame) = trial.next(g, c)? else {
                return Ok(None);
            };
            let result = parse_row_mutation(frame, g, c)?;
            self.cursor = trial;
            Ok(Some(result))
        }
        pub fn finish(self) -> Result<()> {
            self.cursor.finish()
        }
    }
    /// Require exact row-only request structure, order and declared typed
    /// semantics with the caller's independently validated descriptor binding.
    /// Old position is a claimed observed coordinate, not proof of visibility.
    pub fn decode_d1c_write_request<'b>(
        bytes: &'b [u8],
        descriptors: &[D1cObjectDescriptor<'_>],
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<D1cWriteRequest<'b>> {
        let mut outer = Cv1Sequence::new(bytes, g, c)?;
        if verify_cv1_text(required(&mut outer, g, c)?, g)? != "D1C.1" {
            return Err(invalid());
        }
        let store = bytes16(required(&mut outer, g, c)?, g)?;
        let tenant = bytes16(required(&mut outer, g, c)?, g)?;
        let epoch = decode_cv1_u64(required(&mut outer, g, c)?, g, c)?;
        let batch_payload = verify_cv1_atom(required(&mut outer, g, c)?, Some(8), g, c)?;
        outer.finish()?;
        if store == [0; 16] || tenant != store || batch_payload.is_empty() {
            return Err(invalid());
        }
        let request = D1cWriteRequest {
            original: bytes,
            store,
            tenant,
            epoch,
            batch_payload,
        };
        let mut cursor = request.mutations();
        let mut prior = None;
        while let Some(m) = cursor.next(g, c)? {
            validate_mutation(m, prior, epoch, descriptors, g, c)?;
            prior = Some(m);
        }
        cursor.finish()?;
        check(c)?;
        Ok(request)
    }
}
#[cfg(feature = "d1c-id1")]
pub use d1c_structure::{
    decode_cv1_u64, decode_d1c_create_request, decode_d1c_descriptor, decode_d1c_key,
    decode_d1c_kv_value, decode_d1c_row, decode_d1c_write_request, encode_cv1_bool,
    encode_cv1_null, encode_cv1_sequence, encode_cv1_u64, encode_d1c_create_request,
    encode_d1c_descriptor, encode_d1c_key, encode_d1c_kv_value, encode_d1c_row,
    encode_d1c_write_request, validate_d1c_key, validate_d1c_record, verify_d1c_descriptor,
    Cv1Sequence, D1cCreateRequest, D1cDecodedField, D1cDecodedRow, D1cDecodedShape,
    D1cDescriptorShape, D1cDescriptorView, D1cField, D1cFields, D1cObjectDescriptor, D1cRowEffect,
    D1cRowMutation, D1cRowMutations, D1cTypedField, D1cWriteRequest,
};

#[cfg(all(test, feature = "d1c-id1"))]
mod d1c_request_tests {
    use super::*;
    use crate::{structural_digest, DigestPurpose};
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    pub const B: &[u8] = &[
        8, 104, 3, 2, 1, 1, 3, 2, 1, 1, 3, 2, 1, 1, 6, 5, 105, 116, 101, 109, 115, 8, 83, 7, 16, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 8, 63, 8, 28, 7, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 1, 6, 2, 105, 100, 3, 2, 1, 1, 1, 0, 8, 31, 7, 16, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 6, 5, 112, 114, 105, 99, 101, 3, 2, 1, 2, 2, 0,
    ];
    pub const C: &[u8] = &[
        8, 210, 1, 6, 5, 68, 49, 67, 46, 49, 7, 16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
        15, 16, 7, 16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 3, 1, 0, 8, 161, 1,
        8, 158, 1, 7, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 3, 2, 1, 1, 7, 18, 7, 16,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 3, 2, 1, 1, 7, 106, 8, 104, 3,
        2, 1, 1, 3, 2, 1, 1, 3, 2, 1, 1, 6, 5, 105, 116, 101, 109, 115, 8, 83, 7, 16, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 8, 63, 8, 28, 7, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 1, 6, 2, 105, 100, 3, 2, 1, 1, 1, 0, 8, 31, 7, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 2, 6, 5, 112, 114, 105, 99, 101, 3, 2, 1, 2, 2, 0,
    ];
    pub const D: &[u8] = &[
        213, 49, 101, 116, 26, 204, 112, 195, 35, 150, 37, 217, 100, 224, 98, 70, 0, 40, 128, 178,
        255, 254, 239, 197, 242, 220, 62, 105, 189, 151, 181, 197,
    ];
    #[test]
    fn golden_id1_b_c_d_and_refusals() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 20000)
            .with(Dimension::RetainedBytes, 20000)
            .with(Dimension::InputBytes, 20000)
            .with(Dimension::OutputBytes, 20000)
            .with(Dimension::WorkUnits, 30000);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let fields = [
            D1cField {
                id: 1u128.to_be_bytes(),
                name: "id",
                type_code: 1,
                nullable: false,
            },
            D1cField {
                id: 2u128.to_be_bytes(),
                name: "price",
                type_code: 2,
                nullable: true,
            },
        ];
        let shape = D1cDescriptorShape::Relation {
            primary: 1u128.to_be_bytes(),
            fields: &fields,
        };
        let b = encode_d1c_descriptor(1, "items", shape, &mut g, &c).unwrap();
        assert_eq!(b.as_slice(), B);
        assert_eq!(verify_d1c_descriptor(b.as_slice(), &mut g, &c).unwrap(), 1);
        let store = core::array::from_fn(|i| (i + 1) as u8);
        let request = encode_d1c_create_request(
            store,
            store,
            0,
            2u128.to_be_bytes(),
            b.as_slice(),
            &mut g,
            &c,
        )
        .unwrap();
        assert_eq!(request.as_slice(), C);
        assert_eq!(
            structural_digest(
                DigestPurpose::Request,
                C.len() as u64,
                &[request.as_slice()],
                &mut g,
                &c
            )
            .unwrap()
            .as_slice(),
            D
        );
        request.release_checked().unwrap();
        b.release_checked().unwrap();
        assert!(
            encode_d1c_create_request(store, store, 1, 2u128.to_be_bytes(), B, &mut g, &c).is_err()
        );
        assert!(
            encode_d1c_create_request(store, [5; 16], 0, 2u128.to_be_bytes(), B, &mut g, &c)
                .is_err()
        );
        assert!(
            encode_d1c_create_request(store, store, 0, 1u128.to_be_bytes(), B, &mut g, &c).is_err()
        );
        let mut tampered = B.to_vec();
        *tampered.last_mut().unwrap() = 1;
        assert!(encode_d1c_create_request(
            store,
            store,
            0,
            2u128.to_be_bytes(),
            &tampered,
            &mut g,
            &c
        )
        .is_err());
        assert!(encode_d1c_descriptor(
            1,
            "items",
            D1cDescriptorShape::Relation {
                primary: 2u128.to_be_bytes(),
                fields: &fields
            },
            &mut g,
            &c
        )
        .is_err());
        let gap = [
            fields[0],
            D1cField {
                id: 3u128.to_be_bytes(),
                ..fields[1]
            },
        ];
        let reordered = [fields[1], fields[0]];
        let zero = [
            D1cField {
                id: [0; 16],
                ..fields[0]
            },
            fields[1],
        ];
        for wrong in [&gap, &reordered, &zero] {
            assert!(encode_d1c_descriptor(
                1,
                "items",
                D1cDescriptorShape::Relation {
                    primary: 1u128.to_be_bytes(),
                    fields: wrong
                },
                &mut g,
                &c
            )
            .is_err());
        }
        // Locate second field ID by known independent Doc67 encoding.
        let mut wrong = B.to_vec();
        assert_eq!(wrong[92], 2);
        wrong[92] = 3;
        assert!(verify_d1c_descriptor(&wrong, &mut g, &c).is_err());
        let kv = encode_d1c_descriptor(
            u64::MAX,
            "é",
            D1cDescriptorShape::Kv {
                key_type: 5,
                value_type: 3,
            },
            &mut g,
            &c,
        )
        .unwrap();
        assert_eq!(
            verify_d1c_descriptor(kv.as_slice(), &mut g, &c).unwrap(),
            u64::MAX
        );
        kv.release_checked().unwrap();
        for x in [0, 1, 255, 256, u64::MAX] {
            let b = encode_cv1_u64(x, &mut g, &c).unwrap();
            assert_eq!(decode_cv1_u64(b.as_slice(), &mut g, &c).unwrap(), x);
            b.release_checked().unwrap();
        }
        for b in [[3, 2, 1, 0], [3, 2, 2, 1], [3, 2, 0, 1]] {
            assert!(decode_cv1_u64(&b, &mut g, &c).is_err())
        }
        let seq = encode_cv1_sequence(&[&[0, 0], &[2, 0]], &mut g, &c).unwrap();
        assert_eq!(seq.as_slice(), &[8, 4, 0, 0, 2, 0]);
        let mut view = Cv1Sequence::new(seq.as_slice(), &mut g, &c).unwrap();
        assert_eq!(view.next(&mut g, &c).unwrap(), Some(&[0, 0][..]));
        assert_eq!(view.next(&mut g, &c).unwrap(), Some(&[2, 0][..]));
        view.finish().unwrap();
        seq.release_checked().unwrap();
        c.store(true, Ordering::Release);
        assert!(encode_d1c_descriptor(1, "items", shape, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod d1c_projected_record_tests {
    use super::d1c_request_tests::{B, C, D};
    use super::*;
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 20000)
            .with(Dimension::RetainedBytes, 20000)
            .with(Dimension::InputBytes, 20000)
            .with(Dimension::OutputBytes, 20000)
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::NestingDepth, 4)
    }
    #[test]
    fn original_borrowed_projection_request_and_digest() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let view = decode_d1c_descriptor(B, &mut g, &c).unwrap();
        assert_eq!(view.epoch(), 1);
        assert_eq!(view.name(), "items");
        let D1cDecodedShape::Relation {
            primary,
            mut fields,
        } = view.shape()
        else {
            panic!("relation shape")
        };
        assert_eq!(primary, 1u128.to_be_bytes());
        let f = fields.next(&mut g, &c).unwrap().unwrap();
        assert_eq!(
            (f.id, f.name, f.type_code, f.nullable),
            (1u128.to_be_bytes(), "id", 1, false)
        );
        c.store(true, Ordering::Release);
        assert!(fields.next(&mut g, &c).is_err());
        c.store(false, Ordering::Release);
        let f = fields.next(&mut g, &c).unwrap().unwrap();
        assert_eq!(
            (f.id, f.name, f.type_code, f.nullable),
            (2u128.to_be_bytes(), "price", 2, true)
        );
        fields.finish().unwrap();
        let request = decode_d1c_create_request(C, &mut g, &c).unwrap();
        let store = core::array::from_fn(|i| (i + 1) as u8);
        assert_eq!(request.store(), store);
        assert_eq!(request.tenant(), store);
        assert_eq!(request.epoch(), 0);
        assert_eq!(request.object_id(), 2u128.to_be_bytes());
        assert_eq!(request.descriptor(), B);
        assert_eq!(request.digest(&mut g, &c).unwrap().as_slice(), D);
        let rebuild = encode_d1c_create_request(
            store,
            store,
            request.epoch(),
            request.object_id(),
            request.descriptor(),
            &mut g,
            &c,
        )
        .unwrap();
        assert_eq!(rebuild.as_slice(), C);
        rebuild.release_checked().unwrap();
        for n in 0..C.len() {
            assert!(decode_d1c_create_request(&C[..n], &mut g, &c).is_err());
        }
        let mut extra = C.to_vec();
        extra.push(0);
        assert!(decode_d1c_create_request(&extra, &mut g, &c).is_err());
        let mut foreign = C.to_vec();
        foreign[31] ^= 1;
        assert!(decode_d1c_create_request(&foreign, &mut g, &c).is_err());
        let mut wrong = C.to_vec();
        *wrong.last_mut().unwrap() = 1;
        assert!(decode_d1c_create_request(&wrong, &mut g, &c).is_err());
        let mut valid_changed = C.to_vec();
        let at = valid_changed
            .windows(5)
            .position(|b| b == b"price")
            .unwrap();
        valid_changed[at] = b'P';
        let changed = decode_d1c_create_request(&valid_changed, &mut g, &c).unwrap();
        assert_ne!(changed.digest(&mut g, &c).unwrap().as_slice(), D);
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_relation_row_and_kv_scalar_domains() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let view = decode_d1c_descriptor(B, &mut g, &c).unwrap();
        // Signed arbitrary Integer above machine floating precision.
        let key = [3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1];
        let price = [4, 8, 3, 2, 1, 123, 3, 2, 2, 1];
        let row = encode_cv1_sequence(&[&key, &price], &mut g, &c).unwrap();
        validate_d1c_key(&view, &key, &mut g, &c).unwrap();
        validate_d1c_record(&view, &key, row.as_slice(), &mut g, &c).unwrap();
        // The enclosing row + exact decimal children need three actual levels;
        // a smaller grant must refuse, not replace a nullable or omit a field.
        let short = budget().with(Dimension::NestingDepth, 2);
        let other_ledger = ResourceLedger::new(short);
        let mut limited = other_ledger.admit(Estimate::known(short)).unwrap();
        assert!(validate_d1c_record(&view, &key, row.as_slice(), &mut limited, &c).is_err());
        limited.release_checked().unwrap();
        assert_eq!(other_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let mut other = key;
        other[9] = 2;
        assert!(validate_d1c_record(&view, &other, row.as_slice(), &mut g, &c).is_err());
        assert!(validate_d1c_key(&view, &[3, 3, 1, 0, 1], &mut g, &c).is_err());
        assert!(validate_d1c_key(&view, &[7, 1, 1], &mut g, &c).is_err());
        row.release_checked().unwrap();
        let null = encode_cv1_sequence(&[&key, &[0, 0]], &mut g, &c).unwrap();
        validate_d1c_record(&view, &key, null.as_slice(), &mut g, &c).unwrap();
        null.release_checked().unwrap();
        let missing = encode_cv1_sequence(&[&key], &mut g, &c).unwrap();
        assert!(validate_d1c_record(&view, &key, missing.as_slice(), &mut g, &c).is_err());
        missing.release_checked().unwrap();
        let surplus = encode_cv1_sequence(&[&key, &price, &[0, 0]], &mut g, &c).unwrap();
        assert!(validate_d1c_record(&view, &key, surplus.as_slice(), &mut g, &c).is_err());
        surplus.release_checked().unwrap();
        let wrong = encode_cv1_sequence(&[&key, &[3, 1, 0]], &mut g, &c).unwrap();
        assert!(validate_d1c_record(&view, &key, wrong.as_slice(), &mut g, &c).is_err());
        wrong.release_checked().unwrap();
        // Exact KV text key and rational value, reject normalization and null.
        let kv = encode_d1c_descriptor(
            1,
            "kv",
            D1cDescriptorShape::Kv {
                key_type: 4,
                value_type: 3,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let kv_view = decode_d1c_descriptor(kv.as_slice(), &mut g, &c).unwrap();
        let rational = [5, 8, 3, 2, 1, 1, 3, 2, 1, 2];
        validate_d1c_record(&kv_view, &[6, 2, 0xc3, 0xa9], &rational, &mut g, &c).unwrap();
        assert!(validate_d1c_record(&kv_view, &[6, 2, 0xc0, 0xaf], &rational, &mut g, &c).is_err());
        let nonreduced = [5, 8, 3, 2, 1, 2, 3, 2, 1, 4];
        assert!(validate_d1c_record(&kv_view, &[6, 0], &nonreduced, &mut g, &c).is_err());
        assert!(validate_d1c_record(&kv_view, &[6, 0], &[0, 0], &mut g, &c).is_err());
        kv.release_checked().unwrap();
        c.store(true, Ordering::Release);
        assert!(validate_d1c_key(&view, &key, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod d1c_row_request_tests {
    use super::d1c_request_tests::{B, C};
    use super::*;
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const V5: &[u8] = &[3, 8, 1, 32, 0, 0, 0, 0, 0, 1];
    const V6: &[u8] = &[
        8, 20, 3, 8, 1, 32, 0, 0, 0, 0, 0, 1, 4, 8, 3, 2, 1, 123, 3, 2, 2, 1,
    ];
    const V8: &[u8] = &[
        8, 117, 6, 5, 68, 49, 67, 46, 49, 7, 16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
        16, 7, 16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 3, 2, 1, 1, 8, 68, 8, 66,
        7, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 17, 3, 2, 1, 1, 7, 10, 3, 8, 1, 32, 0,
        0, 0, 0, 0, 1, 1, 0, 0, 0, 3, 2, 1, 1, 7, 22, 8, 20, 3, 8, 1, 32, 0, 0, 0, 0, 0, 1, 4, 8,
        3, 2, 1, 123, 3, 2, 2, 1,
    ];
    const V9: &[u8] = &[
        146, 241, 179, 198, 182, 161, 31, 83, 39, 6, 242, 18, 125, 107, 89, 196, 3, 210, 243, 9,
        60, 194, 63, 94, 90, 139, 110, 229, 80, 24, 207, 175,
    ];
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, 200000)
            .with(Dimension::OutputBytes, 200000)
            .with(Dimension::MemoryBytes, 200000)
            .with(Dimension::RetainedBytes, 200000)
            .with(Dimension::WorkUnits, 1_000_000)
            .with(Dimension::NestingDepth, 4)
    }
    #[test]
    fn doc74_v8_v9_exact_typed_row_request() {
        // Doc74 V3 mode2 fixture IDs are not imported. ID1-B equivalent
        // mode3 descriptor has identical type shape under separate assigned IDs.
        let q = budget();
        let led = ResourceLedger::new(q);
        let mut g = led.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let store = core::array::from_fn(|i| (i + 1) as u8);
        let id = 17u128.to_be_bytes();
        let view = decode_d1c_descriptor(B, &mut g, &c).unwrap();
        let binding = [D1cObjectDescriptor {
            object_id: id,
            descriptor: &view,
        }];
        let m = D1cRowMutation {
            object_id: id,
            key: V5,
            old_position: None,
            effect: D1cRowEffect::Put(V6),
        };
        let bytes = encode_d1c_write_request(store, store, 1, &[m], &binding, &mut g, &c).unwrap();
        assert_eq!(bytes.as_slice(), V8);
        let req = decode_d1c_write_request(V8, &binding, &mut g, &c).unwrap();
        assert_eq!(req.store(), store);
        assert_eq!(req.tenant(), store);
        assert_eq!(req.epoch(), 1);
        assert_eq!(req.digest(&mut g, &c).unwrap().as_slice(), V9);
        let mut rows = req.mutations();
        let actual = rows.next(&mut g, &c).unwrap().unwrap();
        assert_eq!(actual.object_id, id);
        assert_eq!(actual.key, V5);
        assert_eq!(actual.old_position, None);
        assert!(matches!(actual.effect,D1cRowEffect::Put(v) if v==V6));
        rows.finish().unwrap();
        bytes.release_checked().unwrap();
        for n in 0..V8.len() {
            assert!(decode_d1c_write_request(&V8[..n], &binding, &mut g, &c).is_err());
        }
        let mut corrupt = V8.to_vec();
        corrupt.push(0);
        assert!(decode_d1c_write_request(&corrupt, &binding, &mut g, &c).is_err());
        let mut foreign = V8.to_vec();
        foreign[30] ^= 1;
        assert!(decode_d1c_write_request(&foreign, &binding, &mut g, &c).is_err());
        assert!(decode_d1c_write_request(C, &binding, &mut g, &c).is_err());
        assert!(decode_d1c_create_request(V8, &mut g, &c).is_err());
        assert!(decode_d1c_write_request(V8, &[], &mut g, &c).is_err());
        assert!(encode_d1c_write_request(store, store, 0, &[m], &binding, &mut g, &c).is_err());
        let duplicate = [
            D1cObjectDescriptor {
                object_id: id,
                descriptor: &view,
            },
            D1cObjectDescriptor {
                object_id: id,
                descriptor: &view,
            },
        ];
        assert!(decode_d1c_write_request(V8, &duplicate, &mut g, &c).is_err());
        g.release_checked().unwrap();
        assert_eq!(led.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_physical_order_old_position_and_independent_decoder_refusals() {
        let q = budget();
        let led = ResourceLedger::new(q);
        let mut g = led.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let store = [1; 16];
        let id = 2u128.to_be_bytes();
        let next_id = 3u128.to_be_bytes();
        let view = decode_d1c_descriptor(B, &mut g, &c).unwrap();
        let binding = [
            D1cObjectDescriptor {
                object_id: id,
                descriptor: &view,
            },
            D1cObjectDescriptor {
                object_id: next_id,
                descriptor: &view,
            },
        ];
        // Lexicographic complete CV1 bytes order differs from numeric order:
        // zero then positive 1 then negative 1.
        let zero = [3, 1, 0];
        let pos = [3, 2, 1, 1];
        let neg = [3, 2, 2, 1];
        let del = D1cRowMutation {
            object_id: id,
            key: &zero,
            old_position: Some(u64::MAX),
            effect: D1cRowEffect::Delete,
        };
        let del_pos = D1cRowMutation {
            key: &pos,
            old_position: Some(1),
            ..del
        };
        let del_neg = D1cRowMutation {
            key: &neg,
            old_position: Some(2),
            ..del
        };
        let other = D1cRowMutation {
            object_id: next_id,
            ..del
        };
        let correct = [del, del_pos, del_neg, other];
        let bytes =
            encode_d1c_write_request(store, store, 1, &correct, &binding, &mut g, &c).unwrap();
        let observed = decode_d1c_write_request(bytes.as_slice(), &binding, &mut g, &c).unwrap();
        let mut rows = observed.mutations();
        for original in correct {
            let actual = rows.next(&mut g, &c).unwrap().unwrap();
            assert_eq!(actual.object_id, original.object_id);
            assert_eq!(actual.key, original.key);
            assert_eq!(actual.old_position, original.old_position);
            assert!(matches!(actual.effect, D1cRowEffect::Delete));
        }
        rows.finish().unwrap();
        for wrong in [
            &[][..],
            &[del, del][..],
            &[del_neg, del_pos][..],
            &[other, del][..],
            &[D1cRowMutation {
                old_position: None,
                ..del
            }][..],
            &[D1cRowMutation {
                old_position: Some(0),
                ..del
            }][..],
            &[D1cRowMutation {
                object_id: 1u128.to_be_bytes(),
                ..del
            }][..],
            &[D1cRowMutation {
                key: &[7, 1, 0],
                ..del
            }][..],
        ] {
            assert!(
                encode_d1c_write_request(store, store, 1, wrong, &binding, &mut g, &c).is_err()
            );
        }
        // Build an independently malformed batch using duplicate and swapped
        // already exact mutation frames, with lengths re-encoded correctly.
        let mut outer = Cv1Sequence::new(bytes.as_slice(), &mut g, &c).unwrap();
        let p = outer.next(&mut g, &c).unwrap().unwrap();
        let sid = outer.next(&mut g, &c).unwrap().unwrap();
        let tenant = outer.next(&mut g, &c).unwrap().unwrap();
        let epoch = outer.next(&mut g, &c).unwrap().unwrap();
        let batch = outer.next(&mut g, &c).unwrap().unwrap();
        let mut frames = Cv1Sequence::new(batch, &mut g, &c).unwrap();
        let first = frames.next(&mut g, &c).unwrap().unwrap();
        let second = frames.next(&mut g, &c).unwrap().unwrap();
        for wrong in [&[first, first][..], &[second, first][..]] {
            let b = encode_cv1_sequence(wrong, &mut g, &c).unwrap();
            let request =
                encode_cv1_sequence(&[p, sid, tenant, epoch, b.as_slice()], &mut g, &c).unwrap();
            assert!(decode_d1c_write_request(request.as_slice(), &binding, &mut g, &c).is_err());
            request.release_checked().unwrap();
            b.release_checked().unwrap();
        }
        // Required old-coordinate-present false/null is not valid for Delete.
        let mut mutation = Cv1Sequence::new(first, &mut g, &c).unwrap();
        let obj = mutation.next(&mut g, &c).unwrap().unwrap();
        let kind = mutation.next(&mut g, &c).unwrap().unwrap();
        let key = mutation.next(&mut g, &c).unwrap().unwrap();
        let _ = mutation.next(&mut g, &c).unwrap().unwrap();
        let _ = mutation.next(&mut g, &c).unwrap().unwrap();
        let value_kind = mutation.next(&mut g, &c).unwrap().unwrap();
        let value = mutation.next(&mut g, &c).unwrap().unwrap();
        let wrong = encode_cv1_sequence(
            &[obj, kind, key, &[1, 0], &[0, 0], value_kind, value],
            &mut g,
            &c,
        )
        .unwrap();
        let b = encode_cv1_sequence(&[wrong.as_slice()], &mut g, &c).unwrap();
        let req = encode_cv1_sequence(&[p, sid, tenant, epoch, b.as_slice()], &mut g, &c).unwrap();
        assert!(decode_d1c_write_request(req.as_slice(), &binding, &mut g, &c).is_err());
        req.release_checked().unwrap();
        b.release_checked().unwrap();
        wrong.release_checked().unwrap();
        // Iterator cancellation must not skip its original first mutation.
        let mut it = observed.mutations();
        c.store(true, Ordering::Release);
        assert!(it.next(&mut g, &c).is_err());
        c.store(false, Ordering::Release);
        assert_eq!(it.next(&mut g, &c).unwrap().unwrap().key, &zero);
        bytes.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(led.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn long_keys_and_exhaustion_are_not_semantic_caps() {
        let q = budget();
        let led = ResourceLedger::new(q);
        let mut g = led.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let d = encode_d1c_descriptor(
            1,
            "kv",
            D1cDescriptorShape::Kv {
                key_type: 5,
                value_type: 1,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let view = decode_d1c_descriptor(d.as_slice(), &mut g, &c).unwrap();
        let id = 2u128.to_be_bytes();
        let store = [1; 16];
        let binding = [D1cObjectDescriptor {
            object_id: id,
            descriptor: &view,
        }];
        let left = [0x61; 300];
        let mut right = left;
        right[200] = 0x62;
        let left = encode_cv1_atom(7, &left, &mut g, &c).unwrap();
        let right = encode_cv1_atom(7, &right, &mut g, &c).unwrap();
        let one = D1cRowMutation {
            object_id: id,
            key: left.as_slice(),
            old_position: Some(128),
            effect: D1cRowEffect::Put(&[3, 1, 0]),
        };
        let two = D1cRowMutation {
            key: right.as_slice(),
            effect: D1cRowEffect::Delete,
            ..one
        };
        let bytes =
            encode_d1c_write_request(store, store, 1, &[one, two], &binding, &mut g, &c).unwrap();
        assert!(decode_d1c_write_request(bytes.as_slice(), &binding, &mut g, &c).is_ok());
        assert!(
            encode_d1c_write_request(store, store, 1, &[two, one], &binding, &mut g, &c).is_err()
        );
        assert!(encode_d1c_write_request(
            store,
            store,
            1,
            &[D1cRowMutation {
                effect: D1cRowEffect::Put(&[0, 0]),
                ..one
            }],
            &binding,
            &mut g,
            &c
        )
        .is_err());
        let short = q.with(Dimension::WorkUnits, 2);
        let limited = ResourceLedger::new(short);
        let mut scarce = limited.admit(Estimate::known(short)).unwrap();
        assert!(
            encode_d1c_write_request(store, store, 1, &[one, two], &binding, &mut scarce, &c)
                .is_err()
        );
        scarce.release_checked().unwrap();
        assert_eq!(limited.snapshot().unwrap().held(), Quantities::ZERO);
        let short = q.with(Dimension::InputBytes, 400);
        let limited = ResourceLedger::new(short);
        let mut scarce = limited.admit(Estimate::known(short)).unwrap();
        assert!(
            encode_d1c_write_request(store, store, 1, &[one, two], &binding, &mut scarce, &c)
                .is_err()
        );
        scarce.release_checked().unwrap();
        assert_eq!(limited.snapshot().unwrap().held(), Quantities::ZERO);
        let short = q.with(Dimension::OutputBytes, 1);
        let limited = ResourceLedger::new(short);
        let mut scarce = limited.admit(Estimate::known(short)).unwrap();
        assert!(
            encode_d1c_write_request(store, store, 1, &[one, two], &binding, &mut scarce, &c)
                .is_err()
        );
        scarce.release_checked().unwrap();
        assert_eq!(limited.snapshot().unwrap().held(), Quantities::ZERO);
        bytes.release_checked().unwrap();
        left.release_checked().unwrap();
        right.release_checked().unwrap();
        d.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(led.snapshot().unwrap().held(), Quantities::ZERO);
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod d1c_typed_bridge_tests {
    use super::d1c_request_tests::B;
    use super::*;
    use core::sync::atomic::{AtomicBool, Ordering};
    use samueldb_numeric::{integer_cmp, BigDecimal, BigInt, BigRational, Sign};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{CheckedBytes, CheckedText, Value};
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::InputBytes, 100000)
            .with(Dimension::OutputBytes, 100000)
            .with(Dimension::WorkUnits, 1_000_000)
            .with(Dimension::NestingDepth, 4)
    }
    #[test]
    fn exact_doc74_b_typed_row_key_and_checked_adoption() {
        let q = budget().with(Dimension::NestingDepth, 8);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let view = decode_d1c_descriptor(B, &mut g, &c).unwrap();
        let key = Value::Integer(BigInt::from_u64(9_007_199_254_740_993, &mut g).unwrap());
        let decimal = Value::Decimal(
            BigDecimal::from_canonical_parts(
                BigInt::from_u64(123, &mut g).unwrap(),
                BigInt::from_i64(-1, &mut g).unwrap(),
                &mut g,
            )
            .unwrap(),
        );
        let fields = [
            D1cTypedField {
                id: 1u128.to_be_bytes(),
                value: &key,
            },
            D1cTypedField {
                id: 2u128.to_be_bytes(),
                value: &decimal,
            },
        ];
        // Doc74 V5/V6 exact wire values, mode3 equivalent typed ID1-B layout.
        let expected_key = [3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1];
        let expected_row = [
            8, 20, 3, 8, 1, 0x20, 0, 0, 0, 0, 0, 1, 4, 8, 3, 2, 1, 123, 3, 2, 2, 1,
        ];
        let keyed = encode_d1c_key(&view, &key, &mut g, &c).unwrap();
        assert_eq!(keyed.as_slice(), &expected_key);
        let row = encode_d1c_row(&view, &key, &fields, &mut g, &c).unwrap();
        assert_eq!(row.as_slice(), &expected_row);
        // Only the temporary key output fits this same-ledger child grant.
        // Refusal after that private encoding must settle the unused key owner.
        let short = Quantities::ZERO
            .with(Dimension::MemoryBytes, 256)
            .with(Dimension::RetainedBytes, 256)
            .with(Dimension::InputBytes, 1024)
            .with(Dimension::OutputBytes, 10)
            .with(Dimension::NestingDepth, 4)
            .with(Dimension::WorkUnits, 3000);
        let mut small = g.split(short).unwrap();
        assert!(encode_d1c_row(&view, &key, &fields, &mut small, &c).is_err());
        small.release_checked().unwrap();
        // Decoding from raw wire under a separate insufficient nesting grant
        // must not leave the first decoded field or outer vector retained.
        let short = q.with(Dimension::NestingDepth, 2);
        let limited = ResourceLedger::new(short);
        let mut scarce = limited.admit(Estimate::known(short)).unwrap();
        assert!(decode_d1c_row(&view, keyed.as_slice(), row.as_slice(), &mut scarce, &c).is_err());
        scarce.release_checked().unwrap();
        assert_eq!(limited.snapshot().unwrap().held(), Quantities::ZERO);
        let decoded_key = decode_d1c_key(&view, keyed.as_slice(), &mut g, &c).unwrap();
        let decoded = decode_d1c_row(&view, keyed.as_slice(), row.as_slice(), &mut g, &c).unwrap();
        let Value::Integer(original) = &key else {
            panic!("integer")
        };
        let Value::Integer(observed) = &decoded_key else {
            panic!("integer")
        };
        assert!(integer_cmp(original, observed, &mut g).unwrap().is_eq());
        assert_eq!(decoded.fields()[0].id(), 1u128.to_be_bytes());
        assert_eq!(decoded.fields()[1].id(), 2u128.to_be_bytes());
        let observed_fields = [
            D1cTypedField {
                id: decoded.fields()[0].id(),
                value: decoded.fields()[0].value(),
            },
            D1cTypedField {
                id: decoded.fields()[1].id(),
                value: decoded.fields()[1].value(),
            },
        ];
        let again = encode_d1c_row(&view, &decoded_key, &observed_fields, &mut g, &c).unwrap();
        assert_eq!(again.as_slice(), row.as_slice());
        again.release_checked().unwrap();
        let wrong = Value::Integer(BigInt::from_u64(9_007_199_254_740_992, &mut g).unwrap());
        assert!(encode_d1c_row(&view, &wrong, &fields, &mut g, &c).is_err());
        let wrong_frame = encode_d1c_key(&view, &wrong, &mut g, &c).unwrap();
        assert!(decode_d1c_row(&view, wrong_frame.as_slice(), row.as_slice(), &mut g, &c).is_err());
        wrong_frame.release_checked().unwrap();
        wrong.release_checked().unwrap();
        assert!(encode_d1c_row(&view, &key, &fields[..1], &mut g, &c).is_err());
        let swapped = [
            D1cTypedField {
                id: 2u128.to_be_bytes(),
                value: &decimal,
            },
            D1cTypedField {
                id: 1u128.to_be_bytes(),
                value: &key,
            },
        ];
        assert!(encode_d1c_row(&view, &key, &swapped, &mut g, &c).is_err());
        let wrong_type = [
            D1cTypedField {
                id: 1u128.to_be_bytes(),
                value: &key,
            },
            D1cTypedField {
                id: 2u128.to_be_bytes(),
                value: &key,
            },
        ];
        assert!(encode_d1c_row(&view, &key, &wrong_type, &mut g, &c).is_err());
        let null = Value::Null;
        let nullable = [
            D1cTypedField {
                id: 1u128.to_be_bytes(),
                value: &key,
            },
            D1cTypedField {
                id: 2u128.to_be_bytes(),
                value: &null,
            },
        ];
        let null_row = encode_d1c_row(&view, &key, &nullable, &mut g, &c).unwrap();
        let null_decoded =
            decode_d1c_row(&view, keyed.as_slice(), null_row.as_slice(), &mut g, &c).unwrap();
        assert!(matches!(null_decoded.fields()[1].value(), Value::Null));
        null_decoded.release_checked().unwrap();
        null_row.release_checked().unwrap();
        // Explicitly drain retained typed original values using the released owned row.
        let mut owned = decoded.into_fields();
        while let Some(f) = owned.swap_remove_owned(0) {
            let (_, v) = f.into_parts();
            v.release_checked().unwrap()
        }
        owned.release_checked().unwrap();
        for n in 0..row.as_slice().len() {
            assert!(
                decode_d1c_row(&view, keyed.as_slice(), &row.as_slice()[..n], &mut g, &c).is_err()
            )
        }
        c.store(true, Ordering::Release);
        assert!(encode_d1c_row(&view, &key, &fields, &mut g, &c).is_err());
        c.store(false, Ordering::Release);
        decoded_key.release_checked().unwrap();
        row.release_checked().unwrap();
        keyed.release_checked().unwrap();
        decimal.release_checked().unwrap();
        key.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn primary_last_multirow_and_late_nested_custody() {
        let q = budget();
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let id = 2u128.to_be_bytes();
        let fields = [
            D1cField {
                id: 1u128.to_be_bytes(),
                name: "amount",
                type_code: 2,
                nullable: false,
            },
            D1cField {
                id: 2u128.to_be_bytes(),
                name: "id",
                type_code: 4,
                nullable: false,
            },
        ];
        let descriptor_bytes = encode_d1c_descriptor(
            1,
            "ordered",
            D1cDescriptorShape::Relation {
                primary: fields[1].id,
                fields: &fields,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let view = decode_d1c_descriptor(descriptor_bytes.as_slice(), &mut g, &c).unwrap();
        let keys: [&[u8]; 2] = [&[6, 1, b'a'], &[6, 2, b'a', b'a']];
        let rows: [&[u8]; 2] = [
            &[8, 13, 4, 8, 3, 2, 1, 123, 3, 2, 2, 1, 6, 1, b'a'],
            &[8, 14, 4, 8, 3, 2, 1, 123, 3, 2, 2, 1, 6, 2, b'a', b'a'],
        ];
        let binding = [D1cObjectDescriptor {
            object_id: id,
            descriptor: &view,
        }];
        let batch = [
            D1cRowMutation {
                object_id: id,
                key: keys[0],
                old_position: None,
                effect: D1cRowEffect::Put(rows[0]),
            },
            D1cRowMutation {
                object_id: id,
                key: keys[1],
                old_position: Some(9),
                effect: D1cRowEffect::Put(rows[1]),
            },
        ];
        let store = [1; 16];
        let request =
            encode_d1c_write_request(store, store, 1, &batch, &binding, &mut g, &c).unwrap();
        let checked = decode_d1c_write_request(request.as_slice(), &binding, &mut g, &c).unwrap();
        let mut iter = checked.mutations();
        // Retain two independently owned nested records at once; round-trip
        // each using the exact descriptor creation order, not primary-first.
        let dec0 = decode_d1c_row(&view, keys[0], rows[0], &mut g, &c).unwrap();
        let dec1 = decode_d1c_row(&view, keys[1], rows[1], &mut g, &c).unwrap();
        for (index, dec) in [dec0, dec1].into_iter().enumerate() {
            let mutation = iter.next(&mut g, &c).unwrap().unwrap();
            assert_eq!(mutation.key, keys[index]);
            assert_eq!(mutation.old_position, batch[index].old_position);
            assert!(matches!(mutation.effect, D1cRowEffect::Put(v) if v == rows[index]));
            let projected = [
                D1cTypedField {
                    id: dec.fields()[0].id(),
                    value: dec.fields()[0].value(),
                },
                D1cTypedField {
                    id: dec.fields()[1].id(),
                    value: dec.fields()[1].value(),
                },
            ];
            let again =
                encode_d1c_row(&view, dec.fields()[1].value(), &projected, &mut g, &c).unwrap();
            assert_eq!(again.as_slice(), rows[index]);
            again.release_checked().unwrap();
            dec.release_checked().unwrap();
        }
        iter.finish().unwrap();
        let repeated = [
            batch[0],
            D1cRowMutation {
                old_position: Some(10),
                effect: D1cRowEffect::Delete,
                ..batch[0]
            },
        ];
        assert!(
            encode_d1c_write_request(store, store, 1, &repeated, &binding, &mut g, &c).is_err()
        );
        // Valid outer lengths but primary mismatch only after both nested
        // values have been retained, or invalid second numeric child.
        let malformed = [8, 13, 4, 8, 3, 2, 1, 123, 3, 2, 2, 0, 6, 1, b'a'];
        let wrong_primary = [8, 13, 4, 8, 3, 2, 1, 123, 3, 2, 2, 1, 6, 1, b'b'];
        for rejected in [&malformed[..], &wrong_primary[..]] {
            let fresh = ResourceLedger::new(q);
            let mut grant = fresh.admit(Estimate::known(q)).unwrap();
            assert!(decode_d1c_row(&view, keys[0], rejected, &mut grant, &c).is_err());
            assert_eq!(fresh.snapshot().unwrap().held(), grant.held());
            grant.release_checked().unwrap();
            assert_eq!(fresh.snapshot().unwrap().held(), Quantities::ZERO);
        }
        // Alter only a late row's raw primary octet while maintaining every
        // enclosing frame extent. The independent receive path must refuse.
        let mut corrupted = request.as_slice().to_vec();
        let last = corrupted.last_mut().unwrap();
        *last = b'b';
        let fresh = ResourceLedger::new(q);
        let mut grant = fresh.admit(Estimate::known(q)).unwrap();
        assert!(decode_d1c_write_request(&corrupted, &binding, &mut grant, &c).is_err());
        assert_eq!(fresh.snapshot().unwrap().held(), grant.held());
        grant.release_checked().unwrap();
        request.release_checked().unwrap();
        descriptor_bytes.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn historical_point_key_identity_and_semantic_order_oracles() {
        use core::cmp::Ordering;
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let foreign = ResourceLedger::new(q);
        let mut fg = foreign.admit(Estimate::known(q)).unwrap();
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        // Independently spelled complete CV1 packets: the physical bytes
        // differ in order from mathematical order for signed wide integers.
        let integer_keys: [&[u8]; 5] = [
            &[3, 10, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0],
            &[3, 2, 2, 1],
            &[3, 1, 0],
            &[3, 2, 1, 1],
            &[3, 10, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        ];
        let descriptor = encode_d1c_descriptor(
            1,
            "integers",
            D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 6,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let view = decode_d1c_descriptor(descriptor.as_slice(), &mut g, &c).unwrap();
        assert!(integer_keys[0] > integer_keys[1]); // not numeric order
        let mut prior: Option<Value<'_>> = None;
        for raw in integer_keys {
            let current = decode_d1c_key(&view, raw, &mut g, &c).unwrap();
            let encoded = encode_d1c_key(&view, &current, &mut g, &c).unwrap();
            assert_eq!(encoded.as_slice(), raw);
            encoded.release_checked().unwrap();
            let same = decode_d1c_key(&view, raw, &mut g, &c).unwrap();
            let (Value::Integer(a), Value::Integer(b)) = (&current, &same) else {
                panic!("exact Integer")
            };
            assert_eq!(integer_cmp(a, b, &mut g).unwrap(), Ordering::Equal);
            same.release_checked().unwrap();
            if let Some(previous) = prior.take() {
                let (Value::Integer(a), Value::Integer(b)) = (&previous, &current) else {
                    panic!("exact Integer")
                };
                assert_eq!(integer_cmp(a, b, &mut g).unwrap(), Ordering::Less);
                previous.release_checked().unwrap();
            }
            prior = Some(current);
        }
        prior.take().unwrap().release_checked().unwrap();
        for raw in [
            &[0, 0][..],
            &[3, 2, 1, 0][..],
            &[3, 3, 2, 0, 1][..],
            &[3, 0][..],
            &[3, 1, 0, 0][..],
            &[3, 0x81, 0, 0][..],
        ] {
            assert!(decode_d1c_key(&view, raw, &mut g, &c).is_err());
        }
        assert!(encode_d1c_key(&view, &Value::Null, &mut g, &c).is_err());
        descriptor.release_checked().unwrap();

        for (domain, tag) in [(4, 6u8), (5, 7u8)] {
            let descriptor = encode_d1c_descriptor(
                1,
                "octets",
                D1cDescriptorShape::Kv {
                    key_type: domain,
                    value_type: 2,
                },
                &mut g,
                &c,
            )
            .unwrap();
            let view = decode_d1c_descriptor(descriptor.as_slice(), &mut g, &c).unwrap();
            let short = [tag, 1, b'z'];
            let long = [tag, 2, b'a', b'a'];
            assert!(short.as_slice() < long.as_slice());
            let a = decode_d1c_key(&view, &long, &mut g, &c).unwrap();
            let b = decode_d1c_key(&view, &short, &mut g, &c).unwrap();
            match (&a, &b) {
                (Value::Text(x), Value::Text(y)) => assert!(x.as_bytes() < y.as_bytes()),
                (Value::Bytes(x), Value::Bytes(y)) => assert!(x.as_bytes() < y.as_bytes()),
                _ => panic!("key domain substitution"),
            }
            let ea = encode_d1c_key(&view, &a, &mut g, &c).unwrap();
            let eb = encode_d1c_key(&view, &b, &mut g, &c).unwrap();
            assert_eq!(ea.as_slice(), &long);
            assert_eq!(eb.as_slice(), &short);
            ea.release_checked().unwrap();
            eb.release_checked().unwrap();
            a.release_checked().unwrap();
            b.release_checked().unwrap();
            let changed = [if tag == 6 { 7 } else { 6 }, 1, b'a'];
            assert!(decode_d1c_key(&view, &changed, &mut g, &c).is_err());
            let retained = decode_d1c_key(&view, &long, &mut fg, &c).unwrap();
            assert_eq!(
                encode_d1c_key(&view, &retained, &mut g, &c)
                    .err()
                    .unwrap()
                    .code(),
                ErrorCode::Denied
            );
            retained.release_checked().unwrap();
            assert_eq!(foreign.snapshot().unwrap().held(), fg.held());
            descriptor.release_checked().unwrap();
        }
        fg.release_checked().unwrap();
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
        c.store(true, core::sync::atomic::Ordering::Release);
        assert_eq!(
            decode_d1c_descriptor(B, &mut g, &c).err().unwrap().code(),
            ErrorCode::Cancelled
        );
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn historical_record_aggregate_input_preflight_and_settlement() {
        let q = budget();
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let field = [D1cField {
            id: 1u128.to_be_bytes(),
            name: "id",
            type_code: 4,
            nullable: false,
        }];
        let descriptor = encode_d1c_descriptor(
            1,
            "history",
            D1cDescriptorShape::Relation {
                primary: field[0].id,
                fields: &field,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let view = decode_d1c_descriptor(descriptor.as_slice(), &mut g, &c).unwrap();
        // Independent exact Text key of 130 octets, sequence containing it.
        let mut key = vec![6, 0x82, 1];
        key.extend([b'a'; 130]);
        let mut row = vec![8, 0x85, 1];
        row.extend_from_slice(&key);
        let extent = u64::try_from(key.len() + row.len()).unwrap();
        for limit in [extent - 1, extent] {
            let bounded = q.with(Dimension::InputBytes, limit);
            let ledger = ResourceLedger::new(bounded);
            let mut grant = ledger.admit(Estimate::known(bounded)).unwrap();
            if limit < extent {
                let before = grant.held();
                assert_eq!(
                    validate_d1c_record(&view, &key, &row, &mut grant, &c)
                        .unwrap_err()
                        .code(),
                    ErrorCode::ResourceExhausted
                );
                assert_eq!(grant.held(), before);
                assert_eq!(
                    decode_d1c_row(&view, &key, &row, &mut grant, &c)
                        .err()
                        .unwrap()
                        .code(),
                    ErrorCode::ResourceExhausted
                );
                assert_eq!(grant.held(), before);
            } else {
                validate_d1c_record(&view, &key, &row, &mut grant, &c).unwrap();
                let result = decode_d1c_row(&view, &key, &row, &mut grant, &c).unwrap();
                let Value::Text(t) = result.fields()[0].value() else {
                    panic!("Text")
                };
                assert_eq!(t.as_bytes(), &[b'a'; 130]);
                result.release_checked().unwrap();
            }
            assert_eq!(ledger.snapshot().unwrap().held(), grant.held());
            grant.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        // Discover the exact bounded work required for one complete receive,
        // then refuse one unit less. No output survives this late failure.
        let measured = ResourceLedger::new(q);
        let mut measured_grant = measured.admit(Estimate::known(q)).unwrap();
        let decoded = decode_d1c_row(&view, &key, &row, &mut measured_grant, &c).unwrap();
        let consumed =
            q.get(Dimension::WorkUnits) - measured_grant.held().get(Dimension::WorkUnits);
        decoded.release_checked().unwrap();
        measured_grant.release_checked().unwrap();
        let bounded_work = q.with(Dimension::WorkUnits, consumed - 1);
        let work_ledger = ResourceLedger::new(bounded_work);
        let mut work_grant = work_ledger.admit(Estimate::known(bounded_work)).unwrap();
        assert!(decode_d1c_row(&view, &key, &row, &mut work_grant, &c).is_err());
        assert_eq!(work_ledger.snapshot().unwrap().held(), work_grant.held());
        work_grant.release_checked().unwrap();
        assert_eq!(work_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        let bounded = q.with(Dimension::InputBytes, extent - 1);
        let ledger = ResourceLedger::new(bounded);
        let mut grant = ledger.admit(Estimate::known(bounded)).unwrap();
        c.store(true, Ordering::Release);
        assert_eq!(
            decode_d1c_row(&view, &key, &row, &mut grant, &c)
                .err()
                .unwrap()
                .code(),
            ErrorCode::Cancelled
        );
        grant.release_checked().unwrap();
        descriptor.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn wide_numeric_text_bytes_bool_domains_and_refusal() {
        let q = budget();
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let c = AtomicBool::new(false);
        let kv = encode_d1c_descriptor(
            1,
            "ratios",
            D1cDescriptorShape::Kv {
                key_type: 4,
                value_type: 3,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let view = decode_d1c_descriptor(kv.as_slice(), &mut g, &c).unwrap();
        let text = Value::Text(CheckedText::from_utf8("é é".as_bytes(), &mut g).unwrap());
        let numerator = BigInt::from_i64(-1, &mut g).unwrap();
        let denominator = BigInt::from_u64(3, &mut g).unwrap();
        let rational = Value::Rational(BigRational::new(&numerator, &denominator, &mut g).unwrap());
        numerator.release_checked().unwrap();
        denominator.release_checked().unwrap();
        let key = encode_d1c_key(&view, &text, &mut g, &c).unwrap();
        assert_eq!(&key.as_slice()[2..], "é é".as_bytes());
        let value = encode_d1c_kv_value(&view, &rational, &mut g, &c).unwrap();
        assert_eq!(value.as_slice(), &[5, 8, 3, 2, 2, 1, 3, 2, 1, 3]);
        let decoded = decode_d1c_kv_value(&view, value.as_slice(), &mut g, &c).unwrap();
        let again = encode_d1c_kv_value(&view, &decoded, &mut g, &c).unwrap();
        assert_eq!(again.as_slice(), value.as_slice());
        again.release_checked().unwrap();
        decoded.release_checked().unwrap();
        assert!(encode_d1c_kv_value(&view, &Value::Null, &mut g, &c).is_err());
        assert!(decode_d1c_kv_value(&view, &[5, 8, 3, 2, 1, 2, 3, 2, 1, 4], &mut g, &c).is_err());
        let other = ResourceLedger::new(q);
        let mut foreign = other.admit(Estimate::known(q)).unwrap();
        let bad = Value::Text(CheckedText::from_utf8("x".as_bytes(), &mut foreign).unwrap());
        assert!(encode_d1c_key(&view, &bad, &mut g, &c).is_err());
        bad.release_checked().unwrap();
        foreign.release_checked().unwrap();
        assert_eq!(other.snapshot().unwrap().held(), Quantities::ZERO);
        key.release_checked().unwrap();
        value.release_checked().unwrap();
        text.release_checked().unwrap();
        rational.release_checked().unwrap();
        kv.release_checked().unwrap();

        let kv = encode_d1c_descriptor(
            1,
            "wide",
            D1cDescriptorShape::Kv {
                key_type: 5,
                value_type: 1,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let view = decode_d1c_descriptor(kv.as_slice(), &mut g, &c).unwrap();
        let blob = Value::Bytes(CheckedBytes::from_bytes(&[0, 255, 128, 0], &mut g).unwrap());
        let wide = Value::Integer(
            BigInt::from_limbs(
                Sign::Negative,
                &[0xdeadbeef, 0, 1, 0, 0xffffffff, 7],
                &mut g,
            )
            .unwrap(),
        );
        let key = encode_d1c_key(&view, &blob, &mut g, &c).unwrap();
        assert_eq!(key.as_slice(), &[7, 4, 0, 255, 128, 0]);
        let wide_frame = encode_d1c_kv_value(&view, &wide, &mut g, &c).unwrap();
        let returned = decode_d1c_kv_value(&view, wide_frame.as_slice(), &mut g, &c).unwrap();
        let Value::Integer(w) = &wide else { panic!() };
        let Value::Integer(r) = &returned else {
            panic!()
        };
        assert!(integer_cmp(w, r, &mut g).unwrap().is_eq());
        let again = encode_d1c_kv_value(&view, &returned, &mut g, &c).unwrap();
        assert_eq!(again.as_slice(), wide_frame.as_slice());
        again.release_checked().unwrap();
        returned.release_checked().unwrap();
        wide_frame.release_checked().unwrap();
        key.release_checked().unwrap();
        wide.release_checked().unwrap();
        blob.release_checked().unwrap();
        kv.release_checked().unwrap();

        let kv = encode_d1c_descriptor(
            1,
            "flags",
            D1cDescriptorShape::Kv {
                key_type: 1,
                value_type: 6,
            },
            &mut g,
            &c,
        )
        .unwrap();
        let view = decode_d1c_descriptor(kv.as_slice(), &mut g, &c).unwrap();
        let flag = encode_d1c_kv_value(&view, &Value::Boolean(true), &mut g, &c).unwrap();
        assert_eq!(flag.as_slice(), &[2, 0]);
        assert!(matches!(
            decode_d1c_kv_value(&view, flag.as_slice(), &mut g, &c).unwrap(),
            Value::Boolean(true)
        ));
        flag.release_checked().unwrap();
        kv.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
