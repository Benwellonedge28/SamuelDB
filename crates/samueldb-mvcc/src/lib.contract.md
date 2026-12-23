---
document_id: "SDB-DOC-E94544997F6201371E54"
title: "Rust contract: crates/samueldb-mvcc/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/lib.contract.md"
implementation_path: "crates/samueldb-mvcc/src/lib.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E94544997F6201371E54-813FFB0E44","REQ-E94544997F6201371E54-6D2BA34116","REQ-E94544997F6201371E54-R150-01","REQ-E94544997F6201371E54-R150-02","REQ-E94544997F6201371E54-R159-01","REQ-E94544997F6201371E54-R196-01","REQ-E94544997F6201371E54-R197-01","REQ-E94544997F6201371E54-R222-01","REQ-E94544997F6201371E54-R223-01","REQ-E94544997F6201371E54-R225-01","REQ-E94544997F6201371E54-R237-01"]
test_ids: ["TEST-E94544997F6201371E54-A2E94225D0","TEST-E94544997F6201371E54-9FC8F8A341","TEST-E94544997F6201371E54-A565AFE1CA","TEST-E94544997F6201371E54-R150-01","TEST-E94544997F6201371E54-R150-02","TEST-E94544997F6201371E54-R159-01","TEST-E94544997F6201371E54-R196-01","TEST-E94544997F6201371E54-R197-01","TEST-E94544997F6201371E54-R222-01","TEST-E94544997F6201371E54-R223-01","TEST-E94544997F6201371E54-R225-01","TEST-E94544997F6201371E54-R237-01"]
referenced_requirement_ids: ["F12","F13","F65","P099"]
prior_document_sha256: "e9f2b767c62217b804149d5beede929fbd02006996e452ef28d7d86c21f4d796"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "20203ed2bbe36ad013ea720af54ea09c68b04aca24c95a064658331fe62c68e8"
paired_requirement_tests: [{"requirement":"REQ-E94544997F6201371E54-R150-01","test":"TEST-E94544997F6201371E54-R150-01","status":"NotRun"},{"requirement":"REQ-E94544997F6201371E54-R150-02","test":"TEST-E94544997F6201371E54-R150-02","status":"NotRun"},{"requirement":"REQ-E94544997F6201371E54-R159-01","test":"TEST-E94544997F6201371E54-R159-01","status":"NotRun"},{"requirement":"REQ-E94544997F6201371E54-R196-01","test":"TEST-E94544997F6201371E54-R196-01","status":"NotRun"},{"requirement":"REQ-E94544997F6201371E54-R197-01","test":"TEST-E94544997F6201371E54-R197-01","status":"NotRun"},{"requirement":"REQ-E94544997F6201371E54-R222-01","test":"TEST-E94544997F6201371E54-R222-01","status":"NotRun"},{"requirement":"REQ-E94544997F6201371E54-R223-01","test":"TEST-E94544997F6201371E54-R223-01","status":"NotRun"},{"requirement":"REQ-E94544997F6201371E54-R225-01","test":"TEST-E94544997F6201371E54-R225-01","status":"NotRun"},{"requirement":"REQ-E94544997F6201371E54-R237-01","test":"TEST-E94544997F6201371E54-R237-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure branch-base and retention plan approval pending; actual branch isolated authority, native conditional removal, physical erasure and distributed/tenant handling remain separate."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified."}
---

# Rust contract: crates/samueldb-mvcc/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/lib.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for mvcc; bind declared sibling modules (branch_base, conflict, garbage_collection, retention, snapshot, vacuum, version, visibility), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Expose qualified snapshot references that retain scoped pin lifetime, not unscoped setters for visibility or reclamation floors. Dropping a competing handle cannot revoke another snapshot's pin. A retained raw version identifier passed alone cannot reconstruct a visibility capability after expiry.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-031](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-031).

Expose only verified MVCC reconstruction after appropriate storage/recovery proof; importing the façade cannot mark an uninitialized or recovered candidate Ready. Compare recovered state against independently expected visible versions and tombstones at pinned cut, rather than inferring correctness from a readable version file.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

At verified cut C expose snapshot H only after recovered version/tombstone set and store-incarnation proof are admitted together. Create H and separate competing handle H2, close H2, and observe H still resolves historical k=7; then expire H and require opaque refusal even if raw version id matches a later stored value. Compare independent pin counter and resolver visible version; raw ID, readable file and façade import are not evidence of Ready.

## Paired interface R092 · R02

[Integration rule R02](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r02) · [Counterpart](../../../crates/samueldb-core/src/database_id.contract.md).

R02 consumer of core/src/database_id: admit a snapshot only with matching scope, accepted incarnation and pinned coherent cut. Possession of stable store ID is not pin or operation authorization. Positive old reader retains its own root after a permitted write inside same admission; foreign open handle from another incarnation must not access it even if both include the same store ID.

## Implementation acceptance R097-ROOT-11

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D11. Inspect metadata for privately verified version file stating root G4; it is not Ready or a granted snapshot. Authoritatively admit G4 in positive control and obtain counted H4, then install G5; old H4 sees its retained exact value while new H5 sees new value. Input from other store reusing raw G4 yields refusal with no admitted pin. Both public lookup and sealed pin constructor boundary must be tested.

## End-to-end schedule R102-T02-3

[Implementation schedule T02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t02) · [Step 1](../../../crates/samueldb-core/src/lib.contract.md#end-to-end-schedule-r102-t02-1) · [Step 2](../../../crates/samueldb-catalog/src/lib.contract.md#end-to-end-schedule-r102-t02-2). Documentary acceptance only; not executed.

T02 · Step 3 of 3. Read the unchanged old root from the authorized c0 handle while the sole writer stages, and acquire a fresh c1 after eligible publication. Verify old and new views are each complete without mixing generations. Mismatched context yields no row; release its temporary reservations without revoking the valid old reader and close the reader's pin separately.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-T02 stage a valid sole writer alongside a reader pinned at c0, then inspect the returned catalog and row generation against an independent c0 witness before publishing c1. Verify fresh c1 and old c0 each remain coherent; a database-mismatched handle yields no row and frees only its own transient resources. Count pins until each actual borrower closes.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Expose only the typed snapshot/visibility/version facade backed by the existing coherent engine-root and current namespace protections. Require retention admission before a reader receives a pinned cut, then route reads to the qualified version owner. Refuse missing history or malformed scope; do not acquire newer roots silently or create parallel transaction authority.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An authorized coherent cut with its exact retention hold can expose the bounded version view. Wrong-instance scope must refuse without disclosing history; unavailable retained dependencies are not ordinary empty results and cannot silently switch the cut. Failed attempts release only their transient handles; current legal reader pins stay until their real borrowers close.

## Master clause reconciliation R118 M14-022

[Pinned master clause M14-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L724-L724) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-022). Reviewed-partial; design only, runtime NotRun.

Version comparison is meaningful only inside the qualified namespace/incarnation and comparable logical cut. For an authorized snapshot, use the canonical per-key ordering and exact tombstones provided by the version owner before qualifying the visible read. Never order unrelated databases or copied intervals by timestamps, transport ordering or display labels.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

G1-V requires coherent read ownership through the facade's exact root/epoch/frontier and scope. Test independent old and fresh readers around a single authorized publication and refusal of a foreign handle; no durable history retention is inferred. Missing observation of actual held/released pins or a mixed cut stops the first release rather than assuming atomicity.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Expose version and pin-owned visibility using only core, types, resource and error internal edges. Storage and transaction remain outside the MVCC facade as actual effect owners; no direct foreign provider or parser import is needed to resolve a cut. Return unavailable if the required coherent scope/retained evidence cannot be supplied.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet SNAPSHOT-TOKEN-NOT-PIN, NotRun: explicit G1-V control admits one current volatile snapshot through owner and delivers exactly its scoped version; copied token after last borrow drains cannot fabricate counted lease. Independent fixture records root identity, version visibility and active borrow counts through cancellation. Reviewer checks facade does not grant durable snapshot reopen, historical eligibility or branch root because unqualified descriptor parses.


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
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L77: literal candidate | Review context |
| Determinism | L83: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E94544997F6201371E54-813FFB0E44 | 12 | requirement_group |
| REQ-E94544997F6201371E54-6D2BA34116 | 17 | requirement_group |
| TEST-E94544997F6201371E54-A2E94225D0 | 22 | evidence_group |
| TEST-E94544997F6201371E54-9FC8F8A341 | 61 | evidence_group |
| TEST-E94544997F6201371E54-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Façade binds declared branch_base, conflict, garbage_collection, retention, snapshot, vacuum, version and visibility modules; expose owner-safe Version/Snapshot/ReadDependency/RetentionFloor only via qualified scoped constructors. Candidate direct dependencies core/types/resource/error; zero reverse transaction or provider ownership.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [MVCC.md](../../../docs/transactions/MVCC.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [visibility.contract.md](visibility.contract.md) · [conflict.contract.md](conflict.contract.md) · [version.contract.md](version.contract.md) · [retention.contract.md](retention.contract.md) · [branch_base.contract.md](branch_base.contract.md) · [garbage_collection.contract.md](garbage_collection.contract.md) · [vacuum.contract.md](vacuum.contract.md).

### Normative behaviour and paired verification

**REQ-E94544997F6201371E54-R150-01.** MUST expose counted immutable snapshot/version capabilities tied to actual admitted scope, generation and pin; raw identity, readable recovered file or import alone cannot supply readiness, authorization or retention. Private reclamation and provider validators not wildcard re-exported; G1-V façade does not activate history/branch/OCC.

**TEST-E94544997F6201371E54-R150-01 (NotRun; verifies REQ-E94544997F6201371E54-R150-01).** NotRun: import minimal façade from synthetic host and inspect no provider I/O or allocation side effect. Attempt raw version ID construction as live Snapshot, and unqualified branch/parallel writer APIs: blocked/unsupported. Positive current scoped snapshot acquires counted pin; closing a separate handle leaves original pin usable.

**REQ-E94544997F6201371E54-R150-02.** MUST preserve one public narrow dependency-safe surface over exact type/resource/core/error semantics; no direct storage/transaction/query or encoding dependency to infer cut, visibility or reclaim authority. Any required imported or recovered evidence remains unqualified until corresponding owner/lease admitted.

**TEST-E94544997F6201371E54-R150-02 (NotRun; verifies REQ-E94544997F6201371E54-R150-02).** NotRun: inspect selected resolved normal/build/dev units against activated manifest; inject reverse transaction dependency under optional flag → activation rejects. Supply readable version file for cut C before recovery readiness; façade cannot expose historical value. With verified and authorized C consume counted lease only within qualified recovery profile.

### Applicability and open decisions

Narrow facade no engine lifecycle publication, cryptographic policy, physical format, provider deletion or runtime registration; optional feature gates remain disabled outside named qualified profile.

**Open before D4:** Exact public Rust signatures, compiler visibility and real locked target/feature graph remain unresolved; no compile/fault/runtime tests were executed.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `conflict.rs`, `lib.rs`, `retention.rs`, `snapshot.rs`, `version.rs`, `visibility.rs`. Exclude from this cell: `branch_base.rs`, `garbage_collection.rs`, `vacuum.rs`. Counted snapshot and exact visibility/version/retention of old volatile roots; conflict checks only admitted one-writer base/current scope. No durable branch/history, vacuum or reclamation planner. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [conflict.contract.md](conflict.contract.md) · [retention.contract.md](retention.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [version.contract.md](version.contract.md) · [visibility.contract.md](visibility.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. MVCC façade MUST expose versions only when authorized terminal application has completed, not when terminal bytes are merely readable. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-E94544997F6201371E54-R159-01.** MVCC façade MUST expose versions only when authorized terminal application has completed, not when terminal bytes are merely readable.

**TEST-E94544997F6201371E54-R159-01 (NotRun; verifies REQ-E94544997F6201371E54-R159-01).** A complete cached Commit lacks persistence proof; façade never promotes its version.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `conflict.rs`, `garbage_collection.rs`, `lib.rs`, `retention.rs`, `snapshot.rs`, `version.rs`, `visibility.rs`. Exclude from this cell: `branch_base.rs`, `vacuum.rs`. Role: Coherent retained snapshot/version/visibility, expected predecessor conflict only, conservative protection/GC eligibility with no destruction or speculative refund; no branch, OCC or vacuum. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [conflict.contract.md](conflict.contract.md) · [garbage_collection.contract.md](garbage_collection.contract.md) · [retention.contract.md](retention.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [version.contract.md](version.contract.md) · [visibility.contract.md](visibility.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Separate default-off mvcc-plan-v1 lib/branch_base/vacuum only Resource/Error. Positive exact pinned branch-base fixture and visibility-preserving version omission proposal; no actual writer branch, storage reclaim, compaction selection, transaction commit or erasure. Existing G1-V/D1C behavior unchanged. Source and output retained separately, no unchecked proof constructor. Actual providers/authorized real pins still outside.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [28-branch-snapshots-what-if.md](../../../docs/implementation/28-branch-snapshots-what-if.md).

**REQ-E94544997F6201371E54-R196-01.** MVCC facade MUST expose only positive pure base/retention plan, not actual branch or reclaim authority.

**TEST-E94544997F6201371E54-R196-01 (NotRun; verifies REQ-E94544997F6201371E54-R196-01).** MV-01: selected fixture returns matched base proposal and retained-version candidate; cannot obtain native delete or branch writer API. Default inert. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure branch-base and retention plan approval pending; actual branch isolated authority, native conditional removal, physical erasure and distributed/tenant handling remain separate..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Separate predicate-fence0-reference selector on samueldb-mvcc default off; exactly lib.rs and conflict.rs, normal direct Resource/g1-v and Error/g1-v only (defaults off), Resource→Error/Error→none; no Core/Types, actual MVCC provider or normal g1-v feature union. Test target serializable_predicate_fences at ../../tests/fault/serializable_predicate_fences.rs from crates/samueldb-mvcc with required selector; no new files, dev/build/external dependency or extra target. Exact 18 selected source paths 2 MVCC+15 inherited+1 test, x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
Expose one narrow pure PredicateConflictFixture function over original frozen signed-i64 point/range/whole-object proof-shaped inputs and exact complete journal. No live fence, pin, MVCC root or commit permission can be minted by this function.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [205-p021-serializable-predicate-conflicts.md](../../../docs/implementation/205-p021-serializable-predicate-conflicts.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [conflict.contract.md](conflict.contract.md).

**REQ-E94544997F6201371E54-R197-01.** Fixture facade MUST not leak an authorizing conflict/validation token from reference result.

**TEST-E94544997F6201371E54-R197-01 (NotRun; verifies REQ-E94544997F6201371E54-R197-01).** PFV-01 positive nonintersecting history only fixture EligibleCandidate; actual transaction cannot publish from it. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — MVCC-PLAN-V1 scoped local implementation

**REQ-E94544997F6201371E54-R222-01.** Expose only synthetic BasePlan, checked fixture admission, and VacuumPlan checked keep/eligible-only result under mvcc-plan-v1. No actual pin, branch writer, removal or provider transaction API. Private backing prevents caller-minted plans; all checked input and output remain synthetic fixture data.

**TEST-E94544997F6201371E54-R222-01 (verifies REQ-E94544997F6201371E54-R222-01).** Selected native tests and compile-fail doctests verify inaccessible plan backing and unavailable writer/deletion methods; G1-V retains its original facade. Local selected-source evidence lives in the separate revision register; D0 metadata retains runtime NotRun, and production activation remains excluded.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-E94544997F6201371E54-R223-01.** Expose only the exact existing R160 source role set through the new distinct selector. Shared native structural algorithms reuse existing source; volatile-specific methods require original volatile owner permits which must not be issued by the mode3 cell, and neither the compiled module set nor those methods establish mode3 durable authority. The new mode3-only owner interfaces are scoped structural/proposal roles, not recovered root admission.

**TEST-E94544997F6201371E54-R223-01 (verifies REQ-E94544997F6201371E54-R223-01).** Independent d1c-id1 and original G1-V build/test, exact compiled role audit; real mode3 logical mutation, provider and recovery remain NotRun. Actual integrated evidence is recorded separately.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-E94544997F6201371E54-R225-01: Expose durable logical coordinate arithmetic under the independent d1c-id1 selector. It is not an independent provider or publication route.

TEST-E94544997F6201371E54-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.


## Revision 237 — Selected owner-scoped implementation

Independent predicate-fixture reexports only under selected predicate-fence0-reference. Existing predecessor comparison and other owner profiles unchanged; incompatible features explicitly refuse.

**REQ-E94544997F6201371E54-R237-01.** Preserve the exact approved scope, ownership and fail-closed selector.

**TEST-E94544997F6201371E54-R237-01 (NotRun contract register; verifies REQ-E94544997F6201371E54-R237-01).** Reproduce the actual scoped positive and negative observations listed above; record separately collected local evidence without production or hosted readiness claims.
