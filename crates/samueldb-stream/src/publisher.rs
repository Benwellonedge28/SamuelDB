//! Whole batch credit debit only after exact complete synthetic preconditions.
use crate::{delivery::receipt, stream::meter, Batch, Credits, State, Status};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub(crate) fn deliver(
    old: State,
    b: Batch,
    g: &mut RequestGrant<'_>,
    s: &AtomicBool,
) -> Result<(State, Status)> {
    meter(g, s)?;
    if old.binding != b.binding || !b.authorized {
        return Ok((old, Status::Refused));
    }
    meter(g, s)?;
    if !b.coverage || b.predecessor != old.frontier || b.next <= b.predecessor {
        return Ok((old, Status::Gap));
    }
    meter(g, s)?;
    if old.outstanding.is_some() || b.bytes > old.credits.bytes || old.credits.batches == 0 {
        return Ok((old, Status::Pause));
    }
    let Some(serial) = old.serial.checked_add(1) else {
        return Ok((old, Status::Exhausted));
    };
    let r = receipt(b, serial);
    meter(g, s)?;
    Ok((
        State {
            credits: Credits {
                bytes: old.credits.bytes - b.bytes,
                batches: old.credits.batches - 1,
            },
            serial,
            outstanding: Some(r),
            ..old
        },
        Status::Delivered(r),
    ))
}
