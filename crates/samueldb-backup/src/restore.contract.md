---
document_id: "SDB-DOC-89187BE3EDC7F65001B5"
title: "Rust contract: crates/samueldb-backup/src/restore.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 243
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/restore.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/restore.contract.md"
implementation_path: "crates/samueldb-backup/src/restore.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-89187BE3EDC7F65001B5-9E73E878F3","REQ-89187BE3EDC7F65001B5-53D0C7ED15","REQ-89187BE3EDC7F65001B5-R152-01","REQ-89187BE3EDC7F65001B5-R152-02","REQ-89187BE3EDC7F65001B5-R160-01","REQ-89187BE3EDC7F65001B5-R162-01","REQ-89187BE3EDC7F65001B5-R163-01","REQ-89187BE3EDC7F65001B5-R173-01","REQ-89187BE3EDC7F65001B5-R242-01","REQ-89187BE3EDC7F65001B5-R243-HISTORY-01"]
test_ids: ["TEST-89187BE3EDC7F65001B5-2B1D6194EB","TEST-89187BE3EDC7F65001B5-0D13250ACB","TEST-89187BE3EDC7F65001B5-85D3849F55","TEST-89187BE3EDC7F65001B5-R152-01","TEST-89187BE3EDC7F65001B5-R152-02","TEST-89187BE3EDC7F65001B5-R160-01","TEST-89187BE3EDC7F65001B5-R162-01","TEST-89187BE3EDC7F65001B5-R163-01","TEST-89187BE3EDC7F65001B5-R173-01","TEST-89187BE3EDC7F65001B5-R242-01","TEST-89187BE3EDC7F65001B5-R243-HISTORY-01"]
referenced_requirement_ids: ["F19","F58","F64","F75","P018"]
prior_document_sha256: "d4276e64d369139c9680e2f90aa776cc908862b2fe01e5f72ff4727c88e276ae"
source_revision: "Rev145"
coverage_status: "R173 AP1 structural verification and closed-scope evidence; exact wire/build registry held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "96430aee051cf15855abedde3ec36c7ee738bc3a10fdf31d99b43c8e4e801832"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-89187BE3EDC7F65001B5-9E73E878F3","REQ-89187BE3EDC7F65001B5-53D0C7ED15"],"dependency":["TEST-89187BE3EDC7F65001B5-85D3849F55"],"verification":["TEST-89187BE3EDC7F65001B5-85D3849F55"]}}
paired_requirement_tests: [{"requirement":"REQ-89187BE3EDC7F65001B5-R152-01","test":"TEST-89187BE3EDC7F65001B5-R152-01","status":"NotRun"},{"requirement":"REQ-89187BE3EDC7F65001B5-R152-02","test":"TEST-89187BE3EDC7F65001B5-R152-02","status":"NotRun"},{"requirement":"REQ-89187BE3EDC7F65001B5-R160-01","test":"TEST-89187BE3EDC7F65001B5-R160-01","status":"NotRun"},{"requirement":"REQ-89187BE3EDC7F65001B5-R162-01","test":"TEST-89187BE3EDC7F65001B5-R162-01","status":"NotRun"},{"requirement":"REQ-89187BE3EDC7F65001B5-R163-01","test":"TEST-89187BE3EDC7F65001B5-R163-01","status":"NotRun"},{"requirement":"REQ-89187BE3EDC7F65001B5-R173-01","test":"TEST-89187BE3EDC7F65001B5-R173-01","status":"NotRun"},{"requirement":"REQ-89187BE3EDC7F65001B5-R242-01","test":"TEST-89187BE3EDC7F65001B5-R242-01","status":"NotRun"},{"requirement":"REQ-89187BE3EDC7F65001B5-R243-HISTORY-01","test":"TEST-89187BE3EDC7F65001B5-R243-HISTORY-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-backup/src/restore.rs

**D1C-B1 seam:** Default to an isolated read-only state. Do not promote without qualified authority transfer proving the original writer is excluded, the cut is exact and the new writer grant is active. [B1 specification](../../../docs/implementation/79-d1c-restore-and-promotion.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/restore.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F58](../../../docs/implementation/features/F58.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
The profile and immutable preview binding are checked before staging; current authorization, exact B1 cut or explicit H1 selector and a fresh isolated destination may produce verified read-only state, not writer eligibility.

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Replay exactly to target, preserve source and suppress redispatch; promotion requires separate fence and custody.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
RestoreBlocked refuses missing key or gap without promoting older results.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Restore at commit 23 from covering 20–25 and verify only through 23 with original source unchanged.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## B1 private inspection versus relocation (R061)

Conceptual VerifyAndOpenB1(AuthorizedRestorePlan, ExpectedArtifactDigest, ExpectedStoreID, IsolatedTargetPort) returns either read-only inspection at exact verified cut or scoped refusal, never a writer grant. Gate concrete selected archive profile/required flags before accessing or constructing decoded scope. D1C/B1 synthetic path does not handle protected P1R1 artifacts or alternate H1 selectors; the qualified owning profile is required. Check inventory, catalog/rows, physical and terminal/outcome evidence independently, and current authorization at result release. Use provider-owned generated staging names, never source/archive names as paths. Isolation target cannot overwrite source or upgrade inspection into writes.

Relocation uses separate approved transfer ID and monotonic authority outside both roots, exact frozen source cut and no-writer proof before assignment. Fresh WriterID plus current fence, not changing pathname, makes the candidate eligible. Unknown assignment resolves by original transfer; no second writer. Before release compare exact source digest/cut and expected outcomes independently. Fixture readable copy plus failed exclusion permits only qualified read-only inspection; old root never reopened by a timeout.

A separate explicitly selected H1 path verifies admitted base+extent and exact requested CommitThrough or TerminalThrough before staging and keeps default read-only. CommitThrough(20) and TerminalThrough(abort after 20) are different bindings even when data rows agree. A protected P018 archive sent to the B1/H1 synthetic path refuses with zero destination writes/key calls, regardless of a nearby valid bare archive.

## Current governance at restore publication (R067)

For a governance-qualified restore, activation compares sealed target root, lineage and hold registration proof against the current independently rooted governance generation in one qualified decision. Unknown marker stays isolated and resolves the original attempt. P1R1 remains read-only; a derived writable target requires its own admission.

## Shared backup bytes and independent archive authority (R076)

Open a shared backing object under the exact source archive's authorized logical edge and current counted use pin. Recheck live custody and scope at release. An expired or retired archive handle cannot borrow another archive's permission to the same backing bytes. No implicit reparenting or alias substitution.

## Portable archive and independently witnessed drills (R078)

Use fresh isolated scratch destination for drill, with restricted attempt custody and current permission before probe output. Production aliases or source writes are not allowed as remediation; previously passing drill cannot bypass new authorization.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Restore inspection receives authorized immutable reference, qualified exact B1 cut or H1 selector, and isolated destination grant. Validate source and current custody before staging, apply verified state and validate typed evidence under same request before ordinary read-only release; never import a live writer lease. Drain isolated scratch on refused validation. Equal rows without required terminal evidence do not qualify; successful inspection still does not adopt a writable root.

## Paired interface R089 · S08

[Integration rule S08](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s08) · [Counterpart](../../../crates/samueldb-backup/src/verification.contract.md).

S08 consumer of backup/src/verification evidence: match verified artifact/cut and requested operation, requalify current custody and fresh isolated destination before replay, and verify expected outputs before read-only release. A passed prior drill is not current authorization; release staging on refusal without altering source. Fixture structurally accepted artifact under different tenant or expired custody does not produce a readable view or writable promotion.

## Implementation acceptance R095-STORAGE-23

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate DISJOINT-DESTINATION: request qualified read-only restore with scratch authorized for exact expected artifact. Swap destination alias to a source or previously writable target just before publishing restored view: compare fails, no mutation to alias occupant, no writable promotion. Assistance with ambiguous attempt preserves identity for resolution; clean only scratch known to belong exclusively to failed attempt after all reads drain.

## End-to-end schedule R098-S04-3

[Implementation schedule S04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s04) · [Step 1](../../../crates/samueldb-backup/src/snapshot.contract.md#end-to-end-schedule-r098-s04-1) · [Step 2](../../../crates/samueldb-backup/src/archive.contract.md#end-to-end-schedule-r098-s04-2). Documentary acceptance only; not executed.

S04 inspection, phase 3: use independently verified exact published B1 and currently authorized fresh isolated target for ordinary read-only inspection. Injection tries to select a new alias with same rows but different artifact/authority; refuse and do not alter existing target. Positive control full exact evidence yields authorized historical outcome lookup and read-only state, never writable promotion. Do not inspect disputed publishing stage as ordinary verified export; drain any private scratch.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: test isolated B1/H1 authorized read-only target by instrumenting fresh destination identity/custody, exact validated artifact and terminal cut, and live operation counters. Independently replace using a byte-identical artifact with differently authorized scope; no reusing stale verification, scratch promotion or outward calls. Matching control emits exact isolated expected evidence, not writer readiness. Dispose only owned scratch after cancellation.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: consume verified scoped artifact, explicit B1/H1 target and independent current authorization, then prepare isolated destination through storage-api and invoke recovery for verified decisions. Only a separately qualified owner can publish read-only availability after checking exact state and receipts. Do not add promotion or reverse dependencies into recovery; no restoration fallback to nearest cut, foreign artifact or older readable root.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Qualified exact published artifact plus authorized isolated target can proceed to scoped verified read-only result when cut and receipts match. Revoked target/custody or proof gap before release blocks access and drains known-private scratch; unresolved destination handoff retains exact attempt for owner resolution. Successful inspection cannot mint writer lease, and mismatch cannot trigger fallback to newer, older or similar-row artifact.

## Master clause reconciliation R118 M23-012

[Pinned master clause M23-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1131-L1131) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m23-012). Reviewed-partial; design only, runtime NotRun.

Read-only restore validation requires comparison of exact artifact/target and current governance at release, not merely at preview or first access. An intervening revocation can leave staged replay healthy but block ordinary view; report withheld scope without discarding source or reauthorizing via archived policy. Control verified read-only release still cannot confer writer promotion or claim wider permitted history than the selected cut.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: B1/H1 restore can first issue authorized isolated read-only view only when verified exact artifact/selector, current custody, fresh target and checked receipt/cut all qualify. Later governance failure leaves stage unexposed or old authorized view unchanged, never normal writable Ready. Requalify exact target/current rights and independent evidence; promotion, if ever qualified, remains a distinct owner gate.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: use backup-owned verified artifact and admitted security custody with StoragePort isolated target and recovery verification through allowed dependencies; backup does not import migration, layout providers or service activation/writer owner. Read-only result requires exact expected target/cut/governance, and missing proof blocks release. A valid artifact or recovery pass does not promote itself or carry old authority.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet RESTORE-TARGET-ALIAS-SWAP, NotRun: authorized exact B1/H1 artifact target is independently identified as empty isolated scratch. Swap destination alias after successful staging validation, leaving two equal-content directories with different authority. Expected block before ordinary read-only release, no writes to replacement target, no promotion. Reviewer retains exact target identity/expected cut/receipt evidence and cleanup of proven private scratch.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L41: Shared backup bytes and independent archive authority (R076) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R087 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L85: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L97: Release qualification relevance R123 | Review section |
| Observability | L73: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-89187BE3EDC7F65001B5-9E73E878F3 | 14 | requirement_group |
| REQ-89187BE3EDC7F65001B5-53D0C7ED15 | 19 | requirement_group |
| TEST-89187BE3EDC7F65001B5-2B1D6194EB | 24 | evidence_group |
| TEST-89187BE3EDC7F65001B5-0D13250ACB | 73 | evidence_group |
| TEST-89187BE3EDC7F65001B5-85D3849F55 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L50–55, Implementation handoff R087; L54: Restore inspection receives authorized immutable reference, qualified exact B1 cut or H1 selector, and isolated destination grant. Validate source and current custody before staging, apply verified state and validate typed evidence under same request before ordinary read-only release; never import a live writer lease. Drain isolated scratch on refused validation. Equal rows without required terminal evidence do not qualify; successful inspection still does not adopt a writable root. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Replay exactly to target, preserve source and suppress redispatch; promotion requires separate fence and custody.; existing IDs REQ-89187BE3EDC7F65001B5-9E73E878F3, REQ-89187BE3EDC7F65001B5-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R126; L108: Dependency boundary: use backup-owned verified artifact and admitted security custody with StoragePort isolated target and recovery verification through allowed dependencies; backup does not import migration, layout providers or service activation/writer owner. Read-only result requires exact expected target/cut/governance, and missing proof blocks release. A valid artifact or recovery pass does not promote itself or carry old authority.; existing IDs TEST-89187BE3EDC7F65001B5-85D3849F55 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R112; L90: Failure-decision sheet: Qualified exact published artifact plus authorized isolated target can proceed to scoped verified read-only result when cut and receipts match. Revoked target/custody or proof gap before release blocks access and drains known-private scratch; unresolved destination handoff retains exact attempt for owner resolution. Successful inspection cannot mint writer lease, and mismatch cannot trigger fallback to newer, older or similar-row artifact. | Review applicability and completeness |
| Acceptance evidence | L110–116, Implementation evidence packet R132; L114: Worksheet RESTORE-TARGET-ALIAS-SWAP, NotRun: authorized exact B1/H1 artifact target is independently identified as empty isolated scratch. Swap destination alias after successful staging validation, leaving two equal-content directories with different authority. Expected block before ordinary read-only release, no writes to replacement target, no promotion. Reviewer retains exact target identity/expected cut/receipt evidence and cleanup of proven private scratch.; existing IDs TEST-89187BE3EDC7F65001B5-85D3849F55 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-89187BE3EDC7F65001B5-9E73E878F3, REQ-89187BE3EDC7F65001B5-53D0C7ED15 and existing verification identifiers TEST-89187BE3EDC7F65001B5-85D3849F55 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Authorized exact-cut restore plan plus verified archive identity, independent cut evidence and isolated target yields read-only inspection or scoped refusal; only a distinct fenced promotion can establish writer eligibility.

Related controlling paths: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [backup.md](../../../docs/implementation/crates/backup.md) · [point_in_time.contract.md](point_in_time.contract.md) · [verification.contract.md](verification.contract.md).


**REQ-89187BE3EDC7F65001B5-R152-01.** Restore MUST reject a different source StoreID even if the requested commit number and archive digest are otherwise plausible for another independently verified archive; staging evidence MUST retain the source binding.

**TEST-89187BE3EDC7F65001B5-R152-01 (NotRun; verifies REQ-89187BE3EDC7F65001B5-R152-01).** NotRun: copy an archive whose commit 23 belongs to store B while the authorized plan names store A and target T; ensure no promotion, no replay attributed to A, and source archives remain untouched.

**REQ-89187BE3EDC7F65001B5-R152-02.** Restore MUST refuse release of an otherwise complete isolated inspection result when authorization has changed since admission; refusal MUST not dispatch source effects or overwrite the source.

**TEST-89187BE3EDC7F65001B5-R152-02 (NotRun; verifies REQ-89187BE3EDC7F65001B5-R152-02).** NotRun: complete isolated replay at the selected exact cut, then revoke inspection authorization before result release; require no user-visible inspection, no external effect redispatch, and cleanup restricted to isolated target custody.

**Applicability:** Qualified B1 inspection and independently selected H1/protected profiles cannot borrow one another's format, key or history evidence. Restore does not grant writer custody or authorize source relocation.

**Open before D4:** Provider-isolated namespace, fencing and recovery runtime evidence are not established by this review; no direct dependency beyond owner contract inferred.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Restore of same comparable StoreID MUST preserve exact selected H, entries and required suffix, then separately require verified old-writer exclusion before promotion; historic mode 1/2 cannot upcast. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-89187BE3EDC7F65001B5-R160-01.** Restore of same comparable StoreID MUST preserve exact selected H, entries and required suffix, then separately require verified old-writer exclusion before promotion; historic mode 1/2 cannot upcast.

**TEST-89187BE3EDC7F65001B5-R160-01 (NotRun; verifies REQ-89187BE3EDC7F65001B5-R160-01).** Restore bytes with exact logical root but lower H; refuse same-scope promotion; correct H still cannot promote while old writer is live.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Restore MUST verify exact trusted current or historical target cut and mode-3 H plus all eligible allocation entries and their physical coverage in private staging, returning only an inspection result; no store reopen or upgrade even after verification. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-89187BE3EDC7F65001B5-R162-01.** Restore MUST verify exact trusted current or historical target cut and mode-3 H plus all eligible allocation entries and their physical coverage in private staging, returning only an inspection result; no store reopen or upgrade even after verification.

**TEST-89187BE3EDC7F65001B5-R162-01 (NotRun; verifies REQ-89187BE3EDC7F65001B5-R162-01).** A reservation-only position-zero archive passes exact verification with H=2. Open read-only inspection, then request native writer or promotion: both refuse, source contents unchanged.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected archive design only. Restore MUST fence output on unavailable, revoked or wrong-scope current archive custody, and give no partial plaintext or writer release; verify in private isolation. No new algorithms, archive bytes, dependencies or D4 evidence.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-89187BE3EDC7F65001B5-R163-01.** Restore MUST fence output on unavailable, revoked or wrong-scope current archive custody, and give no partial plaintext or writer release; verify in private isolation.

**TEST-89187BE3EDC7F65001B5-R163-01 (NotRun; verifies REQ-89187BE3EDC7F65001B5-R163-01).** Lose authorization after the final required member is validated and before view publication; publish no data or writer handle; preserve source and committed archive.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [verification.contract.md](verification.contract.md).

**REQ-89187BE3EDC7F65001B5-R173-01.** MUST refuse logical restore, physical history replay and any writer promotion when given only AP1 structural inspection; require independently authorized profile-specific evidence on those other paths and never dispatch based on recognizable typed values or physical-looking payload.

**TEST-89187BE3EDC7F65001B5-R173-01 (NotRun; verifies REQ-89187BE3EDC7F65001B5-R173-01).** NotRun: A closed AP1 object contains D1C-like row bytes and a locally labeled checkpoint. Restore does not open source or destination, issue a write handle, or qualify typed equivalence; inspection stays inert.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 238 — Detached B1/H1 exact reference fixture

Exact expected structural cut comparison selects original scoped footer/store/physical record identity and independently accumulated F/H; result private-constructed inert structural inspection. No destination staging root, typed rows or historical authorization, receipt, restored writer, promotion or publication. Fully typed exact historical replay and actual isolated target proof remain separate qualification gates.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.

## Rev241 — exact typed genesis B1/H1 fixture binding

`verify_typed_h1` owns the Backup-side correlation of independently expected store, B1 and H1 footers to actual retained checked B1 and H1 archive members and the Recovery owner's complete typed genesis replay. It does not infer authorization or source enrollment from supplied expected values. Preconditions: same resource ledger, actual verified empty state, B1 generation/F/E zero, H one, no allocation or coverage, exact original header-only active and its writer/object, genesis context predecessor/commit zero and no prior sealed object. Recovery must compare independent exact expected member writer/object/sealed digests and verify all canonical operations including the later suffix before any selection, even if selecting an earlier commit. An incorrect later request digest, stale old coordinate or incomplete canonical record refuses the whole fixture, not just its suffix.

`TypedH1Fixture` retains borrowed original immutable archive objects and the original Recovery owner, cannot be assembled by callers, and transfers no writable or disclosure authority. `select` compares independently expected physical locator/kind/F/H/footer/store and exact typed F/E/H/kind/abort-count cut. It enforces structural versus semantic equality of F/H/writer/object/ordinal/kind. Allocation and abort are distinct; allocation cut may exclude matching later terminal and no row read advances logical position. Exact original `SealedHistory` borrow identity is checked by Recovery before and after selected binding, not equality of independently reparsed bytes. All operations refuse wrong resource ledger, cancellation and insufficient budget. Typed point, catalog and inventory return only the selected bounded owner view, with checked release for failed final verification; no arbitrary later selection is exposed by the selected view. No new encoding: B1 and H1 wire unchanged, existing canonical owner parser remains sole owner, outputs are inert local fixture facts, not live receipts or data privileges.

Acceptance: linked actual B1+H1 canonical bytes, exact older and later cut, mixed Create+Write row/descriptor observations, reserve-only before terminal, equal frontier distinct abort, wrong independent footer/writer/member digest/cut and wrong ledger/cancellation/resource exhaustion; independently rehashed structurally valid later wrong request and stale-version extents MUST refuse typed replay. Individually reparsed equal history must refuse pointer identity qualification. Existing structural/reserve-only and BKP-CUT-V1 remain unchanged. Nonempty prior typed B1 delta continuation remains held without exact Recovery owner handoff across the real prior history.


## Revision 242 — Concrete retained typed H1 point fixture observation

**REQ-89187BE3EDC7F65001B5-R242-01.** TypedH1Selection::observe_point_fixture borrows exact original selection and canonical request key for returned fact lifetime. Independently expected fixture labels compare exact retained source/base/extent cut, selected CommitThrough kind and current Resource attempt lineage before catalog or point lookup. This does not authorize historical data access. Recheck complete original checked owner source, use actual owner catalog at that cut, locate only exact immutable object and settle catalog allocation on every path. Begin neutral typed fixture from actual descriptor bytes and creation coordinate; canonical key validated before actual owner point observation. Forward actual row identity, exact key, version and row bytes or owner-reported missing/tombstone, never raw caller claims. Descriptor absence or inconsistency refuses; incomplete/unavailable history must not map to absence. Recheck exact owner source and fixture original lineage again before returning. Local fact and completion cannot outlive selection, cannot qualify a current lease, provider drain, policy, authorization, Security or Core witness, and do not prove ordinary release. Real current historical policy proof and original live source enrollment remain unavailable from the test-private Core/Security fixtures; no fallback to live Get/Scan, old policy or boolean. Separate approved host review needed for actual binding and final authority.

**TEST-89187BE3EDC7F65001B5-R242-01 (NotRun in design; verifies REQ-89187BE3EDC7F65001B5-R242-01).** Actual detached complete genesis B1/H1 source selection returns typed relation descriptor and exact wide-Integer/Decimal row at commits F3/F4/F6, F1 reported missing, F5 tombstone. Wrong base/extent/commit, foreign lineage, malformed key, absent descriptor, cancellation, and physical Abort target refuse; fresh selected observation still matches. Rehashed invalid future suffix remains refused before selection. Compile-negative result cannot leave original selected source borrow. Check all original custody settled. No actual authority claimed.

Actual scoped fixture evidence is recorded separately. No historical publication or production qualification.

## Rev243 — nonempty same-source typed continuation fixture

`verify_typed_nonempty_h1` owns the exact correlation between original already checked `TypedBaseH1` and Recovery's full typed continuation under the existing default-off `archive-typed-fixture` selector. No public caller-provided proof replacement, no raw H/F/E seed, no separately reconstructed proof, no detached nonempty `BoundSnapshot` fallback. Independently expected exact store/base-footer/extent-footer/history member identities must match original actual immutable bytes; Recovery validates the exact complete prior Checkpoint proof and complete suffix including later effects. Recovery checks pointer-equal retained original base and suffix on subsequent selection. The original reopened source and typed B1 are rechecked before and after binding, selection and every selected observation. The retained source borrow is not actual source enrollment or a live retention pin.

`TypedNonemptyH1Fixture.select` compares independently expected structural cut and independently expected semantic cut, requiring the same exact F/H/writer/object/ordinal/kind and original footer/store; semantic E and abort count remain independently checked by Recovery. Selection only within H1. Distinguish later same-frontier allocation and abort from commit. A selected object exposes typed point, catalog and live inventory only through source rechecks on both sides of every operation; no raw Recovery selection escape or ability to bypass those checks. Failure after owned inventory/catalog allocation explicitly drains the result. Returned typed observations remain inert fixture values from immutable original evidence, not authorized disclosure, public time-travel result, receipt, writer, installed destination or restore promotion. No new dependencies, selected profile, public runtime activation or serialization change.

Verification: actual Native typed B1 F6/E2/H4, actual canonical WAL8 continuation F7/E2/H4 and H5 reserve/abort with distinct physical identity/abort counts, relational and KV versions7, same original catalog and live inventory, independent exact B1/H1 SHA vectors. Refuse wrong expected store/footer/member/semantic cut, cancellation, insufficient work, detached untyped B1, changed physical CURRENT after selection. A separate 1307-byte H1 that structurally accepts early F7 but repeats an earlier original terminal in a later fully rehashed valid frame MUST refuse the complete typed fixture before selection. Independently reproduce all H1 bytes. Original source rechecks are bounded by the supplied resource grant, not an arbitrary data-count limit. No protected/encrypted/provider authority.


## Revision 243 — Original current-permit fixture source lease

**REQ-89187BE3EDC7F65001B5-R243-HISTORY-01.** Only the separately selected diagnostic owner path binds a moved, single-issued Core HistoryFixtureSourceSlot and exact original counted attempt with actual same-attempt Security HistoricalPointFixturePermit. Validate permit and source slot/attempt prior to selecting or looking up source or descriptor; independently compare actual retained typed H1 CommitThrough cut, exact B1/H1 labels and catalog epoch to original Core request; fresh selected source recheck. Source lease borrows the actual original TypedH1Selection and owns private noncopyable marker, single local observation state. Observe only the original attempt point (no caller request substitute), use already qualified exact source descriptor/key/point fixture, attach original private marker before returning and recheck exact current slot and permit. Complete only the exact original neutral completion, same marker pointer and grant lineage, same live slot/permission, actual original selected source recheck; no reuse, no label-only substitution. Local source invalidation invokes same original Core slot. Refused/unknown local fixture does not manufacture a production provider drain, live source lease or public result. Core separately settles original counted fixture child. Actual typed row release, actual source enrollment and whole physical/provider cleanup remain held.

**TEST-89187BE3EDC7F65001B5-R243-HISTORY-01 (NotRun as full design evidence; verifies REQ-89187BE3EDC7F65001B5-R243-HISTORY-01).** Actual selected source with Core/Security fixture permit and original marker completion; foreign or unbound completion, revoked/cancelled/invalidation and duplicate observation refuse; private source completion compile-refuses forgery. No ordinary release evidence.

Actual selected diagnostic evidence is separate; production source, policy and release qualification remain held.

## Rev244 — nonempty concrete historical source lease and local source work custody

The existing default-off `archive-history-source-fixture` also admits `TypedNonemptyH1Selection.bind_history_fixture_source`. It owns one concrete lease borrowing its actual same-source selected nonempty typed continuation, move-owning one original Core source slot, one private neutral completion marker and a one-shot local source-work token. Independent expected fixture store, B1/H1 footer, base frontier, committed target and catalog epoch are matched against original selected committed physical/semantic cut. No allocation/abort selected point is eligible. Exact current original Core attempt/source slot and Security permit are checked before native lookup, throughout initial binding and after the original source/semantic check. Initial registration labels are inert content expectations, not a pre-enrolled authentic source pointer: equal-byte independently verified candidates might pass initial labels. Once concretely enrolled, the original selection is retained and no substitute proof, source, slot, marker or completion can replace it.

Only the lease's original requested object, canonical key and lineage feed the private neutral point. The actual selected owner produces exact descriptor, historical row/tombstone/absence at same cut; selected original source/base proof and suffix are rechecked before and after. Descriptor and catalog temporaries are explicitly released; no raw semantic selection escape. One point observation only. Completion consumes the exact original bound neutral marker and matching attempt lineage after revalidating current original Security and Core source slot, then rechecks the original selected source and ends local source work. A foreign/missing marker, stale source, revoked/cancelled attempt, mismatched slot or lineage refuses. No additional dependency or selector and no change to ordinary APIs.

Both existing genesis and new nonempty leases share the original Core local source work cell. Begin only immediately before actual local source lookup, after current permit and one-shot phase check. Known synchronous failure before any fact exposure may settle the token only after the local operation has returned; Core accounting must still succeed. Once a fact exists, only exact owner-completion can settle. Pending token prevents Core diagnostic preparation and counted-child settlement. Dropping an incomplete lease, failed post-exposure completion or unresolved cleanup retains the original unresolved obligation; never call cancellation, policy revocation or lease invalidation a drain proof. Successful local source settlement permits only the existing fixture diagnostic marker, not a production provider drain, live source pin, authenticated historical retrieval, ordinary row release, receipt, restore promotion, or write access. No plaintext or protected/encrypted fallback.

Acceptance: actual original native nonempty B1 F6/E2/H4 and H1 F7/E2 typed relation, real Core source slot and current Security fixture permission, exact version7 canonical bytes and successful local completion, diagnostic-only marker. Denied projection/wrong source content expectation/refused repeated observation, post-completion policy/source/cancellation controls, and separately abandoned original lease with pending observed fact must refuse diagnostic preparation and counted child settlement, leave close DrainIncomplete and fence original ledger. Successful known outcomes settle all charges; abandoned fixture intentionally refuses ordinary resource observation rather than claiming cleanup. Preserve existing genesis fixture and prior archive structural selectors.

## Rev245 — same original prepared diagnostic source observation and explicit physical boundary

A nonempty fixture lease retains the original Core attempt lineage at binding and exposes `recheck_completed_source` only after exact original local completion. Before accessing the selected source it authenticates the exact provided Core Prepared candidate, original source slot and originating grant lineage; unrelated grant or staged candidate cannot invalidate an otherwise valid source. It rechecks the original retained typed B1, same proof/suffix, original selected point scope and actual reopened observation through the existing owner comparison port, checks the exact Prepared candidate again, and propagates any failure after original authentication by invalidating that same Core source slot before returning. A changed CURRENT after Prepared must therefore cause subsequent diagnostic finish to refuse; restoring prior bytes cannot clear this invalidation. This optional host-composed observation does not synchronize physical media and Core atomically or provide a stable live source pin. The immutable diagnostic marker is not an ordinary row or proof of production disclosure.

The public StorageAPI `ReopenedMaterialization` trait may be implemented by a byte-only adapter returning the same independent expected bytes and a fabricated successful recheck. Such a source can qualify only these inert logical comparisons, never physical provenance, a concrete Native drain, or authorized data retrieval. Backup has no new Native dependency and issues no physical drain witness. The selected static fixture host must independently retain the actual original Native inspection identity, register exact Core provider work/Resource charge, finish local source point and recheck exact Prepared, end all selected/lease and B1/H1 borrows, consume the actual original Native owner with checked member/fence settlement, compare concrete native drain identity, then consume original Resource settlement in Core before the diagnostic marker can finish. A Resource marker alone is not physical evidence; fixture host composition is distinct from production provider authority. Missing or failed concrete drain is unresolved/refusal, never manufacture a successful result.

## Rev246 — consuming exact Prepared slot handoff; retained-fence diagnostic sequencing

`NonemptyHistoryFixtureSourceLease.into_prepared_source_slot` consumes the exact original locally completed lease only after successful exact Prepared-bound recheck with original lineage, same source and qualified selected cut. Any prior neutral fact/completion borrow must end before moving this lease. Fresh, pending, refused, cancelled, foreign prepared/grant or failed original source checks cannot extract the slot. Pending original local source work retains its existing fail-closed Drop behavior. Successful extraction moves only the original Core slot, never a new slot, provider token, physical retention witness or proof of data authority. It permits a static fixture host to continue checking/invalidate that one staged original diagnostic registration after all immutable source/selection borrows end, without a Backup→Native dependency. A terminal slot cannot start new work: original Core phase checks remain owner-controlled.

Separate Native/Platform retention evidence is required after member drain. In the closed cooperative local fixture, the exact original exclusive lock/root/anchor/parent identity must remain held and rechecked through the diagnostic terminal decision; the original member bytes are fully rechecked immediately before draining their read handles. Retained-root liveness after member drain does not imply continued original member bytes, hostile direct filesystem write exclusion, atomic source/current-policy publication, ordinary row transfer or production provider authority. Any failed authenticated retained-root/fence check invalidates the original slot before terminal handling; a foreign retained identity cannot be substituted by comparing bytes/digest labels. The fixture host independently validates exact Native drain/retention witness and original Resource charge and separately settles retained fence only after the Core terminal decision (or explicit refusal/checked cleanup). Unknown unlock or retention cannot attest physical or accounting completion. The public comparison trait is not this concrete physical authority.

Same-store writable promotion remains held by the existing [restore and promotion contract](../../../docs/implementation/79-d1c-restore-and-promotion.md). Neither this slot handoff, diagnostic decision nor Native read retention constructs a fresh isolated destination, transfers durable writer authority or publishes CURRENT. Required independent next evidence: exact disjoint target root/identity and no-overwrite conditional staging, source B1/H1 actual selected authoritative cut and complete outcomes/allocation high-water verification, typed recovery plus readback of target's same cut and identity, current custody/governance at publication, then separately qualified old writer exclusion, original transfer/resolution identity and actual file+parent durability for target publication. A byte-identical destination alias swap, source-tail movement, old writer still live, unknown barrier or changed governance refuses. Rotation similarly requires exact original qualified checkpoint/recovery and matching successor coordinates, old original writer fencing, checked staged successor and exact authorized atomic publication; no raw positive booleans or older fallback. Public writer/restore/promotion, protected/encrypted storage and production release remain unqualified.

At the selected diagnostic terminal gate, the host must pass the exact still-owned retention charge borrowed from the concrete Native retained wrapper together with the original Core retention work. A sibling, settled, foreign or recreated charge does not qualify. The one-shot postterminal release permit is distinct from that borrowed charge; checked Native/Platform unlock consumes the original dispatch against exact charge and returns its exact Resource settlement marker, then Core consumes the permit with that marker. A Resource marker cannot substitute for Native identity, and the retained charge must not be released before terminal.

## Rev247 — exact typed B1 flat staging prerequisite and actual disjoint readback

The existing archive-id1 fixture scope admits an inert typed source staging plan. `prepare_typed_b1_stage` accepts solely the retained independently verified `TypedReopenedSnapshot` and independently expected exact B1 cut, bundle footer, allocation high-water and physical coverage. Revalidate original full typed state, source media observation, store and original archive bytes; mismatch refuses. `TypedB1StagePlan.member` yields an exact original validated member in canonical B1 ordinal order (role, writer/object, digest and bytes), never a destination path, caller-derived filename or publication instruction. Count is the actual validated roster with checked conversion, not a hardcoded application member limit. Original source proof remains borrowed. An original attempted source check that fails is sticky for this plan; returning bytes to the previous state cannot launder a failed stage. Foreign ledger rejection precedes the source check and cannot poison original plan. No detached structural-only nonempty base, no fabricated high-water, no fallback nearest cut.

The concretely selected static filesystem fixture host alone acquires the original Native source and a new disjoint Platform destination under that original fence, exact attempt lineage and expected roster size. Destination names are generated flat private ordinal names by Platform. Original bootstrap CURRENT and Store.meta are copied **as ordinal member bytes**, not installed as database bootstrap files or published to a database root. Reject source path, nested source descendant and pre-existing destination; no overwrite, aliases or implicit adoption. Platform owns copied member creation, synchronization, retained exact file names and identities, independent charged actual readback, complete directory inventory, and checked local disposal. Backup has no direct Platform or Native dependency and no production destination write permission.

`compare_readback` compares the complete supplied readback roster, in original B1 order, via the existing single exact B1 compare/metadata owner (role, writer/object, length and every byte, allocation H and coverage); typed original source and exact B1 footer/cut/state are rechecked before and after. Missing, extra, duplicate, wrong order/role or changed bytes refuse. The private-constructed `B1StageReadback` contains only an inert compared-byte diagnostic, not a destination physical root or trust proof, actual restored/readable database, publication, target open or promotion. A public byte observer can fabricate copies; only actual independent static host inspection qualifies the selected local physical stage. Readback buffers explicitly settle, failed staging remains private and unadopted without deleting or changing unrelated existing occupants, and source remains unchanged. Current original policy authorization and real fresh target read-only materialization are separate gates; point permission is not destination-write authority.

Acceptance: actual Native typed B1 F6/E2/H4, exact seven members (Store.meta68, selected slot100, manifest573, outcome2114, segment1072, sealed WAL3590, header-only active64) staged through actual source fence to private flat destination; independent readback matches 8225-byte B1 raw SHA-256 000dedbdd1f7fa1049fa675b07c974a26a1bc24ef95c6738e35ba220b96ae74a and B1 footer ad589950bc4329186f3a897034e93428c1efe931886a0bb805c0c9470027188e. Real source path nested/existing conflict refusal, repeated ordinal without overwrite, wrong supplied cut/roster, actual same-content directory alias replacement, same-size member mutation, incomplete stage and foreign ledger/cancel refusal; restored source CURRENT cannot requalify a failed original plan. Independently reconstruct B1 wire from actual copied files; no data files named CURRENT.B or Store.meta in candidate stage. Checked known cleanup settles resource balance. No production/ordinary read-only published target, writable restore, successor CURRENT rotation, writer transfer, protected/encrypted storage or production readiness. Next distinct gate: exact Native target materialization/read-only reopen from these staged immutable bytes under separately admitted disjoint destination/custody, then independent complete logical replay/target readback and current authorization. Same-store writable promotion additionally needs external monotonic old-writer exclusion, frozen final recapture, exact transfer identity and durable target publication.

## Revision 248 — retained staged destination typed semantic replay and genesis parity

The existing archive-id1 `TypedB1StagePlan.verify_typed_readback` compares the exact complete stage roster and original source, reconstructs the canonical B1 bundle with existing format writer/parser and requires original cut/footer. Parse the manifest from supplied stage bytes; follow exact sealed predecessor chain from genesis and fresh WAL scan for each complete selected member and header-only active bytes. Do not reuse the source WAL scans, cached semantic inventory or original outcome proof as the new result. The original retained Checkpoint proof independently compares exact manifest/outcome/objects and fresh WAL context/bytes, verifies complete materialized coverage and segment history, then performs fresh selected mixed typed replay. The existing B1 state owner recomputes typed state digest, H/F/E, physical coverage, catalog/liveness/outcome/allocation counts and compares all facts with the original independently qualified snapshot. For each independent typed point expectation at the exact B1 frontier, the selected history must validate the descriptor/key and return the expected absent, tombstone with exact position, or live canonical row bytes and exact position. Invalid key, precreation/nonexistent descriptor, wrong point/version/content, omitted/changed member, differing cut, incomplete ancestry, stale original source, cancellation or foreign ledger refuse. Work and nested scans/history/manifest/bundle/readback buffers are grant-bound and checked-disposed, with no arbitrary point-count limit. Inert semantic result includes compared facts and checked point count, never raw row output or native authority.

The static fixture host retains actual Platform stage readback custody from physical independent files before owner replay until after full target inventory/identity/bytes recheck. The host MUST complete the exact readback lease and stage disposition successfully before accepting this local diagnostic. An inert Backup semantic result alone is insufficient: public byte arrays can be copied or fabricated, and physical stage corruption or namespace replacement after replay invalidates the host result even if the original bytes are restored. Actual stage contains flat private ordinal files, not a published database or reopened Native target. No CURRENT bootstrap installation or promotion. No new dependency or selector. True fresh Native target materialization/reopen, independently admitted destination auth, old-writer exclusion, final source recapture, exact transfer identity and durable publication remain held.

Within existing archive-history-source-fixture selection, genesis HistoryFixtureSourceLease now has parity with nonempty original Prepared-bound `recheck_completed_source` and consuming `into_prepared_source_slot`. Retain exact original grant lineage from binding. Before rechecking the actual retained selected genesis semantic fixture require original settled phase, originating lineage and exact authentic Prepared slot; unrelated attempts cannot invalidate it. Recheck exact original immutable B1/H1/semantic ownership before/after Prepared comparison; genuine original failure invalidates that original source slot. Successful handoff consumes only exact completed lease and returns original move-owned Core source slot. Detached H1 history is not physical Native provenance. Both actual root and original provider work/retention must be checked separately by the static host. No new live authority, policy, ordinary disclosure, writer or native retention witness.

Acceptance: real nonempty selected F6/E2/H4 staged seven-member files with actual retained Platform capture. Recompute original B1 8225 bytes/footer and typed facts (2 descriptors, 2 live rows, 8 outcomes, 3 allocations, End27), compare both independent relation/KV live points at version6. Wrong point version, absent instead of live, wrong value, missing roster and exact original reused scan refuse. Actual mutated destination after semantic check fails retained target recheck and sticky finish even after original bytes restored. Explicit buffer/stage disposal and zero residual on known outcomes. Separate dual-genesis source host must test original Prepared slot movement and physical owner checks before terminal; all other held production gates unchanged.
