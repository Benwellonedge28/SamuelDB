---
document_id: "SDB-DOC-0465E811EEFF32593D16"
title: "Rust contract: crates/samueldb-storage-native/src/free_space.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 222
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/free_space.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/free_space.contract.md"
implementation_path: "crates/samueldb-storage-native/src/free_space.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0465E811EEFF32593D16-813FFB0E44","REQ-0465E811EEFF32593D16-6D2BA34116","REQ-0465E811EEFF32593D16-R151-01","REQ-0465E811EEFF32593D16-R151-02","REQ-0465E811EEFF32593D16-R159-01","REQ-0465E811EEFF32593D16-R165-01","REQ-0465E811EEFF32593D16-R193-01","REQ-0465E811EEFF32593D16-R195-01","REQ-0465E811EEFF32593D16-R196-01","REQ-0465E811EEFF32593D16-R222-01"]
test_ids: ["TEST-0465E811EEFF32593D16-A2E94225D0","TEST-0465E811EEFF32593D16-8DBAC4B228","TEST-0465E811EEFF32593D16-36E14C9B42","TEST-0465E811EEFF32593D16-R151-01","TEST-0465E811EEFF32593D16-R151-02","TEST-0465E811EEFF32593D16-R159-01","TEST-0465E811EEFF32593D16-R165-01","TEST-0465E811EEFF32593D16-R193-01","TEST-0465E811EEFF32593D16-R195-01","TEST-0465E811EEFF32593D16-R196-01","TEST-0465E811EEFF32593D16-R222-01"]
referenced_requirement_ids: ["F09","F10","F22","P099"]
prior_document_sha256: "bef12e19f5a983c4f7c38bd15681879465d24f485755b429b60f0d0428ee9284"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cd607d2f8348625906d8792d2d663b6cc84ad560967b25af3fb7e41103fd380a"
paired_requirement_tests: [{"requirement":"REQ-0465E811EEFF32593D16-R151-01","test":"TEST-0465E811EEFF32593D16-R151-01","status":"NotRun"},{"requirement":"REQ-0465E811EEFF32593D16-R151-02","test":"TEST-0465E811EEFF32593D16-R151-02","status":"NotRun"},{"requirement":"REQ-0465E811EEFF32593D16-R159-01","test":"TEST-0465E811EEFF32593D16-R159-01","status":"NotRun"},{"requirement":"REQ-0465E811EEFF32593D16-R165-01","test":"TEST-0465E811EEFF32593D16-R165-01","status":"NotRun"},{"requirement":"REQ-0465E811EEFF32593D16-R193-01","test":"TEST-0465E811EEFF32593D16-R193-01","status":"NotRun"},{"requirement":"REQ-0465E811EEFF32593D16-R195-01","test":"TEST-0465E811EEFF32593D16-R195-01","status":"NotRun"},{"requirement":"REQ-0465E811EEFF32593D16-R196-01","test":"TEST-0465E811EEFF32593D16-R196-01","status":"NotRun"},{"requirement":"REQ-0465E811EEFF32593D16-R222-01","test":"TEST-0465E811EEFF32593D16-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact provider conditional removal, holder enumeration, durability barrier and occupant-credit lifecycle still require selected contract."}
r195_review: {"disposition":"Scoped positive interval proposal candidate","remaining_gate":"Pure synthetic extent/identity inventory candidate pending owner review; no host removal, real native page/format, file allocator, durable ID issuance or storage activation."}
approved_design_scopes: ["NATIVE-EXTENT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-native/src/free_space.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/free_space.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified retirements and active pins produce an eligible reusable-range set.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Do not recycle data referenced by the selected or predecessor authority or any protected generation.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
RetentionBlocked preserves a pinned range rather than prematurely reclaiming it.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Keep a historical snapshot pin across generation change and verify its extent is not reused.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Historical admission and cleanup fencing (R074)

Credit/pool reuse requires verified disposal of the exact immutable generation, including all retained root references after barrier resolution. File/path reuse or an unverified missing name is not a receipt. Keep unresolved bytes charged. WAL cleanup still obeys separate coverage and retention rules.

## Repair against the authoritative root (R077)

Keep damaged/current evidence and stage charges through unknown repair outcome. Dispose only after normal ownership, pin and retention closure. Removing damaged bytes to make namespace inspection look clean never authorizes Ready.

## Exact physical projection and retirement (R080)

Keep retirement evidence separate from reuse eligibility. Recheck reachability under all required roots and retention pins before granting reuse. Adjacent extents may merge only with matching scope and eligibility; not across a protected hole.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M13-012](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-012), [M13-013](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-013), [M39-109](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-109).

Within qualified native maintenance, issue reuse only after exact immutable identity has detached from every still-eligible root and all applicable readers/recovery/backup/hold references. Consume the retirement proof at conditional removal, not on planned delete. Fixtures include a pinned predecessor and lost delete reply; neither permits early reuse or a refund. Registration of a hold blocks affected logical eligibility even before physical cleanup.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Reclaim authorization receives proven detached immutable extent, current pin inventory and expected ownership generation. Check all independently protected owners, compare exact occupancy at removal, and confirm deletion before credit and reuse. Keep unknown outcomes charged. Fixture clearing the primary owner does not release extent when an archive/read pin is retained, and a lost deletion reply cannot license immediate new occupant.

## Paired interface R089 · S05

[Integration rule S05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s05) · [Counterpart](../../../crates/samueldb-checkpoint/src/coordinator.contract.md).

S05 consumer of checkpoint/src/coordinator protected-root evidence: enumerate all surviving root/pin/retention scopes even if checkpoint publication succeeded, then execute separately authorized identity-bound retirement and confirm provider result before reuse or credit. Unresolved or stale publication is no release. Fixture successor qualifies but old A/B root or backup remains eligible: its WAL remains protected; if parent barrier is unresolved both candidate/plausible predecessor protections are respected.

## Implementation acceptance R095-STORAGE-16

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate REUSE-CAPACITY: retire one exact extent referenced by both eligible old root and backup, releasing old root first. Reclaim remains blocked on backup pin regardless of elapsed time. After last owner drains, inject unknown removal and keep reservation/extent non-reusable until exact provider deletion confirmation. Reclaimed capacity credited once; duplicated confirmation may confirm same receipt but cannot free a replacement occupant.

## End-to-end schedule R098-S02-3

[Implementation schedule S02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s02) · [Step 1](../../../crates/samueldb-checkpoint/src/validation.contract.md#end-to-end-schedule-r098-s02-1) · [Step 2](../../../crates/samueldb-checkpoint/src/coordinator.contract.md#end-to-end-schedule-r098-s02-2). Documentary acceptance only; not executed.

S02 retirement, phase 3: enumerate exact WAL member owners after coordinator qualifies checkpoint, including old eligible slot and backup borrower. Control releases both in sequence and independently confirms provider removal before reuse; after S02 unknown parent barrier, neither candidate nor required existing member can be declared detached. No credit until checked actual removal of exact intended member; delayed duplicate receipt cannot credit replacement occupant.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: in the qualified native reclaim fixture, instrument exact object protection count, detachment authority, provider removal confirmation and final refund. Independent ledger starts with two eligible owner pins; remove one, then both, then lose deletion result. No refund/reuse until exact removal confirmed; duplicate removal receipt never credits new occupant. Conflating checkpoint publication, detachment and confirmed physical deletion blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume owner-provided exact detachment, retention and pin closure facts at native reclamation seam before attempting scope-bound provider removal and advising allocator of reusable extent. Do not import checkpoint/recovery/backup to infer their ownership; protected authority roots and external leases are typed dependencies. Missing withdrawal proof or ambiguous deletion leaves old capacity charged and identity nonreusable.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Detached identity with no surviving qualified owner may proceed to separately authorized exact removal; provider confirmation of actual same-object removal permits one refund. Unknown delete retains charge and nonreuse, and still-pinned member never qualifies cleanup. Reclamation owner compares exact incarnation rather than location; duplicate proof cannot refund again, and none of these outcomes changes logical decision history.

## Master clause reconciliation R117 M13-013

[Pinned master clause M13-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L686-L686) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m13-013). Reviewed-partial; design only, runtime NotRun.

Decouple logical deletion visibility from proof of provider removal and capacity credit. Reclamation must preserve the original removal attempt and immutable identity through verification even if aliases move; subsequent absence is not proof unless independently attached to the permitted exact removal scope. After lost acknowledgement never target a replacement at the same location to make counts agree. Release retirement charge only on owner-qualified removal; no claim of secure erasure.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: native D1C reuse eligibility requires authoritatively detached exact immutable identity, complete surviving root and pin dependencies, current removal authority and positively proved same-object deletion. Checkpoint/backup success alone is not release; unknown removal leaves range charged and nonreusable. Requalify exact scope/identity and current dependencies before confirmed reclaim, with no early credit or secure-erasure claim.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: native free-space module accepts exact current detached-object and retention proof as scoped input via existing StoragePort; platform supplies qualified removal confirmation. No direct checkpoint/MVCC/backup dependency to inspect and assume owner releases. Unknown removal or incomplete surviving-root/borrower closure keeps capacity charged; scope compare relies on object identity rather than file-path successor or elapsed age.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-RETAINED-SLOT, NotRun: synthetic dependency oracle has old eligible slot plus checkpoint/backup borrower holding exact WAL member. Remove one owner, then last, then lose effectful delete reply. Reviewer expects protected state before final drop and charged nonreuse after uncertain delete; release only with exact confirmed qualified cleanup. Do not treat numeric generation or archive copy success as conclusive all-owner detachment.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R087 | Review section |
| Concurrency | L27: Historical admission and cleanup fencing (R074) | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L27: Historical admission and cleanup fencing (R074) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L93: Release qualification relevance R123 | Review section |
| Observability | L69: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0465E811EEFF32593D16-813FFB0E44 | 12 | requirement_group |
| REQ-0465E811EEFF32593D16-6D2BA34116 | 17 | requirement_group |
| TEST-0465E811EEFF32593D16-A2E94225D0 | 22 | evidence_group |
| TEST-0465E811EEFF32593D16-8DBAC4B228 | 69 | evidence_group |
| TEST-0465E811EEFF32593D16-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Current exact occupancy, detached proof, selected/predecessor and all surviving owner/pin inventory, confirmed removal evidence produce eligible reusable intervals; no independent logical horizon.

Controlling and related design paths: [allocator.contract.md](allocator.contract.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

### Normative behaviour and paired verification

**REQ-0465E811EEFF32593D16-R151-01.** MUST protect any selected, predecessor, backup/read or other surviving pin referencing an extent; clearing one owner does not release its bytes. Reclaim requires complete owner closure, exact identity and current lease generation.

**TEST-0465E811EEFF32593D16-R151-01 (NotRun; verifies REQ-0465E811EEFF32593D16-R151-01).** Extent A has selected and archive owners. Drop selected ownership, retain archive pin: RetentionBlocked and charge unchanged. Remove archive only under owner proof; before actual deletion extent still not credited (NotRun).

**REQ-0465E811EEFF32593D16-R151-02.** MUST credit reuse only after qualified actual removal confirmation for the same occupant; ambiguous deletion retains charge. Reject stale completion or duplicate cleanup after a new occupant has reused offset, never infer retirement from directory absence or age alone.

**TEST-0465E811EEFF32593D16-R151-02 (NotRun; verifies REQ-0465E811EEFF32593D16-R151-02).** Lose removal completion for A and attempt B at same offset: block. Resolve exact proof of A deletion, credit once and install B. Replay A completion; B remains occupied, unchanged charge (NotRun).

### Applicability and open decisions

Physical reclamation only; checkpoint/MVCC/backup owners supply retention proof through existing storage authority, no direct dependency into their implementations.

**Open before D4:** Actual deletion and directory barrier evidence, exact pin closure and crash-safe idempotent accounting require qualified profile tests.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md).

**REQ-0465E811EEFF32593D16-R159-01.** Reclamation MUST compare the exact occupant and current surviving pins immediately before any authorized removal and keep the resource charged when completion is unknown.

**TEST-0465E811EEFF32593D16-R159-01 (NotRun; verifies REQ-0465E811EEFF32593D16-R159-01).** NotRun: Drop a selected manifest pin but retain a reader pin; removal is refused. After the reader drains, lose the removal outcome; the name remains unavailable for reuse.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. Cleanup eligibility MUST remain advisory for inspection and must bind positive private staging identity and scoped ownership before any cleanup; unknown overlap with archive/source blocks destruction. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-0465E811EEFF32593D16-R165-01.** Cleanup eligibility MUST remain advisory for inspection and must bind positive private staging identity and scoped ownership before any cleanup; unknown overlap with archive/source blocks destruction.

**TEST-0465E811EEFF32593D16-R165-01 (NotRun; verifies REQ-0465E811EEFF32593D16-R165-01).** Cancellation leaves temporary candidate but one presumed removable path resolves to a source member. Retain it without mutation and report cleanup blocked.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Eligible reclamation is a proposal for an exact physical occupant and all independently closed owners; do not add the range to reusable inventory at plan generation. Conditional remove and actual qualified removal/durability observation precede free-credit publication. When outcome unknown, retain old occupancy charge and block reuse. Duplicate late receipt must match current original attempt, never successor occupant at same range.

Candidate reusable-range normalization operates within a single exact admitted medium and physical address space. For each owner-confirmed freed interval [start,end), prove checked start≤end and end within authorized medium extent. Adjacent intervals may coalesce in a private allocation proposal only if both removal receipts and grant/custody closures are independently settled and identity space matches; original receipt ledger retains independent occupancy identities. Overlap between two conflicting authoritative occupancy removal facts is not repaired by union to manufacture reusable capacity.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md) · [page_id.contract.md](page_id.contract.md) · [vacuum.contract.md](../../samueldb-mvcc/src/vacuum.contract.md).

