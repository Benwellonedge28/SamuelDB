//! MODEL-SP1-box-pure exact planar point/rectangle predicates only.
mod coordinate;
mod geometry;
pub use coordinate::{validate_space, Point, Space};
pub use geometry::{
    contained, intersects, intersects_pair, validate_geometry, Geometry, Rectangle,
};
#[cfg(feature = "model-sp-node1-split-proposal-pure")]
pub mod topology;
