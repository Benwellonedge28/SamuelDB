---
document_id: "SDB-DOC-60FC1A0042B09450F170"
title: "Rust contract: crates/samueldb-migration/src/branch_merge.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/branch_merge.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/branch_merge.contract.md"
implementation_path: "crates/samueldb-migration/src/branch_merge.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-60FC1A0042B09450F170-813FFB0E44","REQ-60FC1A0042B09450F170-6D2BA34116","REQ-60FC1A0042B09450F170-R154-01","REQ-60FC1A0042B09450F170-R154-02","REQ-60FC1A0042B09450F170-R193-01","REQ-60FC1A0042B09450F170-R195-01","REQ-60FC1A0042B09450F170-R196-01","REQ-60FC1A0042B09450F170-R196-02"]
test_ids: ["TEST-60FC1A0042B09450F170-A2E94225D0","TEST-60FC1A0042B09450F170-E3641F06A0","TEST-60FC1A0042B09450F170-66BC268FF8","TEST-60FC1A0042B09450F170-R154-01","TEST-60FC1A0042B09450F170-R154-02","TEST-60FC1A0042B09450F170-R193-01","TEST-60FC1A0042B09450F170-R195-01","TEST-60FC1A0042B09450F170-R196-01","TEST-60FC1A0042B09450F170-R196-02"]
referenced_requirement_ids: ["F65"]
prior_document_sha256: "6dbfc21399a9b9d7bda67646a1a40c2f13b5289326c60204ed58f9e80f1d3c75"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e6b5c2dedd014d1eeff188fb5e94657e8f801e2d8bfaa7070571df00e4a448ed"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-60FC1A0042B09450F170-813FFB0E44","REQ-60FC1A0042B09450F170-6D2BA34116"],"dependency":["TEST-60FC1A0042B09450F170-66BC268FF8"],"verification":["TEST-60FC1A0042B09450F170-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-60FC1A0042B09450F170-R154-01","test":"TEST-60FC1A0042B09450F170-R154-01","status":"NotRun"},{"requirement":"REQ-60FC1A0042B09450F170-R154-02","test":"TEST-60FC1A0042B09450F170-R154-02","status":"NotRun"},{"requirement":"REQ-60FC1A0042B09450F170-R193-01","test":"TEST-60FC1A0042B09450F170-R193-01","status":"NotRun"},{"requirement":"REQ-60FC1A0042B09450F170-R195-01","test":"TEST-60FC1A0042B09450F170-R195-01","status":"NotRun"},{"requirement":"REQ-60FC1A0042B09450F170-R196-01","test":"TEST-60FC1A0042B09450F170-R196-01","status":"NotRun"},{"requirement":"REQ-60FC1A0042B09450F170-R196-02","test":"TEST-60FC1A0042B09450F170-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Branch owner isolation, complete stable identity/cut sets and merge comparator/mapping policy still require selected profile closure."}
r195_review: {"disposition":"Scoped positive pure mapping/merge design candidate; no writer","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["MIG-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/branch_merge.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/branch_merge.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Base, branch head and parent head → reviewed typed three-way merge plan

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use stable keys/versions, detect conflicts and bind plan digest to current epoch

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Conflict or MergePlanStale, no partial parent mutation

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Branches updating same exact key refuse absent reviewed resolution
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Pin base, parent and branch lineage. Distinguish unchanged, one-sided, equal typed changes and conflicting changes during candidate analysis, with deletion a distinct state. Equality grants no publish authority and does not expand the untouched-parent fast path. Recheck full target constraints: branch parent-delete plus head child-insert cannot publish an orphan.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AnalyzeMerge accepts frozen branch and exact original base/parent heads under same lineage with scoped rights. Compute field effects by stable ID; identify two-sided modifications and dependent constraint conflicts, keeping branch-only receipts out of parent history. Absence of parent edits can qualify only the independently gated fast path. Test parent inserts a dependent child while branch deletes its parent; merge proposes no eligible publication of orphan.

## Paired interface R092 · R12

[Integration rule R12](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r12) · [Counterpart](../../../crates/samueldb-sync/src/conflict.contract.md).

R12 branch-side guard paired with sync/src/conflict: require branch/base lineage and reviewed parent generation; conflict classification may share typed equality but receipt and writer authority never cross modes. Fixture same logical field divergent in branch and device: resolving one does not settle the other, and applied parent receipting happens only through admitted own transaction.

## Implementation acceptance R097-ROOT-14

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D14. Starting immutable base P at cut 6 with k=1 and independent q=1, freeze branch staging k=2 while parent only updates q under change set consistent with declared independent-write eligibility. A qualified untouched-object merge may offer k=2 while parent q remains 2; fixture assumes separate objects. Negative changes same stable k object on parent to 3; refuse fast path, preserve original evidence and require authorized review instead of policy-free last-write-wins.

## End-to-end schedule R099-T07-1

[Implementation schedule T07](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t07) · [Step 2](../../../crates/samueldb-migration/src/executor.contract.md#end-to-end-schedule-r099-t07-2) · [Step 3](../../../crates/samueldb-migration/src/rollback.contract.md#end-to-end-schedule-r099-t07-3). Documentary acceptance only; not executed.

T07 · Step 1 of 3. Pin exact branch/base/parent lineage and produce inert merge plan under declared fast path only for untouched parent object: branch edits key on X and parent edits distinct Y. In compared negative both alter same X or dependent constraint, producing review/refusal not last-write-wins. Freeze exact proposed digest and expected parent epoch before execution.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

R099-T07 compare plan binding against pinned base/branch/parent lineage and actual declared conflict policy. In a stale-parent control supply a plausible fast-forward estimate with unchanged row count. Inspect parent state and plan evidence independently; private planning remains inert and cannot use an old lineage digest to advance parent or mark branches merged.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Pin exact base, branch and parent lineage from the history owner together with the declared conflict policy before proposing a merge plan. Send the inert plan and its bindings to the independent apply gate, which must revalidate the parent. Stale parent or unqualified lineage stops advancement; an apparently unchanged row count or fast-forward estimate is not authorization.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: three pinned compatible roots and resolved exact conflicts permit a private reviewed merge plan, not a parent write. An intervening parent/version advance or unresolved conflict blocks the original plan; release only drained candidate work while retained branch/base owners still hold their pins. Legitimate retry recomputes from newly authorized exact bases and resolutions; if original apply might have landed, resolve that same transaction before recomputation.

## Master clause reconciliation R119 M19-051

[Pinned master clause M19-051](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1039-L1039) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m19-051). Reviewed-partial; design only, runtime NotRun.

When divergent parent and branch values cannot be reconciled under explicit qualified policy and exact lineage, produce conflict or a separately authorized proposal. Do not pick newest timestamp to discard an earlier business fact. Review applies canonical typed values and preserved history before any atomic target transition; stage refusal leaves both original heads intact.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

The later branch-merge capability requires the migration and transaction owners' exact base/branch/parent lineage, approved conflict policy and atomic target transition evidence. Accepting stale parent or silently selecting a newer-looking competing value blocks release. Leave merge unavailable, preserving both heads, and requalify the current lineage/decision fence before any new attempt.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use permitted catalog/core identity and lineage witnesses, security's conflict-policy scope and the transaction owner's atomic target decision. Migration owns the private merge proposal, not direct model/storage/WAL mutation or timestamp-based conflict disposal. If exact base/branch/parent evidence or current authority is unavailable, preserve both heads and decline publication rather than issuing an inferred merge.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Pin base row x=1, parent x=2 and branch x=3 at three exact lineage cuts. Without a qualified conflict policy the expected outcome is pending conflict with both heads intact, never a timestamp winner. For an approved proposal, advance the parent before submission and demand stale refusal. Retain independent lineage digests, policy scope and separate authoritative head/readback evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-60FC1A0042B09450F170-813FFB0E44 | 12 | requirement_group |
| REQ-60FC1A0042B09450F170-6D2BA34116 | 17 | requirement_group |
| TEST-60FC1A0042B09450F170-A2E94225D0 | 22 | evidence_group |
| TEST-60FC1A0042B09450F170-E3641F06A0 | 55 | evidence_group |
| TEST-60FC1A0042B09450F170-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: AnalyzeMerge accepts frozen branch and exact original base/parent heads under same lineage with scoped rights. Compute field effects by stable ID; identify two-sided modifications and dependent constraint conflicts, keeping branch-only receipts out of parent history. Absence of parent edits can qualify only the independently gated fast path. Test parent inserts a dependent child while branch deletes its parent; merge proposes no eligible publication of orphan. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use stable keys/versions, detect conflicts and bind plan digest to current epoch; existing IDs REQ-60FC1A0042B09450F170-813FFB0E44, REQ-60FC1A0042B09450F170-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Use permitted catalog/core identity and lineage witnesses, security's conflict-policy scope and the transaction owner's atomic target decision. Migration owns the private merge proposal, not direct model/storage/WAL mutation or timestamp-based conflict disposal. If exact base/branch/parent evidence or current authority is unavailable, preserve both heads and decline publication rather than issuing an inferred merge.; existing IDs TEST-60FC1A0042B09450F170-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Failure decision: three pinned compatible roots and resolved exact conflicts permit a private reviewed merge plan, not a parent write. An intervening parent/version advance or unresolved conflict blocks the original plan; release only drained candidate work while retained branch/base owners still hold their pins. Legitimate retry recomputes from newly authorized exact bases and resolutions; if original apply might have landed, resolve that same transaction before recomputation. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: Pin base row x=1, parent x=2 and branch x=3 at three exact lineage cuts. Without a qualified conflict policy the expected outcome is pending conflict with both heads intact, never a timestamp winner. For an approved proposal, advance the parent before submission and demand stale refusal. Retain independent lineage digests, policy scope and separate authoritative head/readback evidence.; existing IDs TEST-60FC1A0042B09450F170-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-60FC1A0042B09450F170-813FFB0E44, REQ-60FC1A0042B09450F170-6D2BA34116 and existing verification identifiers TEST-60FC1A0042B09450F170-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Base, branch and current parent heads -> reviewed typed three-way merge plan with pinned digest.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [planner.contract.md](planner.contract.md) · [executor.contract.md](executor.contract.md).

### Normative behaviour and paired acceptance

**REQ-60FC1A0042B09450F170-R154-01.** Merge planner MUST detect overlapping incompatible edits using stable key/version, not display equality.

**TEST-60FC1A0042B09450F170-R154-01 (NotRun; verifies REQ-60FC1A0042B09450F170-R154-01).** NotRun: Change same stable record in both branches with different values but same label; conflict remains unresolved.

**REQ-60FC1A0042B09450F170-R154-02.** Merge plan MUST reject changed parent head before publication unless independently re-reviewed.

**TEST-60FC1A0042B09450F170-R154-02 (NotRun; verifies REQ-60FC1A0042B09450F170-R154-02).** NotRun: Approve plan against parent P1 then new parent P2 adds unrelated data; old digest cannot publish any partial changes.

### Applicability and remaining decisions

Merge plans do not grant transactional publication, source writer or conflict policy authority.

**Open before D4:** Exact merge identity and conflict oracle remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Compare each stable object/row identity using the pinned common base and the two pinned heads. Distinguish unchanged, unilateral change, identical bilateral change and divergent changes; presence/absence is explicit and deletion cannot be inferred from omitted observations. Return a private conflict/merge plan in deterministic identity order without modifying either branch. Recheck both head identities before handing off any approved plan.

For a future qualified exact comparator, evaluate a single admitted key as one of Present(typed value), Deleted(authorized tombstone), or Unknown. Unknown in any needed comparison blocks that row. With complete observations, if branch=head equal parent, retain that observed state; else if branch equals base select parent; else if parent equals base select branch; otherwise record conflict. Validate each comparison in the same stable identity/type context; equality refusal cannot be treated as unequal and thereby manufacture a merge conflict. This leaf owns only proposed rows, not application.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [28-branch-snapshots-what-if.md](../../../docs/implementation/28-branch-snapshots-what-if.md) · [branch_base.contract.md](../../samueldb-mvcc/src/branch_base.contract.md) · [planner.contract.md](planner.contract.md).

**REQ-60FC1A0042B09450F170-R193-01.** Three-way merge MUST reject incomplete base coverage and distinguish explicit deletion from an unobserved row before proposing a merge. The complete three-way candidate MUST follow a deterministic case totality rather than selecting from latest version or arrival order.

**TEST-60FC1A0042B09450F170-R193-01 (NotRun; verifies REQ-60FC1A0042B09450F170-R193-01).** Base has K=1; branch K=2 and parent K deleted. Report conflicting changes. Repeat with parent observation for K unavailable: report incomplete evidence, not a deletion or a merge. No writer dispatch in either plan-only case. For base Present(1), independently exercise B=Present(2),P=Present(1) → branch; B=P=Deleted → one Deleted proposal; B=Present(2),P=Present(3) → Conflict; B=Unknown,P=Present(1) → incomplete; zero mutation.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Branch owner isolation, complete stable identity/cut sets and merge comparator/mapping policy still require selected profile closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Separate positive pure three-way row decision in exact synthetic row ID and single NullableI128 field domain. Original base/branch/parent inventories complete immutable sorted unique; independent expected affected row IDs and exact ancestry/schema/context supplied by caller, each source has exactly one explicit state for each affected ID: Present(None/Some(i128)) or Deleted (explicit admitted tombstone), unknown/missing not deletion. Sequential walk same IDs, choose if both heads equal their common state; else if branch=base choose parent; else if parent=base choose branch; else Conflict fixed scoped row ID. Present(None), Present(Some(0)), Deleted distinct. Plan outputs per-row proposal/state or conflict in order to moved preheld fixed capacity, no raw values for conflict. Context or missing observation/denial stops full plan; genuine conflict is valid complete proposal awaiting real owner decision. No actual branch writer, runtime ancestry proof or activation from matching labels. O(n) after complete ordered coverage, fixed scratch, finite work.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [28-branch-snapshots-what-if.md](../../../docs/implementation/28-branch-snapshots-what-if.md).

**REQ-60FC1A0042B09450F170-R195-01.** Branch merge MUST compute complete deterministic positive proposal/conflict without interpreting missing as deletion or committing branch effects.

**TEST-60FC1A0042B09450F170-R195-01 (NotRun; verifies REQ-60FC1A0042B09450F170-R195-01).** MP-08: base1 branch2 parent1→2; base1 branch1 parent3→3; both Deleted→Deleted; base1 branch2 parent3→Conflict; base None, branch0,parentNone→0. Missing required parent state prevents plan. NotRun.

**Design handoff disposition:** Scoped positive pure mapping/merge design candidate; no writer.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-migration/src/branch_merge.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MIG-PLAN-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-60FC1A0042B09450F170-R196-01.** Preserve exact approved role crates/samueldb-migration/src/branch_merge.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-60FC1A0042B09450F170-R196-01 (NotRun; verifies REQ-60FC1A0042B09450F170-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-migration/src/branch_merge.contract.md membership and scope MIG-PLAN-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. mig-plan-v1 -> tests/integration/advanced_feature_contracts.rs (relative ../../../tests/integration/advanced_feature_contracts.rs).

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [advanced_feature_contracts.contract.md](../../../tests/integration/advanced_feature_contracts.contract.md).

**REQ-60FC1A0042B09450F170-R196-02.** crates/samueldb-migration/src/branch_merge.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-60FC1A0042B09450F170-R196-02 (NotRun; verifies REQ-60FC1A0042B09450F170-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/advanced_feature_contracts.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-60FC1A0042B09450F170-R234-FIXTURE-01.** Explicit complete three-way ordered nullable i128/deleted state proposal with conflict only scoped row identity, no branch publication; approved private test child only under selected test build. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-60FC1A0042B09450F170-R234-FIXTURE-01 (NotRun in design; verifies REQ-60FC1A0042B09450F170-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
