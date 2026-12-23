//! Local static typed catalogue descriptor, never operational output.
use crate::commands::Group;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseError {
    WrongArity,
    UnknownGroup,
    UnsupportedVerb,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapabilityCategory {
    ArtifactPublication,
    TopologyProposal,
    TargetComposition,
    ScopedDiagnostics,
    QueryExecution,
    RestoreWorkflow,
    SchemaChange,
    ScopedStatus,
    IdentityAdmin,
}
impl CapabilityCategory {
    pub const fn name(self) -> &'static str {
        match self {
            Self::ArtifactPublication => "ArtifactPublication",
            Self::TopologyProposal => "TopologyProposal",
            Self::TargetComposition => "TargetComposition",
            Self::ScopedDiagnostics => "ScopedDiagnostics",
            Self::QueryExecution => "QueryExecution",
            Self::RestoreWorkflow => "RestoreWorkflow",
            Self::SchemaChange => "SchemaChange",
            Self::ScopedStatus => "ScopedStatus",
            Self::IdentityAdmin => "IdentityAdmin",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Inspect,
    Preview,
    Stage,
    Apply,
    Promote,
    Resolve,
    Execute,
    Create,
    Open,
}
impl Mode {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Inspect => "Inspect",
            Self::Preview => "Preview",
            Self::Stage => "Stage",
            Self::Apply => "Apply",
            Self::Promote => "Promote",
            Self::Resolve => "Resolve",
            Self::Execute => "Execute",
            Self::Create => "Create",
            Self::Open => "Open",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandShape {
    group: Group,
    category: CapabilityCategory,
    modes: &'static [Mode],
}
impl CommandShape {
    pub(crate) const fn new(
        group: Group,
        category: CapabilityCategory,
        modes: &'static [Mode],
    ) -> Self {
        Self {
            group,
            category,
            modes,
        }
    }
    pub const fn group(self) -> Group {
        self.group
    }
    pub const fn category(self) -> CapabilityCategory {
        self.category
    }
    pub const fn modes(self) -> &'static [Mode] {
        self.modes
    }
    pub const fn executable(self) -> bool {
        false
    }
}
