//! Last accepted exact whole-batch frontier only, never durable checkpoint.
use crate::{Receipt, State};
pub const fn frontier(s: State) -> u64 {
    s.frontier
}
pub(crate) fn accept(old: State, r: Receipt) -> State {
    State {
        frontier: r.next,
        last: Some(r),
        outstanding: None,
        ..old
    }
}
