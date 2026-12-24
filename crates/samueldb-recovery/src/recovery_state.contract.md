---
document_id: "SDB-DOC-7F3588BFE953239E9FCA"
title: "Rust contract: crates/samueldb-recovery/src/recovery_state.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 225
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/recovery_state.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/recovery_state.contract.md"
implementation_path: "crates/samueldb-recovery/src/recovery_state.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7F3588BFE953239E9FCA-813FFB0E44","REQ-7F3588BFE953239E9FCA-6D2BA34116","REQ-7F3588BFE953239E9FCA-R151-01","REQ-7F3588BFE953239E9FCA-R151-02","REQ-7F3588BFE953239E9FCA-R159-01","REQ-7F3588BFE953239E9FCA-R160-01","REQ-7F3588BFE953239E9FCA-R161-01","REQ-7F3588BFE953239E9FCA-R162-01","REQ-7F3588BFE953239E9FCA-R163-01","REQ-7F3588BFE953239E9FCA-R224-01","REQ-7F3588BFE953239E9FCA-R225-01"]
test_ids: ["TEST-7F3588BFE953239E9FCA-A2E94225D0","TEST-7F3588BFE953239E9FCA-53324E2052","TEST-7F3588BFE953239E9FCA-F6E841C861","TEST-7F3588BFE953239E9FCA-R151-01","TEST-7F3588BFE953239E9FCA-R151-02","TEST-7F3588BFE953239E9FCA-R159-01","TEST-7F3588BFE953239E9FCA-R160-01","TEST-7F3588BFE953239E9FCA-R161-01","TEST-7F3588BFE953239E9FCA-R162-01","TEST-7F3588BFE953239E9FCA-R163-01","TEST-7F3588BFE953239E9FCA-R224-01","TEST-7F3588BFE953239E9FCA-R225-01"]
referenced_requirement_ids: ["F11","F19","F75"]
prior_document_sha256: "721136968d608c7d5c0280a571ac5ddfec46860697b80625636984c8904e4eca"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dc08c5e9cd9b1eda5a1b6789522097b3de7fa37704ca485a9bb66dd09483a3d8"
paired_requirement_tests: [{"requirement":"REQ-7F3588BFE953239E9FCA-R151-01","test":"TEST-7F3588BFE953239E9FCA-R151-01","status":"NotRun"},{"requirement":"REQ-7F3588BFE953239E9FCA-R151-02","test":"TEST-7F3588BFE953239E9FCA-R151-02","status":"NotRun"},{"requirement":"REQ-7F3588BFE953239E9FCA-R159-01","test":"TEST-7F3588BFE953239E9FCA-R159-01","status":"NotRun"},{"requirement":"REQ-7F3588BFE953239E9FCA-R160-01","test":"TEST-7F3588BFE953239E9FCA-R160-01","status":"NotRun"},{"requirement":"REQ-7F3588BFE953239E9FCA-R161-01","test":"TEST-7F3588BFE953239E9FCA-R161-01","status":"NotRun"},{"requirement":"REQ-7F3588BFE953239E9FCA-R162-01","test":"TEST-7F3588BFE953239E9FCA-R162-01","status":"NotRun"},{"requirement":"REQ-7F3588BFE953239E9FCA-R163-01","test":"TEST-7F3588BFE953239E9FCA-R163-01","status":"NotRun"},{"requirement":"REQ-7F3588BFE953239E9FCA-R224-01","test":"TEST-7F3588BFE953239E9FCA-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-recovery/src/recovery_state.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-recovery/src/recovery_state.rs` · **Owner:** [recovery authority](../../../docs/implementation/crates/recovery.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified manifest, retained pins and ordered verified data/evidence → bounded recovery or repair step

This file operates inside the recovery boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use only qualified redundant history; quarantine ambiguity; never reclaim live pins or invent a commit

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Quarantined or Unsupported; no speculative fallback

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inject required-prefix gap and confirm refusal; safe pin remains protected
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Repair against the authoritative root (R077)

REPAIR-ADOPT1 distinguishes private stage, verified conditional install and ordinary reopen validation. Unknown install remains fenced pending exact operation/root resolution; if active authority changed, discard or replan without relabeling any old evidence.

## Recovery boundary and independently checked evidence (R081)

Own exact recovery attempt and namespace, selected root, validation envelope and fence. No private stage grants ordinary Ready, and callback from a superseded attempt cannot establish that current validation passed. Keep unresolved adoption evidence scoped and leave cleanup fenced; a fresh attempt must qualify the new authority rather than copy readiness.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

RecoveryState is keyed by attempt and selected root; consume private stage verification, qualified adoption evidence and independent reopen result in that order. Do not reuse validation across a new root identity. On late refusal remain isolated and protect unresolved adoption stages; clear only known unreachable attempts. Fixture delayed Ready callback for superseded attempt cannot activate new root, even if it has identical row digest.

## Paired interface R090 · B12

[Integration rule B12](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b12) · [Counterpart](../../../crates/samueldb-recovery/src/undo.contract.md).

B12 producer to recovery/src/undo: classify exact recovery attempts and candidate object identities as unresolved, installed or eligible for detached cleanup only after authority evidence resolves; no general delete by approximate path or observer timeout. Keep unresolved attempts charged and evidence pinned. Fixture recovery status loses an adoption reply: candidate is not detached simply because later diagnostics no longer see the temporary name.

## Implementation acceptance R095-STORAGE-24

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate SAME-ATTEMPT-RESOLVE: inject failure after candidate physical installation may have happened, then deliver late verifier proof for a different attempt with identical logical rows. Keep exact current attempt isolated and reject borrowed proof; resolve only original matched root/operation. Successful physical validation and qualified reopen are distinct. Never free old damaged authority's dependencies before evidence confirms decision and separate cleanup eligibility.

## End-to-end schedule R100-S08-2

[Implementation schedule S08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s08) · [Step 1](../../../crates/samueldb-checkpoint/src/lib.contract.md#end-to-end-schedule-r100-s08-1) · [Step 3](../../../crates/samueldb-recovery/src/redo.contract.md#end-to-end-schedule-r100-s08-3). Documentary acceptance only; not executed.

S08 recovery attempt qualification, phase 2: bind attempt A to exact selected root and required local publication proof (no distributed authority implied). During attempt B replay receive delayed validation result from A with equal row digest. Discard stale callback and preserve B's own unresolved/protected dependencies; control matching attempt with exact anchor may proceed to isolated apply. No ordinary readiness or cleanup from a stale valid descriptor.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: in existing qualified recovery coordination fixture trace isolated stage, adoption attempt, exact provider result and separately matched reopening. Force delayed success callback from previous attempt with equal visible rows; independent authority ledger expects current attempt still blocked. New Ready, deletion of stale-but-uncertain staged object or drifting ownership from same location but different identity prevents signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require scoped selected-root identity from analysis and owner-issued publication/installation evidence before each recovery transition. Keep private stage, verified adoption and exact ordinary reopen distinct, returning readiness facts only for the current attempt to composition. Unknown installs preserve original resolution identity; stale callbacks or readable stage cannot clear isolation or release prior dependencies.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: verified private stage can prepare conditional adoption but cannot expose Ready; attempted adoption with unclear response remains isolated for same-attempt exact owner resolution. Qualified matching adoption and ordinary reopen evidence is separate from late result for replaced attempt. Preserve original candidate/required roots if unresolved, draining only disposable temporary work. Never clear quarantine by matching row digest alone.

## Master clause reconciliation R119 M23-013

[Pinned master clause M23-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1132-L1132) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m23-013). Reviewed-partial; design only, runtime NotRun.

A recovery test must distinguish planned phase order, injected fault actually reached, condition of durable artifact at restart and exact classified owner outcome after reopen. If the fault injector cannot prove it interrupted between the intended attempt's stage and publication result, mark that case unproved rather than inferred tested. Keep scope/profile, exact artifact and independently checked receipt/row oracle bound to each attempt; no production qualification from fixture design.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C ordinary readiness evidence follows isolated verified replay and exact current-root, owner-controlled installation/reopen as required. Unknown install, stale completion or substituted identity blocks live release; cleanup only proved private work. Resolve exact original attempt with retained root dependencies, and revalidate current reopened scope under current grants before admitting owner-led service.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: ordered recovery state consumes scoped selected observations through StoragePort and independent checkpoint/WAL plus transaction-owner application evidence. No direct platform/native storage, backup or service-composition edge to infer adoption from names or emit Ready while installation unproved. Preserve exact attempt/root and blocked state on ambiguity, return staging/readiness facts separately so composing owner decides admission.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-STALE-ATTEMPT, NotRun: owner records attempt A selected root and then starts B after independent authority change. Inject late A completion while B protected. Reviewer verifies no B Ready, no dropping A uncertainty by equal row digest, and no wrong-generation cleanup. Control exact owner publication/reopen evidence permits only scope-matched next stage, not automatic protected or distributed promotion.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L31: Recovery boundary and independently checked evidence (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-recovery/src/recovery_state.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R123 | Review section |
| Observability | L31: Recovery boundary and independently checked evidence (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7F3588BFE953239E9FCA-813FFB0E44 | 12 | requirement_group |
| REQ-7F3588BFE953239E9FCA-6D2BA34116 | 17 | requirement_group |
| TEST-7F3588BFE953239E9FCA-A2E94225D0 | 22 | evidence_group |
| TEST-7F3588BFE953239E9FCA-53324E2052 | 59 | evidence_group |
| TEST-7F3588BFE953239E9FCA-F6E841C861 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

RecoveryState tracks one exact attempt, source/incarnation, selected root, fence, pins, stage validation, conditional adoption and independent reopen status. Expose typed transition disposition; keep private stages and unresolved owners fenced. Does not own storage or transaction publication.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [analysis.contract.md](analysis.contract.md) · [undo.contract.md](undo.contract.md) · [replay.contract.md](replay.contract.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md).

### Normative behaviour and paired verification

**REQ-7F3588BFE953239E9FCA-R151-01.** MUST bind every validation/adoption/reopen result to same exact current attempt/root/fence and require transition order private validation → qualified adoption → independent normal reopen before offering readiness to owner. Identical logical rows cannot substitute for proof continuity.

**TEST-7F3588BFE953239E9FCA-R151-01 (NotRun; verifies REQ-7F3588BFE953239E9FCA-R151-01).** Attempt A validates root R1; authority changes to R2 with identical rows and starts B. Deliver delayed A Ready/reopen callback. B remains unqualified; neither current pointer nor admission changes. Require B-specific validation, adoption evidence and reopen; old pins released only when independently eligible.

**REQ-7F3588BFE953239E9FCA-R151-02.** MUST classify uncertain adoption as unresolved and fenced; preserve exact stage evidence and grants until owner resolves original install. No detached-cleanup classification from a renamed/missing temporary path or observer timeout.

**TEST-7F3588BFE953239E9FCA-R151-02 (NotRun; verifies REQ-7F3588BFE953239E9FCA-R151-02).** Crash after conditional root install invocation, lose acknowledgement, and remove original visible temp name via namespace move. State remains unresolved with exact candidate identity and dependencies retained; cancel does not release candidate credit. Only matching original decision plus complete surviving-owner analysis permits cleanup/adoption classification.

### Applicability and open decisions

REPAIR-ADOPT1 private stage and ordinary reopen are separate; protected and replicated authority use their qualified bindings. No implicit stale fallback or logical rollback.

**Open before D4:** Exact transition enum, concurrency enforcement, retention/cleanup grants and interrupted-adoption runtime injection remain open.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Recovery state MUST keep UnknownOutcome when terminal I/O may have occurred and persistence proof is absent. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md).

**REQ-7F3588BFE953239E9FCA-R159-01.** Recovery state MUST keep UnknownOutcome when terminal I/O may have occurred and persistence proof is absent.

**TEST-7F3588BFE953239E9FCA-R159-01 (NotRun; verifies REQ-7F3588BFE953239E9FCA-R159-01).** P03 complete record becomes readable after uncertain sync; with new barrier unavailable stay unknown and fenced.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Recovery state MUST separate prefix verified, allocation ledger verified, terminal outcome known and writer ready; ambiguous physical reserve append cannot qualify ordinary writer admission. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Recovery implements the transaction-owned abstract RecoveredStateSource through existing recovery→transaction edge. The returned handoff transfers the exact admitted provider-instance/fence evidence, coherent F/E and H, current allocation/outcome coverage and owned retention into the same transaction adapter. No independent native open, new writer, registry lease, or freestanding Ready marker minted by recovery. Missing or changed original proof remains fenced. Core consumes only the adapter through its separate durable port; no reverse transaction→recovery edge.

Controlling design references: [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md).

**REQ-7F3588BFE953239E9FCA-R160-01.** Recovery state MUST separate prefix verified, allocation ledger verified, terminal outcome known and writer ready; ambiguous physical reserve append cannot qualify ordinary writer admission.

**TEST-7F3588BFE953239E9FCA-R160-01 (NotRun; verifies REQ-7F3588BFE953239E9FCA-R160-01).** Short-write reserve 02 after possible submission; keep admitted scope unknown and fence, even if verified prefix yields H=1.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode 3 D1C-ID1 only. Recovery MUST transfer the live instance/fence and owned retention together; failed adoption leaves responsibility with current owner until drained or exclusion independently established. No change to G1-V, existing formats, or positive reclaim/repair qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-7F3588BFE953239E9FCA-R161-01.** Recovery MUST transfer the live instance/fence and owned retention together; failed adoption leaves responsibility with current owner until drained or exclusion independently established.

**TEST-7F3588BFE953239E9FCA-R161-01 (NotRun; verifies REQ-7F3588BFE953239E9FCA-R161-01).** Lose receiver before adoption while old I/O may finish; contender cannot acquire mutation authority through the failed handoff.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-7F3588BFE953239E9FCA-R162-01.** Historical inspection state MUST stay distinct from ordinary Ready, with privately validated extent, selected cutoff and read-only qualified output recorded separately; cannot adopt or return a writer lease.

**TEST-7F3588BFE953239E9FCA-R162-01 (NotRun; verifies REQ-7F3588BFE953239E9FCA-R162-01).** NotRun: Full seal succeeds and selection is earlier than latest terminal; result allows inspection only, while attempted transition to Ready is denied.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [protected_authority.contract.md](protected_authority.contract.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-7F3588BFE953239E9FCA-R163-01.** Recovery state MUST track protected stage/barrier evidence, uncertain original root publication, proved allocated-only successor, and proved terminal publication as distinct classifications; uncertainty does not become local Ready.

**TEST-7F3588BFE953239E9FCA-R163-01 (NotRun; verifies REQ-7F3588BFE953239E9FCA-R163-01).** NotRun: Supply durable staged reserve but no CAS result; then exact current root inclusion but no terminal. Only second establishes burn, neither supplies a terminal receipt.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev224 — D1C-ID1 checked recovery candidate

**REQ-7F3588BFE953239E9FCA-R224-01.** Inert private Transaction replay is never usable writer, receipt or live provider state. Prefix/ledger verified and terminal completeness reported separately; every unresolved reservation prevents all-terminal-known. Torn, incomplete and uncertain state remains fenced. Recovery does not implement actual RecoveredStateSource until exact transferred provider-instance/fence/owned retention qualified; writer_ready always false.

**TEST-7F3588BFE953239E9FCA-R224-01 (verifies REQ-7F3588BFE953239E9FCA-R224-01).** Compile-negative nonexistent writer promotion; no real recovered-state adoption or provider proof. Actual integrated evidence is recorded in the separate register.


## Rev225 — Exact inert terminal and physical evidence controls

**REQ-7F3588BFE953239E9FCA-R225-01.** A verified complete structural prefix exposes only cached counts of original committed, aborted and unresolved reservations. Counts remain absent for fenced/incomplete/torn candidates; sum must equal H-1 for the untrimmed admitted mode3 profile. These counts do not validate typed logical application or qualify provider authority, and cannot disclose individual operation bindings.

**TEST-7F3588BFE953239E9FCA-R225-01 (verifies REQ-7F3588BFE953239E9FCA-R225-01).** Exact terminal batch plus standalone abort returns 1 committed, 1 aborted, 0 unknown and writer_ready false; removing abort preserves 1 unknown and never fabricates abort; original grant custody fully released.
