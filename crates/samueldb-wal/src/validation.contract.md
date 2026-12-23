---
document_id: "SDB-DOC-219846208E4754A14447"
title: "Rust contract: crates/samueldb-wal/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/validation.contract.md"
implementation_path: "crates/samueldb-wal/src/validation.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-219846208E4754A14447-813FFB0E44","REQ-219846208E4754A14447-6D2BA34116","REQ-219846208E4754A14447-R151-01","REQ-219846208E4754A14447-R151-02","REQ-219846208E4754A14447-R159-01","REQ-219846208E4754A14447-R160-01","REQ-219846208E4754A14447-R161-01","REQ-219846208E4754A14447-R224-01"]
test_ids: ["TEST-219846208E4754A14447-A2E94225D0","TEST-219846208E4754A14447-045C4D0ACB","TEST-219846208E4754A14447-FCECD3959D","TEST-219846208E4754A14447-R151-01","TEST-219846208E4754A14447-R151-02","TEST-219846208E4754A14447-R159-01","TEST-219846208E4754A14447-R160-01","TEST-219846208E4754A14447-R161-01","TEST-219846208E4754A14447-R224-01"]
referenced_requirement_ids: ["F09","F11","P099"]
prior_document_sha256: "161f10cdd9ba5706a673615d266431ff2048814448bfeb1114abd777599ead37"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "af8e58de7406a6668010de9ce6bb6e57a53ddf1a35cde34f1ca3a95411a60510"
paired_requirement_tests: [{"requirement":"REQ-219846208E4754A14447-R151-01","test":"TEST-219846208E4754A14447-R151-01","status":"NotRun"},{"requirement":"REQ-219846208E4754A14447-R151-02","test":"TEST-219846208E4754A14447-R151-02","status":"NotRun"},{"requirement":"REQ-219846208E4754A14447-R159-01","test":"TEST-219846208E4754A14447-R159-01","status":"NotRun"},{"requirement":"REQ-219846208E4754A14447-R160-01","test":"TEST-219846208E4754A14447-R160-01","status":"NotRun"},{"requirement":"REQ-219846208E4754A14447-R161-01","test":"TEST-219846208E4754A14447-R161-01","status":"NotRun"},{"requirement":"REQ-219846208E4754A14447-R224-01","test":"TEST-219846208E4754A14447-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-wal/src/validation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/validation.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Frame sequence, seal, batch marker and required frontier produce accepted decision batches.

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate ordinals, digests and coordinates before passing effects to recovery or transaction.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Quarantined refuses contradictory or corrupted acknowledged evidence.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Submit a valid marker pointing to wrong ordinal count and confirm no mutation publishes.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Compare sealed final prefix and predecessor ownership before accepting active continuation. Same lengths, valid CRC or copied alternate suffix do not prove exact ancestry or permit missing members.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-034](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-034), [M14-037](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-037), [M14-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-038), [M14-043](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-043).

Confirm exact D1C domain and complete committed batch against owning registry. Changing a Mutation payload and recomputing its CRC still invalidates Commit's original batch digest; a conflicting Abort cannot be accepted just because both frames validate structurally. Structural integrity is necessary but never selects the authoritative terminal decision on its own.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input verified prefix and typed candidate Commit with exact same-Tx logical frames; output acceptance for transaction owner only. Validate inclusive range and count with checked arithmetic before traversing, then compare request/batch digest over the prescribed exact preimage and classify terminal consistency. Drop temporary fold state on mismatch. Valid one-batch contiguous prefix qualifies; a gap cannot be repaired by replacing a missing frame with a duplicate whose individual CRC passes.

## Paired interface R090 · B03

[Integration rule B03](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b03) · [Counterpart](../../../crates/samueldb-wal/src/record.contract.md).

B03 consumer of wal/src/record: check canonical participating records and governing context before folding the exact specified commit/prefix digest preimages. Valid CRC and valid individual typed record are necessary but not proof of admitted full batch; compare required batch ancestry and terminal consistency. Failed proof releases work buffers while preserving required scoped evidence. Fixture modified logical bytes with recomputed record CRC still fail original Commit digest.

## Implementation acceptance R094-STORAGE-10

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate BATCH-PREIMAGE: verify matching header identity and exact contiguous accepted logical-record range with existing D1 digest domains before accepting terminal evidence. Fixture transplant CRC-valid TxBegin and Mutation from another writer/object with unchanged terminal copied verbatim; no Commit qualifies. Retain diagnostic position and owner proof dependencies while dropping scratch folds; do not normalize payloads or silently recompute request identity.

## End-to-end schedule R099-S01-3

[Implementation schedule S01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s01) · [Step 1](../../../crates/samueldb-wal/src/record.contract.md#end-to-end-schedule-r099-s01-1) · [Step 2](../../../crates/samueldb-wal/src/reader.contract.md#end-to-end-schedule-r099-s01-2). Documentary acceptance only; not executed.

S01 decision proof, phase 3: consume contiguous checked controls under the original header and exact Tx ranges; verify governing batch digest and terminal proof before admitting existing owner outcome. Negative attempt with subsequent individually valid terminal cannot replace missing/malformed required middle frame. Keep unusable candidate out of replay and release private digest work while preserving referenced required bytes.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: in the synthetic D1C batch validation target, compare trace of exact consumed F1 payload roles and expected ordinal interval against an independent preimage worksheet and an original terminal digest. Change one same-length Mutation and recompute its CRC; terminal proof must fail without canonical re-encoding normalization or authorizing replay. Preserve original diagnostic scope and release digest-fold scratch; accepted altered preimage blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: after checked records and verified header/order contexts, fold exact existing D1C digest preimages using encoding/core identity without reserialization or normalization. Compare required range membership, scoped terminal and original request digest, then return eligible evidence to recovery/transaction owner. CRC and individually parseable frames do not establish accepted batch; stop on conflict or missing typed extent without filling gaps.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: individually parseable records and matching CRC pass structural phase only; checked exact complete registered batch plus linked scoped terminal may hand proof to existing decision owner. A missing logical record, conflicting terminal or foreign context blocks qualified evidence, even when later frame is valid. Drop private fold scratch, retain required physical evidence; no re-encoding to save malformed bytes or same-key resequencing.

## Master clause reconciliation R118 M14-037

[Pinned master clause M14-037](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L744-L744) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-037). Reviewed-partial; design only, runtime NotRun.

Even an individually valid Commit extent with the expected digest cannot validate a batch if its declared range includes a record owned by another transaction or requires a transaction-scoped operation kind not qualified in the selected profile. Check exact transaction/identity ownership per required logical frame and reject competing terminal evidence before offering a commit to its owner; do not normalize away an unexpected but well-framed kind.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C terminal evidence reaches decision owner after exact header, complete ordered scoped logical-frame input, registered preimage digests and terminal consistency verify. CRC or readable individual Commit does not suffice. Missing member or competing terminal stops exact decision qualification and protects required bytes; requalify same original authority rather than recompute new accepted digest from normalized records.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: encoding owns registered record/preimage semantics while approved core/storage-api supply exact scoped identity and physical proof. WAL returns validated candidate terminal evidence without importing transaction, native provider or recovery to derive effect outcomes. Missing complete exact range, conflicting terminal or invalid scope refuses; CRC and matching normalized values cannot authorize application.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-INDEPENDENT-BATCH-PREIMAGE, NotRun: use expected Step-A exact header/range/payload worksheet distinct from tested codec, then modify Mutation bytes with correct CRC and keep original Commit. Compare complete interpreted roles and calculated exact proof; batch mismatch blocks terminal eligibility. Reviewer must see structural validation versus decision eligibility separately, including refusal when TxID or request digest substitutions preserve counts.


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
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-219846208E4754A14447-813FFB0E44 | 12 | requirement_group |
| REQ-219846208E4754A14447-6D2BA34116 | 17 | requirement_group |
| TEST-219846208E4754A14447-A2E94225D0 | 22 | evidence_group |
| TEST-219846208E4754A14447-045C4D0ACB | 61 | evidence_group |
| TEST-219846208E4754A14447-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Validator receives contiguous exact bounded F1 observations and required chain anchor/domain/role, then returns qualified candidate batch/terminal evidence or precise failed range. Encoding owns frame/preimage rules; transaction/recovery owns logical terminal decisions/Ready.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [reader.contract.md](reader.contract.md) · [record.contract.md](record.contract.md) · [sequence.contract.md](sequence.contract.md).

### Normative behaviour and paired verification

**REQ-219846208E4754A14447-R151-01.** MUST validate inclusive first/last ordinal and exact checked count, same TxID and complete contiguous begin/logical frames preceding Commit, request digest, exact registered header/batch preimages and expected next commit coordinate. CRC-valid altered or unrelated payload cannot substitute for batch evidence.

**TEST-219846208E4754A14447-R151-01 (NotRun; verifies REQ-219846208E4754A14447-R151-01).** Prepare valid begin0, mutation1, commit2 referencing [0,1], count2. Alter mutation bytes and recompute frame CRC but retain Commit batch digest: reject. Also replace ordinal1 with unrelated TxID or set count1: reject exact range/digest; no accepted candidate terminal handed off.

**REQ-219846208E4754A14447-R151-02.** MUST verify End prefix digest and predecessor full-object digest separately and require consistent terminal evidence across required range; conflicting Abort/Commit for original attempt or missing required predecessor blocks closure. Preserve original physical evidence, no winner by later ordinal or normalization.

**TEST-219846208E4754A14447-R151-02 (NotRun; verifies REQ-219846208E4754A14447-R151-02).** Seal object O with End prefix digest then supply successor referencing that prefix digest rather than full sealed digest: reject chain. Independently add otherwise structurally valid TxAbort after matching Commit for same admitted attempt: conflicting terminal evidence → stopping/quarantine, no fabricated decision and temporary digest scratch released.

### Applicability and open decisions

D1/D1C candidate format; H1 exact archived extent only when admitted. No G1-V physical WAL or direct recovery/transaction linkage.

**Open before D4:** Frozen digest/chain and actual corruption tests, provider-backed required visibility evidence and decision owner integration NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Terminal conflict hidden by later well-formed decision.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-219846208E4754A14447-R159-01.** Validator MUST fail closed on contradictory original scoped terminal decisions even when each frame parses; report evidence for owner without choosing latest.

**TEST-219846208E4754A14447-R159-01 (NotRun; verifies REQ-219846208E4754A14447-R159-01).** NotRun: Supply scoped Commit and contradictory Abort at distinct valid ordinals; quarantine rather than select later or produce logical publication.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

High-water, batch membership and scope reconciliation. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md).

