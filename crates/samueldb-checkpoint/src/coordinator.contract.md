---
document_id: "SDB-DOC-EA9F1E9BE3FFD8943262"
title: "Rust contract: crates/samueldb-checkpoint/src/coordinator.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 163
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
requirement_ids: ["REQ-EA9F1E9BE3FFD8943262-813FFB0E44","REQ-EA9F1E9BE3FFD8943262-6D2BA34116","REQ-EA9F1E9BE3FFD8943262-R151-01","REQ-EA9F1E9BE3FFD8943262-R151-02","REQ-EA9F1E9BE3FFD8943262-R159-01","REQ-EA9F1E9BE3FFD8943262-R160-01","REQ-EA9F1E9BE3FFD8943262-R162-01","REQ-EA9F1E9BE3FFD8943262-R163-01"]
test_ids: ["TEST-EA9F1E9BE3FFD8943262-A2E94225D0","TEST-EA9F1E9BE3FFD8943262-8DBAC4B228","TEST-EA9F1E9BE3FFD8943262-36E14C9B42","TEST-EA9F1E9BE3FFD8943262-R151-01","TEST-EA9F1E9BE3FFD8943262-R151-02","TEST-EA9F1E9BE3FFD8943262-R159-01","TEST-EA9F1E9BE3FFD8943262-R160-01","TEST-EA9F1E9BE3FFD8943262-R162-01","TEST-EA9F1E9BE3FFD8943262-R163-01"]
referenced_requirement_ids: ["F11","F19","P099"]
prior_document_sha256: "2be9f7289fa35b94d3d8d507dd1f6185c7e8356d6c19c512ff6b3694293d2429"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5ef7e6879c6f353dbabe43db210e7a6029d172a3b958b86f25c9573e6fd55a27"
paired_requirement_tests: [{"requirement":"REQ-EA9F1E9BE3FFD8943262-R151-01","test":"TEST-EA9F1E9BE3FFD8943262-R151-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R151-02","test":"TEST-EA9F1E9BE3FFD8943262-R151-02","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R159-01","test":"TEST-EA9F1E9BE3FFD8943262-R159-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R160-01","test":"TEST-EA9F1E9BE3FFD8943262-R160-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R162-01","test":"TEST-EA9F1E9BE3FFD8943262-R162-01","status":"NotRun"},{"requirement":"REQ-EA9F1E9BE3FFD8943262-R163-01","test":"TEST-EA9F1E9BE3FFD8943262-R163-01","status":"NotRun"}]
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
