//! Exact mandatory profile request, not an active instance.
pub(crate) mod negotiation;
use samueldb_core::database_builder::DurableOpenRequest;
use samueldb_registry::RequestedProfile;
#[derive(Clone, Copy)]
pub struct ProfileRequest {
    pub profile: RequestedProfile,
    pub open: DurableOpenRequest,
    /// Exact host-provided configuration revision, not configuration authority.
    pub config_generation: u64,
}
impl ProfileRequest {
    pub(crate) fn exact(self, other: Self) -> bool {
        self.profile == other.profile
            && self.config_generation == other.config_generation
            && self.open.descriptor == other.open.descriptor
            && self.open.expected_store == other.open.expected_store
            && self.open.scope == other.open.scope
            && self.open.local_scope == other.open.local_scope
            && self.open.version == other.open.version
            && self.open.ceiling == other.open.ceiling
            && self.open.child_capacity == other.open.child_capacity
    }
}
