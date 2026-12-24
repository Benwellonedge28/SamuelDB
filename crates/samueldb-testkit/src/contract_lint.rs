//! Exact sibling companion inventory and atomic proposed path-change audit.
//! This module validates supplied repository observations; it does not discover
//! files, parse Cargo, prove links/semantics, or certify any release/build.
use samueldb_error::{G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};

pub type Digest = [u8; 32];

/// Result of an independent input collector/reviewer, not a command runner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observation {
    Observed,
    NotRun,
    Blocked,
    Failed,
}
/// A complete independently collected exact path is distinct from an alias,
/// symlink or unobserved repository object. Hash is of actual pinned bytes.
#[derive(Clone, Copy, Debug)]
pub struct PathEvidence<'a> {
    pub path: &'a str,
    pub resolved_path: &'a str,
    pub digest: Digest,
    pub regular_file: Observation,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompanionRole {
    Active,
    /// A reviewed planned source, not an active source or runtime credit.
    PlannedDesign,
    /// An expressly documented historical/trace-only role.
    RetiredTrace,
}
#[derive(Clone, Copy, Debug)]
pub struct CompanionEvidence<'a> {
    pub file: PathEvidence<'a>,
    pub declared_source: &'a str,
    pub role: CompanionRole,
    /// Exact approving owner-document path for non-active roles.
    pub inactive_basis: Option<&'a str>,
    pub basis_review: Observation,
}
#[derive(Clone, Copy, Debug)]
pub struct ReferenceEvidence<'a> {
    pub from: &'a str,
    pub target: &'a str,
    /// Independent reference/anchor resolution, not just target basename.
    pub resolution: Observation,
}
#[derive(Clone, Copy, Debug)]
pub struct Inventory<'a> {
    pub source_tree: Digest,
    pub selected_target_graph: Digest,
    pub collection: Observation,
    pub sources: &'a [PathEvidence<'a>],
    pub companions: &'a [CompanionEvidence<'a>],
    pub references: &'a [ReferenceEvidence<'a>],
}
#[derive(Clone, Copy, Debug)]
pub struct PairRename<'a> {
    pub old_source: &'a str,
    pub new_source: &'a str,
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum FindingKind {
    UnobservedInventory,
    InvalidPath,
    Alias,
    MissingFileEvidence,
    DuplicatePath,
    CaseCollision,
    FileDirectoryCollision,
    InvalidSourceRole,
    InvalidCompanionRole,
    MissingCompanion,
    OrphanActiveCompanion,
    UnreviewedInactiveBasis,
    MissingReference,
    UnobservedReference,
    BaseMismatch,
    InvalidRename,
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Finding<'a> {
    pub path: &'a str,
    pub kind: FindingKind,
    pub related: Option<&'a str>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoverageStatus {
    ExactPairs,
    Incomplete,
    Failed,
}
pub struct CoverageReport<'a, 'g> {
    pub source_count: u64,
    pub companion_count: u64,
    pub exact_active_pairs: u64,
    pub planned_designs: u64,
    pub retired_traces: u64,
    pub changed_pairs: u64,
    pub status: CoverageStatus,
    findings: ChargedBuffer<'g, Vec<Finding<'a>>>,
}
impl<'a> CoverageReport<'a, '_> {
    pub fn findings(&self) -> &[Finding<'a>] {
        self.findings.as_slice()
    }
}

fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| overflow())
}
fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(overflow)
}

