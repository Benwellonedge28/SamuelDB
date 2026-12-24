---
document_id: "SDB-DOC-1BC318E0383337818FFC"
title: "Rust contract: crates/samueldb-recovery/src/undo.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/undo.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/undo.contract.md"
implementation_path: "crates/samueldb-recovery/src/undo.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1BC318E0383337818FFC-813FFB0E44","REQ-1BC318E0383337818FFC-6D2BA34116","REQ-1BC318E0383337818FFC-R151-01","REQ-1BC318E0383337818FFC-R151-02","REQ-1BC318E0383337818FFC-R159-01","REQ-1BC318E0383337818FFC-R160-01","REQ-1BC318E0383337818FFC-R224-01"]
test_ids: ["TEST-1BC318E0383337818FFC-A2E94225D0","TEST-1BC318E0383337818FFC-BD8C88C062","TEST-1BC318E0383337818FFC-765BC025D7","TEST-1BC318E0383337818FFC-R151-01","TEST-1BC318E0383337818FFC-R151-02","TEST-1BC318E0383337818FFC-R159-01","TEST-1BC318E0383337818FFC-R160-01","TEST-1BC318E0383337818FFC-R224-01"]
referenced_requirement_ids: ["F11","F19","F75"]
prior_document_sha256: "9cbf0324ebeae5157bbf30c49cff40ea9bfcc6bd55e02b2b1dfd913f375c4a0e"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f449a46f9328d183f7a65a4cc329c2b6386613b7a1232b534347d71f0331c5b8"
paired_requirement_tests: [{"requirement":"REQ-1BC318E0383337818FFC-R151-01","test":"TEST-1BC318E0383337818FFC-R151-01","status":"NotRun"},{"requirement":"REQ-1BC318E0383337818FFC-R151-02","test":"TEST-1BC318E0383337818FFC-R151-02","status":"NotRun"},{"requirement":"REQ-1BC318E0383337818FFC-R159-01","test":"TEST-1BC318E0383337818FFC-R159-01","status":"NotRun"},{"requirement":"REQ-1BC318E0383337818FFC-R160-01","test":"TEST-1BC318E0383337818FFC-R160-01","status":"NotRun"},{"requirement":"REQ-1BC318E0383337818FFC-R224-01","test":"TEST-1BC318E0383337818FFC-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-recovery/src/undo.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-recovery/src/undo.rs` · **Owner:** [recovery authority](../../../docs/implementation/crates/recovery.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Proven unpublished staging and generation references produce safe discard plan.

This file operates inside the recovery boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Never infer rollback of an acknowledged or uncertain authoritative decision from missing temporary data.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ResolutionRequired preserves ambiguous objects and admission fence.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Leave staged uncommitted object and durable uncertain marker; only proven unpublished junk is eligible.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Recovery boundary and independently checked evidence (R081)

Accept a discard request only for immutable staged identity proven unpublished, detached and no longer borrowed by applicable dependencies. A missing file name after restart is not proof of detachment or prior authoritative rollback. If a barrier may have landed, resolve exact intended root and staged reference before deleting; do not infer logical undo from physical cleanup.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Detached-stage cleanup consumes exact unpublished immutable identities and qualified proof no required owner references them. Check detachment before issuing removal, compare current identity at effect, then accept only confirmed absence for that object. Do not translate a path-not-found observation into proof of logical rollback. Fixture lost slot publication followed by unreadable stage stays unresolved until publication authority accounts for the exact object.

## Paired interface R090 · B12

[Integration rule B12](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b12) · [Counterpart](../../../crates/samueldb-recovery/src/recovery_state.contract.md).

B12 consumer of recovery/src/recovery_state: accept a scoped detached candidate/discard classification only after comparing exact immutable instance, verified no-surviving-owner proof and applicable provider removal conditions. Unknown adoption retains evidence and requires exact Resolve before cleanup. Fixture lost adoption reply plus renamed object forbids deletion/reclamation; confirmed never-published isolated stage can be retired once borrowers drain without inferring logical rollback.

## Implementation acceptance R094-STORAGE-17

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate DETACHED-CLEANUP: accept exact identity plus independently proved nonpublication and no surviving owner before obtaining deletion lease; confirm same-instance removal before returning capacity. Fixture lost publication reply and a replacement object at same path: no remove or inferred abort from either. A never-published stage with confirmed detachment can release once the final borrowed inspection handle drains.

## End-to-end schedule R098-S08-3

[Implementation schedule S08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s08) · [Step 1](../../../crates/samueldb-storage-native/src/io.contract.md#end-to-end-schedule-r098-s08-1) · [Step 2](../../../crates/samueldb-storage-api/src/error.contract.md#end-to-end-schedule-r098-s08-2). Documentary acceptance only; not executed.

S08 cleanup, phase 3: ask to remove exact candidate under original scope after seeing inaccessible temporary path while S08 classification still unresolved. Original path loss or replacement does not prove unpublished immutable identity; block deletion and credit pending owner Resolve. Positive control proves never-published exact stage detached/no borrowers and confirms provider removal, then releases ownership once. No logical rollback is inferred from temporary artifact cleanup.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: qualified recovery cleanup fixture traces immutable staged identity, independent no-surviving-member/never-published proof, provider removal and confirmed credit. Inject lost publication reply followed by reuse of a path under another object. No deletion, refund or inferred logical undo until exact original authority resolves. Known detached control cleans once after last borrower drains; duplicate cleanup cannot free new occupant.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: accept only owner-established exact never-published/detached identity and no-surviving-reference proof from selected recovery state. Execute eligible removal through existing scoped provider interface; confirm actual same-object retirement before releasing credits to resource owner. Unknown install or path reuse stops deletion regardless of apparent missing temporary file, and physical stage discard never represents a logical transaction undo.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Never-published candidate proved detached with no surviving borrower permits authorized physical cleanup against exact identity, then confirmation and single release. Adoption possibly occurred, or path changed without exact proof, means retain command identity and ask original authority to resolve; no deletion, capacity refund or logical rollback. Cleanup owner handles physical removal only, leaving authoritative affirmative abort/commit to transaction owner.

## Master clause reconciliation R117 M13-015

[Pinned master clause M13-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L689-L689) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m13-015). Reviewed-partial; design only, runtime NotRun.

Record destructive maintenance interruption by exact original cleanup identity and last positively verified detachment/removal step under already qualified ownership. Before effect, a definitely rejected operation may release its temporary attempt when drained. After possible removal, reconcile against same object and provider evidence rather than issuing a second mutation or inferring logical rollback. Preserve unresolved credit/roots and refuse if the original identity can no longer be verified.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: scoped native/G1-V private-stage cleanup remains disabled until owner proves exact identity, never-published or detached status and absence of surviving borrowers. Lost adoption proof or same pathname is insufficient to release capacity or infer logical abort. Requalify scoped original disposition and provider-confirmed removal; charge uncertainty conservatively, with active root, current owner and other retained scopes untouched.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: exact detached-stage identity and publication absence come from qualified recovery/installation owner, deletion via existing StoragePort. Do not import native allocator/filesystem internals or invoke logical transaction rollback to dispose of bytes. Unknown install, still-active borrow or path reuse denies credit/removal until exact owner Resolve; original recorded outcome stays unchanged.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet DETACHED-STAGE-OBJECT-REUSE, NotRun: mark stage A exact identity, lose original authority result, then create unrelated object B at same address/name in isolated fixture. Independent cleanup authority ledger blocks A retirement while unresolved and B is never authorized for this cleanup. Reviewer checks no deletion or refund on ambiguous comparison, and exact single release when separate control proves never-published A detached and unborrowed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Recovery boundary and independently checked evidence (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-recovery/src/undo.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L27: Recovery boundary and independently checked evidence (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1BC318E0383337818FFC-813FFB0E44 | 12 | requirement_group |
| REQ-1BC318E0383337818FFC-6D2BA34116 | 17 | requirement_group |
| TEST-1BC318E0383337818FFC-A2E94225D0 | 22 | evidence_group |
| TEST-1BC318E0383337818FFC-BD8C88C062 | 55 | evidence_group |
| TEST-1BC318E0383337818FFC-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume exact immutable staged identity and qualified evidence of nonpublication, detachment and zero surviving required owner references/borrows. Output scoped discard plan and confirmed cleanup evidence; physical removal is provider-owned conditional effect, not logical undo.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [recovery_state.contract.md](recovery_state.contract.md) · [analysis.contract.md](analysis.contract.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md).

### Normative behaviour and paired verification

**REQ-1BC318E0383337818FFC-R151-01.** MUST restrict discard to independently proven unpublished detached identities; unknown terminal/adoption or active required reference is ineligible. A missing name, unreadable bytes or timeout does not prove transaction rollback or object detachment.

**TEST-1BC318E0383337818FFC-R151-01 (NotRun; verifies REQ-1BC318E0383337818FFC-R151-01).** Two objects share a recycled path name: A proven unpublished attempt and B original install with lost response. Request cleanup by name alone: refuse. After exact identity/no-reference proof for A, A alone eligible; B retains pins and resolve duty even when original temporary name disappears.

**REQ-1BC318E0383337818FFC-R151-02.** MUST recheck exact identity, fence and surviving references at conditional removal; report retirement/credit only on qualified actual cleanup proof for that object. Repeated cleanup cannot release another allocation or infer historical NotAdmitted.

**TEST-1BC318E0383337818FFC-R151-02 (NotRun; verifies REQ-1BC318E0383337818FFC-R151-02).** Plan discard for detached stage generation 5. Before removal, generation 6 replaces it at same path; conditional check refuses deleting 6 and frees no credit. Independently prove absence for exact 5 and no owners, retire once; duplicate stale reply cannot free 6 or alter operation disposition.

### Applicability and open decisions

Only proven private-stage cleanup; acknowledged or ambiguous durable decisions belong to original owner resolution. No logical compensation or ordinary append resumption in this module.

**Open before D4:** Exact provider conditional deletion, proof of no surviving owner and charged-retirement evidence must be implemented with owner ports.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Undo MUST NOT turn incomplete terminal evidence into a durable abort or touch committed prefix effects. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md).

**REQ-1BC318E0383337818FFC-R159-01.** Undo MUST NOT turn incomplete terminal evidence into a durable abort or touch committed prefix effects.

**TEST-1BC318E0383337818FFC-R159-01 (NotRun; verifies REQ-1BC318E0383337818FFC-R159-01).** At P02 admitted scope has interrupted terminal write; no terminal effect published and status remains unknown.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Undo MUST NOT decrement H, discard accepted allocations or synthesize abort from their missing terminal decision. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md).

**REQ-1BC318E0383337818FFC-R160-01.** Undo MUST NOT decrement H, discard accepted allocations or synthesize abort from their missing terminal decision.

**TEST-1BC318E0383337818FFC-R160-01 (NotRun; verifies REQ-1BC318E0383337818FFC-R160-01).** Recover verified reserve 02 followed by no TxBegin; leave 02 burned, same scoped key unresolved, no durable abort.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev224 — D1C-ID1 checked recovery candidate

**REQ-1BC318E0383337818FFC-R224-01.** Unresolved terminal is UnknownOutcome, never a synthesized abort, decrement H or destructive rollback. Reserve-only remains a candidate with terminal completeness false.

**TEST-1BC318E0383337818FFC-R224-01 (verifies REQ-1BC318E0383337818FFC-R224-01).** Unknown terminal classification; no durable abort/repair through this module. Actual integrated evidence is recorded in the separate register.