**REQ-0465E811EEFF32593D16-R193-01.** Free-space inventory MUST NOT reuse an extent until exact original occupant removal is confirmed, and MUST apply the refund once to that original charge. Reusability MUST preserve original receipt/occupancy accounting through any interval coalescing; no overlap-based double credit.

**TEST-0465E811EEFF32593D16-R193-01 (NotRun; verifies REQ-0465E811EEFF32593D16-R193-01).** Extent [32,64) occupant A has two pins; release one, keep other: no eligible reuse. After both drain lose conditional-removal reply: no free credit. Resolve exact A removal, reuse for B, replay old A refund and require no change to B accounting. Confirmed A [0,16) and B [16,32) may produce proposed [0,32), exactly 32 bytes. Replay A and propose overlapping C [8,24) with no independent proof; do not yield a second sixteen-byte free credit or change successor allocation.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact provider conditional removal, holder enumeration, durability barrier and occupant-credit lifecycle still require selected contract..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### Private complete partition and retirement/allocation decision
Admit one closed immutable medium [0,N), N>0, ordered nonempty disjoint positive-length interval vector covering exactly [0,N) with start0, each next start previous end, last end N; use checked length≤N−start before addition. States Active(exact occupant tuple and independently admitted pin set), PendingRemoval(exact occupant with original synthetic operation identity), Free(confirmed reusable), and HeldUnknown(still charged; no allocation). Verify unique nonzero occupant IDs and original operation identities by checked bounded scans, including independently admitted retired identity/receipt history. Pin set complete and unique exact original holder identities under same medium/generation; unknown closure makes affected interval ineligible. Pure model does not derive removal proof from absence; synthetic confirmed receipt supplied independently matches original pending identity, exact occupant tuple, no surviving pins, and original known disposal/barrier observation. Positive state transition PendingRemoval→Free only after proof; retain retired exact receipt in history, no new physical effect; duplicate receipt matches retired original and yields inert same candidate, conflicting/foreign receipt refusal. Unknown removal remains HeldUnknown and same original charge. No actual file deletion or actual resource refund issued by model. Adjacent Free regions may coalesce only exact known partition; retain independent retired receipts and occupant histories, no duplicate credit.
Allocation proposal: request length>0, alignment a>0 arbitrary admitted u64, independently supplied fresh nonzero occupant ID not in original history/current inventory. Scan original candidate Free intervals in ascending start; compute rem=start%a, delta=0 if rem=0 else a−rem; require delta≤end−start then s=start+delta; require len≤end−s then e=s+len. First fitting interval selected deterministically; split into optional nonempty left Free, Active(new exact occupant, empty admitted pin set), optional nonempty right Free, preserve other intervals. If none, explicit no fit; no fallback media or shrink. Revalidate full new partition and ID uniqueness. New candidate is independent immutable owner, exact input ledger retained; output counts/capacity precomputed with checked max three replacement pieces, actual Vec backing measured and held (including immutable input and candidate overlap); work charged before each interval/identity check/copy, no dynamic grant enlargement. On incomplete candidate or stale proof, no output. Multiple operation ordering is caller-serialized private proposal; no durable CAS or logical root publication. Native physical removal/accounting authority remains separate.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [page_id.contract.md](page_id.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md).

