//! Catalogue-only CLI0 parser, not an operational database command.
#![forbid(unsafe_code)]
#![no_std]
#[cfg(feature = "cli0-catalog")]
mod commands;
#[cfg(feature = "cli0-catalog")]
mod output;
#[cfg(feature = "cli0-catalog")]
pub use commands::{parse, Group};
#[cfg(feature = "cli0-catalog")]
pub use output::{CapabilityCategory, CommandShape, Mode, ParseError};
#[cfg(all(test, feature = "cli0-catalog"))]
mod tests {
    use super::*;
    #[test]
    fn exact_catalogue_and_precedence() {
        let expected = [
            (
                "backup",
                CapabilityCategory::ArtifactPublication,
                &[Mode::Inspect, Mode::Stage, Mode::Resolve][..],
            ),
            (
                "cluster",
                CapabilityCategory::TopologyProposal,
                &[Mode::Inspect, Mode::Preview, Mode::Apply, Mode::Resolve][..],
            ),
            (
                "database",
                CapabilityCategory::TargetComposition,
                &[Mode::Inspect, Mode::Open, Mode::Create][..],
            ),
            (
                "diagnostics",
                CapabilityCategory::ScopedDiagnostics,
                &[Mode::Inspect][..],
            ),
            (
                "query",
                CapabilityCategory::QueryExecution,
                &[Mode::Preview, Mode::Execute][..],
            ),
            (
                "restore",
                CapabilityCategory::RestoreWorkflow,
                &[Mode::Inspect, Mode::Stage, Mode::Promote, Mode::Resolve][..],
            ),
            (
                "schema",
                CapabilityCategory::SchemaChange,
                &[Mode::Inspect, Mode::Preview, Mode::Apply, Mode::Resolve][..],
            ),
            (
                "status",
                CapabilityCategory::ScopedStatus,
                &[Mode::Inspect, Mode::Resolve][..],
            ),
            (
                "user",
                CapabilityCategory::IdentityAdmin,
                &[Mode::Inspect, Mode::Preview, Mode::Apply][..],
            ),
        ];
        for (name, category, modes) in expected {
            let shape = parse(&[name, "describe"]).unwrap();
            assert_eq!(shape.group().name(), name);
            assert_eq!(shape.category(), category);
            assert_eq!(shape.modes(), modes);
            assert!(!shape.executable());
        }
        assert_eq!(parse(&["bad"]), Err(ParseError::WrongArity));
        assert_eq!(parse(&["BAD", "wrong"]), Err(ParseError::UnknownGroup));
        assert_eq!(
            parse(&["restore", "apply"]),
            Err(ParseError::UnsupportedVerb)
        );
        assert_eq!(
            parse(&["restore", "Describe"]),
            Err(ParseError::UnsupportedVerb)
        );
    }
}
