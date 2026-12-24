//! First-profile base relation, exact frozen field layout.
mod column;
mod constraint;
mod row;
mod table;
#[cfg(feature = "query-view1-delta-fixture")]
pub mod view;
pub use column::column_ordinal;
pub use constraint::{require_constraint, ConstraintKind};
pub use row::validate_row;
pub use table::Table;
