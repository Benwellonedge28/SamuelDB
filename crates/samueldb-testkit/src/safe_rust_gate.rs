//! Independent evidence consistency gate for a selected build cell.
//! No Rust lexer, compiler invocation, parser, artifact hashing, runtime
//! permission, or claim that an untrusted reviewer observation is true.
use crate::contract_lint::{path_conflict, valid_path, Digest, Observation};
use samueldb_error::{G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BuildIdentity<'a> {
    pub profile: &'a str,
    pub host: &'a str,
    pub target: &'a str,
    pub rustc_version: &'a str,
    pub source_tree: Digest,
    pub lock: Digest,
    pub selected_graph: Digest,
    pub rustc_binary: Digest,
    pub cargo_binary: Digest,
    pub trusted_sysroot: Digest,
    pub linker_binary: Digest,
    pub effective_flags: Digest,
}
impl BuildIdentity<'_> {
    fn complete(self, g: &mut RequestGrant<'_>) -> Result<bool> {
        let mut valid_text = true;
        for field in [self.profile, self.host, self.target, self.rustc_version] {
            g.consume_work(sum(1, units(field.len())?)?)?;
            valid_text &= !field.is_empty() && !field.chars().any(char::is_control);
        }
        Ok(valid_text
            && [
                self.source_tree,
                self.lock,
                self.selected_graph,
                self.rustc_binary,
                self.cargo_binary,
                self.trusted_sysroot,
                self.linker_binary,
                self.effective_flags,
            ]
            .iter()
            .all(|d| *d != [0; 32]))
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetKind {
    Library,
    Binary,
    IntegrationTest,
    UnitTest,
    DocTest,
    Example,
    Bench,
    BuildScript,
    ProcMacro,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnitRole {
    Runtime,
    VerificationOnly,
    BuildOnly,
}
/// Exact resolved unit identity, including feature selection and host/target
/// compilation context. Unit identity is not the package name alone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnitIdentity<'a> {
    pub id: &'a str,
    pub package: &'a str,
    pub version: &'a str,
    pub source_digest: Digest,
    pub source_path: &'a str,
    pub kind: TargetKind,
    pub role: UnitRole,
    pub compilation_target: &'a str,
    pub edition: &'a str,
    pub features: &'a [&'a str],
    pub default_features_enabled: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PolicyObservation {
    Clear,
    Unknown,
    Prohibited,
}
#[derive(Clone, Copy, Debug)]
pub struct UnitReview {
    pub source_provenance: Observation,
    pub independent_source_review: Observation,
    pub effective_forbid_unsafe: PolicyObservation,
    pub unsafe_rust: PolicyObservation,
    pub generated_code: PolicyObservation,
    pub native_or_ffi: PolicyObservation,
    pub linked_material: PolicyObservation,
    /// Positive observation includes explicit absence where no build script
    /// or generated unit is selected; omission is NotRun, not approval.
    pub build_material_review: Observation,
    pub expanded_source_review: Observation,
}
#[derive(Clone, Copy, Debug)]
pub struct UnitEvidence<'a> {
    pub identity: UnitIdentity<'a>,
    pub review: UnitReview,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EdgeKind {
    Normal,
    Development,
    Build,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Edge<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub kind: EdgeKind,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RootRole {
    Production,
    Verification,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SelectedRoot<'a> {
    pub unit: &'a str,
    pub role: RootRole,
}
pub struct ExpectedGraph<'a> {
    pub identity: BuildIdentity<'a>,
    /// Independent approval observation and exact controlling plan bytes.
    pub plan_digest: Digest,
    pub plan_review: Observation,
    pub units: &'a [UnitIdentity<'a>],
    pub edges: &'a [Edge<'a>],
    pub roots: &'a [SelectedRoot<'a>],
}
pub struct ObservedGraph<'a> {
    pub identity: BuildIdentity<'a>,
    pub identity_observation: Observation,
    pub graph_collection: Observation,
    pub trusted_toolchain_review: Observation,
    pub compile: Observation,
    pub units: &'a [UnitEvidence<'a>],
    pub edges: &'a [Edge<'a>],
    pub roots: &'a [SelectedRoot<'a>],
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum GateIssue {
    MissingTupleEvidence,
    UnapprovedPlan,
    UnsupportedProfile,
    TestkitCellMismatch,
    TupleMismatch,
    MissingToolchainEvidence,
    MissingGraphEvidence,
    InvalidUnit,
    DuplicateUnit,
    ConflictingUnitSource,
    MissingUnit,
    UnexpectedUnit,
    UnitMismatch,
    SourceReviewMissing,
    SourceReviewFailed,
    ForbidPolicyMissing,
    ForbidPolicyViolation,
    UnsafeEvidenceMissing,
    UnsafeRust,
    ExpansionEvidenceMissing,
    GeneratedProhibited,
    NativeEvidenceMissing,
    NativeOrFfi,
    LinkageEvidenceMissing,
    ProhibitedLinkage,
    BuildReviewMissing,
    BuildReviewFailed,
    DuplicateEdge,
    MissingEdge,
    UnexpectedEdge,
    DanglingEdge,
    GraphCycle,
    DuplicateRoot,
    MissingRoot,
    UnexpectedRoot,
    DanglingRoot,
    UnreachableUnit,
    VerificationInProduction,
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct GateFinding<'a> {
    pub unit: &'a str,
    pub issue: GateIssue,
    pub related: Option<&'a str>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GateStatus {
    EvidenceConsistent,
    Incomplete,
    Failed,
}
pub struct GateReport<'a, 'g> {
    pub status: GateStatus,
    /// Compiler status is separate. Consistency is never a build pass.
    pub compile: Observation,
    pub observed_units: u64,
    pub observed_edges: u64,
    findings: ChargedBuffer<'g, Vec<GateFinding<'a>>>,
}
impl<'a> GateReport<'a, '_> {
    pub fn findings(&self) -> &[GateFinding<'a>] {
        self.findings.as_slice()
    }
}
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| overflow())
}
fn sum(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(overflow)
}
fn charge(g: &mut RequestGrant<'_>, a: &str, b: &str) -> Result<()> {
    g.consume_work(sum(1, sum(units(a.len())?, units(b.len())?)?)?)
}
impl<'a, 'g> GateReport<'a, 'g> {
    fn issue(
        &mut self,
        unit: &'a str,
        issue: GateIssue,
        related: Option<&'a str>,
        incomplete: bool,
    ) -> Result<()> {
        if !incomplete {
            self.status = GateStatus::Failed;
        } else if self.status == GateStatus::EvidenceConsistent {
            self.status = GateStatus::Incomplete;
        }
        self.findings.try_push(GateFinding {
            unit,
            issue,
            related,
        })
    }
    fn finish(mut self, g: &mut RequestGrant<'_>) -> Result<Self> {
        let n = units(self.findings.as_slice().len())?;
        let text = self.findings.as_slice().iter().try_fold(0u64, |max, f| {
            Ok::<u64, G1vError>(max.max(sum(
                units(f.unit.len())?,
                units(f.related.map_or(0, str::len))?,
            )?))
        })?;
        g.consume_work(
            n.checked_mul(n)
                .and_then(|v| v.checked_mul(text.checked_add(1)?))
                .ok_or_else(overflow)?,
        )?;
        self.findings.as_mut_slice().sort_unstable();
        Ok(self)
    }
}
fn observation<'a>(
    report: &mut GateReport<'a, '_>,
    unit: &'a str,
    value: Observation,
    missing: GateIssue,
    failed: GateIssue,
) -> Result<()> {
    match value {
        Observation::Observed => Ok(()),
        Observation::Failed => report.issue(unit, failed, None, false),
        _ => report.issue(unit, missing, None, true),
    }
}
fn policy<'a>(
    report: &mut GateReport<'a, '_>,
    unit: &'a str,
    value: PolicyObservation,
    missing: GateIssue,
    failed: GateIssue,
) -> Result<()> {
    match value {
        PolicyObservation::Clear => Ok(()),
        PolicyObservation::Unknown => report.issue(unit, missing, None, true),
        PolicyObservation::Prohibited => report.issue(unit, failed, None, false),
    }
}
fn validate_unit(unit: &UnitIdentity<'_>, g: &mut RequestGrant<'_>) -> Result<bool> {
    for text in [
        unit.id,
        unit.package,
        unit.version,
        unit.source_path,
        unit.compilation_target,
        unit.edition,
    ] {
        g.consume_work(sum(1, units(text.len())?)?)?;
        if text.is_empty() || text.chars().any(char::is_control) {
            return Ok(false);
        }
    }
    if !valid_path(unit.source_path) || unit.source_digest == [0; 32] {
        return Ok(false);
    }
    // G1-V is the exact native build cell. A matching graph proposal
    // cannot make a foreign target or falsely labelled test unit admissible.
    if unit.compilation_target != "x86_64-unknown-linux-gnu"
        || match unit.kind {
            TargetKind::IntegrationTest
            | TargetKind::UnitTest
            | TargetKind::DocTest
            | TargetKind::Bench => unit.role != UnitRole::VerificationOnly,
            TargetKind::BuildScript | TargetKind::ProcMacro => unit.role != UnitRole::BuildOnly,
            _ => false,
        }
    {
        return Ok(false);
    }
    let mut previous = None;
    for feature in unit.features {
        charge(g, feature, previous.unwrap_or(""))?;
        if feature.is_empty()
            || feature.chars().any(char::is_control)
            || previous.is_some_and(|p| p >= *feature)
        {
            return Ok(false);
        }
        previous = Some(*feature);
    }
    Ok(true)
}
fn review<'a>(u: &UnitEvidence<'a>, r: &mut GateReport<'a, '_>) -> Result<()> {
    let id = u.identity.id;
    let x = u.review;
    for obs in [x.source_provenance, x.independent_source_review] {
        observation(
            r,
            id,
            obs,
            GateIssue::SourceReviewMissing,
            GateIssue::SourceReviewFailed,
        )?;
    }
    policy(
        r,
        id,
        x.effective_forbid_unsafe,
        GateIssue::ForbidPolicyMissing,
        GateIssue::ForbidPolicyViolation,
    )?;
    policy(
        r,
        id,
        x.unsafe_rust,
        GateIssue::UnsafeEvidenceMissing,
        GateIssue::UnsafeRust,
    )?;
    policy(
        r,
        id,
        x.generated_code,
        GateIssue::ExpansionEvidenceMissing,
        GateIssue::GeneratedProhibited,
    )?;
    policy(
        r,
        id,
        x.native_or_ffi,
        GateIssue::NativeEvidenceMissing,
        GateIssue::NativeOrFfi,
    )?;
    policy(
        r,
        id,
        x.linked_material,
        GateIssue::LinkageEvidenceMissing,
        GateIssue::ProhibitedLinkage,
    )?;
    observation(
        r,
        id,
        x.build_material_review,
        GateIssue::BuildReviewMissing,
        GateIssue::BuildReviewFailed,
    )?;
    observation(
        r,
        id,
        x.expanded_source_review,
        GateIssue::ExpansionEvidenceMissing,
        GateIssue::GeneratedProhibited,
    )
}
fn same_unit(a: &UnitIdentity<'_>, b: &UnitIdentity<'_>, g: &mut RequestGrant<'_>) -> Result<bool> {
    for (a, b) in [
        (a.id, b.id),
        (a.package, b.package),
        (a.version, b.version),
        (a.source_path, b.source_path),
        (a.compilation_target, b.compilation_target),
        (a.edition, b.edition),
    ] {
        charge(g, a, b)?;
    }
    for feature in a.features.iter().chain(b.features) {
        g.consume_work(sum(1, units(feature.len())?)?)?;
    }
    Ok(a == b)
}
/// The selected tuple does not define two distinct compiled units with the
/// same semantic identity under arbitrary alternate IDs. Different target
/// kinds/features remain independent units; their shared source path must
/// still refer to the same exact bytes.
fn unit_pair(
    current: &UnitIdentity<'_>,
    prior: &UnitIdentity<'_>,
    g: &mut RequestGrant<'_>,
) -> Result<(bool, bool)> {
    charge(g, current.id, prior.id)?;
    let mut normalized = *prior;
    normalized.id = current.id;
    let duplicate = current.id == prior.id || same_unit(current, &normalized, g)?;
    // Both Unicode case-fold traversals can inspect the entire paths.
    let extent = sum(
        1,
        sum(
            units(current.source_path.len())?,
            units(prior.source_path.len())?,
        )?,
    )?;
    g.consume_work(extent.checked_mul(4).ok_or_else(overflow)?)?;
    let conflict = (current.source_path == prior.source_path
        && current.source_digest != prior.source_digest)
        || (current.source_path != prior.source_path
            && path_conflict(current.source_path, prior.source_path).is_some());
    Ok((duplicate, conflict))
}
fn check_unit_conflicts<'a>(
    current: &UnitIdentity<'a>,
    others: impl Iterator<Item = (usize, UnitIdentity<'a>)>,
    index: usize,
    r: &mut GateReport<'a, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    let mut duplicate: Option<&str> = None;
    let mut conflict: Option<&str> = None;
    for (i, other) in others {
        if i == index {
            continue;
        }
        let (same, source_conflict) = unit_pair(current, &other, g)?;
        if same && duplicate.is_none_or(|p| other.id < p) {
            duplicate = Some(other.id)
        }
        if source_conflict && conflict.is_none_or(|p| other.id < p) {
            conflict = Some(other.id)
        }
    }
    if let Some(other) = duplicate {
        r.issue(current.id, GateIssue::DuplicateUnit, Some(other), false)?;
    }
    if let Some(other) = conflict {
        r.issue(
            current.id,
            GateIssue::ConflictingUnitSource,
            Some(other),
            false,
        )?;
    }
    Ok(())
}

