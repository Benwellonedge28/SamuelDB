//! Single terminal structural composition after exact original evidence drainage.
mod coverage;
use super::{
    copy,
    manifest::{manifest, Cursor, Frame, Manifest, Member},
    work, AtomicBool, Capture, Expected, Profile, RequestGrant, Result, Status,
};
use crate::error::StructuralReport;
use samueldb_resource::{Dimension, Quantities};
pub fn verify_archive<'a>(
    capture: Capture<'a>,
    expected: Expected<'_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<StructuralReport> {
    // Fixed logical scratch/result record inventory. This is not a physical
    // stack or RSS measurement. The provider state obtains its own ticket.
    let fixed = core::mem::size_of::<[Frame<'_>; 18]>()
        + 2 * core::mem::size_of::<[Frame<'_>; 7]>()
        + core::mem::size_of::<[Frame<'_>; 3]>()
        + 4 * core::mem::size_of::<Cursor<'_>>()
        + core::mem::size_of::<Manifest<'_>>()
        + 2 * core::mem::size_of::<Member>()
        + core::mem::size_of::<[u64; 16]>();
    let fixed = u64::try_from(fixed)
        .map_err(|_| super::error(samueldb_error::ErrorCode::ResourceExhausted))?;
    let bound = Quantities::ZERO
        .with(Dimension::MemoryBytes, fixed)
        .with(Dimension::RetainedBytes, fixed);
    let report_size = u64::try_from(core::mem::size_of::<StructuralReport>())
        .map_err(|_| super::error(samueldb_error::ErrorCode::ResourceExhausted))?;
    let mut terminal = match g.split(
        Quantities::ZERO
            .with(Dimension::MemoryBytes, report_size)
            .with(Dimension::RetainedBytes, report_size)
            .with(Dimension::WorkUnits, 1),
    ) {
        Ok(t) => t,
        Err(e) => {
            capture.release_checked()?;
            return Err(e);
        }
    };
    let scratch = match g.split(bound) {
        Ok(x) => x,
        Err(e) => {
            capture.release_checked().and(terminal.release_checked())?;
            return Err(e);
        }
    };
    let result = (|| {
        work(g, c, 1)?;
        if !expected.admitted
            || expected.scope == [0; 16]
            || expected.origin == [0; 16]
            || expected.schema == [0; 16]
        {
            return Ok(Status::Refused);
        }
        if expected.profile != Profile::Ap1S1 {
            return Ok(Status::Unsupported);
        }
        if !capture.slots.same_ledger(g) {
            return Ok(Status::Indeterminate);
        }
        let roles = match copy(expected.roles, g, c) {
            Ok(x) => x,
            Err(_) => return Ok(Status::Indeterminate),
        };
        let status = (|| {
            let index = coverage::namespace(capture.slots.as_slice(), capture.complete, g, c)?;
            let bytes = capture
                .slots
                .as_slice()
                .get(index)
                .and_then(|s| s.payload.as_ref())
                .ok_or(Status::Invalid)?
                .as_slice();
            let m = manifest(bytes, g, c)?;
            let expected = Expected {
                roles: roles.as_slice(),
                ..expected
            };
            coverage::coverage(m, &expected, capture.slots.as_slice(), g, c)?;
            Ok(Status::StructurallyValidUnauthenticated)
        })()
        .unwrap_or_else(|status| status);
        roles.release_checked()?;
        Ok(status)
    })();
    let settled = capture.release_checked().and(scratch.release_checked());
    if let Err(e) = settled {
        terminal.release_checked()?;
        return Err(e);
    }
    let status = match result {
        Ok(s) => s,
        Err(e) => {
            terminal.release_checked()?;
            return Err(e);
        }
    };
    let final_check = work(&mut terminal, c, 1);
    terminal.release_checked()?;
    final_check?;
    Ok(StructuralReport::new(status))
}

#[cfg(test)]
#[path = "../../../../../tests/integration/portability.rs"]
mod portability;
