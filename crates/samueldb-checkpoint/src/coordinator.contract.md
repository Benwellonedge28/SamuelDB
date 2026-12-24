---
document_id: "SDB-DOC-EA9F1E9BE3FFD8943262"
title: "Rust contract: crates/samueldb-checkpoint/src/coordinator.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 242
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-checkpoint/src/coordinator.rs"
contract_level: 4
design_path: "crates/samueldb-checkpoint/src/coordinator.contract.md"
implementation_path: "crates/samueldb-checkpoint/src/coordinator.rs"
parent_contract: "docs/implementation/crates/checkpoint.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EA9F1E9BE3FFD8943262-813FFB0E44","REQ-EA9F1E9BE3FFD8943262-6D2BA34116","REQ-EA9F1E9BE3FFD8943262-R151-01","REQ-EA9F1E9BE3FFD8943262-R151-02","REQ-EA9F1E9BE3FFD8943262-R159-01","REQ-EA9F1E9BE3FFD8943262-R160-01","REQ-EA9F1E9BE3FFD8943262-R162-01","REQ-EA9F1E9BE3FFD8943262-R163-01","REQ-EA9F1E9BE3FFD8943262-R224-CKP-01","REQ-EA9F1E9BE3FFD8943262-R225-CKP-01","REQ-EA9F1E9BE3FFD8943262-R226-01","REQ-EA9F1E9BE3FFD8943262-R227-REOPEN-01","REQ-EA9F1E9BE3FFD8943262-R228-TYPED-HISTORY-01","REQ-EA9F1E9BE3FFD8943262-R242-01"]
test_ids: ["TEST-EA9F1E9BE3FFD8943262-A2E94225D0","TEST-EA9F1E9BE3FFD8943262-8DBAC4B228","TEST-EA9F1E9BE3FFD8943262-36E14C9B42","TEST-EA9F1E9BE3FFD8943262-R151-01","TEST-EA9F1E9BE3FFD8943262-R151-02","TEST-EA9F1E9BE3FFD8943262-R159-01","TEST-EA9F1E9BE3FFD8943262-R160-01","TEST-EA9F1E9BE3FFD8943262-R162-01","TEST-EA9F1E9BE3FFD8943262-R163-01","TEST-EA9F1E9BE3FFD8943262-R224-CKP-01","TEST-EA9F1E9BE3FFD8943262-R225-CKP-01","TEST-EA9F1E9BE3FFD8943262-R226-01","TEST-EA9F1E9BE3FFD8943262-R227-REOPEN-01","TEST-EA9F1E9BE3FFD8943262-R228-TYPED-HISTORY-01","TEST-EA9F1E9BE3FFD8943262-R242-01"]
referenced_requirement_ids: ["F11","F19","P099"]
prior_document_sha256: "2be9f7289fa35b94d3d8d507dd1f6185c7e8356d6c19c512ff6b3694293d2429"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5ef7e6879c6f353dbabe43db210e7a6029d172a3b958b86f25c9573e6fd55a27"
paired_requirement_tests: [{"requirement":"REQ-EA9F1E9BE3FFD8943262-R151-01","test":"TEST-EA9F1E9BE3FFD8943262-R151-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R151-02","test":"TEST-EA9F1E9BE3FFD8943262-R151-02","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R159-01","test":"TEST-EA9F1E9BE3FFD8943262-R159-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R160-01","test":"TEST-EA9F1E9BE3FFD8943262-R160-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R162-01","test":"TEST-EA9F1E9BE3FFD8943262-R162-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R163-01","test":"TEST-EA9F1E9BE3FFD8943262-R163-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R224-CKP-01","test":"TEST-EA9F1E9BE3FFD8943262-R224-CKP-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R225-CKP-01","test":"TEST-EA9F1E9BE3FFD8943262-R225-CKP-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R226-01","test":"TEST-EA9F1E9BE3FFD8943262-R226-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R227-REOPEN-01","test":"TEST-EA9F1E9BE3FFD8943262-R227-REOPEN-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R228-TYPED-HISTORY-01","test":"TEST-EA9F1E9BE3FFD8943262-R228-TYPED-HISTORY-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R242-01","test":"TEST-EA9F1E9BE3FFD8943262-R242-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-checkpoint/src/coordinator.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-checkpoint/src/coordinator.rs` · **Owner:** [checkpoint authority](../../../docs/implementation/crates/checkpoint.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Committed frontier, snapshot and qualified barrier provider produce one atomically published checkpoint.

This file operates inside the checkpoint boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Write and sync immutable objects, then manifest, then authority slot and directory; retain protected WAL.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PublishUnknown blocks promotion or reclaim until verified.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash after manifest sync before slot durability and verify no needed WAL is reclaimed.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C coherent checkpoint candidate (R061)

Acquire exact committed data+catalog+policy frontier, scoped outcome inventory and terminal physical cursor together under authorized store fence, including abort-only WAL records. Charge private immutable stage and retained old pins separately. At publish validate descriptor and exact protected post-base required history; compare expected active root/epoch through the admitted checkpoint authority. Failed publication must not remove old root, eligible outcomes or retained WAL/backup pins. Checkpoint swaps storage generation only, not logical data commit. Fixture no new data, one abort imposes later physical cursor; checkpoint preserves eligible abort and exact prior data while retention rejects dropping live anchor. B1 capture remains separately constrained.

## Restart receipt evidence (R069)

Pin prior verified OutcomeRoot, contiguous physical suffix and proposed terminal cut. Hold evidence on unknown slot/namespace publication. Revalidate current qualified ancestry and other durable roots/pins before separate reclamation; publication does not itself dispatch deletion.

## Verified WAL and checkpoint replay boundaries (R079)

Resume only same admitted operation under still-qualified pinned predecessor and expected fence. Lost slot-barrier reply resolves original attempt; changed root requires fresh validation, not renaming staged artifacts.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-039](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-039), [M14-040](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-040), [M14-045](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-045).

Admit D1C boundary only after exact required images, selected descriptor/slot and namespace durability under existing authority. An image and file barrier alone do not move the protected terminal floor. If result is uncertain, hold the predecessor and required WAL, and resolve original checkpoint publication before providing a reclaim candidate.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input frozen source cut, exact predecessor fence, qualified file/namespace barriers and staged member grants; output published checkpoint evidence or unresolved attempt. Verify/sync member objects first, then publish manifest and selected slot under governing barriers without early pin release. Retain required predecessor and WAL when the directory barrier is unknown. Fixture member success plus missing slot/directory evidence returns no checkpoint publication, whereas complete qualified barriers establish the new candidate.

## Paired interface R089 · S05

[Integration rule S05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s05) · [Counterpart](../../../crates/samueldb-storage-native/src/free_space.contract.md).

S05 producer to storage-native/src/free_space (via existing authority/retention evidence, no new import): issue scoped published-checkpoint facts only after expected-root/fence compare, durable members, selected slot and parent barrier, then qualified reopen/revalidation where required. Receipt is a dependency input, not a deletion command. Lost namespace proof retains predecessor/WAL pins. Fixture candidate slot readable after lost parent barrier cannot authorize releasing the predecessor chain.

## Implementation acceptance R094-STORAGE-14

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate AUTHORITATIVE-CHECKPOINT: verify complete images, submit only under pinned root/fence, then require durable authority slot and parent barrier and promised revalidation under existing profile. Fault at three seams: before slot write, after slot write with lost result, and after qualified reopen. Only last case can report publication; middle case fences cleanup for same attempt, and first cleans only known-private unowned work.

## End-to-end schedule R098-S02-2

[Implementation schedule S02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s02) · [Step 1](../../../crates/samueldb-checkpoint/src/validation.contract.md#end-to-end-schedule-r098-s02-1) · [Step 3](../../../crates/samueldb-storage-native/src/free_space.contract.md#end-to-end-schedule-r098-s02-3). Documentary acceptance only; not executed.

S02 publication, phase 2: after successful private proof, compare exact predecessor/fence and complete member barriers, write authorized slot, then lose parent barrier response. Readable candidate alone yields PublishUnknown with pending exact attempt; control confirms approved publication and required reopen/validation. No cleanup instruction from lost response. Drain copy scratch but maintain selected/possible predecessor proof dependencies.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: instrument D1C checkpoint coordinator's exact selected-root/slot steps and provider parent-barrier witness with controlled crash immediately after slot write before known namespace durability. Independent oracle expects private or uncertain state at this fault point, no ordinary Ready or retirement. Positive qualified reopen shows matching original checkpoint and exact separately retained dependencies. Any new candidate treated as published solely from path readability is no-go.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: assemble independently validated staged descriptor, exact admitted catalog/MVCC snapshot, WAL coverage and qualified provider fence/barriers before submitting the existing conditional publication and namespace completion. Expose published checkpoint or unresolved operation separately; do not schedule reclaim from an unselected image. Resolving logical recovery belongs upstream, so repeated safe manifest observations are not a shortcut to borrowing recovery authority.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Private coherent stage with no publication attempt can release candidate-owned space after drain, without changing selected root. Slot/parent confirmation uncertain keeps required old and candidate bindings and blocks reclaim pending exact owner Resolve. Matching published proof and required reopen allow handoff of that checkpoint's evidence but do not themselves delete WAL; physical retirement requires independent surviving-root and pin closure.

## Master clause reconciliation R118 M13-009

[Pinned master clause M13-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L682-L682) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m13-009). Reviewed-partial; design only, runtime NotRun.

When candidate A is private and correct for predecessor P but a different candidate B publishes first, A's verification cannot be carried over by editing predecessor metadata. Reacquire scope and independently validate coverage of fresh candidate, or resolve original A if its handoff was ambiguous. Previous checkpoint protection may only end through owner proof retention, not by seeing a later numeric generation in a slot.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C checkpoint publish requires exact cut and complete checked outcome/member closure, expected authority comparison, explicit file/slot and required namespace durability and qualified reopening as specified. Verified private image alone does not qualify ordinary release or WAL reclaim. Lost publication confirmation keeps both applicable proof sets protected and fences retirement pending exact Resolve.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: allowed WAL, MVCC/catalog and StoragePort inputs establish exact original outcome coverage, frozen logical image and physical publication evidence. Export checked/published/unknown checkpoint phases to recovery and backup without importing either as owner, and do not ask transaction directly to patch missing outcome closure. Unknown slot or namespace result protects prior dependencies and never authorizes reclaim.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-CHECKPOINT-PUBLICATION-TRACE, NotRun: inject crash before slot replace, after possible replace/unknown parent barrier, and after full qualified reopen. Independent expected state classifies first known private, second unresolved and third published if all controls hold. Record actual exact root/attempt, resource and retained WAL ownership. No cleanup or ordinary readiness from a valid private image or visible but uncertain slot alone.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L81: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L93: Release qualification relevance R122 | Review section |
| Observability | L31: Restart receipt evidence (R069) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EA9F1E9BE3FFD8943262-813FFB0E44 | 12 | requirement_group |
| REQ-EA9F1E9BE3FFD8943262-6D2BA34116 | 17 | requirement_group |
| TEST-EA9F1E9BE3FFD8943262-A2E94225D0 | 22 | evidence_group |
| TEST-EA9F1E9BE3FFD8943262-8DBAC4B228 | 69 | evidence_group |
| TEST-EA9F1E9BE3FFD8943262-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Checkpoint publication owner takes privately validated candidate, pinned expected predecessor/fence and qualified provider barriers. Authorizes generation publication only, not another transaction decision, restore promotion or destruction of prior evidence.

Controlling and related design paths: [346-r051-wal-checkpoint-contract.md](../../../docs/implementation/346-r051-wal-checkpoint-contract.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [free_space.contract.md](../../samueldb-storage-native/src/free_space.contract.md).

### Normative behaviour and paired verification

**REQ-EA9F1E9BE3FFD8943262-R151-01.** MUST compare qualified current fence and predecessor ancestry, check required post-base physical history, then write/verify/sync immutable members, sync manifest, publish selected authority slot and sync namespace in the admitted order. Reopen/revalidate where required; no durable published handoff from file sync or readable slot alone.

**TEST-EA9F1E9BE3FFD8943262-R151-01 (NotRun; verifies REQ-EA9F1E9BE3FFD8943262-R151-01).** NotRun: inject loss at member sync, after manifest sync and before slot, and after slot installation before namespace barrier. Verify no early published fact; ambiguous slot case retains original attempt and protection. Under exact complete barriers/reopen verify only the intended new generation becomes authoritative with unchanged logical transaction cut.

**REQ-EA9F1E9BE3FFD8943262-R151-02.** MUST resolve uncertain publication as the same attempt, never issue cleanup from a candidate or acknowledgement alone. After verified successor, derive reclaim eligibility separately from all surviving authority slots, active WAL and independently declared reader/backup/restore/proof references, requiring current owner/fence and actual disposal evidence before credit.

**TEST-EA9F1E9BE3FFD8943262-R151-02 (NotRun; verifies REQ-EA9F1E9BE3FFD8943262-R151-02).** NotRun: with new slot confirmed and independently eligible older slot still referencing sealed WAL W, request retirement W and refuse. Drop older slot evidence under admitted authority but keep backup pin, still refuse; release backup and verify separate authorized retirement with exact W identity and credit only after provider deletion proof. A delayed duplicate cleanup cannot credit W twice.

### Applicability and open decisions

D1C data checkpoint only; C1 CDC acknowledgement and B1 backup quiescence remain separate. Unknown publication retains pins; G1-V does not acquire durable barriers.

**Open before D4:** Qualified provider file and namespace barrier proofs, exact same-attempt resolver, fence-loss behavior and actual crash/reopen/retirement execution remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Coordinator MUST compare frozen Catalog, MVCC and OutcomeRoot cut and coverage before successor publication. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-EA9F1E9BE3FFD8943262-R159-01.** Coordinator MUST compare frozen Catalog, MVCC and OutcomeRoot cut and coverage before successor publication.

**TEST-EA9F1E9BE3FFD8943262-R159-01 (NotRun; verifies REQ-EA9F1E9BE3FFD8943262-R159-01).** Stage a newer Catalog snapshot beside older physical outcome coverage; refuse candidate and do not publish.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Coordinator MUST verify retained entries, exact allocation prefix and matching physical coverage before publishing successor authority or releasing WAL; a staged snapshot is not authority. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-EA9F1E9BE3FFD8943262-R160-01.** Coordinator MUST verify retained entries, exact allocation prefix and matching physical coverage before publishing successor authority or releasing WAL; a staged snapshot is not authority.

**TEST-EA9F1E9BE3FFD8943262-R160-01 (NotRun; verifies REQ-EA9F1E9BE3FFD8943262-R160-01).** Crash after snapshot file barrier without qualified slot publication; restart from qualified old snapshot plus complete WAL, preserving the durable allocation.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md).

**REQ-EA9F1E9BE3FFD8943262-R162-01.** Coordinator MUST retain exact checkpoint/member/coverage pins until the current snapshot handoff transfers custody or refusal causes confirmed disposal; a newer checkpoint or archive timeout cannot release another participant's pin.

**TEST-EA9F1E9BE3FFD8943262-R162-01 (NotRun; verifies REQ-EA9F1E9BE3FFD8943262-R162-01).** NotRun: Acquire checkpoint 7 backup lease, publish checkpoint 8 independently, and lose archive result for 7; 7 remains pinned until owner evidence reconciles original lease.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-EA9F1E9BE3FFD8943262-R163-01.** Checkpoint coordination MUST retain the previous qualified live root and its pins until the exact expected-current conditional publication is independently proved; ambiguous result holds both candidate and old evidence, even at equal F/E.

**TEST-EA9F1E9BE3FFD8943262-R163-01 (NotRun; verifies REQ-EA9F1E9BE3FFD8943262-R163-01).** NotRun: Stage checkpoint H=7 at same F/E as H=6; lose publication reply and see both local slots. Keep pins and resolve the exact request via authority, not slot ordering.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 224 — Scoped D1C-ID1 checkpoint implementation

**REQ-EA9F1E9BE3FFD8943262-R224-CKP-01.** Prepare only synthetic independently observed pinned complete data/catalog cut with exact same store/root/frontier/catalog/policy, exact parent generation/digest and all required immutable object descriptors. Compare structural segment/chunk bytes and exact F1 identity/length/digest/frames; outcome bytes exact descriptor. Candidate emits existing exact fully qualified structural fixture bytes without reinterpretation, separately compares independent current publication facts to exact original scope and manifest hash and requires every file/slot/same-parent/parent-barrier observation before EligibleForOwnerReview. Even positive result is inert and never a live publication or retention release; no actual provider mutation, live lock, pin, receipt or reclaim. Missing barrier keeps original; typed live cut/real provider qualification held.

**TEST-EA9F1E9BE3FFD8943262-R224-CKP-01 (verifies REQ-EA9F1E9BE3FFD8943262-R224-CKP-01).** doc67_genesis_and_reserve_only_prepare_roundtrip, source_coverage_rejects_valid_crc_foreign_reservation_and_cut, short_budget_cancellation_and_truncated_refuse; exact H2/F0/E0, original bytes, interrupted parent barrier RetainOriginal and held ledger restored. Scope excludes separate CDC C1 and actual crash qualification. Actual local structural evidence is recorded separately; runtime NotRun is retained in D0 metadata.

Recovery may revalidate a previously prepared exact structural prefix against complete freshly parsed WAL scans. An originally clean genesis can have a later matching active suffix without being manufactured anew; a non-genesis checkpoint still requires original inclusive exact coverage. Rev224 actual fixture exercises both repetition and original-clean-genesis with later reservation. No live authority gate is inferred.


## Revision 225 — Terminal checkpoint and coherent materialization candidate

**REQ-EA9F1E9BE3FFD8943262-R225-CKP-01.** Prepare exact original materialized root against checked complete WAL prefix and exact independent cut. Revalidate_materialized_cut repeats manifest immutable descriptors, byte/digest/identity/extent/frame and exact original mutation materialization, inclusive prefix and original cut comparison against freshly supplied separately inspected bytes. It does not create a native receipt, qualified provider or slot publication witness. Actual cross-owner nonforgeable publication gate remains held; existing synthetic publication comparison stays explicitly inert and cannot authorize retention release.

**TEST-EA9F1E9BE3FFD8943262-R225-CKP-01 (verifies REQ-EA9F1E9BE3FFD8943262-R225-CKP-01).** Positive terminal checkpoint and exact fresh materialized revalidation; omitted object or wrong tenant with structurally valid rehashed bytes rejects. Actual native owner publication/retention tests remain held, not claimed. Local scoped verification evidence is recorded separately; D0 runtime NotRun preserved.

Selected create-only reconciliation requires every terminal (including an abort without Begin) to match an exact original previously observed allocation under the same transaction, tenant/client/kind/key/window/digest; unknown reservations stay burned. Structurally well-formed unallocated outcome-only abort syntax does not enter PreparedCheckpoint. Paired fixture independently rebuilds sealed WAL, active chain, OutcomeRoot, terminal and manifest CRC/digest without ID3 reservation: structural bytes parse but checkpoint preparation refuses; positive allocated ID2 commit plus ID3 abort yields H3/F1/E1.


## Rev226 — borrowed materialization and recovery proof

**REQ-EA9F1E9BE3FFD8943262-R226-01.** Private borrowed MaterializedCutProof requires same-ledger prepared manifest, outcome and every checked complete WAL scan, exact fresh selected manifest and outcome bytes, revalidation of coherent original cut and required immutable object inventory. Retain these exact scan identities by borrow; no raw digest or bool mints a proof. It certifies structural comparison only, not current native authority or logical publication.

**TEST-EA9F1E9BE3FFD8943262-R226-01 (NotRun in design; verifies REQ-EA9F1E9BE3FFD8943262-R226-01).** Linked original allocated commit+abort checkpoint confirms exact proof, refuses changed manifest/outcome, absent outcome, missing objects, foreign ledger, and same-byte alternate scan. Compile-negative private constructor. Actual local scoped execution recorded separately.


## Rev227 — provider-borrowed reopened comparison

**REQ-EA9F1E9BE3FFD8943262-R227-REOPEN-01.** Compare an untrusted read-only reopened provider projection against exact borrowed materialization: expected media tuple, selected manifest, every immutable required descriptor in original order including segment/chunk/outcome/sealed WAL, original active bytes. Require current source owner rechecks before and after and exact ledger. Expose exact immutable scan iteration only. Public trait implementations never qualify native authority.

**TEST-EA9F1E9BE3FFD8943262-R227-REOPEN-01 (NotRun in design; verifies REQ-EA9F1E9BE3FFD8943262-R227-REOPEN-01).** Real two-slot native historical fixture selected gen1, verifies exact three members and active, rejects swapped required object adapter, wrong media and stale recheck, replays H3/F1/E1 commit plus allocated abort. Prior materialization checks and foreign grants preserved. Scoped runtime evidence archived separately.


## Rev228 — selected canonical allocated-create history

**REQ-EA9F1E9BE3FFD8943262-R228-TYPED-HISTORY-01.** Independently verify selected canonical create history from every original complete borrowed scan, including covered and active suffix. Match exact ledger and selected store. Return inert SelectedCreateHistory only; prior structural comparison unchanged and no live owner/adoption authority.

**TEST-EA9F1E9BE3FFD8943262-R228-TYPED-HISTORY-01 (NotRun in design; verifies REQ-EA9F1E9BE3FFD8943262-R228-TYPED-HISTORY-01).** Actual linked two distinct committed descriptors plus allocated abort H4/F2/E2; separately rehashed descriptor substitution, duplicate name, and row-only borrowed creation allocation refuse. Doc67 reserve-only H2/F0/E0 unknown without terminal. Scoped runtime evidence archived separately.


## Revision 229 — Mixed checkpoint preparation

**REQ-EA9F1E9BE3FFD8943262-R229-MIXED-01.** Prepare a separately marked read-only mixed structural checkpoint from the exact full OutcomeRoot allocation and independent terminal entries; revalidate original immutable objects, prior history and pinned structural cut. Preserve the prior create-only entry and synthetic verifier. Mixed prepared checkpoint cannot return eligible-for-owner-review publication. Materialized proof binds exact private original scans and exposes checked selected mixed history; no public constructor, installed owner or receipt. References: implementation/56 terminal evidence, 72 transaction execution and 73 typed keys and rows. Complete-retention slice continues to require exact historical version objects including tombstones, not compaction. Actual native fixture setup is non-production, no publication or receipt authority.

**TEST-EA9F1E9BE3FFD8943262-R229-MIXED-01 (NotRun in design; verifies REQ-EA9F1E9BE3FFD8943262-R229-MIXED-01).** Linked actual retained Native fixture with two typed creates, one allocated abort, four exact row commits including put/update/delete/reinsert and one independent standalone row abort. Check H4/F6/E2, eight terminal identities, three allocation records, complete row history including tombstone, and checked resource cleanup. Independently reconstructed stale old-version and original digest substitution must refuse typed comparison. Legacy create-only checkpoint selection remains separate. Scoped measured evidence archived separately.


## Revision 242 — Nonempty exact materialized ancestry

**REQ-EA9F1E9BE3FFD8943262-R242-01.** An archive-typed-fixture continuation MUST consume the original MaterializedCutProof and independently validated SealedHistory. Require complete nonempty retained prior sealed ancestry, exact header-only active observation, same ledger and exact context, prior sealed object inventory, actual typed base H/F/E and inclusive physical coverage. Revalidate the checkpoint coverage before a single complete genesis-to-suffix replay, omitting only the original active header placeholder. No caller-supplied seed, partial ancestry, compaction, cross-source admission, or positive source authority.

**TEST-EA9F1E9BE3FFD8943262-R242-01 (NotRun in design; verifies REQ-EA9F1E9BE3FFD8943262-R242-01).** Nonempty F6/E2/H4 base with retained End27, WAL8 update yields F7/E2/H4; stale cross-boundary prior version, reused TxID, reused original key and missing member refuse even if canonical new digest and seal are valid. Scoped actual evidence recorded separately.

## Revision 248 — independent staged mixed-state reconstruction

The originally qualified materialized proof now allows a separate diagnostic `verify_mixed_readback` using actual readback bytes. It MUST retain the original checkpoint and compare exact independent cut, manifest/outcome bytes, complete sealed roster and active scan, scan contexts/order, exact selected object pairs and object bytes, and original resource ledger. A scan borrowing the same original byte slice is not a fresh independent readback and MUST refuse; pointer distinction is only a replay-independence check, not physical identity or an attestation. Each freshly parsed complete scan feeds the existing Checkpoint mixed typed replay and must pass exact coverage, materialized segment version, historical operation, old-version, terminal outcome and allocation invariants. No seed from source cached facts. The returned selected mixed history is private-owner generated diagnostic only, with explicit charged cleanup; original cut accessor is an immutable fixture fact, not root pin authority. Backup must supply fresh bytes from its separately qualified physical stage host and independently compare regenerated B1 digest, counts and requested typed points. Foreign ledger, missing or reordered coverage, wrong bytes, cancellation and resource failure refuse without a positive result. Existing source proof, structural comparison and separate create-only entry remain unchanged. No destination publication, recovery installation, ordinary query result or writer grant.

## Rev251 — detached selected-only archive semantic validation

`verify_selected_archive_readonly` is a distinct existing d1c-id1 inert archive verification entry; it cannot return PreparedCheckpoint or MaterializedCutProof, select a live root, assert a captured RootPin, or publish. No prior live owner, earlier manifest/slot, caller-supplied typed seed or synthetic predecessor is accepted. The independently verified B1-selected-only manifest and OutcomeRoot supplied by Backup must be parsed on the original grant ledger; nonzero selected frontier, policy epoch0, exact complete nonempty sealed genesis ancestry with no open batch and exact header-only complete active, matching scope and predecessor chain. The shared selected OutcomeRoot descriptor/identity/digest/position validation is unchanged for ordinary checkpoint preparation. Require complete original allocation ledger/terminal entries/physical inclusive coverage, every exact selected materialized segment and every original committed typed version including tombstones, no chunks/compaction fallback; exact object roster and independently verified original header/digests, full mixed typed replay with original request digest and old-version checks. Final H/F/E and exact physical terminal must match selected manifest/OutcomeRoot; any unknown original operation or trailing uncovered history refuses. Explicit grant-bound cleanup; no source receipt, active provider, native custody, generation-predecessor proof or write admission. Backup owns independently expected full B1 footer/cut/state digest comparison and actual pinned detached archive/target host check; matching selected summary bytes alone do not establish authority.

Acceptance: after real original fixture removed and all original checkpoint proofs disposed, selected generation1 B1 F6/E2/H4 can reconstruct its complete typed archive history without fabricating older manifest. Fully rehashed structurally consistent archive missing a final original committed catalog segment version refuses despite matching outer/member/manifest/CURRENT digests. Prior exact source-backed preparation/revalidation unchanged.
