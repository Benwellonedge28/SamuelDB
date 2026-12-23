---
document_id: "SDB-DOC-600D0FF3A4F88E2FDCB0"
title: "Rust contract: crates/samueldb-transaction/src/rollback.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/rollback.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/rollback.contract.md"
implementation_path: "crates/samueldb-transaction/src/rollback.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-600D0FF3A4F88E2FDCB0-813FFB0E44","REQ-600D0FF3A4F88E2FDCB0-6D2BA34116","REQ-600D0FF3A4F88E2FDCB0-R150-01","REQ-600D0FF3A4F88E2FDCB0-R150-02","REQ-600D0FF3A4F88E2FDCB0-R158-01","REQ-600D0FF3A4F88E2FDCB0-R159-01","REQ-600D0FF3A4F88E2FDCB0-R160-01","REQ-600D0FF3A4F88E2FDCB0-R224-01"]
test_ids: ["TEST-600D0FF3A4F88E2FDCB0-A2E94225D0","TEST-600D0FF3A4F88E2FDCB0-CC6A21A591","TEST-600D0FF3A4F88E2FDCB0-B707C7B799","TEST-600D0FF3A4F88E2FDCB0-R150-01","TEST-600D0FF3A4F88E2FDCB0-R150-02","TEST-600D0FF3A4F88E2FDCB0-R158-01","TEST-600D0FF3A4F88E2FDCB0-R159-01","TEST-600D0FF3A4F88E2FDCB0-R160-01","TEST-600D0FF3A4F88E2FDCB0-R224-01"]
referenced_requirement_ids: ["F04","F11","F13","F67","P099"]
prior_document_sha256: "6b4ade6136fa4ee641fc9e692f1d57a320f1eb80d975d7060cd17deac0c93ab0"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ef8e81a951305bc5b314a597632491b9005e48f091e43fdfe4bbd1b125dca3ca"
paired_requirement_tests: [{"requirement":"REQ-600D0FF3A4F88E2FDCB0-R150-01","test":"TEST-600D0FF3A4F88E2FDCB0-R150-01","status":"NotRun"},{"requirement":"REQ-600D0FF3A4F88E2FDCB0-R150-02","test":"TEST-600D0FF3A4F88E2FDCB0-R150-02","status":"NotRun"},{"requirement":"REQ-600D0FF3A4F88E2FDCB0-R158-01","test":"TEST-600D0FF3A4F88E2FDCB0-R158-01","status":"NotRun"},{"requirement":"REQ-600D0FF3A4F88E2FDCB0-R159-01","test":"TEST-600D0FF3A4F88E2FDCB0-R159-01","status":"NotRun"},{"requirement":"REQ-600D0FF3A4F88E2FDCB0-R160-01","test":"TEST-600D0FF3A4F88E2FDCB0-R160-01","status":"NotRun"},{"requirement":"REQ-600D0FF3A4F88E2FDCB0-R224-01","test":"TEST-600D0FF3A4F88E2FDCB0-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-transaction/src/rollback.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/rollback.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md), [F11](../../../docs/implementation/features/F11.md), [F13](../../../docs/implementation/features/F13.md), [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Proven predecision state and staged resources produce definitive abort and cleanup.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Never discard durable or in-doubt effects; delegate outcome resolution under authoritative evidence.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ResolutionRequired preserves prepared or uncertain transaction.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Request rollback while prepare durability is unresolved and verify no lock/intent discarded.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Fenced shared-to-exclusive lock conversion (R076)

Canceling only a pending promotion withdraws that exact wait and leaves original S under the still-active root. Root abort releases waits and owned holds only once definitively aborted. An uncertain durable outcome never waives ownership; reschedule compatible waiters after verifiable release.

## Transaction ownership, identities and staged resource lifetimes (R081)

After proven abort, transfer each exclusively owned staged resource to cleanup at most once; keep shared or unresolved resources charged until exact release evidence. Treat two cleanup callbacks for the same retired lease as idempotent, but never release a newer lease that reused its queue position. A cleanup failure is not a reopened transaction or a new logical decision.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-019](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-019).

A local rollback discards only unpublished effects still under the ownership of the transaction; resolve decisions already transferred before any roll-forward or compensation. Fixture: stalled rollback arrives after the transaction committed, so no visible effect is removed and existing outcome remains discoverable if authorized.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-104](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-104).

After a successful savepoint rollback, reads under the parent can see eligible earlier parent writes but none of the discarded child effects. Outside readers at earlier cuts remain unaffected. Resolve any externally handed-off terminal request through authority; a normal cleanup event cannot retract a durable outcome.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: scoped write token and candidate state. Output: discarded private stage if still owned, or authority-governed disposition if handed off. In G1-V detach unpublished overlay, invalidate owned cursors and return grants once; old readers remain pinned. In D1C a cleanup request racing an uncertain terminal barrier cannot erase staged decision evidence or report known abort. A second cancellation of the same abandoned private transaction does not discharge a new writer's reservation.

