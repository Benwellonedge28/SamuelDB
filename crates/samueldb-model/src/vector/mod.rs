//! MODEL-VEC1-l2-pure. Exact Integer squared L2, never inference or ANN.
mod embedding;
mod metric;
#[path = "vector.rs"]
mod vector_shape;
pub use crate::embedding_space::{compatible, Space};
use core::sync::atomic::{AtomicBool, Ordering};
pub use embedding::{attach, Embedding, EmbeddingSource};
pub use metric::squared_l2;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
pub use vector_shape::{construct, Vector};
pub(crate) fn check(g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<()> {
    if c.load(Ordering::Acquire) {
        return Err(samueldb_error::G1vError::refusal(
            samueldb_error::ErrorCode::Cancelled,
            samueldb_error::OperationPhase::Validation,
        ));
    }
    g.consume_work(1)
}