**REQ-0465E811EEFF32593D16-R195-01.** Pure extent ledger MUST positively calculate exact confirmed retirement/free coalescing and deterministic first-fit aligned candidate under complete partition/occupant/pin/receipt identities, no actual physical reuse or duplicate credit.

**TEST-0465E811EEFF32593D16-R195-01 (NotRun; verifies REQ-0465E811EEFF32593D16-R195-01).** NE-04: N32, Active A[0,8), pending B[8,16), Free[16,32). Confirm B exact receipt/no pins→Free[8,32) size24; allocate length5 align8→[8,13), free[13,32); replay B receipt after allocation inert, no credit to successor. If B unknown, first fit [16,21); no reuse B. Check a=3 starting13 computes15; max u64 overflow refused before addition. NotRun.

**Design handoff disposition:** Scoped positive interval proposal candidate.

**Remaining gate:** Pure synthetic extent/identity inventory candidate pending owner review; no host removal, real native page/format, file allocator, durable ID issuance or storage activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-native/src/free_space.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): NATIVE-EXTENT-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-native.md](../../../docs/implementation/crates/storage-native.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0465E811EEFF32593D16-R196-01.** Preserve exact approved role crates/samueldb-storage-native/src/free_space.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0465E811EEFF32593D16-R196-01 (NotRun; verifies REQ-0465E811EEFF32593D16-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-native/src/free_space.contract.md membership and scope NATIVE-EXTENT-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — Scoped synthetic native implementation

**REQ-0465E811EEFF32593D16-R222-01.** The complete charged immutable ledger validates full nonoverlapping partition, duplicate identity/receipt/pin refusal, pending original removal receipt with disposal/barrier and no live pins, exact replay inert, HeldUnknown preserves charge and identity. Independent checked aligned first fit splits and coalesces known free ranges, retains receipt history and revalidates closure.

**TEST-0465E811EEFF32593D16-R222-01 (verifies REQ-0465E811EEFF32593D16-R222-01).** NE-04 verifies confirmed retirement and first fit with arbitrary alignment, replay, no fit, unknown exclusion; malformed partition and pinned retirement refuse. Local verification evidence is recorded separately; actual host, durable and production qualification remain NotRun.