**REQ-219846208E4754A14447-R160-01.** Mode3 WAL validation MUST require one unique standalone reservation per admitted scoped identity, exact next checked object ID against prior verified high-water, before matching d1c.create begin/terminal; accept only exact TxID/key/digest and reserved ObjectID in committed create. Non-create attempts cannot consume reservations. Abort without begin is permitted only as the existing qualified outcome-only abort; no other typed rule changes.

**TEST-219846208E4754A14447-R160-01 (NotRun; verifies REQ-219846208E4754A14447-R160-01).** NotRun: At H=1 validate reserved 2; reject duplicate or gap, TxID/key mismatch, use of another ID, duplicate terminal, and reserve inside batch. A proved matching outcome-only abort advances physical evidence but not logical frontier or ID reusability.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Reservation matching rule should explicitly consume owner-proved checkpoint context rather than carry H authority or manufacture coverage from decoded frames. Clarification applies to the proposed synthetic D1C-ID1 profile only; no new formats or changes to mode1/2 or G1-V.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-219846208E4754A14447-R161-01.** WAL validation MUST consume the coordinator's already scoped expected allocation prefix context plus checked reachable frame observations; compare exact StoreID, original scoped operation kind/key/digest, TxID, object ID and physical locator, including post-checkpoint next H+1 progression. Report valid candidate continuation or contradiction; parsed evidence alone never proves complete retained prefix, durable burn or receipt. No Recovery, Transaction, checkpoint or native import added.

**TEST-219846208E4754A14447-R161-01 (NotRun; verifies REQ-219846208E4754A14447-R161-01).** NotRun: Use outcome H=3 with exact first reachable post-cut reservation4, then substitute H from a different store or skip to5, and present same-coordinate duplicate with changed owner identity. Valid candidate continuation only for original qualified context; elsewhere reject without reopening/retiring anything.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-219846208E4754A14447-R224-01.** Candidate reservation continuation compares independent scoped expected store, exact H+1 BE (nonwrap), original tx/key/digest/window and physical WAL locator with checked full key comparison; returns inert proposal only. Parsed frame or candidate continuation never qualifies durable burn, complete retained prefix or receipt; Transaction/Recovery owner must independently reconcile actual root prefix and barriers.

**TEST-219846208E4754A14447-R224-01 (verifies REQ-219846208E4754A14447-R224-01).** Exact H1→2, wrong store/H, max H refusal, no terminal behavior. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.