fn same_edge(a: Edge<'_>, b: Edge<'_>, g: &mut RequestGrant<'_>) -> Result<bool> {
    charge(g, a.from, b.from)?;
    charge(g, a.to, b.to)?;
    Ok(a == b)
}
fn same_root(a: SelectedRoot<'_>, b: SelectedRoot<'_>, g: &mut RequestGrant<'_>) -> Result<bool> {
    charge(g, a.unit, b.unit)?;
    Ok(a == b)
}
fn unit_index(
    actual: &ObservedGraph<'_>,
    id: &str,
    g: &mut RequestGrant<'_>,
) -> Result<Option<usize>> {
    for (i, u) in actual.units.iter().enumerate() {
        charge(g, u.identity.id, id)?;
        if u.identity.id == id {
            return Ok(Some(i));
        }
    }
    Ok(None)
}
fn graph_checks<'a>(
    actual: &ObservedGraph<'a>,
    report: &mut GateReport<'a, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    let n = units(actual.units.len())?;
    let mut links = g.try_retained_vector::<(usize, usize)>(units(actual.edges.len())?)?;
    let mut degree = g.try_retained_vector::<u64>(n)?;
    let mut reachable = g.try_retained_vector::<u8>(n)?; // 1 selected, 2 production; monotone
    for _ in 0..n {
        degree.try_push(0)?;
        reachable.try_push(0)?;
    }
    let incomplete = actual.graph_collection != Observation::Observed;
    for edge in actual.edges {
        let Some(from) = unit_index(actual, edge.from, g)? else {
            report.issue(
                edge.from,
                GateIssue::DanglingEdge,
                Some(edge.to),
                incomplete,
            )?;
            continue;
        };
        let Some(to) = unit_index(actual, edge.to, g)? else {
            report.issue(
                edge.from,
                GateIssue::DanglingEdge,
                Some(edge.to),
                incomplete,
            )?;
            continue;
        };
        degree.as_mut_slice()[to] = sum(degree.as_slice()[to], 1)?;
        links.try_push((from, to))?;
    }
    for root in actual.roots {
        let Some(index) = unit_index(actual, root.unit, g)? else {
            report.issue(root.unit, GateIssue::DanglingRoot, None, incomplete)?;
            continue;
        };
        reachable.as_mut_slice()[index] |= match root.role {
            RootRole::Production => 3,
            RootRole::Verification => 1,
        };
    }
    let mut removed = g.try_retained_vector::<u8>(n)?;
    for _ in 0..n {
        removed.try_push(0)?
    }
    // Kahn over exact selected graph; each successful iteration removes one
    // node. Missing endpoints cannot be repaired by a similar package name.
    let mut count = 0u64;
    while count < n {
        g.consume_work(n)?;
        let node = degree
            .as_slice()
            .iter()
            .enumerate()
            .position(|(i, d)| *d == 0 && removed.as_slice()[i] == 0);
        let Some(node) = node else {
            report.issue("", GateIssue::GraphCycle, None, false)?;
            break;
        };
        removed.as_mut_slice()[node] = 1;
        count = sum(count, 1)?;
        g.consume_work(units(links.as_slice().len())?)?;
        for &(from, to) in links.as_slice() {
            if from == node {
                degree.as_mut_slice()[to] =
                    degree.as_slice()[to].checked_sub(1).ok_or_else(overflow)?;
            }
        }
    }
    // Propagate root reachability to a fixed point. At most two monotone bits
    // per unit change. No runtime reachability for verification-only testkit.
    loop {
        let mut changed = false;
        g.consume_work(sum(1, units(links.as_slice().len())?)?)?;
        for &(from, to) in links.as_slice() {
            let next = reachable.as_slice()[from] | reachable.as_slice()[to];
            if next != reachable.as_slice()[to] {
                reachable.as_mut_slice()[to] = next;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for (i, u) in actual.units.iter().enumerate() {
        g.consume_work(1)?;
        if !incomplete && reachable.as_slice()[i] == 0 {
            report.issue(u.identity.id, GateIssue::UnreachableUnit, None, false)?;
        }
        if reachable.as_slice()[i] & 2 != 0
            && (u.identity.role == UnitRole::VerificationOnly
                || u.identity.package == "samueldb-testkit"
                || matches!(
                    u.identity.kind,
                    TargetKind::IntegrationTest
                        | TargetKind::UnitTest
                        | TargetKind::DocTest
                        | TargetKind::Bench
                ))
        {
            report.issue(
                u.identity.id,
                GateIssue::VerificationInProduction,
                None,
                false,
            )?;
        }
    }
    let links_release = links.release_checked();
    let degree_release = degree.release_checked();
    let reach_release = reachable.release_checked();
    let removed_release = removed.release_checked();
    links_release
        .and(degree_release)
        .and(reach_release)
        .and(removed_release)
}
/// Testkit's specifically approved Rev156 G1-V library/dependency cell.
/// Other units remain independently matched against the approved graph.
fn check_testkit_cell<'a>(
    actual: &ObservedGraph<'a>,
    report: &mut GateReport<'a, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    const EDGES: [&str; 7] = [
        "samueldb-core",
        "samueldb-platform",
        "samueldb-resource",
        "samueldb-storage-memory",
        "samueldb-types",
        "samueldb-numeric",
        "samueldb-error",
    ];
    for unit in actual.units {
        let u = &unit.identity;
        if u.package != "samueldb-testkit" {
            continue;
        }
        if u.role != UnitRole::VerificationOnly
            || u.source_path != "crates/samueldb-testkit/src/lib.rs"
            || !matches!(
                u.kind,
                TargetKind::Library | TargetKind::UnitTest | TargetKind::DocTest
            )
            || u.compilation_target != "x86_64-unknown-linux-gnu"
            || u.edition != "2021"
            || u.features != ["g1-v"]
            || u.default_features_enabled
        {
            report.issue(u.id, GateIssue::TestkitCellMismatch, None, false)?;
        }
        let mut present = [false; 7];
        let mut bad_edge = false;
        for edge in actual.edges {
            charge(g, edge.from, u.id)?;
            if edge.from != u.id {
                continue;
            }
            let Some(index) = unit_index(actual, edge.to, g)? else {
                if actual.graph_collection == Observation::Observed {
                    bad_edge = true;
                }
                continue;
            };
            let target = &actual.units[index].identity;
            let mut selected = None;
            for (j, package) in EDGES.iter().enumerate() {
                charge(g, target.package, package)?;
                if target.package == *package {
                    selected = Some(j);
                    break;
                }
            }
            let declared_owner_path = target
                .source_path
                .strip_prefix("crates/")
                .and_then(|p| p.split_once('/'))
                .is_some_and(|(package, path)| package == target.package && path == "src/lib.rs");
            if edge.kind != EdgeKind::Normal
                || !declared_owner_path
                || target.kind != TargetKind::Library
                || target.role != UnitRole::Runtime
                || target.compilation_target != "x86_64-unknown-linux-gnu"
                || target.edition != "2021"
                || target.features != ["g1-v"]
                || target.default_features_enabled
            {
                bad_edge = true;
            } else if let Some(j) = selected {
                if present[j] {
                    bad_edge = true;
                }
                present[j] = true;
            } else {
                bad_edge = true;
            }
        }
        if bad_edge {
            report.issue(u.id, GateIssue::TestkitCellMismatch, None, false)?;
        }
        for (j, is_present) in present.into_iter().enumerate() {
            if !is_present {
                report.issue(
                    u.id,
                    GateIssue::TestkitCellMismatch,
                    Some(EDGES[j]),
                    actual.graph_collection != Observation::Observed,
                )?;
            }
        }
    }
    Ok(())
}
/// Exact expected-vs-observed selected closure and independent evidence
/// consistency. The report is not executable verification, a trusted review
/// signature, a production safety certificate, or runtime authorization.
pub fn evaluate<'a, 'g>(
    expected: &ExpectedGraph<'a>,
    actual: &ObservedGraph<'a>,
    g: &mut RequestGrant<'g>,
) -> Result<GateReport<'a, 'g>> {
    let total = [
        expected.units.len(),
        actual.units.len(),
        expected.edges.len(),
        actual.edges.len(),
        expected.roots.len(),
        actual.roots.len(),
    ]
    .into_iter()
    .try_fold(0u64, |n, len| sum(n, units(len)?))?;
    let capacity = sum(total.checked_mul(24).ok_or_else(overflow)?, 16)?;
    let mut r = GateReport {
        status: GateStatus::EvidenceConsistent,
        compile: actual.compile,
        observed_units: units(actual.units.len())?,
        observed_edges: units(actual.edges.len())?,
        findings: g.try_retained_vector(capacity)?,
    };
    observation(
        &mut r,
        "",
        expected.plan_review,
        GateIssue::UnapprovedPlan,
        GateIssue::UnapprovedPlan,
    )?;
    if expected.plan_digest == [0; 32] {
        r.issue("", GateIssue::UnapprovedPlan, None, true)?;
    }
    if expected.identity.profile != "g1-v"
        || actual.identity.profile != "g1-v"
        || expected.identity.host != "x86_64-unknown-linux-gnu"
        || expected.identity.target != "x86_64-unknown-linux-gnu"
    {
        r.issue("", GateIssue::UnsupportedProfile, None, false)?;
    }
    observation(
        &mut r,
        "",
        actual.identity_observation,
        GateIssue::MissingTupleEvidence,
        GateIssue::TupleMismatch,
    )?;
    let expected_complete = expected.identity.complete(g)?;
    let actual_complete = actual.identity.complete(g)?;
    if !expected_complete || !actual_complete {
        r.issue("", GateIssue::MissingTupleEvidence, None, true)?;
    }
    if actual.identity_observation == Observation::Observed && actual.identity != expected.identity
    {
        r.issue("", GateIssue::TupleMismatch, None, false)?;
    }
    observation(
        &mut r,
        "",
        actual.trusted_toolchain_review,
        GateIssue::MissingToolchainEvidence,
        GateIssue::TupleMismatch,
    )?;
    observation(
        &mut r,
        "",
        actual.graph_collection,
        GateIssue::MissingGraphEvidence,
        GateIssue::MissingGraphEvidence,
    )?;
    let incomplete = actual.graph_collection != Observation::Observed;
    for (i, wanted) in expected.units.iter().enumerate() {
        if !validate_unit(wanted, g)? {
            r.issue(wanted.id, GateIssue::InvalidUnit, None, false)?;
        }
        check_unit_conflicts(
            wanted,
            expected.units.iter().copied().enumerate(),
            i,
            &mut r,
            g,
        )?;
        let mut found = None;
        for unit in actual.units {
            charge(g, wanted.id, unit.identity.id)?;
            if wanted.id == unit.identity.id {
                found = Some(unit);
                break;
            }
        }
        match found {
            None => r.issue(wanted.id, GateIssue::MissingUnit, None, incomplete)?,
            Some(unit) if !same_unit(wanted, &unit.identity, g)? => {
                r.issue(wanted.id, GateIssue::UnitMismatch, None, false)?
            }
            _ => {}
        }
    }
    for (i, unit) in actual.units.iter().enumerate() {
        if !validate_unit(&unit.identity, g)? {
            r.issue(unit.identity.id, GateIssue::InvalidUnit, None, false)?;
        }
        check_unit_conflicts(
            &unit.identity,
            actual.units.iter().map(|u| u.identity).enumerate(),
            i,
            &mut r,
            g,
        )?;
        let mut found = false;
        for wanted in expected.units {
            charge(g, wanted.id, unit.identity.id)?;
            if wanted.id == unit.identity.id {
                found = true;
                break;
            }
        }
        if !found {
            r.issue(unit.identity.id, GateIssue::UnexpectedUnit, None, false)?;
        }
        review(unit, &mut r)?;
    }
    for (i, &edge) in expected.edges.iter().enumerate() {
        for &prior in &expected.edges[..i] {
            if same_edge(edge, prior, g)? {
                r.issue(edge.from, GateIssue::DuplicateEdge, Some(edge.to), false)?;
                break;
            }
        }
        let mut found = false;
        for &actual_edge in actual.edges {
            if same_edge(edge, actual_edge, g)? {
                found = true;
                break;
            }
        }
        if !found {
            r.issue(edge.from, GateIssue::MissingEdge, Some(edge.to), incomplete)?;
        }
    }
    for (i, &edge) in actual.edges.iter().enumerate() {
        for &prior in &actual.edges[..i] {
            if same_edge(edge, prior, g)? {
                r.issue(edge.from, GateIssue::DuplicateEdge, Some(edge.to), false)?;
                break;
            }
        }
        let mut found = false;
        for &expected_edge in expected.edges {
            if same_edge(edge, expected_edge, g)? {
                found = true;
                break;
            }
        }
        if !found {
            r.issue(edge.from, GateIssue::UnexpectedEdge, Some(edge.to), false)?;
        }
    }
    for (i, &root) in expected.roots.iter().enumerate() {
        for &prior in &expected.roots[..i] {
            charge(g, root.unit, prior.unit)?;
            if root.unit == prior.unit {
                r.issue(root.unit, GateIssue::DuplicateRoot, None, false)?;
                break;
            }
        }
        let mut found = false;
        for &actual_root in actual.roots {
            if same_root(root, actual_root, g)? {
                found = true;
                break;
            }
        }
        if !found {
            r.issue(root.unit, GateIssue::MissingRoot, None, incomplete)?;
        }
    }
    for (i, &root) in actual.roots.iter().enumerate() {
        for &prior in &actual.roots[..i] {
            charge(g, root.unit, prior.unit)?;
            if root.unit == prior.unit {
                r.issue(root.unit, GateIssue::DuplicateRoot, None, false)?;
                break;
            }
        }
        let mut found = false;
        for &expected_root in expected.roots {
            if same_root(root, expected_root, g)? {
                found = true;
                break;
            }
        }
        if !found {
            r.issue(root.unit, GateIssue::UnexpectedRoot, None, false)?;
        }
    }
    if actual.roots.is_empty() {
        r.issue("", GateIssue::MissingRoot, None, incomplete)?;
    }
    check_testkit_cell(actual, &mut r, g)?;
    graph_checks(actual, &mut r, g)?;
    r.finish(g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn identity() -> BuildIdentity<'static> {
        BuildIdentity {
            profile: "g1-v",
            host: "x86_64-unknown-linux-gnu",
            target: "x86_64-unknown-linux-gnu",
            rustc_version: "reviewed-compiler-identity",
            source_tree: [1; 32],
            lock: [2; 32],
            selected_graph: [3; 32],
            rustc_binary: [4; 32],
            cargo_binary: [5; 32],
            trusted_sysroot: [6; 32],
            linker_binary: [7; 32],
            effective_flags: [8; 32],
        }
    }
    fn unit(id: &'static str, role: UnitRole) -> UnitIdentity<'static> {
        UnitIdentity {
            id,
            package: id,
            version: "0.1.0",
            source_digest: [9; 32],
            source_path: "crates/fixture/src/lib.rs",
            kind: TargetKind::Library,
            role,
            compilation_target: "x86_64-unknown-linux-gnu",
            edition: "2021",
            features: &["g1-v"],
            default_features_enabled: false,
        }
    }
    fn review() -> UnitReview {
        UnitReview {
            source_provenance: Observation::Observed,
            independent_source_review: Observation::Observed,
            effective_forbid_unsafe: PolicyObservation::Clear,
            unsafe_rust: PolicyObservation::Clear,
            generated_code: PolicyObservation::Clear,
            native_or_ffi: PolicyObservation::Clear,
            linked_material: PolicyObservation::Clear,
            build_material_review: Observation::Observed,
            expanded_source_review: Observation::Observed,
        }
    }
    fn budget() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 100_000)
            .with(Dimension::RetainedBytes, 100_000)
            .with(Dimension::WorkUnits, 100_000_000)
    }
    fn observe<'a>(
        units: &'a [UnitEvidence<'a>],
        edges: &'a [Edge<'a>],
        roots: &'a [SelectedRoot<'a>],
    ) -> ObservedGraph<'a> {
        ObservedGraph {
            identity: identity(),
            identity_observation: Observation::Observed,
            graph_collection: Observation::Observed,
            trusted_toolchain_review: Observation::Observed,
            compile: Observation::NotRun,
            units,
            edges,
            roots,
        }
    }
    #[test]
    fn matching_plan_cannot_relabel_tests_or_select_foreign_native_target() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let base = unit("selected", UnitRole::Runtime);
        for (kind, role, target, wanted) in [
            (
                TargetKind::Library,
                UnitRole::Runtime,
                "x86_64-unknown-linux-gnu",
                GateStatus::EvidenceConsistent,
            ),
            (
                TargetKind::UnitTest,
                UnitRole::VerificationOnly,
                "x86_64-unknown-linux-gnu",
                GateStatus::EvidenceConsistent,
            ),
            (
                TargetKind::UnitTest,
                UnitRole::Runtime,
                "x86_64-unknown-linux-gnu",
                GateStatus::Failed,
            ),
            (
                TargetKind::IntegrationTest,
                UnitRole::Runtime,
                "x86_64-unknown-linux-gnu",
                GateStatus::Failed,
            ),
            (
                TargetKind::DocTest,
                UnitRole::Runtime,
                "x86_64-unknown-linux-gnu",
                GateStatus::Failed,
            ),
            (
                TargetKind::Bench,
                UnitRole::Runtime,
                "x86_64-unknown-linux-gnu",
                GateStatus::Failed,
            ),
            (
                TargetKind::BuildScript,
                UnitRole::Runtime,
                "x86_64-unknown-linux-gnu",
                GateStatus::Failed,
            ),
            (
                TargetKind::ProcMacro,
                UnitRole::VerificationOnly,
                "x86_64-unknown-linux-gnu",
                GateStatus::Failed,
            ),
            (
                TargetKind::Library,
                UnitRole::Runtime,
                "aarch64-unknown-linux-gnu",
                GateStatus::Failed,
            ),
        ] {
            let selected = UnitIdentity {
                kind,
                role,
                compilation_target: target,
                ..base
            };
            let expected_units = [selected];
            let actual_units = [UnitEvidence {
                identity: selected,
                review: review(),
            }];
            let roots = [SelectedRoot {
                unit: selected.id,
                role: RootRole::Verification,
            }];
            let expected = ExpectedGraph {
                identity: identity(),
                plan_digest: [12; 32],
                plan_review: Observation::Observed,
                units: &expected_units,
                edges: &[],
                roots: &roots,
            };
            let report = evaluate(&expected, &observe(&actual_units, &[], &roots), &mut g).unwrap();
            assert_eq!(report.status, wanted, "{kind:?} {role:?} {target}");
            if wanted == GateStatus::Failed {
                assert!(report
                    .findings()
                    .iter()
                    .any(|f| f.issue == GateIssue::InvalidUnit));
            }
        }
    }
    #[test]
    fn exact_graph_is_not_runtime_or_compile_pass_and_extra_native_fails() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let a = unit("host", UnitRole::Runtime);
        let b = unit("core", UnitRole::Runtime);
        let expected_units = [a, b];
        let expected_edges = [Edge {
            from: "host",
            to: "core",
            kind: EdgeKind::Normal,
        }];
        let roots = [SelectedRoot {
            unit: "host",
            role: RootRole::Production,
        }];
        let expected = ExpectedGraph {
            identity: identity(),
            plan_digest: [12; 32],
            plan_review: Observation::Observed,
            units: &expected_units,
            edges: &expected_edges,
            roots: &roots,
        };
        let actual_units = [
            UnitEvidence {
                identity: a,
                review: review(),
            },
            UnitEvidence {
                identity: b,
                review: review(),
            },
        ];
        let report = evaluate(
            &expected,
            &observe(&actual_units, &expected_edges, &roots),
            &mut g,
        )
        .unwrap();
        assert_eq!(report.status, GateStatus::EvidenceConsistent);
        assert_eq!(report.compile, Observation::NotRun);
        drop(report);
        let mut native = review();
        native.native_or_ffi = PolicyObservation::Prohibited;
        let extra = [
            actual_units[0],
            actual_units[1],
            UnitEvidence {
                identity: unit("native-helper", UnitRole::BuildOnly),
                review: native,
            },
        ];
        let edges = [
            expected_edges[0],
            Edge {
                from: "core",
                to: "native-helper",
                kind: EdgeKind::Build,
            },
        ];
        let bad = evaluate(&expected, &observe(&extra, &edges, &roots), &mut g).unwrap();
        assert_eq!(bad.status, GateStatus::Failed);
        assert!(bad
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::NativeOrFfi && f.unit == "native-helper"));
        assert!(bad
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::UnexpectedEdge));
    }
    #[test]
    fn missing_expansion_and_same_label_different_features_not_pass() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let a = unit("lib", UnitRole::Runtime);
        let units = [a];
        let roots = [SelectedRoot {
            unit: "lib",
            role: RootRole::Production,
        }];
        let expected = ExpectedGraph {
            identity: identity(),
            plan_digest: [12; 32],
            plan_review: Observation::Observed,
            units: &units,
            edges: &[],
            roots: &roots,
        };
        let mut missing = review();
        missing.expanded_source_review = Observation::NotRun;
        let evidence = [UnitEvidence {
            identity: a,
            review: missing,
        }];
        let report = evaluate(&expected, &observe(&evidence, &[], &roots), &mut g).unwrap();
        assert_eq!(report.status, GateStatus::Incomplete);
        assert!(report
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::ExpansionEvidenceMissing));
        drop(report);
        let extra = UnitIdentity {
            features: &["g1-v", "unsafe-optional"],
            ..a
        };
        let changed = [UnitEvidence {
            identity: extra,
            review: review(),
        }];
        assert_eq!(
            evaluate(&expected, &observe(&changed, &[], &roots), &mut g)
                .unwrap()
                .status,
            GateStatus::Failed
        );
    }
    #[test]
    fn production_cannot_reach_verification_only_unit() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let a = unit("host", UnitRole::Runtime);
        let b = unit("testkit", UnitRole::VerificationOnly);
        let units = [a, b];
        let edges = [Edge {
            from: "host",
            to: "testkit",
            kind: EdgeKind::Normal,
        }];
        let roots = [SelectedRoot {
            unit: "host",
            role: RootRole::Production,
        }];
        let expected = ExpectedGraph {
            identity: identity(),
            plan_digest: [12; 32],
            plan_review: Observation::Observed,
            units: &units,
            edges: &edges,
            roots: &roots,
        };
        let evidence = [
            UnitEvidence {
                identity: a,
                review: review(),
            },
            UnitEvidence {
                identity: b,
                review: review(),
            },
        ];
        let result = evaluate(&expected, &observe(&evidence, &edges, &roots), &mut g).unwrap();
        assert_eq!(result.status, GateStatus::Failed);
        assert!(result
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::VerificationInProduction));
    }
    #[test]
    fn exact_testkit_owner_cell_rejects_extra_build_edge_even_if_expected() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let owner = UnitIdentity {
            source_path: "crates/samueldb-testkit/src/lib.rs",
            ..unit("samueldb-testkit", UnitRole::VerificationOnly)
        };
        let packages = [
            "samueldb-core",
            "samueldb-platform",
            "samueldb-resource",
            "samueldb-storage-memory",
            "samueldb-types",
            "samueldb-numeric",
            "samueldb-error",
        ];
        let mut identities = [owner; 8];
        let mut evidence = [UnitEvidence {
            identity: owner,
            review: review(),
        }; 8];
        let mut edges = [Edge {
            from: owner.id,
            to: packages[0],
            kind: EdgeKind::Normal,
        }; 7];
        for (i, package) in packages.into_iter().enumerate() {
            let paths = [
                "crates/samueldb-core/src/lib.rs",
                "crates/samueldb-platform/src/lib.rs",
                "crates/samueldb-resource/src/lib.rs",
                "crates/samueldb-storage-memory/src/lib.rs",
                "crates/samueldb-types/src/lib.rs",
                "crates/samueldb-numeric/src/lib.rs",
                "crates/samueldb-error/src/lib.rs",
            ];
            identities[i + 1] = UnitIdentity {
                source_path: paths[i],
                ..unit(package, UnitRole::Runtime)
            };
            evidence[i + 1].identity = identities[i + 1];
            edges[i].to = package;
        }
        let roots = [SelectedRoot {
            unit: owner.id,
            role: RootRole::Verification,
        }];
        let expected = ExpectedGraph {
            identity: identity(),
            plan_digest: [12; 32],
            plan_review: Observation::Observed,
            units: &identities,
            edges: &edges,
            roots: &roots,
        };
        let report = evaluate(&expected, &observe(&evidence, &edges, &roots), &mut g).unwrap();
        assert_eq!(report.status, GateStatus::EvidenceConsistent);
        drop(report);
        let mut changed = edges;
        changed[6].kind = EdgeKind::Build;
        let expected = ExpectedGraph {
            edges: &changed,
            ..expected
        };
        let report = evaluate(&expected, &observe(&evidence, &changed, &roots), &mut g).unwrap();
        assert_eq!(report.status, GateStatus::Failed);
        assert!(report
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::TestkitCellMismatch));
        drop(report);
        // Same seven package labels and feature sets, but the first edge
        // targets a binary rather than its exact approved owner library.
        let mut wrong_identities = identities;
        let mut wrong_evidence = evidence;
        wrong_identities[1].kind = TargetKind::Binary;
        wrong_evidence[1].identity = wrong_identities[1];
        let expected = ExpectedGraph {
            units: &wrong_identities,
            edges: &edges,
            ..expected
        };
        let report =
            evaluate(&expected, &observe(&wrong_evidence, &edges, &roots), &mut g).unwrap();
        assert_eq!(report.status, GateStatus::Failed);
        assert!(report
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::TestkitCellMismatch));
    }
    #[test]
    fn semantic_unit_alias_and_conflicting_source_cannot_be_approved_by_matching_lists() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let a = unit("unit-a", UnitRole::Runtime);
        let alias = UnitIdentity { id: "unit-b", ..a };
        let roots = [
            SelectedRoot {
                unit: a.id,
                role: RootRole::Production,
            },
            SelectedRoot {
                unit: alias.id,
                role: RootRole::Production,
            },
        ];
        let units = [a, alias];
        let evidence = [
            UnitEvidence {
                identity: a,
                review: review(),
            },
            UnitEvidence {
                identity: alias,
                review: review(),
            },
        ];
        let expected = ExpectedGraph {
            identity: identity(),
            plan_digest: [12; 32],
            plan_review: Observation::Observed,
            units: &units,
            edges: &[],
            roots: &roots,
        };
        let result = evaluate(&expected, &observe(&evidence, &[], &roots), &mut g).unwrap();
        assert_eq!(result.status, GateStatus::Failed);
        assert!(result
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::DuplicateUnit && f.related == Some(alias.id)));
        drop(result);
        let different = UnitIdentity {
            id: "unit-b",
            source_digest: [10; 32],
            ..a
        };
        let units = [a, different];
        let evidence = [
            UnitEvidence {
                identity: a,
                review: review(),
            },
            UnitEvidence {
                identity: different,
                review: review(),
            },
        ];
        let expected = ExpectedGraph {
            units: &units,
            ..expected
        };
        let result = evaluate(&expected, &observe(&evidence, &[], &roots), &mut g).unwrap();
        assert_eq!(result.status, GateStatus::Failed);
        assert!(result
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::ConflictingUnitSource));
    }
    #[test]
    fn partial_graph_cannot_hide_proved_verification_path_or_duplicate_root() {
        let ledger = ResourceLedger::new(budget());
        let mut g = ledger.admit(Estimate::known(budget())).unwrap();
        let a = unit("host", UnitRole::Runtime);
        let b = unit("testkit", UnitRole::VerificationOnly);
        let units = [a, b];
        let edges = [Edge {
            from: "host",
            to: "testkit",
            kind: EdgeKind::Normal,
        }];
        let roots = [
            SelectedRoot {
                unit: "host",
                role: RootRole::Production,
            },
            SelectedRoot {
                unit: "host",
                role: RootRole::Verification,
            },
        ];
        let expected = ExpectedGraph {
            identity: identity(),
            plan_digest: [12; 32],
            plan_review: Observation::Observed,
            units: &units,
            edges: &edges,
            roots: &roots,
        };
        let evidence = [
            UnitEvidence {
                identity: a,
                review: review(),
            },
            UnitEvidence {
                identity: b,
                review: review(),
            },
        ];
        let mut partial = observe(&evidence, &edges, &roots);
        partial.graph_collection = Observation::Blocked;
        let report = evaluate(&expected, &partial, &mut g).unwrap();
        assert_eq!(report.status, GateStatus::Failed);
        assert!(report
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::VerificationInProduction));
        assert!(report
            .findings()
            .iter()
            .any(|f| f.issue == GateIssue::DuplicateRoot));
    }
}
