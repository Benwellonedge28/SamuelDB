//! Exact descriptor compatibility checks use explicit independently reviewed facts.
//! Structural readability alone is never proof of semantic order or effects.

use crate::Descriptor;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SemanticEvidence {
    pub read_semantics: bool,
    pub write_semantics: bool,
    pub key_order_semantics: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Compatibility {
    Compatible,
    Incompatible,
    Unsupported,
}

/// Baseline structural/semantic comparison; no specialized Q0 compatibility
/// may be emitted from ordinary three-field reviewed facts.
#[cfg(feature = "g1-v")]
pub fn compare_exact(
    expected: Descriptor,
    offered: Descriptor,
    evidence: SemanticEvidence,
) -> Compatibility {
    if expected.specialization().is_some() || offered.specialization().is_some() {
        return Compatibility::Unsupported;
    }
    compare_fields(expected, offered, evidence)
}

/// Internal exact descriptor comparison used only as one prerequisite of
/// specialized trusted-host preparation. It is not its own binding.
#[cfg(feature = "g1-v")]
pub(crate) fn compare_q0_fields(
    expected: Descriptor,
    offered: Descriptor,
    evidence: SemanticEvidence,
) -> Compatibility {
    compare_fields(expected, offered, evidence)
}

#[cfg(feature = "g1-v")]
fn compare_fields(
    expected: Descriptor,
    offered: Descriptor,
    evidence: SemanticEvidence,
) -> Compatibility {
    if expected != offered {
        return Compatibility::Incompatible;
    }
    if !evidence.read_semantics || !evidence.write_semantics || !evidence.key_order_semantics {
        return Compatibility::Unsupported;
    }
    Compatibility::Compatible
}

#[cfg(feature = "d1c-id1")]
pub(crate) fn compare_d1c(
    expected: Descriptor,
    offered: Descriptor,
    qualification: [u8; 32],
    complete: bool,
) -> Compatibility {
    if expected != offered {
        return Compatibility::Incompatible;
    }
    if !complete || !offered.complete_d1c_review_identity(qualification) {
        return Compatibility::Unsupported;
    }
    Compatibility::Compatible
}
