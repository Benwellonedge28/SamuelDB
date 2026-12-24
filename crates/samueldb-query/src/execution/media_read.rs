//! Exact model-validated original byte-range fixture, no provider.
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::media::{validate_asset, validate_range, Asset, RangeInput, Revision};
use samueldb_resource::{ChargedBuffer, RequestGrant};
fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}
#[allow(clippy::too_many_arguments)]
pub fn read<'a>(
    asset: Asset<'_>,
    expected: Revision,
    range: RangeInput,
    original_revision: Revision,
    bytes: &[u8],
    allowed: bool,
    complete: bool,
    g: &mut RequestGrant<'a>,
    s: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    g.consume_work(1)?;
    if !allowed || !complete || original_revision != expected || s.load(Ordering::Acquire) {
        return Err(invalid());
    }
    let asset = validate_asset(asset, g, s)?;
    let r = asset.revision(expected.id, g, s)?;
    if r.source() != expected || u128::try_from(bytes.len()).map_err(|_| invalid())? != r.length() {
        return Err(invalid());
    }
    let range = validate_range(r, range, g, s)?;
    let input = range.source();
    let a = usize::try_from(input.start).map_err(|_| invalid())?;
    let b = usize::try_from(input.end).map_err(|_| invalid())?;
    g.check_input_bytes(u64::try_from(bytes.len()).map_err(|_| invalid())?)?;
    let mut out = g.try_retained_vector(u64::try_from(range.length()).map_err(|_| invalid())?)?;
    for &v in bytes.get(a..b).ok_or_else(invalid)? {
        if s.load(Ordering::Acquire) {
            return Err(invalid());
        }
        g.consume_work(1)?;
        out.try_push(v)?;
    }
    if s.load(Ordering::Acquire) {
        return Err(invalid());
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_model::media::Scope;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    #[test]
    fn original_exact_media_half_open_range() {
        let q = Quantities::ZERO
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::InputBytes, 100000);
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let s = AtomicBool::new(false);
        let scope = Scope {
            fixture: [1; 16],
            provenance: [2; 16],
            generation: 1,
        };
        let r = Revision {
            scope,
            asset: [3; 16],
            id: [4; 16],
            original_length: 5,
            original_digest: [5; 32],
            coordinate: [6; 16],
        };
        let revisions = [r];
        let asset = || Asset {
            scope,
            id: r.asset,
            revisions: &revisions,
            current: Some(r.id),
        };
        let range = RangeInput {
            scope,
            asset: r.asset,
            revision: r.id,
            coordinate: r.coordinate,
            start: 1,
            end: 4,
        };
        let out = read(asset(), r, range, r, b"abcde", true, true, &mut g, &s).unwrap();
        assert_eq!(out.as_slice(), b"bcd");
        out.release_checked().unwrap();
        assert!(read(asset(), r, range, r, b"abcd", true, true, &mut g, &s).is_err());
        assert!(read(
            asset(),
            r,
            RangeInput { end: 6, ..range },
            r,
            b"abcde",
            true,
            true,
            &mut g,
            &s
        )
        .is_err());
        g.release_checked().unwrap();
    }
}