/// Reject noncanonical relative path syntax. Canonical filesystem identity and
/// normalization/alias checks remain the independent collector's obligation.
pub(crate) fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains(['\\', ':'])
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}
fn pair(source: &str, companion: &str) -> bool {
    source
        .strip_suffix(".rs")
        .zip(companion.strip_suffix(".contract.md"))
        .is_some_and(|(a, b)| a == b)
}
fn folded_eq(a: &str, b: &str) -> bool {
    // The native collector still owns filesystem/Unicode normalization
    // evidence. Both Unicode case directions detect more collisions than
    // ASCII/lowercase alone (e.g. final sigma and sharp-s expansion).
    a.chars()
        .flat_map(char::to_lowercase)
        .eq(b.chars().flat_map(char::to_lowercase))
        || a.chars()
            .flat_map(char::to_uppercase)
            .eq(b.chars().flat_map(char::to_uppercase))
}
pub(crate) fn path_conflict(a: &str, b: &str) -> Option<FindingKind> {
    if a == b {
        return Some(FindingKind::DuplicatePath);
    }
    let mut aa = a.split('/');
    let mut bb = b.split('/');
    loop {
        match (aa.next(), bb.next()) {
            (Some(x), Some(y)) if x == y => {}
            // A directory alias is a collision even when the leaf differs.
            (Some(x), Some(y)) if folded_eq(x, y) => return Some(FindingKind::CaseCollision),
            (Some(_), Some(_)) => return None,
            (None, Some(_)) | (Some(_), None) => return Some(FindingKind::FileDirectoryCollision),
            (None, None) => return None,
        }
    }
}
fn paths<'r, 'a>(i: &'r Inventory<'a>) -> impl Iterator<Item = PathEvidence<'a>> + Clone + 'r {
    i.sources
        .iter()
        .copied()
        .chain(i.companions.iter().map(|c| c.file))
}
fn eligible_path(f: PathEvidence<'_>, i: &Inventory<'_>, g: &mut RequestGrant<'_>) -> Result<bool> {
    if i.collection != Observation::Observed
        || i.source_tree == [0; 32]
        || i.selected_target_graph == [0; 32]
        || !valid_path(f.path)
        || f.path != f.resolved_path
        || f.regular_file != Observation::Observed
        || f.digest == [0; 32]
    {
        return Ok(false);
    }
    let mut seen = false;
    for other in paths(i) {
        charge_compare(g, f.path, other.path)?;
        if f.path == other.path {
            if seen {
                return Ok(false);
            }
            seen = true;
        } else if path_conflict(f.path, other.path).is_some() {
            return Ok(false);
        }
        if other.resolved_path != other.path {
            charge_compare(g, f.path, other.resolved_path)?;
            if path_conflict(f.path, other.resolved_path).is_some() {
                return Ok(false);
            }
        }
    }
    Ok(seen)
}
fn charge_compare(g: &mut RequestGrant<'_>, a: &str, b: &str) -> Result<()> {
    let extent = add(1, add(units(a.len())?, units(b.len())?)?)?;
    g.consume_work(extent.checked_mul(4).ok_or_else(overflow)?)
}
impl<'a, 'g> CoverageReport<'a, 'g> {
    fn new(capacity: u64, g: &mut RequestGrant<'g>) -> Result<Self> {
        Ok(Self {
            source_count: 0,
            companion_count: 0,
            exact_active_pairs: 0,
            planned_designs: 0,
            retired_traces: 0,
            changed_pairs: 0,
            status: CoverageStatus::ExactPairs,
            findings: g.try_retained_vector(capacity)?,
        })
    }
    fn issue(
        &mut self,
        path: &'a str,
        kind: FindingKind,
        related: Option<&'a str>,
        incomplete: bool,
    ) -> Result<()> {
        if !incomplete {
            self.status = CoverageStatus::Failed;
        } else if self.status == CoverageStatus::ExactPairs {
            self.status = CoverageStatus::Incomplete;
        }
        self.findings.try_push(Finding {
            path,
            kind,
            related,
        })
    }
    fn finish(mut self, g: &mut RequestGrant<'_>) -> Result<Self> {
        let n = units(self.findings.as_slice().len())?;
        // Independent bounded deterministic order, even when input paths are
        // enumerated differently. The unstable slice sort allocates no heap.
        let maximum = self.findings.as_slice().iter().try_fold(0u64, |m, f| {
            Ok::<u64, G1vError>(m.max(add(
                units(f.path.len())?,
                units(f.related.map_or(0, str::len))?,
            )?))
        })?;
        g.consume_work(
            n.checked_mul(n)
                .and_then(|w| w.checked_mul(maximum.checked_add(1)?))
                .ok_or_else(overflow)?,
        )?;
        self.findings.as_mut_slice().sort_unstable();
        Ok(self)
    }
}
fn capacity(i: &Inventory<'_>) -> Result<u64> {
    let paths = add(units(i.sources.len())?, units(i.companions.len())?)?;
    // Each entry emits bounded distinct diagnostic kinds; collision groups
    // report every implicated path and one deterministic counterpart, rather
    // than allocating the quadratic cross-product of aliases.
    paths
        .checked_mul(12)
        .and_then(|n| n.checked_add(u64::try_from(i.references.len()).ok()?))
        .and_then(|n| n.checked_add(2))
        .ok_or_else(overflow)
}
fn inspect_path<'a>(
    f: &PathEvidence<'a>,
    out: &mut CoverageReport<'a, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    charge_compare(g, f.path, f.resolved_path)?;
    if !valid_path(f.path) || !valid_path(f.resolved_path) {
        out.issue(f.path, FindingKind::InvalidPath, None, false)?;
    }
    if f.path != f.resolved_path {
        out.issue(f.path, FindingKind::Alias, Some(f.resolved_path), false)?;
    }
    if f.regular_file != Observation::Observed || f.digest == [0; 32] {
        out.issue(
            f.path,
            FindingKind::MissingFileEvidence,
            None,
            f.regular_file != Observation::Failed,
        )?;
    }
    Ok(())
}
fn inspect<'a>(
    i: &Inventory<'a>,
    out: &mut CoverageReport<'a, '_>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    if i.collection != Observation::Observed
        || i.source_tree == [0; 32]
        || i.selected_target_graph == [0; 32]
    {
        out.issue(
            "",
            FindingKind::UnobservedInventory,
            None,
            i.collection != Observation::Failed,
        )?;
    }
    out.source_count = units(i.sources.len())?;
    out.companion_count = units(i.companions.len())?;
    let path_names = paths(i).map(|f| f.path);
    for (n, path) in path_names.clone().enumerate() {
        let mut duplicate = false;
        let mut case_related: Option<&str> = None;
        let mut prefix_related: Option<&str> = None;
        for (m, other) in path_names.clone().enumerate() {
            if n == m {
                continue;
            }
            charge_compare(g, path, other)?;
            match path_conflict(path, other) {
                Some(FindingKind::DuplicatePath) => duplicate = true,
                Some(FindingKind::CaseCollision) if case_related.is_none_or(|r| other < r) => {
                    case_related = Some(other)
                }
                Some(FindingKind::FileDirectoryCollision)
                    if prefix_related.is_none_or(|r| other < r) =>
                {
                    prefix_related = Some(other)
                }
                _ => {}
            }
        }
        if duplicate {
            out.issue(path, FindingKind::DuplicatePath, Some(path), false)?;
        }
        if let Some(other) = case_related {
            out.issue(path, FindingKind::CaseCollision, Some(other), false)?;
        }
        if let Some(other) = prefix_related {
            out.issue(
                path,
                FindingKind::FileDirectoryCollision,
                Some(other),
                false,
            )?;
        }
    }
    for source in i.sources {
        inspect_path(source, out, g)?;
        if !source.path.ends_with(".rs") {
            out.issue(source.path, FindingKind::InvalidSourceRole, None, false)?;
            continue;
        }
        let mut hits = 0u64;
        let mut matching = None;
        for companion in i.companions {
            charge_compare(g, source.path, companion.file.path)?;
            if companion.role == CompanionRole::Active
                && pair(source.path, companion.file.path)
                && source.path == companion.declared_source
            {
                hits = add(hits, 1)?;
                matching = Some(companion.file);
            }
        }
        if hits == 1 {
            if eligible_path(*source, i, g)? && eligible_path(matching.ok_or_else(overflow)?, i, g)?
            {
                out.exact_active_pairs = add(out.exact_active_pairs, 1)?;
            }
        } else {
            out.issue(source.path, FindingKind::MissingCompanion, None, false)?;
        }
    }
    for c in i.companions {
        inspect_path(&c.file, out, g)?;
        charge_compare(g, c.file.path, c.declared_source)?;
        if !pair(c.declared_source, c.file.path) || !valid_path(c.declared_source) {
            out.issue(
                c.file.path,
                FindingKind::InvalidCompanionRole,
                Some(c.declared_source),
                false,
            )?;
        }
        let mut active = false;
        for source in i.sources {
            charge_compare(g, source.path, c.declared_source)?;
            if source.path == c.declared_source {
                active = true;
            }
        }
        match c.role {
            CompanionRole::Active if !active => out.issue(
                c.file.path,
                FindingKind::OrphanActiveCompanion,
                Some(c.declared_source),
                false,
            )?,
            CompanionRole::Active => {}
            role => {
                if active {
                    out.issue(
                        c.file.path,
                        FindingKind::InvalidCompanionRole,
                        Some(c.declared_source),
                        false,
                    )?;
                }
                let review_ok = c
                    .inactive_basis
                    .is_some_and(|path| valid_path(path) && path.ends_with(".md"))
                    && c.basis_review == Observation::Observed;
                if !review_ok {
                    out.issue(
                        c.file.path,
                        FindingKind::UnreviewedInactiveBasis,
                        c.inactive_basis,
                        c.basis_review != Observation::Failed,
                    )?;
                }
                if !active
                    && review_ok
                    && pair(c.declared_source, c.file.path)
                    && eligible_path(c.file, i, g)?
                {
                    if role == CompanionRole::PlannedDesign {
                        out.planned_designs = add(out.planned_designs, 1)?;
                    } else {
                        out.retired_traces = add(out.retired_traces, 1)?;
                    }
                }
            }
        }
    }
    for link in i.references {
        charge_compare(g, link.from, link.target)?;
        if !valid_path(link.from)
            || link.target.is_empty()
            || link.target.chars().any(char::is_control)
        {
            out.issue(
                link.from,
                FindingKind::MissingReference,
                Some(link.target),
                false,
            )?;
            continue;
        }
        match link.resolution {
            Observation::Observed => {}
            Observation::Failed => out.issue(
                link.from,
                FindingKind::MissingReference,
                Some(link.target),
                false,
            )?,
            _ => out.issue(
                link.from,
                FindingKind::UnobservedReference,
                Some(link.target),
                true,
            )?,
        }
    }
    Ok(())
}
/// Check exact paths and observed references, not semantic or executable proof.
pub fn lint_inventory<'a, 'g>(
    i: &Inventory<'a>,
    g: &mut RequestGrant<'g>,
) -> Result<CoverageReport<'a, 'g>> {
    let mut out = CoverageReport::new(capacity(i)?, g)?;
    inspect(i, &mut out, g)?;
    out.finish(g)
}
fn has_source(i: &Inventory<'_>, name: &str, g: &mut RequestGrant<'_>) -> Result<bool> {
    for s in i.sources {
        charge_compare(g, s.path, name)?;
        if s.path == name {
            return Ok(true);
        }
    }
    Ok(false)
}
fn active_companion<'a>(
    i: &Inventory<'a>,
    name: &str,
    g: &mut RequestGrant<'_>,
) -> Result<Option<CompanionEvidence<'a>>> {
    for c in i.companions {
        charge_compare(g, c.declared_source, name)?;
        if c.role == CompanionRole::Active && c.declared_source == name && pair(name, c.file.path) {
            return Ok(Some(*c));
        }
    }
    Ok(None)
}
/// Compare the exact before/after inventories of one proposed atomic diff.
/// A source may be newly implemented against a pre-existing reviewed design;
/// changed pair counts do not assert that its semantics have been reviewed.
pub fn lint_diff<'a, 'g>(
    expected_base: Digest,
    before: &Inventory<'a>,
    after: &Inventory<'a>,
    renames: &[PairRename<'a>],
    g: &mut RequestGrant<'g>,
) -> Result<CoverageReport<'a, 'g>> {
    let extra = add(
        add(units(renames.len())?, units(after.companions.len())?)?,
        1,
    )?;
    let mut out = CoverageReport::new(add(capacity(after)?, extra)?, g)?;
    inspect(after, &mut out, g)?;
    let baseline = lint_inventory(before, g)?;
    let base_status = baseline.status;
    baseline.findings.release_checked()?;
    if before.source_tree != expected_base || base_status != CoverageStatus::ExactPairs {
        out.issue(
            "",
            FindingKind::BaseMismatch,
            None,
            base_status == CoverageStatus::Incomplete && before.source_tree == expected_base,
        )?;
    }
    for old in before.sources {
        if !has_source(after, old.path, g)? {
            for c in after.companions {
                charge_compare(g, c.declared_source, old.path)?;
                if c.declared_source == old.path && c.role == CompanionRole::PlannedDesign {
                    // Previously active source is now absent: a planned-only
                    // label cannot quietly erase that abandoned active pair.
                    out.issue(
                        c.file.path,
                        FindingKind::OrphanActiveCompanion,
                        Some(old.path),
                        false,
                    )?;
                }
            }
        }
    }
    for s in after.sources {
        let mut prior = None;
        for old in before.sources {
            charge_compare(g, s.path, old.path)?;
            if old.path == s.path {
                prior = Some(old.digest);
                break;
            }
        }
        let prev_comp = active_companion(before, s.path, g)?.map(|c| c.file.digest);
        let next_comp = active_companion(after, s.path, g)?.map(|c| c.file.digest);
        if prior != Some(s.digest) || prev_comp != next_comp {
            if let Some(c) = active_companion(after, s.path, g)? {
                if eligible_path(*s, after, g)? && eligible_path(c.file, after, g)? {
                    out.changed_pairs = add(out.changed_pairs, 1)?;
                }
            }
        }
    }
    for (index, rename) in renames.iter().enumerate() {
        charge_compare(g, rename.old_source, rename.new_source)?;
        let mut ambiguous = false;
        for (other_index, other) in renames.iter().enumerate() {
            if index == other_index {
                continue;
            }
            charge_compare(g, rename.old_source, other.old_source)?;
            charge_compare(g, rename.new_source, other.new_source)?;
            if rename.old_source == other.old_source || rename.new_source == other.new_source {
                ambiguous = true;
            }
        }
        let matched = !ambiguous
            && rename.old_source != rename.new_source
            && has_source(before, rename.old_source, g)?
            && !has_source(before, rename.new_source, g)?
            && !has_source(after, rename.old_source, g)?
            && has_source(after, rename.new_source, g)?
            && active_companion(before, rename.old_source, g)?.is_some()
            && active_companion(after, rename.old_source, g)?.is_none()
            && active_companion(after, rename.new_source, g)?.is_some();
        if !matched {
            out.issue(
                rename.old_source,
                FindingKind::InvalidRename,
                Some(rename.new_source),
                false,
            )?;
        }
    }
    out.finish(g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    fn ledger() -> ResourceLedger {
        ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 100_000)
                .with(Dimension::RetainedBytes, 100_000)
                .with(Dimension::WorkUnits, 100_000_000),
        )
    }
    fn file(path: &str) -> PathEvidence<'_> {
        PathEvidence {
            path,
            resolved_path: path,
            digest: [1; 32],
            regular_file: Observation::Observed,
        }
    }
    fn companion<'a>(path: &'a str, source: &'a str) -> CompanionEvidence<'a> {
        CompanionEvidence {
            file: file(path),
            declared_source: source,
            role: CompanionRole::Active,
            inactive_basis: None,
            basis_review: Observation::NotRun,
        }
    }
    fn inventory<'a>(
        sources: &'a [PathEvidence<'a>],
        companions: &'a [CompanionEvidence<'a>],
    ) -> Inventory<'a> {
        Inventory {
            source_tree: [2; 32],
            selected_target_graph: [3; 32],
            collection: Observation::Observed,
            sources,
            companions,
            references: &[],
        }
    }
    #[test]
    fn same_count_wrong_sibling_and_collision_fail() {
        let l = ledger();
        let mut g = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 100_000)
                    .with(Dimension::RetainedBytes, 100_000)
                    .with(Dimension::WorkUnits, 100_000_000),
            ))
            .unwrap();
        let sources = [file("crate/src/lib.rs"), file("crate/build.rs")];
        let wrong = [
            companion("crate/src/lib.contract.md", "crate/src/lib.rs"),
            companion("crate/Build.contract.md", "crate/Build.rs"),
        ];
        let report = lint_inventory(&inventory(&sources, &wrong), &mut g).unwrap();
        assert_eq!(report.status, CoverageStatus::Failed);
        assert!(report
            .findings()
            .iter()
            .any(|f| f.path == "crate/build.rs" && f.kind == FindingKind::MissingCompanion));
        assert!(report
            .findings()
            .iter()
            .any(|f| f.path == "crate/Build.contract.md"
                && f.kind == FindingKind::OrphanActiveCompanion));
        drop(report);
        let exact = [
            companion("crate/src/lib.contract.md", "crate/src/lib.rs"),
            companion("crate/build.contract.md", "crate/build.rs"),
        ];
        assert_eq!(
            lint_inventory(&inventory(&sources, &exact), &mut g)
                .unwrap()
                .status,
            CoverageStatus::ExactPairs
        );
        let collision = [exact[0], exact[1], wrong[1]];
        assert!(lint_inventory(&inventory(&sources, &collision), &mut g)
            .unwrap()
            .findings()
            .iter()
            .any(|f| f.kind == FindingKind::CaseCollision));
    }
    #[test]
    fn matched_rename_and_unmoved_companion() {
        let l = ledger();
        let mut g = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 100_000)
                    .with(Dimension::RetainedBytes, 100_000)
                    .with(Dimension::WorkUnits, 100_000_000),
            ))
            .unwrap();
        let old = [file("tests/old.rs")];
        let old_docs = [companion("tests/old.contract.md", "tests/old.rs")];
        let new = [file("tests/new.rs")];
        let new_docs = [companion("tests/new.contract.md", "tests/new.rs")];
        let change = [PairRename {
            old_source: "tests/old.rs",
            new_source: "tests/new.rs",
        }];
        let before = inventory(&old, &old_docs);
        let report = lint_diff(
            [2; 32],
            &before,
            &inventory(&new, &new_docs),
            &change,
            &mut g,
        )
        .unwrap();
        assert_eq!(report.status, CoverageStatus::ExactPairs);
        assert_eq!(report.changed_pairs, 1);
        drop(report);
        let bad = lint_diff(
            [2; 32],
            &before,
            &inventory(&new, &old_docs),
            &change,
            &mut g,
        )
        .unwrap();
        for kind in [
            FindingKind::MissingCompanion,
            FindingKind::OrphanActiveCompanion,
            FindingKind::InvalidRename,
        ] {
            assert!(bad.findings().iter().any(|f| f.kind == kind));
        }
    }
    #[test]
    fn explicit_retirement_is_not_active_credit_and_alias_is_rejected() {
        let l = ledger();
        let mut g = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 100_000)
                    .with(Dimension::RetainedBytes, 100_000)
                    .with(Dimension::WorkUnits, 100_000_000),
            ))
            .unwrap();
        let sources = [file("sdk/lib.rs")];
        let docs = [companion("sdk/lib.contract.md", "sdk/lib.rs")];
        let before = inventory(&sources, &docs);
        let retired = [CompanionEvidence {
            role: CompanionRole::RetiredTrace,
            inactive_basis: Some("sdk/RETIRE.md"),
            basis_review: Observation::Observed,
            ..docs[0]
        }];
        let report = lint_diff([2; 32], &before, &inventory(&[], &retired), &[], &mut g).unwrap();
        assert_eq!(report.status, CoverageStatus::ExactPairs);
        assert_eq!(report.exact_active_pairs, 0);
        assert_eq!(report.retired_traces, 1);
        drop(report);
        let planned = [CompanionEvidence {
            role: CompanionRole::PlannedDesign,
            ..retired[0]
        }];
        assert_eq!(
            lint_diff([2; 32], &before, &inventory(&[], &planned), &[], &mut g)
                .unwrap()
                .status,
            CoverageStatus::Failed
        );
        let alias = [PathEvidence {
            resolved_path: "sdk/else.rs",
            ..sources[0]
        }];
        assert!(lint_inventory(&inventory(&alias, &docs), &mut g)
            .unwrap()
            .findings()
            .iter()
            .any(|f| f.kind == FindingKind::Alias));
    }
    #[test]
    fn directory_alias_prefix_and_unobserved_pairs_never_receive_credit() {
        let l = ledger();
        let mut g = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 100_000)
                    .with(Dimension::RetainedBytes, 100_000)
                    .with(Dimension::WorkUnits, 100_000_000),
            ))
            .unwrap();
        let sources = [file("crates/Foo/src/a.rs"), file("crates/foo/src/b.rs")];
        let docs = [
            companion("crates/Foo/src/a.contract.md", "crates/Foo/src/a.rs"),
            companion("crates/foo/src/b.contract.md", "crates/foo/src/b.rs"),
        ];
        let report = lint_inventory(&inventory(&sources, &docs), &mut g).unwrap();
        assert_eq!(report.status, CoverageStatus::Failed);
        assert_eq!(report.exact_active_pairs, 0);
        assert!(report
            .findings()
            .iter()
            .any(|f| f.kind == FindingKind::CaseCollision));
        drop(report);
        let sources = [file("a.rs"), file("a.rs/sub.rs")];
        let docs = [
            companion("a.contract.md", "a.rs"),
            companion("a.rs/sub.contract.md", "a.rs/sub.rs"),
        ];
        let report = lint_inventory(&inventory(&sources, &docs), &mut g).unwrap();
        assert_eq!(report.exact_active_pairs, 0);
        assert!(report
            .findings()
            .iter()
            .any(|f| f.kind == FindingKind::FileDirectoryCollision));
        drop(report);
        let sources = [file("a.rs"), file("a.rs")];
        let report = lint_inventory(&inventory(&sources, &docs[..1]), &mut g).unwrap();
        assert_eq!(report.exact_active_pairs, 0);
        assert!(report
            .findings()
            .iter()
            .any(|f| f.kind == FindingKind::DuplicatePath));
        drop(report);
        let sources = [PathEvidence {
            regular_file: Observation::NotRun,
            ..file("a.rs")
        }];
        let report = lint_inventory(&inventory(&sources, &docs[..1]), &mut g).unwrap();
        assert_eq!(report.status, CoverageStatus::Incomplete);
        assert_eq!(report.exact_active_pairs, 0);
        drop(report);
        let sources = [PathEvidence {
            resolved_path: "b.rs",
            ..file("a.rs")
        }];
        let report = lint_inventory(&inventory(&sources, &docs[..1]), &mut g).unwrap();
        assert_eq!(report.status, CoverageStatus::Failed);
        assert_eq!(report.exact_active_pairs, 0);
        drop(report);
        let sources = [file("a.rs")];
        let mut missing = inventory(&sources, &docs[..1]);
        missing.collection = Observation::Blocked;
        let report = lint_inventory(&missing, &mut g).unwrap();
        assert_eq!(report.status, CoverageStatus::Incomplete);
        assert_eq!(report.exact_active_pairs, 0);
    }
    #[test]
    fn duplicate_or_one_to_many_rename_is_not_atomic_evidence() {
        let l = ledger();
        let mut g = l
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 100_000)
                    .with(Dimension::RetainedBytes, 100_000)
                    .with(Dimension::WorkUnits, 100_000_000),
            ))
            .unwrap();
        let old = [file("tests/old.rs")];
        let old_docs = [companion("tests/old.contract.md", "tests/old.rs")];
        let new = [file("tests/one.rs"), file("tests/two.rs")];
        let new_docs = [
            companion("tests/one.contract.md", "tests/one.rs"),
            companion("tests/two.contract.md", "tests/two.rs"),
        ];
        let before = inventory(&old, &old_docs);
        let after = inventory(&new, &new_docs);
        for changes in [
            [
                PairRename {
                    old_source: "tests/old.rs",
                    new_source: "tests/one.rs",
                },
                PairRename {
                    old_source: "tests/old.rs",
                    new_source: "tests/two.rs",
                },
            ],
            [
                PairRename {
                    old_source: "tests/old.rs",
                    new_source: "tests/one.rs",
                },
                PairRename {
                    old_source: "tests/old.rs",
                    new_source: "tests/one.rs",
                },
            ],
        ] {
            let result = lint_diff([2; 32], &before, &after, &changes, &mut g).unwrap();
            assert_eq!(result.status, CoverageStatus::Failed);
            assert_eq!(
                result
                    .findings()
                    .iter()
                    .filter(|f| f.kind == FindingKind::InvalidRename)
                    .count(),
                2
            );
        }
    }
}