## Paired interface R089 · T05

[Integration rule T05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t05) · [Counterpart](../../../crates/samueldb-transaction/src/closed_scope.contract.md).

T05 producer for samueldb-transaction/src/closed_scope: when request arrives after qualified authority handoff, record cleanup disposition apart from exact original decision. Return no-system-effect proof only from authoritative evidence when justified. A canceled wait with unknown durable outcome cannot support new admission or speculative abort; discard only definitely untransferred stage.

## Implementation acceptance R096-ROOT-13

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C13. Pause G1-V before terminal root swap then apply admitted rollback; no new frontier and only its staged resources release. Rerun with known successful swap already made: late rollback cannot reset root and reports authorized existing volatile disposition or qualified closed-scope refusal. A separate D1C in-doubt terminal variant retains resolver identity instead of synthetic abort.

## End-to-end schedule R099-T04-3

[Implementation schedule T04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t04) · [Step 1](../../../crates/samueldb-resource/src/priority.contract.md#end-to-end-schedule-r099-t04-1) · [Step 2](../../../crates/samueldb-transaction/src/deadlock.contract.md#end-to-end-schedule-r099-t04-2). Documentary acceptance only; not executed.

T04 · Step 3 of 3. Execute cleanup only for exact approved victim or ordinary cancellation owning unpublished stage. Original no-longer-valid cycle suppression makes zero additional rollback, while verified victim drops only its own private effects/reservations. No durable in-doubt operation is converted into known abort; independently observe logical publication count and grant accounting.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

At R099-T04's stale-cycle control capture the actual cancellation owner and verify no second cleanup or release when the delayed arbitration callback fires. A fresh eligible victim may lose only its private stage; a transaction already in doubt retains qualified protections. Check live effect count and per-attempt resources instead of inferring cleanup from a terminal error.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require the verified current unpublished-state disposition from transaction state plus matching authorization such as validated victim arbitration. Close only effects and reservations owned by that attempt, then report what was actually released to manager and resource owner. A durable terminal or in-doubt operation must go to original scoped outcome resolution, not ordinary stage rollback.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A verified exact private stage and winning cancellation or victim authority can discard only that stage and return its holds. If another attempt owns current work, scope refusal cannot affect its grants. When outcome is durably proved or unresolved, ordinary rollback must not reclassify it; preserve protected evidence and route the original lookup by its actual owner.

## Master clause reconciliation R117 M14-016

[Pinned master clause M14-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L714-L714) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-016). Reviewed-partial; design only, runtime NotRun.

After confirmed eligible victim arbitration, cleanup drops only the victim's privately owned effects and qualified reservations. A race that removes the cycle before arbitration leaves unrelated work untouched. No request timeout, replica status or rollback callback converts durably prepared/outcome-unknown state into an ordinary known abort.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

For first volatile target a witnessed pre-effect abort may clean only the original unpublished attempt. If rollback changes a proved published root or reopens another writer, block G1-V. Optional lock-based victim policies and durable unknown outcomes need independent gates; leave them disabled or unresolved rather than synthesizing safe cleanup.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use owned transaction state and resource/storage-API evidence to discard exact unpublished private effects. Do not import concrete WAL/layout recovery to implement an independent abort or take a CDC redelivery status as cleanup authority. Durable or unresolved original decisions stay with qualified outcome resolution and retain their protected evidence.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-ABORT-HANDOVER: Stage an insert on an originally absent key and abort before publication; compare to its unchanged pinned base and a subsequent fresh read. Retain a resource delta for overlay, pin and writer permit before stage and after abort, and show that a newly admitted writer can stage the same key without old effects.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R085 | Review section |
| Concurrency | L27: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-transaction/src/rollback.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L27: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Observability | L71: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-600D0FF3A4F88E2FDCB0-813FFB0E44 | 12 | requirement_group |
| REQ-600D0FF3A4F88E2FDCB0-6D2BA34116 | 17 | requirement_group |
| TEST-600D0FF3A4F88E2FDCB0-A2E94225D0 | 22 | evidence_group |
| TEST-600D0FF3A4F88E2FDCB0-CC6A21A591 | 71 | evidence_group |
| TEST-600D0FF3A4F88E2FDCB0-B707C7B799 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns exact unpublished-stage discard and cleanup disposition for a verified current transaction attempt. Consumes scoped live state and cancellation/victim authority; returns released stage resources without inventing terminal effect.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [closed_scope.contract.md](closed_scope.contract.md) · [state.contract.md](state.contract.md) · [manager.contract.md](manager.contract.md) · [savepoint.contract.md](savepoint.contract.md) · [retry.contract.md](retry.contract.md).

### Normative behaviour and paired verification

