//! Inert historical exact-key identity; no old handle or fresh write authority.
use crate::retry::{ReplayKey, WindowFence};
pub(crate) fn is_retired(f: WindowFence<'_>, k: ReplayKey<'_>) -> bool {
    f.tenant == k.tenant
        && f.client == k.client
        && f.kind == k.kind
        && k.window <= f.retired_through
}
