//! Exact local redacted structural status partitions. Delivery remains external.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StructuralStatus {
    StructurallyValidUnauthenticated,
    Refused,
    Invalid,
    Unsupported,
    Indeterminate,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotChecked {
    NotChecked,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StructuralReport {
    pub status: StructuralStatus,
    pub provenance: NotChecked,
    pub freshness: NotChecked,
    pub logical_coverage: NotChecked,
}
impl StructuralReport {
    pub(crate) fn new(status: StructuralStatus) -> Self {
        Self {
            status,
            provenance: NotChecked::NotChecked,
            freshness: NotChecked::NotChecked,
            logical_coverage: NotChecked::NotChecked,
        }
    }
}