**REQ-600D0FF3A4F88E2FDCB0-R150-01.** MUST release only the winning current attempt private overlay, cursors and exclusive holds exactly once while preserving independently pinned readers and previous visible state. Reject stale cleanup authority; repeat cancellation does not release replacement writer funds.

**TEST-600D0FF3A4F88E2FDCB0-R150-01 (NotRun; verifies REQ-600D0FF3A4F88E2FDCB0-R150-01).** G1-V stage new k, keep old read pin, cancel before publication. Verify new readers see no k and root unchanged; old reader remains valid. Admit replacement writer with its own hold, replay old cancellation: no refund or mutation of replacement, original holds released once.

**REQ-600D0FF3A4F88E2FDCB0-R150-02.** MUST not erase or reclassify a durable or unresolved original decision on rollback. If terminal authority may have been crossed, preserve original evidence and invoke scoped resolution; cleanup-complete alone is not proven abort. Prepared/uncertain scope stays ineligible for unproved victim cleanup.

**TEST-600D0FF3A4F88E2FDCB0-R150-02 (NotRun; verifies REQ-600D0FF3A4F88E2FDCB0-R150-02).** D1C inject ambiguous terminal barrier, then request rollback and close. Observe ResolutionRequired or qualified unknown, no additional terminal abort or new writer lease. Verified commit later resolves exact original; unrelated private resources only released when independently proved untransferred.

### Applicability and open decisions

Baseline local abort applies before publication, not undo of committed effects; optional savepoint and deadlock owners provide valid inputs only when enabled.

**Open before D4:** Resource ownership and cleanup interleaving fault tests NotRun; exact closed-scope resolver interface pending review.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For the selected local G1-V rollback module, no closed_scope, retry, savepoint or durable resolution module is linked. The active authorized WriteToken consumes its sole unpublished attempt, invalidates its continuation identities and detaches exact writer/base pin under provider gate, then invokes owner-bound discard/release outside final gate; return transaction-owned AbortedVolatile only after proven no-switch and required cleanup. A Commit already consumes terminal authority: an ordinary stale/closed public abort is Denied without protected lookup. If same live invocation has already observed installed evidence, its known CommittedVolatile outcome remains unchanged; no later rollback mutates it. CleanupPermit after terminal/expiry can settle exact previously held resources without minting new business state; unprovable cleanup fences Unavailable with charge retained. No public Resolve entry point, compensating rollback of committed root or savepoints.

Controlling design references: [transaction.contract.md](transaction.contract.md) · [commit.contract.md](commit.contract.md) · [state.contract.md](state.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-600D0FF3A4F88E2FDCB0-R158-01.** G1-V rollback MUST consume only the admitted unpublished owner token and MUST NOT rely on excluded closed-scope, retry or savepoint mechanisms.

**TEST-600D0FF3A4F88E2FDCB0-R158-01 (NotRun; verifies REQ-600D0FF3A4F88E2FDCB0-R158-01).** NotRun: abort a privately prepared W and verify exact discard/base release plus AbortedVolatile; invoke stale abort after known successful W2 switch -> nondisclosing Denied, unchanged root; separately owner cleanup late exact ticket succeeds once without a logical result.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Volatile cleanup rule misapplied after terminal submission.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-600D0FF3A4F88E2FDCB0-R159-01.** D1C rollback MUST NOT discard retained evidence or emit abort once commit append may have occurred. A named durable abort requires original admitted scope and qualified barrier under existing terminal contract.

**TEST-600D0FF3A4F88E2FDCB0-R159-01 (NotRun; verifies REQ-600D0FF3A4F88E2FDCB0-R159-01).** NotRun: Cancel at P02 then P03; both preserve original locator and no compensating abort. Separately prove preterminal named abort and verify no commit frontier movement.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Abort can finish exact scope only, never rewind allocation. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-600D0FF3A4F88E2FDCB0-R160-01.** Mode3 rollback MUST NOT retract known reserve, release its retained proof, or reset H. Existing owner-named abort may be retained only if exact original scope matches and terminal path can positively prove no conflicting prior commit and qualify abort barrier; an unproved reserve-only timeout/Close yields unknown, not abort.

**TEST-600D0FF3A4F88E2FDCB0-R160-01 (NotRun; verifies REQ-600D0FF3A4F88E2FDCB0-R160-01).** NotRun: Barrier reserve2, cancel before begin, lose evidence access: no abort response and never reuse2. Independently qualify permitted same-scope outcome-only abort and verify next reservation uses3, frontier unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-600D0FF3A4F88E2FDCB0-R224-01.** Named abort candidate reason restricted to existing WAL registry 1..5, matching exact retained original allocation and optional exact active Begin. Abort never rewinds retained H or advances F/E, no cleanup-derived terminal output.

**TEST-600D0FF3A4F88E2FDCB0-R224-01 (verifies REQ-600D0FF3A4F88E2FDCB0-R224-01).** Actual WAL named abort preserves H and original candidate terminal while exact wrong key/digest conflicts; no actual receipt. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.
