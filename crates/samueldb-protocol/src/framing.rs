//! Exact one-extent outer inspection; never reads payload content.
use crate::{
    error::{exhausted, invalid, unsupported},
    FrameKind, FrameView,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

#[cfg(feature = "w1-inert-reference")]
pub fn inspect_exact_frame<'b>(
    bytes: &'b [u8],
    selected_major: u8,
    payload_cap: u32,
    g: &mut RequestGrant<'_>,
) -> Result<FrameView<'b>> {
    inspect_frame(bytes, selected_major, payload_cap, true, g)
}
#[cfg(feature = "w1-hello-codec0-reference")]
pub(crate) fn inspect_hello_frame<'b>(
    bytes: &'b [u8],
    selected_major: u8,
    payload_cap: u32,
    g: &mut RequestGrant<'_>,
) -> Result<FrameView<'b>> {
    inspect_frame(bytes, selected_major, payload_cap, false, g)
}
fn inspect_frame<'b>(
    bytes: &'b [u8],
    selected_major: u8,
    payload_cap: u32,
    allow_chosen: bool,
    g: &mut RequestGrant<'_>,
) -> Result<FrameView<'b>> {
    g.consume_work(1)?;
    let extent = u64::try_from(bytes.len()).map_err(|_| exhausted())?;
    if extent < 20 {
        return Err(invalid());
    }
    g.consume_work(20)?;
    if bytes[..4] != *b"SDB1" {
        return Err(invalid());
    }
    let major = bytes[4];
    if major != selected_major {
        return Err(unsupported());
    }
    let kind = match bytes[5] {
        1 => FrameKind::HelloShape,
        2 if allow_chosen => FrameKind::ChosenShape,
        _ => return Err(unsupported()),
    };
    if bytes[6..8] != [0; 2] {
        return Err(invalid());
    }
    let length = u32::from_be_bytes(bytes[8..12].try_into().map_err(|_| invalid())?);
    if extent != 20u64.checked_add(u64::from(length)).ok_or_else(exhausted)? {
        return Err(invalid());
    }
    if length > payload_cap {
        return Err(exhausted());
    }
    let correlation = u64::from_be_bytes(bytes[12..20].try_into().map_err(|_| invalid())?);
    Ok(FrameView {
        kind,
        major,
        correlation,
        payload: &bytes[20..],
    })
}

/// Fixed already admitted header fill, no fallible action after payload write.
#[cfg(feature = "w1-hello-codec0-reference")]
pub(crate) fn write_hello_header(header: &mut [u8; 20], major: u8, correlation: u64, length: u32) {
    header[..4].copy_from_slice(b"SDB1");
    header[4] = major;
    header[5] = 1;
    header[6..8].copy_from_slice(&[0; 2]);
    header[8..12].copy_from_slice(&length.to_be_bytes());
    header[12..20].copy_from_slice(&correlation.to_be_bytes());
}

#[cfg(all(test, feature = "w1-inert-reference"))]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const FRAME: [u8; 23] = [
        0x53, 0x44, 0x42, 0x31, 1, 1, 0, 0, 0, 0, 0, 3, 1, 2, 3, 4, 5, 6, 7, 8, 0x61, 0x62, 0x63,
    ];
    fn with_budget(
        bytes: &[u8],
        cap: u32,
        work: u64,
        oracle: core::result::Result<FrameKind, ErrorCode>,
        consumed: u64,
    ) {
        let q = Quantities::ZERO.with(Dimension::WorkUnits, work);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let result = inspect_exact_frame(bytes, 1, cap, &mut g);
        match oracle {
            Ok(kind) => {
                let value = result.unwrap();
                assert_eq!(value.kind(), kind);
                assert_eq!(value.payload(), &bytes[20..]);
                assert_eq!(value.correlation(), 0x0102030405060708);
            }
            Err(code) => assert_eq!(result.unwrap_err().code(), code),
        }
        g.release_checked().unwrap();
        assert_eq!(
            ledger
                .snapshot()
                .unwrap()
                .consumed()
                .get(Dimension::WorkUnits),
            consumed
        );
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn wi01_02_exact_extent_and_cap() {
        with_budget(&FRAME, 3, 21, Ok(FrameKind::HelloShape), 21);
        let mut chosen = FRAME;
        chosen[5] = 2;
        chosen[11] = 0;
        with_budget(&chosen[..20], 0, 21, Ok(FrameKind::ChosenShape), 21);
        with_budget(&FRAME[..22], 3, 21, Err(ErrorCode::InvalidValue), 21);
        let mut trailing = FRAME.to_vec();
        trailing.push(0);
        with_budget(&trailing, 3, 21, Err(ErrorCode::InvalidValue), 21);
        with_budget(&FRAME, 2, 21, Err(ErrorCode::ResourceExhausted), 21);
    }
    #[test]
    fn wi03_06_precedence_extent_and_full_u32_length() {
        let mut b = FRAME;
        b[0] = 0;
        b[4] = 2;
        with_budget(&b, 3, 21, Err(ErrorCode::InvalidValue), 21);
        with_budget(&b, 3, 20, Err(ErrorCode::ResourceExhausted), 1);
        b[0] = FRAME[0];
        b[7] = 1;
        with_budget(&b, 3, 21, Err(ErrorCode::Unsupported), 21);
        b[4] = 1;
        b[5] = 3;
        with_budget(&b, 3, 21, Err(ErrorCode::Unsupported), 21);
        b[5] = 1;
        with_budget(&b, 3, 21, Err(ErrorCode::InvalidValue), 21);
        with_budget(&b[..19], 3, 1, Err(ErrorCode::InvalidValue), 1);
        b[7] = 0;
        b[8..12].copy_from_slice(&u32::MAX.to_be_bytes());
        with_budget(&b, 0, 21, Err(ErrorCode::InvalidValue), 21);
    }
}
