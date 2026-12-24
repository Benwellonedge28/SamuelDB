//! Separately selected synthetic immutable capture and exact structural dispatcher.
mod manifest;
mod member;
mod verify;
use crate::error::StructuralStatus as Status;
use core::sync::atomic::{AtomicBool, Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};
pub use verify::verify_archive;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    Ap1S1,
    Unsupported,
}
pub struct SlotInput<'b> {
    pub name: &'b [u8],
    pub payload: Option<&'b [u8]>,
}
pub struct Expected<'b> {
    pub profile: Profile,
    pub admitted: bool,
    pub scope: [u8; 16],
    pub origin: [u8; 16],
    pub schema: [u8; 16],
    pub cut: u64,
    pub roles: &'b [u64],
}
struct Slot<'a> {
    name: ChargedBuffer<'a, Vec<u8>>,
    payload: Option<ChargedBuffer<'a, Vec<u8>>>,
}
pub struct Capture<'a> {
    slots: ChargedBuffer<'a, Vec<Slot<'a>>>,
    complete: bool,
}
fn error(code: ErrorCode) -> G1vError {
    G1vError::refusal(code, OperationPhase::Admission)
}
fn n(v: usize) -> Result<u64> {
    u64::try_from(v).map_err(|_| error(ErrorCode::ResourceExhausted))
}
fn work(g: &mut RequestGrant<'_>, c: &AtomicBool, n: u64) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(error(ErrorCode::Cancelled));
    }
    g.consume_work(n)
}
fn copy<'a, T: Copy>(
    x: &[T],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<T>>> {
    let mut out = g.try_retained_vector(n(x.len())?)?;
    let build = (|| {
        for &v in x {
            work(g, c, 1)?;
            out.try_push_owned(v)
                .map_err(|_| error(ErrorCode::ResourceExhausted))?;
        }
        Ok(())
    })();
    if let Err(e) = build {
        out.release_checked()?;
        return Err(e);
    }
    Ok(out)
}
impl Slot<'_> {
    fn release(self) -> Result<()> {
        let a = self.name.release_checked();
        let b = self.payload.map(|x| x.release_checked()).transpose();
        a.and(b.map(|_| ()))
    }
}
impl Capture<'_> {
    pub fn release_checked(mut self) -> Result<()> {
        let mut result = Ok(());
        while let Some(slot) = self.slots.swap_remove_owned(0) {
            let r = slot.release();
            result = result.and(r);
        }
        result.and(self.slots.release_checked())
    }
}
pub fn capture<'a>(
    inputs: &[SlotInput<'_>],
    complete: bool,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<Capture<'a>> {
    let mut total = 0u64;
    for item in inputs {
        work(g, c, 1)?;
        total = total
            .checked_add(n(item.name.len())?)
            .and_then(|x| x.checked_add(u64::try_from(item.payload.map_or(0, <[u8]>::len)).ok()?))
            .ok_or_else(|| error(ErrorCode::ResourceExhausted))?;
    }
    g.check_input_bytes(total)?;
    let mut captured = Capture {
        slots: g.try_retained_vector(n(inputs.len())?)?,
        complete,
    };
    let result = (|| {
        for item in inputs {
            work(g, c, 1)?;
            let name = copy(item.name, g, c)?;
            let payload = match item.payload {
                Some(p) => match copy(p, g, c) {
                    Ok(p) => Some(p),
                    Err(e) => {
                        name.release_checked()?;
                        return Err(e);
                    }
                },
                None => None,
            };
            if let Err(slot) = captured.slots.try_push_owned(Slot { name, payload }) {
                slot.release()?;
                return Err(error(ErrorCode::ResourceExhausted));
            }
        }
        work(g, c, 0)
    })();
    if let Err(e) = result {
        captured.release_checked()?;
        return Err(e);
    }
    Ok(captured)
}
type Audit<T> = core::result::Result<T, Status>;
fn pay(g: &mut RequestGrant<'_>, c: &AtomicBool, n: u64) -> Audit<()> {
    work(g, c, n).map_err(|_| Status::Indeterminate)
}
fn width(n_: usize) -> Audit<u64> {
    n(n_).map_err(|_| Status::Indeterminate)
}
