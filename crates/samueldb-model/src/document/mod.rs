//! Pure typed document path fixture. No storage, provider, or writer authority.
#[path = "document.rs"]
mod fixture;
mod path;
pub use fixture::{Document, DocumentBasis};
pub use path::{resolve, validate_path_route, PathPermission, PathStep, PathUse};
#[cfg(feature = "model-doc1-set-proposal")]
mod update;
#[cfg(feature = "model-doc1-set-proposal")]
pub use update::{propose_set, Set, SetProposal};
