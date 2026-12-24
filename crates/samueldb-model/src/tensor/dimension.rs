//! Exact axis ordinal/label independence; dense bounded native and arbitrary COO coordinates.
#[cfg(feature = "model-tensor1-shape-pure")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DenseAxis {
    pub label: [u8; 16],
    pub extent: u128,
}
#[cfg(feature = "model-tensor1-shape-pure")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slice {
    pub start: u128,
    pub end: u128,
    pub step: u128,
}
#[cfg(feature = "model-tensor1-shape-pure")]
impl Slice {
    pub(super) fn count(self, axis: DenseAxis) -> samueldb_error::Result<u128> {
        if self.step == 0 || self.start > self.end || self.end > axis.extent {
            return Err(crate::invalid());
        }
        Ok(if self.start == self.end {
            0
        } else {
            1 + (self.end - 1 - self.start) / self.step
        })
    }
}
#[cfg(feature = "model-coo1-lookup-pure")]
pub struct ExactAxis<'v, 'a> {
    pub label: [u8; 16],
    pub extent: &'v samueldb_types::Value<'a>,
}
