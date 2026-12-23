//! Exact lease-bound credit and ACK; no implicit refill.
use crate::{checkpoint, stream::meter, Binding, Credits, Receipt, State, Status};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub(crate) fn grant(
    old: State,
    b: Binding,
    c: Credits,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<(State, Status)> {
    meter(g, s)?;
    if old.binding != b {
        return Ok((old, Status::Refused));
    }
    let Some(bytes) = old.credits.bytes.checked_add(c.bytes) else {
        return Ok((old, Status::Exhausted));
    };
    let Some(batches) = old.credits.batches.checked_add(c.batches) else {
        return Ok((old, Status::Exhausted));
    };
    meter(g, s)?;
    if bytes > old.caps.bytes || batches > old.caps.batches {
        return Ok((old, Status::Refused));
    }
    Ok((
        State {
            credits: Credits { bytes, batches },
            ..old
        },
        Status::Granted,
    ))
}
pub(crate) fn ack(
    old: State,
    r: Receipt,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<(State, Status)> {
    meter(g, s)?;
    if old.binding != r.binding {
        return Ok((old, Status::Refused));
    }
    if old.last == Some(r) {
        return Ok((old, Status::Existing));
    }
    if old.outstanding != Some(r) {
        return Ok((old, Status::Refused));
    }
    meter(g, s)?;
    Ok((checkpoint::accept(old, r), Status::Acknowledged))
}
