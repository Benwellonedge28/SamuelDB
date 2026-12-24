use crate::{
    error::{eq, step},
    Connection, PoolPhase,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
pub(crate) fn return_fixture(
    mut state: Connection,
    generation: u64,
    drained: bool,
    g: &mut RequestGrant<'_>,
) -> Result<Connection> {
    if eq(&state.generation, &generation, g)? && !eq(&state.phase, &PoolPhase::Closed, g)? {
        step(g)?;
        state.phase = if drained && state.pending.is_none() {
            PoolPhase::Idle
        } else {
            PoolPhase::Quarantined
        };
    }
    Ok(state)
}
