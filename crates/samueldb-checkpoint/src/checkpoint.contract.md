---
document_id: "SDB-DOC-9D2AE5480D46B62ED2B3"
title: "Rust contract: crates/samueldb-checkpoint/src/checkpoint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 226
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-checkpoint/src/checkpoint.rs"
contract_level: 4
design_path: "crates/samueldb-checkpoint/src/checkpoint.contract.md"
implementation_path: "crates/samueldb-checkpoint/src/checkpoint.rs"
parent_contract: "docs/implementation/crates/checkpoint.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9D2AE5480D46B62ED2B3-813FFB0E44","REQ-9D2AE5480D46B62ED2B3-6D2BA34116","REQ-9D2AE5480D46B62ED2B3-R151-01","REQ-9D2AE5480D46B62ED2B3-R151-02","REQ-9D2AE5480D46B62ED2B3-R159-01","REQ-9D2AE5480D46B62ED2B3-R160-01","REQ-9D2AE5480D46B62ED2B3-R162-01","REQ-9D2AE5480D46B62ED2B3-R224-CKP-01","REQ-9D2AE5480D46B62ED2B3-R225-CKP-01","REQ-9D2AE5480D46B62ED2B3-R226-01"]
test_ids: ["TEST-9D2AE5480D46B62ED2B3-A2E94225D0","TEST-9D2AE5480D46B62ED2B3-BD8C88C062","TEST-9D2AE5480D46B62ED2B3-8FD252933C","TEST-9D2AE5480D46B62ED2B3-R151-01","TEST-9D2AE5480D46B62ED2B3-R151-02","TEST-9D2AE5480D46B62ED2B3-R159-01","TEST-9D2AE5480D46B62ED2B3-R160-01","TEST-9D2AE5480D46B62ED2B3-R162-01","TEST-9D2AE5480D46B62ED2B3-R224-CKP-01","TEST-9D2AE5480D46B62ED2B3-R225-CKP-01","TEST-9D2AE5480D46B62ED2B3-R226-01"]
referenced_requirement_ids: ["F11","F19"]
prior_document_sha256: "cdde98afedd6a01504e1d525d130e7bd48954a8a7af3368e42adab7a436b90d3"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6cd68fc9e0074206574dc2c9ae4d3adbdfc66716d5bd757e9ad76fef47a16037"
paired_requirement_tests: [{"requirement":"REQ-9D2AE5480D46B62ED2B3-R151-01","test":"TEST-9D2AE5480D46B62ED2B3-R151-01","status":"NotRun"},{"requirement":"REQ-9D2AE5480D46B62ED2B3-R151-02","test":"TEST-9D2AE5480D46B62ED2B3-R151-02","status":"NotRun"},{"requirement":"REQ-9D2AE5480D46B62ED2B3-R159-01","test":"TEST-9D2AE5480D46B62ED2B3-R159-01","status":"NotRun"},{"requirement":"REQ-9D2AE5480D46B62ED2B3-R160-01","test":"TEST-9D2AE5480D46B62ED2B3-R160-01","status":"NotRun"},{"requirement":"REQ-9D2AE5480D46B62ED2B3-R162-01","test":"TEST-9D2AE5480D46B62ED2B3-R162-01","status":"NotRun"},{"requirement":"REQ-9D2AE5480D46B62ED2B3-R224-CKP-01","test":"TEST-9D2AE5480D46B62ED2B3-R224-CKP-01","status":"NotRun"},{"requirement":"REQ-9D2AE5480D46B62ED2B3-R225-CKP-01","test":"TEST-9D2AE5480D46B62ED2B3-R225-CKP-01","status":"NotRun"},{"requirement":"REQ-9D2AE5480D46B62ED2B3-R226-01","test":"TEST-9D2AE5480D46B62ED2B3-R226-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-checkpoint/src/checkpoint.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-checkpoint/src/checkpoint.rs` · **Owner:** [checkpoint authority](../../../docs/implementation/crates/checkpoint.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized immutable point and durability/pins → checked generation/frontier

This file operates inside the checkpoint boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Freeze named positions and record required redo continuity; publish durable metadata only after healthy inspection

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unavailable/Corrupt on missing evidence

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interruption before authority publication retains previous verified view
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Require staged bytes durability plus exact slot and parent namespace barrier before calling a checkpoint published. Distinguish verified private image from authority and suppress ordinary ready before known boundary.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Checkpoint candidate takes one frozen authorized image, its exact physical/logical anchors and active grants; output private validated generation, not a complete publication result. Validate metadata and referenced member closure before submitting to coordinator; attach ownership of pins until verified decision or no-effect cancellation. Fixture serializing a complete private image allows inspection but does not advance ordinary readiness or a pruning frontier.

## Paired interface R090 · B11

[Integration rule B11](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b11) · [Counterpart](../../../crates/samueldb-recovery/src/validation.contract.md).

B11 producer via existing publication owner to recovery/src/validation: prepare coherent cut and exact member dependencies as private candidate; only separately qualified published evidence can then nominate it to recovery as current root. Hold pins while copy/build or publication status unresolved, and release only private known-unused image work. Fixture complete readable candidate after lost slot barrier is an inspection image, not a verified current replay base.

## Implementation acceptance R096-STORAGE-06

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate GENESIS-DOES-NOT-EQUAL-ZERO: build two candidate cuts at logical position zero, one truly clean genesis and one after exact durable abort. Only independent genesis evidence permits no outcome dependency; abort cut without required receipt link refuses before publication. Crash after private descriptor construction and prove both old authority and source dependencies unchanged. No pruning authorization follows from candidate validation.

## End-to-end schedule R099-S02-2

[Implementation schedule S02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s02) · [Step 1](../../../crates/samueldb-checkpoint/src/metadata.contract.md#end-to-end-schedule-r099-s02-1) · [Step 3](../../../crates/samueldb-recovery/src/validation.contract.md#end-to-end-schedule-r099-s02-3). Documentary acceptance only; not executed.

S02 private constrained candidate, phase 2: assemble candidate image under held pins from matched metadata and applicable inventory. Inject omission of outcome member from abort-only cut despite empty row image; refuse/retain protected provenance without yielding a publication candidate representing complete coverage. Control offers coherent private proofs for each independently valid image. Interrupt after coherent stage but before authority decision: no activated checkpoint and candidate-only work may retire only when provably unadopted.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: synthetic D1C private checkpoint target traces selected root, exact logical and terminal cut, then binds independently authored clean-genesis versus position-zero-after-abort fixtures. Require a private coherent stage only when all necessary outcome evidence exists. Acceptance without abort-only receipt closure, or inferring qualified publication from healthy staged bytes, blocks release. Return only owned candidate scratch upon known refusal.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume frozen authorized MVCC/catalog image and exact WAL coverage under required provider pins before building one scoped candidate. Pass candidate to checkpoint validation and owning coordinator only after coherent exact closure; checkpoint API should not promise durable publication from image build. A zero logical cut with abort-only history cannot omit physical outcome evidence; no backup/recovery dependency to synthesize readiness.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: coherent private image describes exact cut and proof requirements; missing abort-only outcome at position zero is known closure refusal and cannot pass as genesis. Qualified complete stage can go to publication owner only; interruption after stage holds original evidence until safely discarded or adopted. Rebuild must revalidate pinned cut, never remap prior scope or authorize actual WAL cleanup.

## Master clause reconciliation R119 M39-108

[Pinned master clause M39-108](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2601-L2601) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-108). Reviewed-partial; design only, runtime NotRun.

The proposed checkpoint module must hand off coherent private image only after exact selected cut and mandatory reference inventory remain mutually consistent. A source mutation after image copy cannot be retroactively bound to that earlier checkpoint; either it belongs to later verified replay or needs new scoped capture. Build readiness must demonstrate phase separation between image construction, independent validation and authority publication; private success never credits WAL reclamation.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: private D1C checkpoint image may reach validation after exact authorized MVCC/catalog cut, physical terminal boundary and outcome closure are named under eligible pins. Missing abort-only evidence even at logical position zero blocks candidate, and successful candidate is not release/publish. Requalify complete exact inventory and retained source proofs before owner submission; no WAL retirement from image production.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: allowed catalog/MVCC, WAL and StoragePort facts describe coherent cut and private storage plan before checkpoint verification. Recovery and backup consume completed proof later but are not checkpoint dependencies. Missing mandatory OutcomeRoot references or exact terminal suffix qualification blocks candidate acceptance; readable partial image cannot activate ordinary replay or trigger destructive retention work.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet D1C-CANDIDATE-ABORT-AT-ZERO, NotRun: private empty-row images at genuine verified genesis and after independently proved abort-only physical history share commit position zero. Control permits required genesis form only at genesis; negative after abort without outcome evidence is incomplete. Reviewer traces source anchor, logical and physical coordinates, private-only candidate status and retained resources; successful construction is not slot publication or WAL release.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9D2AE5480D46B62ED2B3-813FFB0E44 | 12 | requirement_group |
| REQ-9D2AE5480D46B62ED2B3-6D2BA34116 | 17 | requirement_group |
| TEST-9D2AE5480D46B62ED2B3-A2E94225D0 | 22 | evidence_group |
| TEST-9D2AE5480D46B62ED2B3-BD8C88C062 | 55 | evidence_group |
| TEST-9D2AE5480D46B62ED2B3-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume one authorized frozen MVCC/catalog/policy image, selected predecessor and distinct commit/physical-terminal cut, exact required member/receipt inventory and retained proof grants; produce bounded immutable private candidate for validation, never logical transaction outcome, published root or reclamation authority.

Controlling and related design paths: [346-r051-wal-checkpoint-contract.md](../../../docs/implementation/346-r051-wal-checkpoint-contract.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [metadata.contract.md](metadata.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired verification

**REQ-9D2AE5480D46B62ED2B3-R151-01.** MUST hold the coherent source image and independent WAL/OutcomeRoot references through assembly; copy exactly one admitted generation and use the selected format's required members. A readable candidate cannot prove publication or imply clean genesis from position zero alone.

**TEST-9D2AE5480D46B62ED2B3-R151-01 (NotRun; verifies REQ-9D2AE5480D46B62ED2B3-R151-01).** NotRun: assemble one independently proved genesis image at commit zero and one with the same empty rows after a durable abort. Omit required outcome object only from abort candidate; refuse it even though row/catalog digests agree. Correct abort candidate remains private and no old evidence pin is released.

**REQ-9D2AE5480D46B62ED2B3-R151-02.** MUST retain predecessor and exact proof pins when a stage is interrupted or an authority decision is uncertain; reclaim only private scratch proven unreachable. Rebuild from a current frozen cut, not a newer descriptor grafted onto older rows.

**TEST-9D2AE5480D46B62ED2B3-R151-02 (NotRun; verifies REQ-9D2AE5480D46B62ED2B3-R151-02).** NotRun: pause a c20 image build, advance catalog/terminal state through independently committed owner transition, then resume at old pins. Produce either same old candidate for revalidation or discard/rebuild after explicit cut check; never mix new metadata with old rows. Interrupt private stage and assert no published root, logical advance or WAL deletion.

### Applicability and open decisions

D1C mode 2 candidate scope requires its qualified storage/provider and complete unpruned receipt proof; G1-V is process-local volatile and cannot publish a durable checkpoint. No backup, recovery or transaction owner dependencies are introduced.

**Open before D4:** Exact source handles, grants and cancellation/fault interfaces, actual immutable-copy allocation and qualified checkpoint publication tests remain open.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Checkpoint MUST hold the frozen logical cut and its verified physical outcome coverage together; successful publication cannot release independent pins. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-9D2AE5480D46B62ED2B3-R159-01.** Checkpoint MUST hold the frozen logical cut and its verified physical outcome coverage together; successful publication cannot release independent pins.

**TEST-9D2AE5480D46B62ED2B3-R159-01 (NotRun; verifies REQ-9D2AE5480D46B62ED2B3-R159-01).** At P10, backup pin covers old abort-only WAL while the new checkpoint verifies; retain that WAL.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Checkpoint MUST freeze one selected state with logical commit position, physical OutcomeRoot coverage, H and all its allocation entries, including reserve-only scopes. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-9D2AE5480D46B62ED2B3-R160-01.** Checkpoint MUST freeze one selected state with logical commit position, physical OutcomeRoot coverage, H and all its allocation entries, including reserve-only scopes.

**TEST-9D2AE5480D46B62ED2B3-R160-01 (NotRun; verifies REQ-9D2AE5480D46B62ED2B3-R160-01).** Reserve ID 02 without a terminal record at position zero, then checkpoint; snapshot must carry H=2 plus 02 with its origin, not genesis.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-9D2AE5480D46B62ED2B3-R162-01.** Checkpoint MUST hand off frozen same-writer cut, OutcomeRef or verified clean genesis, and exact pinned required physical members together; the returned cut MUST NOT certify archive publication or a new write authority.

**TEST-9D2AE5480D46B62ED2B3-R162-01 (NotRun; verifies REQ-9D2AE5480D46B62ED2B3-R162-01).** NotRun: Stage a verified mode3 checkpoint with one reserve-only allocation and no archive destination. Hand off cut and custody only; F/E unchanged and no backup Published result.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — Scoped D1C-ID1 checkpoint implementation

**REQ-9D2AE5480D46B62ED2B3-R224-CKP-01.** Parse exact F1 Outcome root and ordered terminal/allocation frames, typed canonical operation atoms via owner-forwarded Encoding, exact checked H−1 allocation count and positive IDs in order 2..H. Allocation body validated via WAL owner parser, reject duplicate tx/scoped retry tuples or origin; retain exact original reservation bytes and WAL locator. Terminal entries retain scope/client/epoch/kind/key/digest/tx/class/position or reason/origin; exact sorted identity and distinct terminal tx/origin; all counts and buffers checked. Structural parse alone is not receipt/ledger authority; nonempty fences remain held from actual checkpoint qualification until independently proved expiry/trimmed prefix admission.

**TEST-9D2AE5480D46B62ED2B3-R224-CKP-01 (verifies REQ-9D2AE5480D46B62ED2B3-R224-CKP-01).** Doc67 Outcome N H2 position0 one allocation, original scope and allocation payload compare; valid CRC mutated TxID rejected by source matching; truncated input and resource failures settle charges. Actual local structural evidence is recorded separately; runtime NotRun is retained in D0 metadata.


## Revision 225 — Terminal checkpoint and coherent materialization candidate

**REQ-9D2AE5480D46B62ED2B3-R225-CKP-01.** Encode exact mode3 OutcomeRoot and ordered terminal/retained allocation frames with checked H−1 count, independent declared coverage and F, zero fences only for this scope. Exact outcome terminal frame carries committed position or abort reason, complete original key/digest/tx/locator. Allocation entry uses checked WAL reservation body and exact original origin locator. Prehold full measured output, bounded per-frame scratch, independent exact reparse; any denied input or resource fails without partial bytes. The result is structural, not a known durable receipt.

**TEST-9D2AE5480D46B62ED2B3-R225-CKP-01 (verifies REQ-9D2AE5480D46B62ED2B3-R225-CKP-01).** Terminal fixture exact H3/F1 with two distinct original terminal states (Commit 1, allocated Abort reason1), two allocations object2/3 and inclusive End coverage; missing original terminal refuses prepare, selective reissue does not become valid. Local scoped verification evidence is recorded separately; D0 runtime NotRun preserved.

Selected create-only reconciliation requires every terminal (including an abort without Begin) to match an exact original previously observed allocation under the same transaction, tenant/client/kind/key/window/digest; unknown reservations stay burned. Structurally well-formed unallocated outcome-only abort syntax does not enter PreparedCheckpoint. Paired fixture independently rebuilds sealed WAL, active chain, OutcomeRoot, terminal and manifest CRC/digest without ID3 reservation: structural bytes parse but checkpoint preparation refuses; positive allocated ID2 commit plus ID3 abort yields H3/F1/E1.


## Rev226 — borrowed materialization and recovery proof

**REQ-9D2AE5480D46B62ED2B3-R226-01.** Provide crate-private same-ledger consistency of all charged outcome inventory components for materialization qualification; never transfer allocation or outcome authority across grants or reinterpret original bytes.

**TEST-9D2AE5480D46B62ED2B3-R226-01 (NotRun in design; verifies REQ-9D2AE5480D46B62ED2B3-R226-01).** Foreign-ledger materialization refusal and existing outcome exact roundtrip; all released custody accounted. Actual local scoped execution recorded separately.
