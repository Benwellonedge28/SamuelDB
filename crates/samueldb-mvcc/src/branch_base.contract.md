---
document_id: "SDB-DOC-D1D4FDFF2AC458B6DB97"
title: "Rust contract: crates/samueldb-mvcc/src/branch_base.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/branch_base.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/branch_base.contract.md"
implementation_path: "crates/samueldb-mvcc/src/branch_base.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D1D4FDFF2AC458B6DB97-813FFB0E44","REQ-D1D4FDFF2AC458B6DB97-6D2BA34116","REQ-D1D4FDFF2AC458B6DB97-R150-01","REQ-D1D4FDFF2AC458B6DB97-R150-02","REQ-D1D4FDFF2AC458B6DB97-R193-01","REQ-D1D4FDFF2AC458B6DB97-R196-01","REQ-D1D4FDFF2AC458B6DB97-R197-01","REQ-D1D4FDFF2AC458B6DB97-R222-01"]
test_ids: ["TEST-D1D4FDFF2AC458B6DB97-A2E94225D0","TEST-D1D4FDFF2AC458B6DB97-054E306228","TEST-D1D4FDFF2AC458B6DB97-A565AFE1CA","TEST-D1D4FDFF2AC458B6DB97-R150-01","TEST-D1D4FDFF2AC458B6DB97-R150-02","TEST-D1D4FDFF2AC458B6DB97-R193-01","TEST-D1D4FDFF2AC458B6DB97-R196-01","TEST-D1D4FDFF2AC458B6DB97-R197-01","TEST-D1D4FDFF2AC458B6DB97-R222-01"]
referenced_requirement_ids: ["F65","P099"]
prior_document_sha256: "519a282b2d6b54e53ec136da5871a0a0450d0a66560d28ba8984c9b231cb1a99"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "06c9da123bf19bcec53f5dff2a18065d3b9066640b833f4307fbeddf258ec553"
paired_requirement_tests: [{"requirement":"REQ-D1D4FDFF2AC458B6DB97-R150-01","test":"TEST-D1D4FDFF2AC458B6DB97-R150-01","status":"NotRun"},{"requirement":"REQ-D1D4FDFF2AC458B6DB97-R150-02","test":"TEST-D1D4FDFF2AC458B6DB97-R150-02","status":"NotRun"},{"requirement":"REQ-D1D4FDFF2AC458B6DB97-R193-01","test":"TEST-D1D4FDFF2AC458B6DB97-R193-01","status":"NotRun"},{"requirement":"REQ-D1D4FDFF2AC458B6DB97-R196-01","test":"TEST-D1D4FDFF2AC458B6DB97-R196-01","status":"NotRun"},{"requirement":"REQ-D1D4FDFF2AC458B6DB97-R197-01","test":"TEST-D1D4FDFF2AC458B6DB97-R197-01","status":"NotRun"},{"requirement":"REQ-D1D4FDFF2AC458B6DB97-R222-01","test":"TEST-D1D4FDFF2AC458B6DB97-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact isolated branch/writer authority, retained base-sharing versus copy profile, residency and lifecycle semantics unselected."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure branch-base and retention plan approval pending; actual branch isolated authority, native conditional removal, physical erasure and distributed/tenant handling remain separate."}
approved_design_scopes: ["MVCC-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-mvcc/src/branch_base.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/branch_base.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized base snapshot and branch lease → fenced immutable baseline pin

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check scope and retention, pin base before opening independent branch authority

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
HistoryUnavailable or Denied when base cannot be used

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Branch copy leaves parent identity unchanged across compaction
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## MVCC visibility, version evidence and retention (R081)

Acquire base pin and check current authorization before branch ownership is exposed. A branch that failed to install must drain its child work before dropping the counted pin; scope mismatch or changed descriptor invalidates proposed attachment. The new head of the parent cannot stand in for the specified historical base even with matching visible row counts.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-020](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-020).

The MVCC pin bundle comprises exact authority cut, store incarnation, catalog/descriptor basis and scoped version dependencies, including applicable branch-base owners. Branch pin creation must be atomic with respect to making the cutoff unrecoverable. A branch reopening by a reused label may not substitute a newer base; no new branch or historical profile becomes enabled.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under a separately approved branch profile, attachment to B at parent cut 4 must atomically acquire the qualifying pin before publishing the branch. Hold a qualified compactor between dependency snapshot and swap; publish B's exact cut-4 dependency, then require compactor revalidation while live parent advances to cut 5. A failed draft based on a foreign parent incarnation exposes no branch and retains its temporary pin until child drain. Independent expected values k=1 at 4 and k=2 at 5 distinguish exact base from newer fallback.

## Paired interface R091 · M06

[Integration rule M06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m06) · [Counterpart](../../../crates/samueldb-mvcc/src/retention.contract.md).

M06 producer for mvcc/src/retention: publish exact parent root, scope and immutable base-cut dependency as one counted handoff before any eligible branch becomes readable. Parent continues independently; a same schema with new incarnation does not satisfy old branch origin. Fixture parent advances to cut 5 after branch requested cut 4; branch binds only exact old eligible cut or refuses.

## Implementation acceptance R096-ROOT-15

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C15. Freeze an eligible branch at exact parent cut 4 containing k=1, then advance live parent to cut 5 with k=2. While staging the branch, revoke retained-base authorization; block readable branch release and preserve conservative temporary references until worker drain. Positive retains exact k=1 while base and grant eligible, no implicit rebase or inherited parent write authority.

## End-to-end schedule R098-T08-1

[Implementation schedule T08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t08) · [Step 2](../../../crates/samueldb-mvcc/src/retention.contract.md#end-to-end-schedule-r098-t08-2) · [Step 3](../../../crates/samueldb-mvcc/src/vacuum.contract.md#end-to-end-schedule-r098-t08-3). Documentary acceptance only; not executed.

T08 · Step 1 of 3, bind branch's optional parent cut. Fixture authorized immutable P at cut 6 with value k=1, then live parent advances to 7 with k=2. Preserve exact old root dependency before branch release. Suspend after candidate pin before publication: revoked/absent base denies branch and releases only private state after drain.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use R098-T08's exact parent identifier, pinned cut and borrower identity as separate witness fields. Recreate the branch label around a different base and attempt to reuse the previous handle. An independent historical read must still match the original cut for its legal owner; the stale request cannot get a new borrower or protection on another branch by reusing a name.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build historical branch use only after the qualified parent resolver returns an immutable root/cut with appropriate ownership and an exact retention borrower. Bind that paid hold before exposing a historical branch handle. A matching branch name or current parent key cannot substitute for the pinned lineage or authorize copying/unpinning someone else's base.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A current verified old cut can be inherited with the exact irreversible-looking history protected by its own hold; a same-named branch with changed lineage cannot silently borrow that proof. On refusal release the unadopted borrow only, keep existing branch and backup holders intact, and reacquire using explicit authorised base identity rather than comparing names.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/28-branch-snapshots-what-if.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Record the immutable parent cut, ancestry and the distinct branch retention borrower before opening a qualified branch. Same display name or equal current branch values do not authorize reuse of prior lineage. Disposing an unadopted candidate may release its own stage but must not drop the underlying history retained by original readers or backups.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Optional branch and historical-retention qualification is not a first G1-V positive exit. Independently verify base cut and lineage plus distinct retention ownership while a matching label is replaced. If an old branch root can reclaim another owner's hold or silence missing history, leave branching disabled pending named scope evidence.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use permitted core/types/resource/error semantics for exact immutable base and owner-bound retention supplied at the approved seam. Do not import branch migration, backup or physical providers to choose base by latest data. A mismatched scope or missing durable retention proof in a qualified history path refuses without changing legitimate borrowers.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet BRANCH-CUT-NOT-LATEST, NotRun: optional branch profile only, fixture pins parent cut P6 with k=old and advances parent to P7 with k=new before branch activation. Independent exact root/lease ledger expects branch to open only against still-qualified P6 or refuse if base availability/authority is lost. Reviewer retains source/branch scope, original counted dependencies and denial cleanup; baseline G1-V does not gain branch admission or restart history.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L27: MVCC visibility, version evidence and retention (R081) | Review section |
| Observability | L27: MVCC visibility, version evidence and retention (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D1D4FDFF2AC458B6DB97-813FFB0E44 | 12 | requirement_group |
| REQ-D1D4FDFF2AC458B6DB97-6D2BA34116 | 17 | requirement_group |
| TEST-D1D4FDFF2AC458B6DB97-A2E94225D0 | 22 | evidence_group |
| TEST-D1D4FDFF2AC458B6DB97-054E306228 | 61 | evidence_group |
| TEST-D1D4FDFF2AC458B6DB97-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Inputs: authorized exact parent immutable base snapshot and origin, parent scope/incarnation, admitted branch profile and grant, counted lease or verified qualified copy. Output: fenced immutable base reference for separate branch authority. MVCC owns pin/base selection, not new branch writer, crypto namespace or merge/transaction authority.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [28-branch-snapshots-what-if.md](../../../docs/implementation/28-branch-snapshots-what-if.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [234-p014-compaction-retention-proof.md](../../../docs/implementation/234-p014-compaction-retention-proof.md) · [snapshot.contract.md](snapshot.contract.md) · [retention.contract.md](retention.contract.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md).

### Normative behaviour and paired verification

**REQ-D1D4FDFF2AC458B6DB97-R150-01.** MUST attach the requested exact parent cut, catalog epoch, origin mapping and current authorized scope only after acquiring qualified retained dependency or verified permitted immutable copy; never substitute newer parent head. Branch readiness requires separate branch owner and isolated writer/receipt/key scope; no G1-V branch or cross-tenant fork inferred.

**TEST-D1D4FDFF2AC458B6DB97-R150-01 (NotRun; verifies REQ-D1D4FDFF2AC458B6DB97-R150-01).** NotRun: optional F65/G6 requests cut 6 with k=old; parent advances cut 7 to k=new before activation. Branch sees exact retained cut 6 or refuses if no qualified dependency; trying same raw cut from foreign tenant/incarnation never exposes base. Assert no parent commit or branch receipt on failure.

**REQ-D1D4FDFF2AC458B6DB97-R150-02.** MUST keep branch-base attachment and eventual drain/cleanup tied to exact immutable owner identity. Compaction that planned before a new branch base pin MUST revalidate before root swap. Revoking/expiring parent token or closing branch blocks new uses as applicable, but child readers retain actual protection until drained; no automatic merge or external effect.

**TEST-D1D4FDFF2AC458B6DB97-R150-02 (NotRun; verifies REQ-D1D4FDFF2AC458B6DB97-R150-02).** NotRun: plan compaction at parent P, pause before publish; branch pins old exact cut while qualified, forcing compaction plan correction/refusal. Branch expires while child scan holds sublease; parent continues independent commits, old dependency persists until drain and last release. Confirm no merge or parent receipt, and exact retired accounting.

### Applicability and open decisions

Only optional branch profile F65/G6; no baseline G1-V branching, durable branch capability or automatic merge. Branch/migration and parent transaction owners own effects, policy/key custody remains separate.

**Open before D4:** Exact branch owner handoff, permitted base-sharing vs verified copy, encryption/residency qualification, lifecycle/lease and merge fixture evidence remain open; NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Represent a branch base by immutable parent cut identity plus retained pin/copy proof and branch incarnation, separate from the parent head pointer. Retaining a base does not allow writes to the parent. A copy-based branch is eligible only after exact qualified source closure and target copy identity verification; a parent lease loss before closure leaves branch creation incomplete.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [28-branch-snapshots-what-if.md](../../../docs/implementation/28-branch-snapshots-what-if.md) · [branch_merge.contract.md](../../samueldb-migration/src/branch_merge.contract.md) · [vacuum.contract.md](vacuum.contract.md).

**REQ-D1D4FDFF2AC458B6DB97-R193-01.** Branch base MUST NOT use the latest parent head as replacement for the exact pinned base after loss of original lease.

**TEST-D1D4FDFF2AC458B6DB97-R193-01 (NotRun; verifies REQ-D1D4FDFF2AC458B6DB97-R193-01).** Request base cut C1; parent advances to C2 during deferred copy and the C1 lease becomes unavailable. Return unresolved/refused candidate, never branch from C2 without new authorized request. Confirm no parent write or leaked branch-ready token.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact isolated branch/writer authority, retained base-sharing versus copy profile, residency and lifecycle semantics unselected..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Admit synthetic nonzero parent scope/branch identities B16, exact independently requested parent generation/cut/catalog epoch, sealed complete sorted finite original u64 stable row IDs and Option<i128> fields (no live DB schema claim), external fixture proof of immutable retained base and authorized isolation. Match exact parent/cut/epoch and independent ordered row inventory; if retained original proof admitted, return private retained-base borrowed handle under exact lifetime; if explicit copy mode, prehold exact measured private rows, two-pass complete copy and independently compare ordered row IDs/value equality against original, then return immutable copied base scoped to separately supplied branch identity. No source generation fallback, branch writer, owner issue, parent write or cross-tenant move. Resource grants/custody and cancellation before output explicit, no partial branch readiness. Empty fully observed base valid. Original proof lifetime persists in shared mode and drains only when handle disposed; copied mode release original after verified copy, separate new backing.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [28-branch-snapshots-what-if.md](../../../docs/implementation/28-branch-snapshots-what-if.md) · [vacuum.contract.md](vacuum.contract.md).

**REQ-D1D4FDFF2AC458B6DB97-R196-01.** Branch base MUST positively create exact original retained or completely verified copied base fixture under independent branch isolation evidence, not substitute newer parent or confer writer.

**TEST-D1D4FDFF2AC458B6DB97-R196-01 (NotRun; verifies REQ-D1D4FDFF2AC458B6DB97-R196-01).** MV-02: request parent C1/epoch5 rows [1,2], live C2 later unavailable to C1. Shared exact C1 proof yields retained view, copy mode yields separate [1,2] before original drain; wrong epoch/new parent identity refuses. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure branch-base and retention plan approval pending; actual branch isolated authority, native conditional removal, physical erasure and distributed/tenant handling remain separate..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-mvcc/src/branch_base.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MVCC-PLAN-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D1D4FDFF2AC458B6DB97-R197-01.** Preserve exact approved role crates/samueldb-mvcc/src/branch_base.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D1D4FDFF2AC458B6DB97-R197-01 (NotRun; verifies REQ-D1D4FDFF2AC458B6DB97-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-mvcc/src/branch_base.contract.md membership and scope MVCC-PLAN-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — MVCC-PLAN-V1 scoped local implementation

**REQ-D1D4FDFF2AC458B6DB97-R222-01.** Retained branch fixture checks complete immutable independently supplied sorted stable row IDs/value observations, exact parent scope/identity/generation/cut/catalog epoch and explicit separate branch isolation. Retained result borrows the exact original fixture/observation. Copy preholds the exact row vector through Resource, copies complete original rows, independently compares every copied row with original, and allows a detached CopiedBase without original lifetime. Valid zero-row fixture is permitted; checked cancellation, resource refusal, stale identity, missing evidence and duplicate/unsorted rows return no partial result. No live pin or writer authority.

**TEST-D1D4FDFF2AC458B6DB97-R222-01 (verifies REQ-D1D4FDFF2AC458B6DB97-R222-01).** mv02_exact_retained_and_detached_copy, mv02_refuses_stale_duplicate_incomplete_and_cancel and mv02_copy_one_short_work_and_memory_no_partial exercise exact no-fallback, independent comparator, pointer separation, copy lifetime, stale/denied/cancel and one-short budget; checked resource settlement. Local selected-source evidence lives in the separate revision register; D0 metadata retains runtime NotRun, and production activation remains excluded.

## Rev257 — Original retained branch and detached copied-base revalidation

**REQ-D1D4FDFF2AC458B6DB97-R257-01.** The existing selected MVCC-PLAN-V1
retained branch-base fixture MUST explicitly revalidate the exact original
borrowed BaseFixture and original cut/branch against a separately supplied
current complete authorized immutable observation, not substitute a newly
constructed fixture with copied equal labels or rows, reuse the same old
observation reference as current proof, or select a later parent head.
Both retained original and current observation must keep the exact parent
scope/identity/generation/cut/catalog epoch and branch isolation; complete,
ordered IDs and original Option<i128> values must match. Unavailable retained
proof, denied branch isolation, changed parent or content, cancellation
or work shortage refuses; successful logical review owns no actual pin,
current authority, branch writer or disclosure. The retained case
continues to own no Resource backing, and meters the caller's admitted
comparison effort without minting a new retention identity.

**REQ-D1D4FDFF2AC458B6DB97-R257-02.** The detached copied-base fixture MUST
verify two separately supplied complete immutable ordered logical
observations against its exact owned original copy/parent metadata/branch,
even after the original fixture borrow ends. Verify original Resource
ledger before consuming work; nonempty observations cannot alias their
peer's backing or the plan's own backing. Distinct observation object
required even for valid empty copies. Compare every stable row identity
and exact field including None, Some(0), minimum and maximum i128; reject
missing, extra, altered, reordered or substituted values/branch/cut.
Bounded linear paid iteration, no new allocation or arbitrary semantic
count cap; on cancellation/exhaustion only the existing original copy
remains accounted until checked disposal. Logical match is not physical
provenance or proof of independent source acquisition; the actual owner
must separately qualify both observations at its gate. No branch, merge,
publication, erasure, rollback, writer or cross-tenant authority.

**TEST-D1D4FDFF2AC458B6DB97-R257-01 (Pass, scoped local selected fixture).**
`mv02_retained_current_must_be_original_borrow_and_exact_cut` checks
original retained exact positive, equal-label substituted fixture,
old observation reuse, changed parent generation/cut, changed branch,
incomplete or denied isolation, changed None to Some(0), cancellation,
then exact original retry and zero final accounted charge.

**TEST-D1D4FDFF2AC458B6DB97-R257-02 (Pass, scoped local selected fixture).**
`mv02_detached_copy_exact_independent_inventory_and_ledger`,
`mv02_detached_copy_many_rows_checked_exactly` and
`mv02_detached_copy_work_refusal_retains_custody` exercise detached
lifetime after original fixture is gone, copied independent readbacks,
alias rejection, wrong parent/branch metadata, incomplete proof,
changed absent/zero/min/max values, missing/reordered rows, foreign
ledger with unchanged allowance, valid empty inventory, 2,048 exact
ordered rows including sparse None/zero/positive values and altered final
row, cancellation/work shortage and exact charge settlement. All scoped
owner tests and strict Clippy pass. Document frontmatter runtime evidence
remains NotRun for comprehensive implementation; no production branch
activation or D4 claim.
