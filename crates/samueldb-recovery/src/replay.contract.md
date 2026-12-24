---
document_id: "SDB-DOC-888154A10EF81E6A8CAC"
title: "Rust contract: crates/samueldb-recovery/src/replay.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 21
package_revision: 244
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/replay.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/replay.contract.md"
implementation_path: "crates/samueldb-recovery/src/replay.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-888154A10EF81E6A8CAC-9E73E878F3","REQ-888154A10EF81E6A8CAC-53D0C7ED15","REQ-888154A10EF81E6A8CAC-R151-01","REQ-888154A10EF81E6A8CAC-R151-02","REQ-888154A10EF81E6A8CAC-R159-01","REQ-888154A10EF81E6A8CAC-R160-01","REQ-888154A10EF81E6A8CAC-R161-01","REQ-888154A10EF81E6A8CAC-R162-01","REQ-888154A10EF81E6A8CAC-R163-01","REQ-888154A10EF81E6A8CAC-R224-01","REQ-888154A10EF81E6A8CAC-R225-01","REQ-888154A10EF81E6A8CAC-R226-01","REQ-888154A10EF81E6A8CAC-R227-REOPEN-01","REQ-888154A10EF81E6A8CAC-R228-TYPED-HISTORY-01","REQ-888154A10EF81E6A8CAC-R240-01","REQ-888154A10EF81E6A8CAC-R241-01","REQ-888154A10EF81E6A8CAC-R242-01","REQ-888154A10EF81E6A8CAC-R243-01","REQ-888154A10EF81E6A8CAC-R244-01"]
test_ids: ["TEST-888154A10EF81E6A8CAC-2B1D6194EB","TEST-888154A10EF81E6A8CAC-8DBAC4B228","TEST-888154A10EF81E6A8CAC-36E14C9B42","TEST-888154A10EF81E6A8CAC-R151-01","TEST-888154A10EF81E6A8CAC-R151-02","TEST-888154A10EF81E6A8CAC-R159-01","TEST-888154A10EF81E6A8CAC-R160-01","TEST-888154A10EF81E6A8CAC-R161-01","TEST-888154A10EF81E6A8CAC-R162-01","TEST-888154A10EF81E6A8CAC-R163-01","TEST-888154A10EF81E6A8CAC-R224-01","TEST-888154A10EF81E6A8CAC-R225-01","TEST-888154A10EF81E6A8CAC-R226-01","TEST-888154A10EF81E6A8CAC-R227-REOPEN-01","TEST-888154A10EF81E6A8CAC-R228-TYPED-HISTORY-01","TEST-888154A10EF81E6A8CAC-R240-01","TEST-888154A10EF81E6A8CAC-R241-01","TEST-888154A10EF81E6A8CAC-R242-01","TEST-888154A10EF81E6A8CAC-R243-01","TEST-888154A10EF81E6A8CAC-R244-01"]
referenced_requirement_ids: ["F11","F19","F75"]
prior_document_sha256: "44f64d95d79500054df4b5077f665c4d253068ecee958ea592a6466216dc9b2a"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b039fbd448b66bec9e8f83932ba188cf8b80d0ec4fd89ad0ec2b94279b58bf4b"
paired_requirement_tests: [{"requirement":"REQ-888154A10EF81E6A8CAC-R151-01","test":"TEST-888154A10EF81E6A8CAC-R151-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R151-02","test":"TEST-888154A10EF81E6A8CAC-R151-02","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R159-01","test":"TEST-888154A10EF81E6A8CAC-R159-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R160-01","test":"TEST-888154A10EF81E6A8CAC-R160-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R161-01","test":"TEST-888154A10EF81E6A8CAC-R161-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R162-01","test":"TEST-888154A10EF81E6A8CAC-R162-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R163-01","test":"TEST-888154A10EF81E6A8CAC-R163-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R224-01","test":"TEST-888154A10EF81E6A8CAC-R224-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R226-01","test":"TEST-888154A10EF81E6A8CAC-R226-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R227-REOPEN-01","test":"TEST-888154A10EF81E6A8CAC-R227-REOPEN-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R228-TYPED-HISTORY-01","test":"TEST-888154A10EF81E6A8CAC-R228-TYPED-HISTORY-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R240-01","test":"TEST-888154A10EF81E6A8CAC-R240-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R241-01","test":"TEST-888154A10EF81E6A8CAC-R241-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R242-01","test":"TEST-888154A10EF81E6A8CAC-R242-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R243-01","test":"TEST-888154A10EF81E6A8CAC-R243-01","status":"NotRun"},{"requirement":"REQ-888154A10EF81E6A8CAC-R244-01","test":"TEST-888154A10EF81E6A8CAC-R244-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-recovery/src/replay.rs

**Revision 017 ownership:** see [cross-crate authority decisions](../../../docs/implementation/83-cross-crate-authority-boundaries.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-recovery/src/replay.rs` · **Owner:** [recovery authority](../../../docs/implementation/crates/recovery.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified checkpoint, parsed contiguous WAL and provider evidence → replay of eligible logical decisions through the transaction port; return a verified logical frontier or quarantine.

This file operates inside the recovery boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate scope, decision completeness and ordering before applying verified commits. Reconstruct eligible abort evidence without data effects. Never execute external intents or perform native file repair. The provider supplies structural observations and transaction owns application of accepted decisions.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Quarantined or Unsupported; no speculative fallback

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inject required-prefix gap and confirm refusal; safe pin remains protected
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Replay qualified D1C terminal units (R061)

`ReplayVerified(VerifiedCheckpoint, VerifiedWalReader, RecoveryApplyPort) → ReplayFrontier | ReplayFault`. Build private state from exact checkpoint and validated gapless WAL prefix; validate each next complete decision, original canonical effect and scoped predecessor against typed pre-state before invoking replay-only apply. Matching local acknowledgement must identify exact decision; a mismatch or unverified active prefix prevents Ready. Apply commit effects+outcome once; an Abort restores disposition and physical cursor only, never increments logical data/catalog cut. Atomically install verified catalog, rows and outcomes as one coherent readiness boundary; never redispatch callbacks, repair files or silently produce partial Ready. Fixture checkpoint visible 10/physical 90, abort at 91 keeps visible 10; commit 92 apply-ack mismatch prevents publish and prior state stays private or safely fenced.

## D1C descriptor-to-receipt reconciliation (R065)

Before trusting a D1C base, reconcile descriptor positions with unique committed create receipts in both directions under complete epoch-1 coverage. Verify the full canonical request digest and retained terminal links. Aborts and interleaved row commits are not descriptors. Incomplete evidence blocks base selection; contradiction under pinned coverage quarantines. No replay from the candidate on either outcome.

## Restart receipt evidence (R069)

Trust a replacement D1C OutcomeRoot only with verified prior-anchor/physical-suffix reconciliation and qualified publication proof. A valid checksum or logical commit high-water cannot replace abort-only evidence. Unknown authority leaves proof pins retained.

## Recovery boundary and independently checked evidence (R081)

Require exact alignment between checkpoint anchors and first eligible WAL unit before applying any suffix. A commit that validates independently cannot repair a gap at the boundary; an abort-only terminal still participates in continuity. A staged replay image with partial successful application is not authoritative until the coordinator validates the complete admitted scope.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RecoveryPlan, counted required-member pins and verified D1C units; output isolated replay evidence, not file repair or live service activation. Check exact anchor, apply each accepted unit through the transaction owner and complete only after the exact terminal and catalog/row/outcome closure is verified. On failure discard uninstalled private results while keeping requested recovery dependencies protected. A qualified abort-only unit records outcome with unchanged rows; a gap preceding it blocks completed replay.

## Paired interface R089 · S03

[Integration rule S03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s03) · [Counterpart](../../../crates/samueldb-wal/src/reader.contract.md).

S03 consumer of wal/src/reader: bind scan observations to exact ReplayPlan and selected ancestry before applying through the existing owner; no stage is complete if a required interval or typed decision failed. Release isolated uninstalled candidate state on failure, retaining original required chain dependencies. Fixture a terminal after a truncated required frame cannot complete replay even if terminal digest and rows can be decoded independently.

## Implementation acceptance R095-STORAGE-25

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NO-EXTERNAL-REPLAY: replay qualified D1C staged units containing passive intent evidence and an abort-only terminal. Verify exact prior and later receipt cutoff and ensure no external adapter calls occur under success, retry or stop after application preparation. Alter passive intent bytes while keeping row operations same: digest/authority mismatch refuses exact replay. Partial isolated stage is not Ready and required history remains pinned.

## End-to-end schedule R098-S01-3

[Implementation schedule S01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s01) · [Step 1](../../../crates/samueldb-wal/src/writer.contract.md#end-to-end-schedule-r098-s01-1) · [Step 2](../../../crates/samueldb-wal/src/flush.contract.md#end-to-end-schedule-r098-s01-2). Documentary acceptance only; not executed.

S01 reopen, phase 3: consume selected authoritative root, exact prefix and A's full typed decision evidence after scope/identity checks. Reopen twice with same successfully resolved A, compare exactly one committed effect and one original receipt; first attempt with missing required coverage remains quarantined rather than inventing abort or fresh operation. Draft application stays isolated until verified; keep necessary WAL refs protected on failure.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: instrument accepted physical interval, ordered consumed decisions, staged application summary and owner-issued receipts for synthetic D1C replay. Independent fixture records same logical rows before/after abort-only terminal and expects receipt visibility to differ at exact terminal cutoff. Fault omits that member; no ready status, external dispatch or complete replay from equal rows. Preserve held proof evidence when partial private recovery is discarded.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: require RecoveryPlan from independently qualified anchor, contiguous WAL and exact catalog context, then hand validated decisions to transaction owner port in order. Checkpoint/WAL and transaction are permitted inputs; avoid callback dependencies from those crates into recovery for ordinary validity. Return verified replay facts to composition/backup only after complete scope, never external dispatch, writer readiness or fallback across missing required prefix.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Complete coherent selected prefix with qualifying terminal decisions can be reconstructed through transaction owner and separately verified before ordinary readiness. Missing required terminal/receipt proof or conflict quarantines selected scope even when visible rows agree; never infer abort, try older readable root or replay external callbacks. Drop only uninstalled private apply buffers while retaining exact required dependencies and original unresolved outcome identity.

## Master clause reconciliation R118 M14-041

[Pinned master clause M14-041](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L748-L748) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-041). Reviewed-partial; design only, runtime NotRun.

If replay ends after reconstructing rows but before restoring a required eligible receipt at the same admitted terminal boundary, staged output remains incomplete and cannot expose either an authoritative observed cut or normal readiness. Require owner-confirmed coherent row, catalog and outcome closure together. Restart exact qualified replay attempt using verified immutable dependencies, never repeat external intent or move cutoff merely to hide missing receipts.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C replay permits scoped isolated typed application only from authorized coherent plan and full terminal decisions, including outcome-only abort at unchanged logical commit position. Installed verification of rows/catalog/receipts and separate readiness checks follow. Missing authoritative terminal blocks ordinary release, not automatically abort or commit; discard private apply work and retain exact resolver evidence.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: consume scoped storage-api observations, checkpoint/WAL proofs, catalog typing and existing transaction apply owner interface. No dependency on concrete storage-native, backup restore job or network/outbox processor to execute or negotiate new recovery outcomes. If required physical suffix or receipt proof is missing, isolate verified stage; never dispatch external effects or substitute an older selected authority.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-REPLAY-EXACT-RECEIPTS, NotRun: independent operation oracle contains qualifying exact typed put and authorized outcome-only abort at same logical cut. Apply accepted history twice in isolated target and compare exact canonical rows, catalog and both scoped original receipts, plus zero external dispatch. Fault removes abort-only terminal or changes original terminal locator; refuse completed replay despite preserved rows. No active writer/readiness from private replay.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-021

**Replay exact adjacent integers.**

- **Input and exact expected result:** Independent synthetic D1C history contains accepted scoped puts of Integer 2^128 and 2^128+1 at distinct typed keys; exact replay control recovers both distinct canonical values and original scopes. A fault imported from rounded materialized image merges keys and must not qualify merely by matching derived approximate checksum/count summary.
- **Scope, failure and reviewer evidence:** Record required prefix, selected artifact/profile and original receipt identities. Reviewer compares isolated typed result to independent exact history and zero adapter dispatch; structural acceptance alone never yields live Ready.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L41: Recovery boundary and independently checked evidence (R081) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-recovery/src/replay.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L93: Release qualification relevance R122 | Review section |
| Observability | L37: Restart receipt evidence (R069) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-888154A10EF81E6A8CAC-9E73E878F3 | 14 | requirement_group |
| REQ-888154A10EF81E6A8CAC-53D0C7ED15 | 19 | requirement_group |
| TEST-888154A10EF81E6A8CAC-2B1D6194EB | 24 | evidence_group |
| TEST-888154A10EF81E6A8CAC-8DBAC4B228 | 69 | evidence_group |
| TEST-888154A10EF81E6A8CAC-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

ReplayVerified consumes selected verified checkpoint, gapless scoped WAL reader and RecoveryApplyPort. Build isolated logical frontier/catalog/rows/outcomes; verify terminal anchor and full scoped application acknowledgements, then owner-controlled coherent readiness handoff or quarantine.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [analysis.contract.md](analysis.contract.md) · [redo.contract.md](redo.contract.md) · [validation.contract.md](validation.contract.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [validation.contract.md](../../samueldb-catalog/src/validation.contract.md).

### Normative behaviour and paired verification

**REQ-888154A10EF81E6A8CAC-R151-01.** MUST prove exact checkpoint-to-first-WAL predecessor and complete ordered eligible decisions before treating replay complete. A verified abort-only terminal is mandatory physical evidence, even when logical rows and position stay unchanged. Missing required chain, unsupported record or mismatched owner apply-ack prevents readiness; no partial publish.

**TEST-888154A10EF81E6A8CAC-R151-01 (NotRun; verifies REQ-888154A10EF81E6A8CAC-R151-01).** Start checkpoint visible 10/physical 90. Abort 91 preserves visible 10 and restores abort evidence; commit 92 applies recorded logical effect. Inject missing 91 or acknowledgement for wrong scope at 92. Neither replay may expose Ready or partial rows/outcomes even if independent commit bytes validate.

**REQ-888154A10EF81E6A8CAC-R151-02.** MUST reconcile D1C mode-2 descriptor creation and committed-create receipts in both directions under pinned complete epoch-1 evidence, compare reconstructed canonical logical request digest and exact retained physical terminal links. Missing trusted coverage blocks; verified contradiction quarantines. Never invent creates from rows or infer aborts from unchanged catalog.

**TEST-888154A10EF81E6A8CAC-R151-02 (NotRun; verifies REQ-888154A10EF81E6A8CAC-R151-02).** Given descriptors at commits 2 and 5, valid intervening data commits, and durable aborted create, match unique committed create receipts. Rename descriptor at 2 and recompute artifact checksum while keeping original receipt; quarantine contradiction. Remove receipt coverage for commit 5 instead: block readiness without declaring that missing evidence is corruption.

### Applicability and open decisions

D1C immutable descriptor mode with unpruned retry epoch 1 only for receipt cross-check; no general schema migration, G1-V, protected, or replicated recovery admitted by this proof.

**Open before D4:** Exact candidate frontier/receipt proof interfaces, authority installation and independently executed restart matrix remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Replay MUST preserve physical abort coverage while leaving logical commit position unchanged and refuse contradictory decisions. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-888154A10EF81E6A8CAC-R159-01.** Replay MUST preserve physical abort coverage while leaving logical commit position unchanged and refuse contradictory decisions.

**TEST-888154A10EF81E6A8CAC-R159-01 (NotRun; verifies REQ-888154A10EF81E6A8CAC-R159-01).** P05 abort-only chain retains receipt; then introduce competing verified commit for the same scoped request in a separate fixture and quarantine.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Post-checkpoint replay MUST validate standalone reservations in verified ordinal order and require exact H+1 for each; terminal units MUST bind exact StoreID, TxID, scope, digest and reserved ID without synthesizing new admission. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-888154A10EF81E6A8CAC-R160-01.** Post-checkpoint replay MUST validate standalone reservations in verified ordinal order and require exact H+1 for each; terminal units MUST bind exact StoreID, TxID, scope, digest and reserved ID without synthesizing new admission.

**TEST-888154A10EF81E6A8CAC-R160-01 (NotRun; verifies REQ-888154A10EF81E6A8CAC-R160-01).** Start H=3 and replay a canonical 05 reservation at next ordinal: refuse; replacing with 04 and a matching qualified barrier burns 04 only, no terminal receipt.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode 3 D1C-ID1 only. Replay MUST resume after the selected inclusive physical coverage, seed H from the exact ledger, and never skip a standalone reservation because logical F/E did not advance. No change to G1-V, existing formats, or positive reclaim/repair qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-888154A10EF81E6A8CAC-R161-01.** Replay MUST resume after the selected inclusive physical coverage, seed H from the exact ledger, and never skip a standalone reservation because logical F/E did not advance.

**TEST-888154A10EF81E6A8CAC-R161-01 (NotRun; verifies REQ-888154A10EF81E6A8CAC-R161-01).** Checkpoint H=2 and F=0; next frame reserves 03 without TxBegin. Verified replay reaches H=3 and F=0; starting earlier and replaying 02 rejects duplicate allocation.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-888154A10EF81E6A8CAC-R162-01.** Historical replay MUST check already covered first-member bytes against the base proof without reapplying them; private validation may proceed beyond the selection, but selected projection applies only records strictly after base physical coverage through its selected physical record inclusive.

**TEST-888154A10EF81E6A8CAC-R162-01 (NotRun; verifies REQ-888154A10EF81E6A8CAC-R162-01).** NotRun: Base H=2 includes R2 in first subsequently sealed file, R3 follows before commit C1, R4 follows C1; CommitThrough(C1) returns H=3, not H=4 or H=5.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [protected_authority.contract.md](protected_authority.contract.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-888154A10EF81E6A8CAC-R163-01.** Protected replay MUST consume no records beyond the exact currently authorized covered prefix as accepted history and seed allocation from the qualified checkpoint; complete later staged records remain unresolved even if recoverable as bytes.

**TEST-888154A10EF81E6A8CAC-R163-01 (NotRun; verifies REQ-888154A10EF81E6A8CAC-R163-01).** NotRun: Current root covers R8; R9 is structurally valid and flushed beyond that exact boundary. Replay H=8 only; preserve R9 evidence without inferring failure or applying effects.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev224 — D1C-ID1 checked recovery candidate

**REQ-888154A10EF81E6A8CAC-R224-01.** Requires private PreparedCheckpoint with independent exact publication observation and current matching comparison, exact selected manifest and media tuple, scoped original WAL observations with independent barrier/reachability and actual exact raw-byte digest comparison. Validate complete declared retained sealed chain and active identity separately from commit coordinates; Chain starts from genesis (trimmed prefix held). Missing/torn/uncertain source returns only held seed metadata and never applies observed partial suffix. Before any replay, checkpoint owner revalidates the newly observed exact original prefix including all allocation and outcome records through inclusive physical coverage. Genesis may have grown complete active suffix. Skip only exact covered coordinate, apply remainder via Transaction and exact chain segment transition; final H/F/E and physical position must equal independently required target. Any excess or conflicting data refuses; missing exact target unavailable. Cancellation cleans private candidate and all checked temporary charges. No physical authority or real typed terminal application inferred.

**TEST-888154A10EF81E6A8CAC-R224-01 (verifies REQ-888154A10EF81E6A8CAC-R224-01).** Independent golden mode3 externally linked replay verifies reserve-only H2/F0/E0 and torn/missing-barrier controls; local selected compile/Clippy. Actual live provider, root adoption and terminal application remain NotRun. Actual integrated evidence is recorded in the separate register.


## Rev225 — Exact inert terminal and physical evidence controls

**REQ-888154A10EF81E6A8CAC-R225-01.** Every separately observed structured WAL file must use its distinct physical object identity. Compare prior objects under charged work before accepting observations. An older-candidate authority does not replay without independent continuity proof, which this API cannot supply. Exact selected current manifest, original inclusive coverage and all physical observations remain required. Do not derive a native provider proof from a public tuple, file reopen, matching digest or current append-only check. Terminal evidence is syntactically replayed through Transaction; every terminal in this selected create-only profile requires one original allocation and exact key, TxID, digest and prior reservation. Outcome-only abort without allocation is broader and remains held (no invented reservation). Semantic application and original provider-bound adoption remain held.

**TEST-888154A10EF81E6A8CAC-R225-01 (verifies REQ-888154A10EF81E6A8CAC-R225-01).** Independent linked actual encoded commit/abort and reserve-only fixtures verify exact cuts, unknown terminal distinction, invalid raw digest, older-candidate refusal, torn/missing barrier and duplicate physical object identity controls. Local tests passed; actual logical root adoption, production provider and crash qualification NotRun.


## Rev226 — borrowed materialization and recovery proof

**REQ-888154A10EF81E6A8CAC-R226-01.** Require exact borrowed checkpoint and every scan from MaterializedCutProof and same ledger before replay. Refuse incomplete materialization, missing or separately parsed scan, unknown terminal or missing barrier, wrong ledger; successful replay keeps original proof borrowed and returns only inert MaterializedRecoveryProof with private constructor, no authority adoption. Synthetic physical input tuples remain diagnostics only; live native proof is held.

**TEST-888154A10EF81E6A8CAC-R226-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R226-01).** Independent linked exact allocated Commit+Abort H3/F1/E1, complete known terminal inventory, no writer, checked resource release; wrong manifest/outcome, absent scan, same bytes but distinct scan object, foreign ledger all refuse; private constructor compile-negative. Actual local scoped execution recorded separately.


## Rev227 — provider-borrowed reopened comparison

**REQ-888154A10EF81E6A8CAC-R227-REOPEN-01.** One shared private logical replay reducer for independently verified synthetic evidence and provider-backed comparison. replay_reopened_candidate accepts no synthetic publication/barrier success tuples; requires exact checkpoint proof, actual provider rechecks before/after and complete known original terminal set and exact requested cut. Return private borrowed source candidate with only inert logical state, explicit recheck and checked release. Trait implementation alone does not qualify live native adoption. No writer, receipt, publication, or repair from this candidate.

**TEST-888154A10EF81E6A8CAC-R227-REOPEN-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R227-REOPEN-01).** Actual linked native historical materialization H3/F1/E1 exact commit/abort, stale CURRENT invalidates recheck, wrong fence/order/cut refuse, all charged resources released. Compile-negative private candidate mint and pre-existing torn/fenced/older synthetic replay regressions. Scoped runtime evidence archived separately.


## Rev228 — selected canonical allocated-create history

**REQ-888154A10EF81E6A8CAC-R228-TYPED-HISTORY-01.** New replay_reopened_typed_candidate independently compares validated canonical full-history descriptor/allocated outcomes to exact borrowed native provider and structural independent replay H/F/E and per-outcome counts before returning private TypedReopenedCandidate. Require same original materialization and actual provider rechecks. Preserve prior explicitly structural diagnostic entry paths; a structural positive result cannot prove typed selected semantics. Row-only unallocated outcomes are held until separate approved owner ledger; no invented allocation or terminal, publication, installed model view or writer readiness.

**TEST-888154A10EF81E6A8CAC-R228-TYPED-HISTORY-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R228-TYPED-HISTORY-01).** Actual linked selected H4/F2/E2 with two committed typed descriptors and one aborted allocation, no writer; exact recovered bytes. Duplicate canonical name, rehashed contradictory descriptor and row-only create-allocation misuse refuse while structural diagnostics remain separately testable. Compile-negative typed private candidate constructor. Scoped runtime evidence archived separately.


## Revision 229 — Reopened mixed typed historical evidence

**REQ-888154A10EF81E6A8CAC-R229-MIXED-01.** Compare exact reopened retained bytes before and after independently reconstructing the mixed ledger. Require exact requested H/F/E and physical inclusive position including sealed End, refuse unknown operation even though allocation remains burned; no public owner-state constructor, no ordinary writer or repair. Standalone outcome-only row abort is retained historical evidence, not independently authorized current receipt. References: implementation/56 terminal evidence, 72 transaction execution and 73 typed keys and rows. Complete-retention slice continues to require exact historical version objects including tombstones, not compaction. Actual native fixture setup is non-production, no publication or receipt authority.

**TEST-888154A10EF81E6A8CAC-R229-MIXED-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R229-MIXED-01).** Linked actual retained Native fixture with two typed creates, one allocated abort, four exact row commits including put/update/delete/reinsert and one independent standalone row abort. Check H4/F6/E2, eight terminal identities, three allocation records, complete row history including tombstone, and checked resource cleanup. Independently reconstructed stale old-version and original digest substitution must refuse typed comparison. Legacy create-only checkpoint selection remains separate. Scoped measured evidence archived separately.


## Revision 230 — Exact read-only historical projection

**REQ-888154A10EF81E6A8CAC-R230-MULTIROW-01.** A mixed reopened candidate MAY expose an inert typed historical row result only after rechecking the retained selected source bytes immediately before the historical projection and again before returning. Propagate validation, cancellation, failed owner/source checks rather than false absence. This is a local candidate observation, not authorized user-facing read, MVCC pin, active root, production writer, or receipt. No retention/reclaim activation.

**TEST-888154A10EF81E6A8CAC-R230-MULTIROW-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R230-MULTIROW-01).** Actual linked retained Native fixture includes two separately committed typed descriptors and allocated abort, four distinct row batches each containing an exact wide Integer/Decimal relation row plus KV Integer row; put/update/delete/reinsert, followed by standalone row abort, H4/F6/E2. Verify each two-row span, exact one terminal ordinal per operation, historical absent/live/tombstone/reinsert and wrong cut/key rejection. A valid first relation mutation followed by stale KV old-version, wrong independently rehashed digest, and missing relation version in independently rehashed materialized segment each refuse; no partial historical candidate. Local measured evidence delivered separately.


## Revision 231 — Exact retained history cut selection and projection

**REQ-888154A10EF81E6A8CAC-R231-HISTCUT-01.** Require matching inert HistoricalScope over the original media tuple, exact selected manifest raw digest (binding immutable required descriptor set) and exact active WAL raw digest, with original owner byte/source compare before and after. Independently count complete original committed/aborted terminal operations in chain order, preserve separate H/F/E, and choose only exact CommitThrough(n>0) or exact TerminalThrough matching writer/object/ordinal and terminal kind, never End or approximate target. Commit selection excludes later aborts at identical F. Match independently final H/F/E and do not expose later operations via selected handle. Distinguish Incomparable scope, Unavailable target, refused lost proof/errors, descriptor absence, row absence, live and tombstone. Bind private selection to original candidate and recheck exact retained bytes before/after each descriptor or point projection. This is complete genesis-retained synthetic local history, not Doc95 B1 BaseCheckpoint, H1 qualifying footer/cursor, timestamp, current authorization, public SDL-T1 or Temporal activation, branch or promotion.

**TEST-888154A10EF81E6A8CAC-R231-HISTCUT-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R231-HISTCUT-01).** Actual retained Native fixture with exact two distinct create descriptors and allocated abort, four two-model row batches, and standalone row abort. CommitThrough(1) at ordinal3 H2/F1/E1 excludes allocated abort at ordinal5 H3/F1/E1; CommitThrough(2) selects actual later descriptor; CommitThrough(6) excludes standalone abort at unchanged F6. Verify earlier absent object, row absence, typed live and tombstone evidence; wrong terminal kind/End/future position/foreign coordinate unavailable; changed scope incomparable; malformed key refuses; after actual selected CURRENT change original historical handle refuses new projections and reselection. Compiled private handle construction refusal. No B1/H1/SDL/Temporal or production qualification claimed; measured evidence delivered separately.


## Revision 232 — Rechecked exact historical catalog and complete retained members

**REQ-888154A10EF81E6A8CAC-R232-HISTINV-01.** Historical selection MAY derive historical catalog, exact original descriptor by name, and complete latest-live physically ordered membership only from its validated original selected source and exact earlier frontier. Recheck source bytes and identity before and after each result; independently require inventory catalog epoch equal to selected historical cut. If final source check fails, checked-release all charged result backing, no successful partial result. Missing descriptor vs empty present inventory remains explicit. Neither physical ordering nor borrowed bytes supplies an authorized typed scan, query range, public SDL/Temporal, H1/B1, retention or writer capability.

**TEST-888154A10EF81E6A8CAC-R232-HISTINV-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R232-HISTINV-01).** Actual retained Native fixture has two exact committed descriptors, four three-effect row batches and scoped aborts. At first create, complete catalog contains only first name; later name absent, exact case match, correct catalog epoch. At earlier existing empty cut, inventory is present and empty; after mixed commits, expected positive/negative KV keys appear in canonical physical (not numeric) order; tombstone suppresses only its key and reinsert returns latest live value. Resource-short grant, cancellation, stale actual CURRENT and incomplete rehashed member image refuse without partial result; all known resources settled. Scoped measured evidence delivered separately.


## Revision 240 — separate synthetic typed archive genesis fixture candidate

REQ-888154A10EF81E6A8CAC-R240-01: Require independently expected exact fixture context/header and ordered whole sealed member identities/digests plus nonforgeable verified WAL SealedHistory; call distinct Checkpoint sealed-genesis semantic replay of entire history before any selection. Select exact commit or physical allocation/abort inclusive with separately expected F/E/H, kind, abort count and coordinate. Allocation selection excludes later same-original terminal, earlier cuts exclude future descriptors and row effects; original scope/TxID/request digest/window comparisons return only inert historical facts. Preserve both absent and tombstone semantics, whole atomic batch and checked grant/cancellation; no source enrollment, actual B1/H1 restore, typed destination materialization, active historical permit or any writable/receipt authority.

TEST-888154A10EF81E6A8CAC-R240-01 (NotRun documentary obligation): Actual independently linked three-sealed-member typed Create, reserve/Abort, two multi-row commits and later pending reservation, verify seven exact independently expected cuts, scoped original outcomes, retained row values/deletion and no future exposure. Require exact member/target/provenance mismatch, stale old-version despite canonical original request, changed later payload with recomputed framing, foreign grant, cancellation and full checked release. Existing d1c-id1 regression and compile-failure proof isolation; no source/provider enrollment or destination materialization/production qualification. Actual local fixture evidence separate; proposed fixture selector does not activate broader H1 or Query graph.


## Revision 241 — Exact retained archive history binding

**REQ-888154A10EF81E6A8CAC-R241-01.** An inert archive genesis semantic fixture and each selected cut MUST check the exact retained owner-validated SealedHistory object, not digest equality, equal bytes parsed a second time, or an asserted Boolean. This comparison MUST recheck the original charged ledger and cancellation before and after identity validation and cannot authorize a source, pin, destination, live restoration or read release. Backup owns exact B1 and H1 footers and independent base/extent comparison; Recovery does not depend on Backup. Full semantic replay before cut selection, strict genesis restriction, and the default-off archive-typed-fixture boundary remain unchanged.

**TEST-888154A10EF81E6A8CAC-R241-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R241-01).** Pass the exact borrowed sealed history through Backup and Recovery, select an independently expected original cut, and check the retained object; refuse a separately parsed equal-byte history, wrong ledger, cancellation, changed member digest, and later semantically corrupt suffix before an earlier selection. No public receipt or destination authority; checked cleanup is required. Actual scoped local evidence is recorded separately.


## Revision 242 — Nonempty original history continuation

**REQ-888154A10EF81E6A8CAC-R242-01.** Require exact materialized base proof, checked suffix and independent expected context/header/member digests. Retain base proof borrow and same structural suffix object with same-ledger and cancellation checks. Full combined semantic replay MUST precede selecting any suffix cut; requested commit/physical target MUST correspond to the new extent, but historical catalog, row, and original outcome inspection uses complete qualified ancestry. No resetting H/F/E, replay from metadata alone, pre-base target fallback, restore authority or provider grant. Backup remains independent owner of B1/H1 footer and source identity binding.

**TEST-888154A10EF81E6A8CAC-R242-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R242-01).** Native nonempty B1 F6/E2/H4 with two descriptors and retained versions; sealed WAL8 updates KV at F7 while prior relation remains at F6; stale canonical previous-version, duplicate TxID and duplicate operation key refuse whole extent. CommitThrough(6) outside suffix refuses. Foreign ledger, cancellation and checked cleanup retained. Scoped actual evidence recorded separately.


## Revision 243 — Exact retained nonempty base owner binding

**REQ-888154A10EF81E6A8CAC-R243-01.** The local archive-typed-fixture continuation and selected output MUST validate the exact retained original MaterializedCutProof object, not a second equivalent qualification or equal bytes/digests, before a consumer can pair the result with the base comparison. Recheck same original ledger and cancellation before and after pointer equality; genesis has no base and refuses this comparison. The exact retained suffix check remains independent. Backup must additionally validate source rechecks and independently expected B1/H1 identity and footers. No authority, live read, destination state or writable restore is conferred.

**TEST-888154A10EF81E6A8CAC-R243-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R243-01).** Nonempty F6/E2/H4 base plus valid F7 update; exact retained base proof and suffix succeed; separately qualified identical base and independently reparsed identical suffix refuse fixture/selected-cut identity. Prior create and abort plus new committed write exact original dispositions remain distinct; wrong digest mismatches. Fully canonical later F8 stale old-position suppresses entire typed history, including earlier F7. Foreign ledger/cancellation refuse and all charged buffers settle. Scoped actual evidence recorded separately.


## Revision 244 — Independently immutable successive extent comparisons

**REQ-888154A10EF81E6A8CAC-R244-01.** A larger newly inspected sealed continuation of the same exact retained nonempty base MUST qualify its own complete typed chain before yielding any selection. No prior smaller fixture may be upgraded in place, have its checked coordinate widened, or substitute the larger chain's identity. A valid earlier cut in the independently full-qualified larger history must expose identical prior row and original outcome facts, never a later effect or terminal. Distinct writer/object identities disambiguate equal local ordinals across successive members. A semantically invalid later member blocks all selected outputs of that proposed larger chain; it does not mutate a genuinely separate earlier already-checked immutable observation or grant positive current source authority. Backup/provider rechecks remain separate.

**TEST-888154A10EF81E6A8CAC-R244-01 (NotRun in design; verifies REQ-888154A10EF81E6A8CAC-R244-01).** Real retained nonempty base F6/E2/H4, first suffix WAL8 F7, second newly checked distinct writer/object WAL9 F8 whose terminal shares local ordinal2 with WAL8. In larger history, F7 rows and outcome are unchanged, F8 exposes new exact row and original F7 terminal; subsequent allocation H5 and Abort retain F8/E2, with allocation cut excluding its own later Abort. Larger and smaller structural proofs cannot substitute for each other, nor may smaller select F8. Fully sealed separately canonical later stale-old-position or reused TxID refuses entire proposed larger history; existing smaller inert fixture remains exact F7. Checked release of all charges. Scoped actual evidence recorded separately.
