//! Derived local error groups. A group cannot authorize an operation or retry.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ErrorCategory {
    Access,
    Capability,
    Resource,
    Contention,
    Validation,
    Numeric,
    Availability,
}
