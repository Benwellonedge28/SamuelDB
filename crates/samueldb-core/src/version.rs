//! # Ownership
//! Inert version vocabulary and exact native profile/version compatibility.
//! # Does not own
//! Storage format interpretation, release authority, migration or live readiness.
//! # Invariants
//! Software labels cannot qualify API or provider editions; read and write
//! format requirements are distinct. G1-V admits no persistence format.
//! # Integration
//! Explicit version request + one negotiated registry descriptor -> inert report.

use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_registry::{Descriptor, StaticEdition};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SoftwareRelease {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

/// Native named semantic edition. No assigned serialized discriminants.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ApiEdition {
    G1V,
    Unknown(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormatVersion {
    pub major: u32,
    pub minor: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormatDirection {
    Read,
    Write,
    ReadWrite,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormatRequirement {
    pub version: FormatVersion,
    pub direction: FormatDirection,
    pub required: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VersionRequest {
    /// Inert diagnostic release label, not the source of compatibility.
    pub release: SoftwareRelease,
    pub api: ApiEdition,
    pub provider_edition: StaticEdition,
    pub persistent_format: Option<FormatRequirement>,
}

impl VersionRequest {
    pub const fn local_g1v(release: SoftwareRelease) -> Self {
        Self {
            release,
            api: ApiEdition::G1V,
            provider_edition: StaticEdition::G1V,
            persistent_format: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OptionalFormat {
    NotRequested,
    Absent(FormatRequirement),
}

/// Inert exact negotiated version metadata, not a live binding or authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VersionReport {
    requested_release: SoftwareRelease,
    api: ApiEdition,
    provider: Descriptor,
    format: OptionalFormat,
}

impl VersionReport {
    pub const fn requested_release(self) -> SoftwareRelease {
        self.requested_release
    }
    pub const fn api(self) -> ApiEdition {
        self.api
    }
    pub const fn provider(self) -> Descriptor {
        self.provider
    }
    pub const fn provider_edition(self) -> StaticEdition {
        self.provider.edition()
    }
    pub const fn persistent_format(self) -> OptionalFormat {
        self.format
    }

    /// Recheck the exact descriptor, including its reviewed identity/artifact;
    /// equal editions alone are insufficient. Registry separately owns
    /// the current generation and counted lease check.
    pub fn check_same_descriptor(self, current: Descriptor) -> Result<()> {
        if self.provider != current {
            Err(G1vError::refusal(
                ErrorCode::Unavailable,
                OperationPhase::Admission,
            ))
        } else {
            Ok(())
        }
    }
}

pub fn negotiate_version(request: VersionRequest, provider: Descriptor) -> Result<VersionReport> {
    if request.api != ApiEdition::G1V
        || request.provider_edition != StaticEdition::G1V
        || provider.edition() != request.provider_edition
    {
        return Err(G1vError::refusal(
            ErrorCode::Unsupported,
            OperationPhase::Admission,
        ));
    }
    let format = match request.persistent_format {
        Some(requirement) if requirement.required => {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Admission,
            ));
        }
        Some(requirement) => OptionalFormat::Absent(requirement),
        None => OptionalFormat::NotRequested,
    };
    Ok(VersionReport {
        requested_release: request.release,
        api: request.api,
        provider,
        format,
    })
}

#[cfg(all(test, feature = "g1-v"))]
mod tests {
    use super::*;

    #[test]
    fn release_is_not_format_or_provider_authority() {
        let provider = Descriptor::local_g1v([1; 32], [2; 32]);
        let replacement = Descriptor::local_g1v([1; 32], [3; 32]);
        for major in [0, 999] {
            let mut req = VersionRequest::local_g1v(SoftwareRelease {
                major,
                minor: 1,
                patch: 0,
            });
            let read = FormatRequirement {
                version: FormatVersion { major: 1, minor: 0 },
                direction: FormatDirection::Read,
                required: true,
            };
            for direction in [
                FormatDirection::Read,
                FormatDirection::Write,
                FormatDirection::ReadWrite,
            ] {
                req.persistent_format = Some(FormatRequirement { direction, ..read });
                assert!(
                    matches!(negotiate_version(req, provider), Err(e) if e.code()==ErrorCode::Unsupported)
                );
            }
            req.persistent_format = Some(FormatRequirement {
                required: false,
                ..read
            });
            let report = negotiate_version(req, provider).unwrap();
            assert_eq!(
                report.persistent_format(),
                OptionalFormat::Absent(req.persistent_format.unwrap())
            );
            assert!(report.check_same_descriptor(provider).is_ok());
            assert!(
                matches!(report.check_same_descriptor(replacement), Err(e) if e.code()==ErrorCode::Unavailable)
            );
            req.api = ApiEdition::Unknown(2);
            assert!(
                matches!(negotiate_version(req, provider), Err(e) if e.code()==ErrorCode::Unsupported)
            );
        }
    }
}

/// Inert native mode/profile declaration; only current mode3 candidate accepted.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DurableVersion {
    pub mode: u8,
    pub capability_mask: u64,
    pub reservation: bool,
}
#[cfg(feature = "d1c-id1")]
impl DurableVersion {
    pub const fn mode3() -> Self {
        Self {
            mode: 3,
            capability_mask: 7,
            reservation: true,
        }
    }
    pub fn validate(self) -> Result<()> {
        if self != Self::mode3() {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Admission,
            ));
        }
        Ok(())
    }
}
