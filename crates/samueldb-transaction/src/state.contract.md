---
document_id: "SDB-DOC-CD5A0AB73F8EC03C4BBE"
title: "Rust contract: crates/samueldb-transaction/src/state.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/state.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/state.contract.md"
implementation_path: "crates/samueldb-transaction/src/state.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CD5A0AB73F8EC03C4BBE-813FFB0E44","REQ-CD5A0AB73F8EC03C4BBE-6D2BA34116","REQ-CD5A0AB73F8EC03C4BBE-R150-01","REQ-CD5A0AB73F8EC03C4BBE-R150-02","REQ-CD5A0AB73F8EC03C4BBE-R158-01","REQ-CD5A0AB73F8EC03C4BBE-R159-01","REQ-CD5A0AB73F8EC03C4BBE-R160-01","REQ-CD5A0AB73F8EC03C4BBE-R163-01","REQ-CD5A0AB73F8EC03C4BBE-R167-01","REQ-CD5A0AB73F8EC03C4BBE-R170-01","REQ-CD5A0AB73F8EC03C4BBE-R194-01","REQ-CD5A0AB73F8EC03C4BBE-R224-01"]
test_ids: ["TEST-CD5A0AB73F8EC03C4BBE-A2E94225D0","TEST-CD5A0AB73F8EC03C4BBE-7D0995E982","TEST-CD5A0AB73F8EC03C4BBE-R150-01","TEST-CD5A0AB73F8EC03C4BBE-R150-02","TEST-CD5A0AB73F8EC03C4BBE-R158-01","TEST-CD5A0AB73F8EC03C4BBE-R159-01","TEST-CD5A0AB73F8EC03C4BBE-R160-01","TEST-CD5A0AB73F8EC03C4BBE-R163-01","TEST-CD5A0AB73F8EC03C4BBE-R167-01","TEST-CD5A0AB73F8EC03C4BBE-R170-01","TEST-CD5A0AB73F8EC03C4BBE-R194-01","TEST-CD5A0AB73F8EC03C4BBE-R224-01"]
referenced_requirement_ids: ["F04","F06","F11","F13","F67"]
prior_document_sha256: "3410f649cb5ed37ecebc16954a2520e67a6053d5f1dc91c0a841b606491b8c2d"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f2746e8ca6b4d7a27fd32a52d88cdf114f99624d24f5748fc105cf946a9869ff"
paired_requirement_tests: [{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R150-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R150-01","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R150-02","test":"TEST-CD5A0AB73F8EC03C4BBE-R150-02","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R158-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R158-01","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R159-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R159-01","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R160-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R160-01","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R163-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R163-01","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R167-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R167-01","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R170-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R170-01","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R194-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R194-01","status":"NotRun"},{"requirement":"REQ-CD5A0AB73F8EC03C4BBE-R224-01","test":"TEST-CD5A0AB73F8EC03C4BBE-R224-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
---

# Rust contract: crates/samueldb-transaction/src/state.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/state.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md), [F11](../../../docs/implementation/features/F11.md), [F13](../../../docs/implementation/features/F13.md), [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Current transaction evidence and requested transition produce next scoped state.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Allow durable states only with qualified proof and never transition durable/unknown to abort by timeout.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidTransition exposes typed current state without changing decision.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Cancel after durable marker, observe wait release but preserved commit outcome.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V transition matrix (R060)

States are ActiveRead(root pin), ActiveWrite(base pin, exclusive writer owner, private overlay generation), CommitPreparing, PublishedVolatile(frontier), ClosedNoEffect, and EndedRead. These are scoped state tags, not D1C decisions. Stage failures preserve an ActiveWrite overlay unless the entire transaction was explicitly canceled/expired. Successful mutations change its overlay generation only when admitted. Commit or Abort consumes external writer ownership; Close/cancel may fence outstanding work before visible effect. No durable terminal or historical Resolve is legal.

Arbitrate final cancel/ownership against coherent root switch. Before switch: no effect and release provisional resources. After switch: known PublishedVolatile even if cancel set; later cleanup cannot change it. A losing completion bound to stale incarnation/ordinal/generation may not install work, nor refund resources owned by survivor. Reopen fresh after process loss without any assertion about the old instance. Test both pre- and post-switch schedules and exhausted frontier rejecting before wrap.

## Fenced shared-to-exclusive lock conversion (R076)

Separate shared hold, pending promotion identity, granted exclusive, and abort-requested states under the existing root arbiter. A delayed callback may alter only its own matching pending state. A prepared, decision-pending or decided root cannot be killed as an eligible predecision victim.

## Transaction ownership, identities and staged resource lifetimes (R081)

Apply transition as a compare over exact root incarnation, expected state and effect ownership, not enum equality alone. A re-entered waiting state with a new wait identity ignores an older timeout. Give the decision owner sole terminal classification once ownership transfers. A duplicated terminal callback may confirm only matching terminal evidence, not overwrite an already established decision.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: a current owner token and admitted event (stage, cancel, freeze, decide, publish, close). Output: transition plus typed disposition. G1-V freeze/cancel precedes swap; swap commits even if cancel is set afterward. D1C ownership moves to Deciding before attempted append and barrier ambiguity fences it until resolution. Reject an unsolicited successor event by incarnation without updating the live transaction. Exercise state transition interleaving at the exact publication barrier, not wall-clock timing.

## Paired interface R090 · F06

[Integration rule F06](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f06) · [Counterpart](../../../crates/samueldb-transaction/src/transaction_id.contract.md).

F06 consumer of transaction/src/transaction_id: enforce owner/incarnation and allowed state transition before executing an event. An obsolete Abort with matching displayed counter does not move J from Collecting or release its grants. If durable attempt may have crossed terminal authority, retain original identity and resolve by existing evidence rather than turning wrong-generation cleanup into a terminal result.

## Implementation acceptance R095-ROOT-12

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-12. One local admitted writer reaches staged G1-V publication gate, then fixture A cancels before final boundary, fixture B cancels after snapshot swap. A remains old and B known volatile success. Deliver A's obsolete cleanup after B admitted; it may release only still-owned A resources and cannot mutate B. Observe root position and generation separately from task receipt.

## End-to-end schedule R099-T03-3

[Implementation schedule T03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t03) · [Step 1](../../../crates/samueldb-resource/src/admission.contract.md#end-to-end-schedule-r099-t03-1) · [Step 2](../../../crates/samueldb-transaction/src/manager.contract.md#end-to-end-schedule-r099-t03-2). Documentary acceptance only; not executed.

T03 · Step 3 of 3. Abort A before final publication and then admit a newly authorized B under exact state/owner transition. Dispatch delayed duplicate cancellation event for A after B begins; it cannot drop B's stage or refund B charges. Positive B commit advances one volatile frontier, no WAL; negative checks exact ownership and unchanged old reader. Assert gate order via reached callbacks, not sleep intervals.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

Trace an admitted valid stage followed by malformed independent stage under one writer: refusal of the second leaves prior private effect and overlay generation intact; a successful later stage increments that generation and invalidates old overlay cursor, while explicit transaction cancellation discards all unpublished stages. Record state deltas at each checked event and distinguish malformed-stage refusal, transaction cancellation and committed volatile terminal.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Derive transitions from actual staged, publication or durability evidence supplied by their owning paths, not caller-supplied flags. Validate state and operation identity before transferring held resources to a confirmed successor or owner cleanup. G1-V emits only volatile outcomes; no timeout, drain or transport callback can invent a known durable abort.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

If the exact attempt has only unpublished staged effects and its normal valid cancellation wins, transition to known stage cleanup. If commit publication already won, preserve the terminal volatile/durable status as appropriate; if proof is incomplete in a durable profile, retain unresolved state and protections. Reject stale or invalid transition requests before changing a decision; resume exact scoped resolution rather than restarting intent.

## Master clause reconciliation R117 M14-013

[Pinned master clause M14-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L711-L711) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-013). Reviewed-partial; design only, runtime NotRun.

Represent cancellation before publication as scoped no-effect only when the owning attempt actually wins the pre-effect cancellation boundary. After a proved terminal decision report that original outcome; after a possibly durable interruption preserve scoped uncertainty. Interruption of response delivery cannot convert published effects to aborted state.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

For the first volatile profile witness deterministic pre-publication cancellation and post-publication unchanged outcome, never a durable receipt. If a stale cancellation mutates a successor or can turn a visible result into a claimed abort, stop G1-V. In qualified D1C, unresolved durable cases preserve original outcome evidence under separately assessed states.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Only the local transaction state owner applies allowed transitions from exact admission, private execution and qualified publication evidence. WAL or MVCC observations may be consumed through the allowed crates but cannot drive a parallel lifecycle. No direct dependency on CDC, server, network transport or sync to infer a terminal decision from external response status.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-TXN-STATE-HANDOVER: Start with a successful stage, then fail one ordinary stage validation and, in a separate run, deliver explicit cancellation. Capture overlay generation, ability to inspect the original item and writer permit ownership after each. Ordinary refusal preserves the first stage; cancellation terminates and discards it. Use the untouched external reader as the no-publication oracle.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L33: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L93: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L33: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Observability | L65: G1-V first-build evidence R102 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L37: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CD5A0AB73F8EC03C4BBE-813FFB0E44 | 12 | requirement_group |
| REQ-CD5A0AB73F8EC03C4BBE-6D2BA34116 | 17 | requirement_group |
| TEST-CD5A0AB73F8EC03C4BBE-A2E94225D0 | 22 | evidence_group |
| TEST-CD5A0AB73F8EC03C4BBE-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns checked local transaction phase and evidence-driven state transition from exact owner/incarnation token. Emits disposition and allowed cleanup/handoff, not a separate commit.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [transaction_id.contract.md](transaction_id.contract.md) · [rollback.contract.md](rollback.contract.md) · [commit.contract.md](commit.contract.md) · [durability.contract.md](durability.contract.md).

### Normative behaviour and paired verification

**REQ-CD5A0AB73F8EC03C4BBE-R150-01.** MUST distinguish active collection from validation/freeze, deciding, publication and closed state; only current owner and profile-specific evidence can advance or terminate. Ordinary stage error leaves Collecting with prior effects, while explicit prepublication cancel closes private state. Volatile swap is terminal even if cancellation arrives afterward.

**TEST-CD5A0AB73F8EC03C4BBE-R150-01 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R150-01).** Stage x=1; inject ordinary validation failure on x=2 with wrong domain, confirm Collecting and unchanged private x=1. Then explicit cancel before publication -> terminal private cleanup, pin/hold released only once, committed root unchanged. In a separate run cancel after switch -> CommittedVolatile remains known.

**REQ-CD5A0AB73F8EC03C4BBE-R150-02.** MUST under qualified D1C transfer to Deciding before possible append, preserve unresolved state and protections while proof ambiguous, and never infer abort from timeout/transport/cleanup. Verified durable decision cannot be erased by failed local materialization; recovery required.

**TEST-CD5A0AB73F8EC03C4BBE-R150-02 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R150-02).** At D1C Deciding inject missing barrier reply; delayed Abort from old generation with same displayed counter refuses without releasing live holds or changing unknown. Then present verified terminal commit proof but inject local materialization failure: preserve original decision and fence ordinary readiness until recovery.

### Applicability and open decisions

Phase names are logical not ABI. Durable and recovery transitions require qualified D1C and supplied owner evidence; G1-V no durable state.

**Open before D4:** Concrete state discriminants, event serialization/interruption and owner-proof types await implementation review.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

The selected native G1-V transaction phase model is a private non-serialized enum, with ReadActive/ReadEnding/ReadClosed and WriteCollecting/WriteFrozen/WriteDeciding/WriteTerminal; terminal disposition carries KnownCommittedVolatile, KnownUnpublishedRefusal(G1vError), KnownAbortedVolatile, or UnavailableFenced with exact unresolved cleanup custody, not a fabricated historical terminal result. Read admission produces ReadActive with coherent pin. End/cancel/expiry fence new output and borrows through the provider gate; public End acknowledges release of its own pin (unit) once proved, without waiting for an independent already admitted child borrow to drain. The internal cleanup phase remains ReadEnding until all its associated independent children drain; only then record internal ReadClosed. No new access through the ended public token and no premature physical refund. WriteCollecting accepts valid successful stage and advances overlay generation, ordinary stage refusal retains prior effects/generation; qualified cancel/deadline closes unpublished state. An admitted Commit invocation freezes the stage and either known prepublication terminal refusal or enters WriteDeciding with complete prepared root and owner witness. One final gate transition installs coherent root and marks KnownCommittedVolatile or refuses before switch and detaches unpublished state; no second commit or return to Collecting after accepted Commit. Unknown/poisoned evidence fences Unavailable and preserves original live accounting until safe drain, not durable retry or exported Resolve. On known commit, cleanup failure changes only cleanup obligation. Abort permitted on active collecting/private unpublished owner and yields KnownAbortedVolatile only after required cleanup; no closed-token reactivation. Scope refusal before an operation is admitted never changes foreign owner state. All transition evidence is from owner gate and private tokens, not a public setter, caller enum value, or persisted/wire format. Existing selected error precedence governs ordinary refusal; no durable states or optional OCC/savepoint/recovery branches in G1-V cell.

Controlling design references: [commit.contract.md](commit.contract.md) · [rollback.contract.md](rollback.contract.md) · [manager.contract.md](manager.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-CD5A0AB73F8EC03C4BBE-R158-01.** G1-V transaction state MUST encode only scoped local read and write transitions with one terminal disposition and separate cleanup obligation.

**TEST-CD5A0AB73F8EC03C4BBE-R158-01 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R158-01).** NotRun: trace admitted ReadActive->Ending, End unit upon proven own-pin release while independent child remains charged, then internal Closed only at child drain; stage normal failure on W keeps Collecting, accepted Commit build refusal terminal; a separate W freezes and installs, then receives cancel and cleanup fault, remaining known CommittedVolatile. Closed and foreign callbacks never return token to Collecting or mint durable outcome.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Conflating durable decided/unpublished and volatile closed.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-CD5A0AB73F8EC03C4BBE-R159-01.** D1C state MUST enter Deciding before first possible terminal append and retain separately known durable-but-unpublished versus unresolved. A cleanup result cannot change either disposition.

**TEST-CD5A0AB73F8EC03C4BBE-R159-01 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R159-01).** NotRun: Trace P02 versus P04 with cleanup error; first stays Unknown, second retains proved decision and blocked ordinary readiness without abort.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Explicit registration phase and uncertain progression. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-CD5A0AB73F8EC03C4BBE-R160-01.** Mode3 transaction state MUST separate private candidate, reservation submission/uncertainty, qualified reservation and terminal deciding/outcome. A verified reserve advances only allocation evidence, not visibility or terminal receipt; once terminal apply is uncertain, established fence and original outcome cannot be lost by Close.

**TEST-CD5A0AB73F8EC03C4BBE-R160-01 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R160-01).** NotRun: Trace preflight failure, interrupted reserve, checked reserve-only replay, and later durable commit awaiting publication as four distinct states; only last has known terminal and none incorrectly opens Ready.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Prospective combined lifecycle: private preflight → sealed and staged (not accepted) → barrier-qualified extent (not published) → allocation CAS submitted/unknown → exact allocation decision verified (burn, no terminal) → terminal staging/barrier/CAS submitted → verified terminal → coherent publication. Failure before possible submission can prove non-admission; uncertain authority stays fenced. New writer/root only after independently qualified recovery; never re-encrypt used ordinal. These are semantic stages, not assigned on-disk state codes.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md).

**REQ-CD5A0AB73F8EC03C4BBE-R163-01.** Protected transaction state MUST not report terminal or Ready from an allocation-only successor or local barrier; retain admitted original operation until authority resolution.

**TEST-CD5A0AB73F8EC03C4BBE-R163-01 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R163-01).** NotRun: interrupt after protected allocation CAS then rotate key; restoration without current authority remains closed; verified allocation-only successor advances H but no terminal, F/E unchanged.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Independent feasibility verdict, documentary only: existing R157 G1-V immutable scoped member inventory and associated opaque borrow/drain fit Q0 without a new storage edge or format. Core is sole logical final-transfer fence; physical backing guard is not an authorization authority. Proposal does not activate Q0 or change existing baseline selectors.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](transaction.contract.md) · [manager.contract.md](manager.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md).

**REQ-CD5A0AB73F8EC03C4BBE-R167-01.** Q0 state MUST register one nonreusable Attempt with open available, then one owned scan; a consumed scan open right cannot reopen. Qualified exhaustion may precede explicit close and does not drain by itself. Only exact successful drain allows Finish; a failed drain consumes the scan token but retains a cleanup-only registered obligation. Finish consumes the pre-reserved right once; Drop/Abort fences unfinished work without closing caller Read.

**TEST-CD5A0AB73F8EC03C4BBE-R167-01 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R167-01).** NotRun: Use attempts A/B; duplicate Open A, Close A before terminal scan, and swap A exhaustion with B drain each refuse. For C inject inability to prove borrow release: no Drained, Finish refuses, retained cleanup survives. Complete D once and reject duplicate finish effects.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate candidate for the restricted local volatile two-role join on an already admitted G1-V Read. No modification to existing single-source Q0 semantics, broader SQL-J1 LIMIT/ORDER BY/D1C alternatives, physical providers, layouts, graph or build/runtime selection. One Core final release authority, no public cursor.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](transaction.contract.md) · [manager.contract.md](manager.contract.md).

**REQ-CD5A0AB73F8EC03C4BBE-R170-01.** Separate JoinAttempt state MUST keep at most one live left scan and one live right replay, one active outer ordinal and one noncopyable open right per accepted outer row. After each right scan compare and consume exact EOF plus drain into checked monotonic completed-outer progress rather than retaining unbounded token vectors. Failure or missing drain blocks Finish and leaves exact registered cleanup obligation; Drop/Abort fences child work without closing caller Read.

**TEST-CD5A0AB73F8EC03C4BBE-R170-01 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R170-01).** NotRun: Open two right children for outer ordinal 1 (refuse), close first before EOF (no completion), then deliver delayed EOF/drain for prior ordinal under new child or duplicate completion (refuse). Clean empty-left control has equality accepted=completed=0, verified left EOF/drain and no right child.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

The point branch of the generic read-extension attempt is disjoint from Scan and Join states. State table uses exact original attempt token and no reopen: Prepared owns unconsumed open right and reserved output; Opening consumes it and registers a point child; Resolved owns one authenticated private result candidate; Draining retains the child until release confirmed; Drained carries both exact PointResolved and PointChildDrained; TransferPrepared hands only the charged candidate to Core once; Transferred terminal consumes the escrow right. Failure or cancellation before transfer marks ClosedForWork, retains unresolved child/charge obligations in CleanupOnly, and cannot transition back to Opening or Drained success. Confirmed cleanup releases private obligations exactly once. Dropped attempt or unknown cleanup cannot free the caller’s still-live borrowed Read or transfer a result. No state or diagnostic label implies a provider mutation, durable decision or public result.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [transaction.contract.md](transaction.contract.md) · [manager.contract.md](manager.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md).

**REQ-CD5A0AB73F8EC03C4BBE-R194-01.** The point attempt state machine MUST consume open and transfer rights once, distinguish point proof from scan exhaustion and retain unresolved cleanup custody.

**TEST-CD5A0AB73F8EC03C4BBE-R194-01 (NotRun; verifies REQ-CD5A0AB73F8EC03C4BBE-R194-01).** K1-S1: after a point child opens, inject observation failure and uncertain disposal. Attempt stays CleanupOnly with child obligation, cannot reopen or transfer. Independently use actual NotFound result, drain on same child and compare one valid transfer; a Drained token from another child or attempt refuses.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-CD5A0AB73F8EC03C4BBE-R224-01.** Move-only RecoveredStateCandidate accepts only complete inert replay, not live owner readiness. RecoveredStateSource is the transaction-owned abstract proof handoff seam with exact Core durable open permit and associated independently qualified ProviderProof; this revision supplies no implementation of provider-bound adoption, and no bool/descriptor manufacturing serving authority.

**TEST-CD5A0AB73F8EC03C4BBE-R224-01 (verifies REQ-CD5A0AB73F8EC03C4BBE-R224-01).** Candidate move/readback after actual checked WAL; malformed or interrupted replay cannot produce complete candidate. Provider recovery adopt-once and actual publication remain NotRun. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.

## Rev253 — exact private fresh-target create boundary

**REQ-CD5A0AB73F8EC03C4BBE-R253-01.** A private new-store import inspection MAY reconstruct an inert RecoveredStateCandidate only from a complete, unsealed active segment rooted at zero prior commit and zero predecessors. The observed full prefix digest MUST equal the independently retained original target prefix digest; the current target context MUST equal the independently supplied context. Transaction MUST perform strict typed create replay from genesis and match each original operation's StoreID, tenant, client, window, kind, key, transaction ID, allocated object, and canonical request digest in exact allocation order. Require all planned creates committed at successive positions, exactly the planned inventory, F=E=planned count and H=planned count+1. Refuse incomplete, torn, unknown, aborted, extra, non-create, sealed, foreign-ledger, changed-prefix or changed-binding evidence. An empty plan does not establish this boundary. This verifier does not establish physical authority: callers must independently retain original target bytes and compare current Native read-only reopen evidence. No row mutation, retry, ordinary write admission, receipt, production import, source grant transfer, or promotion follows from this result. Existing DecidedUnpublished remains fenced; a fresh qualified owner must independently prove old-child drain, exact recovery state and writer admission before any subsequent target row can be submitted.

No semantic count limit is imposed on exact planned creates; checked conversions, allocation capacity, resource accounting and cancellation govern the selected bounded inspection. Replay failures dispose the private charged candidate through existing checked release. Deterministic replay preserves original allocation order; there is no new persistence or encoding.

**TEST-CD5A0AB73F8EC03C4BBE-R253-01.** Linked actual Native private target after original create was DecidedUnpublished: independent pre-close physical prefix and later read-only reopen match exact original planned binding and F1/E1/H2. Changed transaction ID, changed expected digest, empty plan and cancellation are refused; no write then becomes admissible. All independent inspection charges settle on return to clean ledger. Tests of lawful fresh writer admission and actual row submission remain NotRun and held.

## Rev254 — exact append-only private staged import census

**REQ-CD5A0AB73F8EC03C4BBE-R254-01.** RecoveredImportStageCandidate verifies independently retained original create and final staged active WAL digests and context, exact byte-prefix ancestry, and the full Rev253 planned create census. Every subsequent planned original operation MUST be target-scoped (tenant=StoreID), use a distinct original operation identity, have an exact canonical d1c.write request preimage, and correspond to exactly one successive verified committed batch. Derive typed descriptors from the actual preceding verified Catalog mutations, not supplied substitute metadata. In this selected fresh-import cell, require only absent-base Put effects; reject replacements, deletions and repeated object/key insertions over the complete stage sequence. Final mapped inventory comparison, independent physical custody, current policy and provider readiness remain separate owner duties. Missing, extra, torn, aborted, unresolved, malformed, foreign-ledger, cancelled or changed-prefix evidence MUST refuse. Ensure the entire final scan is consumed, F=creations+row stages, E=creations and H=creations+1. No new format, dependency, normal gate change or writer admission.

A proposed stage prefix remains inert: byte validity is not proof of append/barrier, receipt publication, target Model adoption, new writer or import visibility. Existing ordinary DecidedUnpublished stays fenced. Owner privately staged admission and independent complete target comparison remain separate requirements. Resource accounting charges retained descriptors/bindings/outcomes, checked prefix comparison, and cross-stage duplicate comparisons; no arbitrary semantic count limit. Deterministic validation follows exact operation order and canonical typed key equality; quadratic work for repeated-key prevention in this selected inspection must respect work allowances. No persistence or serialization owned here.

**TEST-CD5A0AB73F8EC03C4BBE-R254-01.** Actual native fresh target create-only prefix with original source-mapped exact request extended into a privately proposed WAL byte sequence (no Native write): verify one planned stage F2/E1/H2 and two distinct planned stages F3/E1/H2, refuse missing/extra stages, repeated keys, altered digest/transaction, torn tail, foreign ledger, cancellation. Original Native reopen remains exactly create-only and not writable. Source/target owner publication remains NotRun.

## Rev255 — bounded staged row-key uniqueness validation

**REQ-CD5A0AB73F8EC03C4BBE-R255-01.** After exact planned-stage/typed-WAL census validation, collect only the checked mutation object IDs and borrowed canonical key bytes from the staged suffix in a charged vector. Detect duplicate keys by deterministic in-place heapsort followed by adjacent exact equality. Charge each comparison by conservative maximum compared bytes and ID cost; charge each swap and traversal; check cancellation in comparator and collection. Reject exhausted or cancelled operations and release temporary backing on every outcome. Same canonical key on distinct objects is not a duplicate. Ordering is solely internal equality classification, not database typed key ordering. Row-key uniqueness comparisons and moves are O(M log M) for M mutations and charged O(M) borrowed-key records, with no semantic count limit. Original row operation identity and replay-prefix validation retain independent cost and checks; no whole verifier complexity claim. No new storage format, native append, source grant, writer admission or visibility.

**TEST-CD5A0AB73F8EC03C4BBE-R255-01.** 256 reverse-ordered distinct canonical equality keys plus a distinct-object equal-key control verifies; exact same-object duplicate, cancellation and insufficient work refuse, with zero held resources after checked release. Rev254 actual target prefix + independently proposed stage fixtures remain regression controls for one/two valid stages and repeated-key refusal.

## Rev256 — complete immutable prospective row continuation plan

**REQ-CD5A0AB73F8EC03C4BBE-R256-01.** PreparedPrivateImportPlan prepares, without physical submission, a move-only exact row-continuation proposal under the existing default-off D1C-ID1 candidate scope. The producer MUST independently obtain genuine retained original retired target bytes and current read-only reopened target bytes with exact StoreID, writer, active object, genesis ancestry and expected prefix digest. This pure verifier MUST refuse shared byte backing, altered/incomplete/sealed/open-batch observations, foreign ledger/context/digest, unequal full bytes, or incomplete original create census. Two byte arrays alone do not establish physical provenance; Native and the Core/Registry selected original cleanup review own that independent qualification.

Derive exact typed descriptors from the actual original create WAL; no substitute caller schema. Validate every planned fresh target-scoped d1c.write original operation, nonzero distinct transaction identity, distinct scoped operation key relative to all prior create/planned row identities, exact canonical request bytes and independently recomputed digest at captured catalog epoch. Selected cell permits only nonempty absent-base Put batches, not replacements/deletions; require no duplicate object/canonical-key over complete planned row inventory. Count actual decoded mutations with checked resource allowances. Compute each proposed decision position and Begin/terminal ordinal range from exact original last committed position/record, including all mutations; checked count/coordinate overflow refuses. Compute proposed F=base F+stage count, preserving E/H. Retain charged immutable full original prefix bytes, exact request and operation key bytes, scope, identity/digest, proposed ordinal/position metadata and original create replay; no WAL frames are constructed here. No semantic count limit. Work is charged through all bounded copying, canonical decode, identity comparisons and Rev255 duplicate-key sort.

A consumer MAY use the exact plan getters for separately scoped prospective physical materialization and compare the current read-only target via recheck_target against retained bytes/digest/context/coordinates. This plan MUST NOT establish real writer admission, source/grant transfer, receipt, publication, owner drain, qualified recovery, physical terminal or new operation on the ordinary Core gate. Core separately owns one-shot original retirement review and independent policy authorization; Backup owns independent mapped complete source/target comparison; WAL/Native own any future qualified physical format and submission. Plan refusal and checked disposal release candidate resources without effects. No new dependency, format, public capability or default activation.

**TEST-CD5A0AB73F8EC03C4BBE-R256-01.** Actual prior private target native object consumed and independently reopened read-only with verified original create bytes; prepare one source-mapped exact stage and two distinct prospective stages; verify proposed positions 2/3 and ordinal ranges 4..6,7..9, F/E/H progression and canonical request bytes. Refuse reused source StoreID, reused create TxID, shared observation backing, duplicate key, cancellation and changed read-only target. Retain exact immutable plan for independently proposed byte-stage construction without Native target mutation or ordinary writer admission. Full owner-qualified next write/publication remains NotRun.

## Rev257 — exact original private terminal and prospective WAL materialization

**REQ-CD5A0AB73F8EC03C4BBE-R257-01.** PreparedPrivateImportPlan::verify_original_terminal MUST recheck current complete read-only target against the exact retained create-only prefix bytes, context, digest and cut; match the latest original committed create replay binding to requested original StoreID, persisted tenant/client/window/kind/key/digest; ensure exact replay coverage, physical last commit record, position, original transaction and WAL location agree. Return only an inert borrowed PrivateCreateTerminal (binding, position, location, coordinates). No source-copy identity, earlier create, foreign scope or mismatch can resolve the held original. WAL v1 does not encode Core scope revision, child lineage or current policy; Core selected resolver owner MUST authenticate and retain the exact original scope revision and current one-shot permit independently. This function verifies persisted operation evidence, not that authority. A positive private terminal is not public Completed, user receipt, write admission, debt discharge or Registry claim release. Unknown, absent, conflicting and unavailable observations never establish positive proof.

**REQ-CD5A0AB73F8EC03C4BBE-R257-02.** PreparedPrivateImportPlan::materialize_candidate MUST recheck exact immutable base before and after preparing an inert full active WAL image. Derive typed descriptors only from verified existing original create records. Encode each planned Begin, insert-only Mutation and Commit with the existing WAL owner codec, preserving original fresh target operation identity, canonical request digest, proposed positions/ordinals, captured E/H, and exact batch digest. Policy epoch zero is the existing selected mode3 row encoding, not an authorization claim. The immutable prefix remains byte-identical. Use charged frame buffers, exact count/length checks, checked overflow, cancellation and independently parse/replay the complete proposed image against original base and full planned operation census; ensure exact predicted coordinates and no extra/missing row stage. Return ProspectivePrivateImportImage with checked disposal, full bytes, digest and predicted coordinates only. No physical write, WAL barrier, terminal actuality, PreparedWalWrite, Model installation, receipt, pointer publication, public result or authority is constructed. The prospective image producer is Transaction; WAL owns frame encoding; Native/Platform own independent actual retired/current/staged custody; Backup owns source-to-target complete mapping comparison; Core/Registry own original unresolved lease/child and selected diagnostic review. Existing ordinary fence remains retained. No new dependency, format or feature is introduced.

**TEST-CD5A0AB73F8EC03C4BBE-R257-01.** Actual retired target original create and independently reopened exact physical prefix verify latest binding/tx/ObjectID/F/E/H/WAL position, refuse wrong persisted digest/key/kind/client. Generate one and two proposed typed stage WAL sequences and compare every byte and digest to independently constructed test frame sequences; verify F2/E1/H2 and F3/E1/H2, reject changed target/cancellation. Increasing independently budgeted work limits exercise pre-effect refusal and checked temporary cleanup; original actual Native bytes remain unchanged, ordinary writer remains fenced. New public writer, production durable resolution and publication remain NotRun.

## Rev257 approved private-only settlement/handoff responsibility (design only)
**REQ-CD5A0AB73F8EC03C4BBE-R257-SETTLE-01.** Doc79 SETTLE-01/02 original private disposition requires exact typed complete independently actual replay, current target genesis/metadata/manifest/coverage/WAL context and full original planned roster, exact original binding (StoreID/tenant/client/window/kind/key bytes/digest, tx/object/commit position and WAL writer/object/ordinal), F/E/H, exact current descriptor inventory, all known private outcomes, no unknown/incomplete/extra/duplicate/conflicting stage or pending reservation/effect, original producer owner disposal proof. WAL does not encode Core scope-revision authority and cannot mint it. Distinguish independently known private committed physical original from absent/incomplete/conflicting/unknown; none establishes settlement alone. A deterministic prospective image is not actual effect or private terminal. Exact observed original terminal may be consumed by future selected Core private settlement only with independently checked physical owner/current policy and original dependency disposal. New exact private successor plan uses fresh target-specific operation identity and next preimage after independent qualification. No source receipt, ordinary Completed, Core child release, Registry/API admission or actual append follows from Transaction evidence.
**TEST-CD5A0AB73F8EC03C4BBE-R257-SETTLE-01 (NotRun; proposed runtime acceptance).** Applicable Doc79 TEST-2D0056164B90146D16DB-R257-SETTLE-01 through -05 controls; verify exact positive owner evidence, foreign/stale/conflicting/incomplete and unknown refusal, uninterrupted ordinary exclusion and no public receipt, with every claimed cleanup and local handoff checked independently. Existing Rev257 runtime remains unchanged; no production or successor writer qualification inferred.

## Rev258 — selected actual original logical-dependency settlement S1/S2

**REQ-CD5A0AB73F8EC03C4BBE-R258-01.** Private settlement preflight MUST bind exact freshly current Core selected settlement permit and same-ledger lineage to the independently retained actual PrivateOriginalLogicalDrain marker, exact original root/lease/provider/generation/child, full scope revision/window/key/digest, verified typed latest actual terminal and complete original create census from exact independently reopened current target bytes. Match two distinct separately charged complete old and successor immutable plans (complete original prefix and create roster, exact original terminal, all proposed row scope/identity/key/digest/canonical request bytes/position/ordinals and resulting F/E/H). The plan is only prospective; it never proves later rows submitted. Use settlement_basis to emit the internal length-delimited exact Transaction preimage component, without new persisted or wire format. The static owner independently constructs the full current reviewed preimage starting with u64 little-endian Transaction segment length and exact segment followed by other owner facts; preflight compares full expected bytes to Core's retained exact basis and independently re-emits both plan segments. Other owner Security/current physical/Registry facts MUST be independently qualified by those owners; byte equality alone does not grant authority.

**REQ-CD5A0AB73F8EC03C4BBE-R258-02.** Selected dispose_for_private_settlement requires exact S2 current permit and re-verifies all S1 pre-effect checks; refusal before consumption preserves both old diagnostic plan and actual original logical-drain marker slots. Then consume both once and release all exact old logical diagnostic/marker charges using checked accounting; a separately preheld exact successor plan remains untouched and charged for further private protocol. Return only inert PrivateImportSettlementDisposition bearing the exact retained successor's independently verified original terminal and settlement identity. Failure/unknown after consumption cannot recreate slots or infer positive disposal. Core child Resource escrow and Registry old lease Resource escrow are not owned or released by Transaction; all original ordinary dispatch/close/receipt/publication remains fenced. No production admission, S5 write or new provider authority is implemented.

**TEST-CD5A0AB73F8EC03C4BBE-R258-01.** Linked actual selected S1/S2 owner fixture must produce marker at true original Native consumption, then recheck same independently retained current physical target and independent exact plan basis; compare changed plan/preimage and wrong scope/terminal/child, deny before original token consumption. Known exact old diagnostic/marker disposal occurs once, successor immutable roster remains separately owned. Ultimate Core/Registry escrow/accounting controls and actual S5 independent qualification remain separate; no production writer or visibility.

## Rev259 — one-use pending private successor logical intent (S5 prerequisite)

**REQ-CD5A0AB73F8EC03C4BBE-R259-01.** Under separate default-off private-staging-successor-fixture, validate exact independently retained successor plan before any selected logical custody transfer. Require current same-ledger Core PrivateSuccessorPermit and full reviewed S4 basis bytes, actual old and distinct fresh pending successor instance/lease ordinals on the exact same original Registry host root, target StoreID, complete actual original committed typed create replay at independently rechecked current original physical prefix, exact latest terminal coordinates and full plan roster basis segment. Recheck exact owner-retained successor scope, original full Core scope revision (not persisted in WAL), and first proposed fresh operation tenant/client/window/kind/key/request digest, original distinct TxID, next F and first/terminal ordinals against actual base. Prior plan validates complete typed canonical insert-only request preimages; revalidate exact first request digest. Never infer a later actual row, source grant or writer from a predicted plan.

**REQ-CD5A0AB73F8EC03C4BBE-R259-02.** prepare_successor_admission MUST retain exact current original/fresh root-bound same-instance projections through an independently retained host identity, copy full checked immutable S4 basis under the same grant, and consume the actual Option-held independently retained successor plan once only after all fallible preflight and cancellation/current-permit checks. Refusal leaves the original slot intact and no positive intent; a second call with empty slot refuses. Result PrivateNextStageIntent is move-only inert owner custody of full reviewed prospective roster, exact basis, scope, actual original resolution, settlement/child and pending successor identity. Expose only first exact proposed operation and base/first prospective coordinates; no ordinary grant, Native append object, PreparedWalWrite, actual terminal, receipt, owner activation or transfer of source permissions. recheck independently verifies same actual selected permit, original/fresh pending instance identities, full scoped basis and actual original/predicted-next logical state; stale/changed/foreign/cancelled evidence refuses. Explicit checked release settles exact retained proposal buffers. Core/Registry own actual pending successor qualification, Native/Platform independently current exclusive physical roster, Security current separate private permissions and Backup source-to-target completeness. Actual StageNext row submission, writer admission, public result and PublishImport remain separate held qualification. No new wire format or arbitrary semantic count limit.

**TEST-CD5A0AB73F8EC03C4BBE-R259-01.** Actual local selected S5 fixture must retain original settled S4 successor plan and genuine current exclusive read-only physical target, compare complete typed original terminal and exact reviewed plan, preserve old slot on changed full basis/next/pre-effect cancellation and refuse duplicate consumption after positive intent. Verify prospective first position/ordinal and exact request bytes, same permit current recheck, no actual append or ordinary writer. Production and actual StageNext dispatch remain NotRun.

## Rev259 approved exact first private append logical owner — design only

**REQ-CD5A0AB73F8EC03C4BBE-R259-CONT-01.** Future selected Transaction StageNext MUST independently revalidate actual complete current original typed committed target replay at F/E/H and exact previous physical terminal ordinal O, full current owner-verified prefix and complete original outcomes, no unsettled reservation/open batch/unknown/torn/End, and exact first fresh target operation and canonical typed request from the independently retained reviewed plan, bound to genuine current private Core dispatch permit and separate current scope revision/policy. Prepare one exact canonical mode3 insert-only suffix (TxBegin O+1 at current F/E, M ordered absent-base Put mutations O+2 through O+1+M, Commit O+2+M and F+1, checked actual encoding widths/ranges, exact request and header-bound WAL batch digest) against the same existing physical writer/object/header and exact prefix extent; checked arithmetic and actual Resource grant before possible effect. No prior replay/rewrite, source identity/receipt, stale original operation, following operation or synthetic prospective image as actual result.

**REQ-CD5A0AB73F8EC03C4BBE-R259-CONT-02.** Only after independently observed actual exact suffix and separate original-file barrier under fresh qualified private owner, independently re-read actual full prefix and replay typed original + new row effects, exact private new terminal and F+1/E/H (E/H unchanged for first insert-only), installing only matching private outcome once. Any possible submission/unknown, mismatched replay or accounting failure preserves exact same original selected operation/TxID/physical coordinate and unresolved logical obligation; no retry/new operation, inferred abort, ordinary completion or public receipt. Actual provider write/barrier, current authorization and Registry/Core settlement remain owner-specific; later stage separately qualifies against updated exact actual census.

**TEST-CD5A0AB73F8EC03C4BBE-R259-CONT-01 (NotRun).** Original independently typed actual replay, exact fresh canonical suffix/continued ordinal, actual effect and separately observed barrier/full current typed replay, wrong original/plan/operation/scope/digest/ordinal/hidden row/partial or unknown physical effect refusal; no later stage or public result. Traceability: [Doc79](../../../docs/implementation/79-d1c-restore-and-promotion.md) REQ-2D0056164B90146D16DB-R259-CONT-01/05/06/07; TEST-2D0056164B90146D16DB-R259-CONT-01/04/05/06.

## Rev260 — selected exact first private StageNext extent and typed post-effect replay

**REQ-CD5A0AB73F8EC03C4BBE-R260-01.** The independently retained selected S5 PrivateNextStageIntent MUST now retain exact complete S4 claim-transfer record bytes as well as reviewed basis and full immutable plan, under checked same-ledger resource custody. Selected prepare_next_extent requires exact current fresh private DispatchPermit in Prepared phase, exact original and successor root-bound identities, provider/generation/settlement/child/full scopes, exact retained full S4 record and basis, actual independently observed original complete active target prefix and complete original typed create replay/terminal. First distinct authorized target operation's key/window/digest/canonical request, expected original continued WAL physical pair/header, original last ordinal+1 and decision F+1 must match. Existing full-plan materialization remains inert. Only encode the first exact approved Begin plus canonical absent-base Put mutations plus Commit (existing WAL owner codec, original header/batch digest and continued ordinals), with exact original prefix unchanged, F+1/E/H and independent strict full typed replay. PreparedPrivateNextExtent owns full immutable bytes, exact split offset/prefix/suffix, original physical context and pending exact original binding; no write permission or terminal actual effect.

**REQ-CD5A0AB73F8EC03C4BBE-R260-02.** verify_written_next requires exact same live DispatchPending permit/intent/extent, independently captured complete actual pre-effect old scan and current complete actual after-effect Native scan. Refuse alias of prospective backing, altered/foreign/incomplete/sealed/open-batch scan, exact digest or full byte mismatch, wrong original, count, ordinal, position, epoch or outcome. Strict independently typed complete original + exactly one fresh row batch replay MUST agree with actual parsed Commit TxID/request digest/physical location, mutation count, exact complete preimage, F+1/E/H and actual private committed row outcome inventory. Retain exact independently observed full prefix bytes and row original key/digest/target scope/census in PrivateStageReplayCandidate with checked disposal. Return row-specific original typed private terminal coordinates (multiple objects allowed), not an allocated create ObjectID. The positive candidate is not proof of actual Native append or barrier: concrete selected Native and Platform owner MUST independently demonstrate real exact append and separate same-owner file barrier/complete current full prefix. Core's trusted static owner separately matches actual physical and typed semantic proof under current independent Security rights before any selected private result. No receipt, general recovered Model/serving history installation, public visibility, following-stage permission or ordinary writer. Model owner later qualifies actual private installation/recovery; the selected exact typed replay candidate does not infer it from physical bytes.

Resource requirements: checked bounded frame buffers and evidence copies, existing canonical WAL encoding, checked ordinal/extent/effect count conversions, independent replay, cancellation and cleanup on every refusal. No arbitrary semantic count limit; selected physical format's checked representable counts and work grants constrain admission. Retain extent/intent and exact original operation/effect/location authorization on possible submission or unknown result under actual owner/Core; no new operation/implicit retry or inferred abort. Marker/post-effect verifier failure does not fabricate rollback, public receipt or following-stage readiness.

**TEST-CD5A0AB73F8EC03C4BBE-R260-01.** Actual selected private StageNext fixture must compare first extent canonical bytes to independent original prior prefix and exact real provider-written post-barrier readback; complete typed actual terminal and row census F+1/E/H, wrong prefix/digest/phase/original/foreign grant/alias/cancelled/torn/missing/extra bytes reject. Unknown after possible append blocks subsequent stage and normal serving. Production writer, general Model adoption and whole mapped publication remain NotRun. Independent materialization comparisons are candidate controls, not actual append.

## R261 — actual private post-stage Catalog/Model adoption
**REQ-CD5A0AB73F8EC03C4BBE-R261-01.** recover_catalog and recover_model MUST require exact Core current Recovery permit, separate fresh runtime root/incarnation, original and successor identities/provider/generation, child, settlement, full retained basis and record, both exact persisted operation identities, original terminal and actual committed row terminal. Retained intent binds prior complete review. Require actual independent current complete unsealed scan of same physical pair/header, byte-for-byte equality to independently retained actual post-stage bytes (refuse same backing), no open batch and no blocked or incomplete typed replay. Exact current terminal census and F/E/H, complete create allocations and one row operation; actual Commit and mutation metadata must agree, latest original key/digest/identity must match. Derive every immutable descriptor's canonical bytes and decoded typed field/shape from actual create mutations at exact committed physical positions; no supplied descriptor or allocator replacement. Catalog owns charged fixed descriptor inventory under fresh selected owner; retained typed Model rows are reconstructed from actual exact row Put mutation range, with count, position, object, absent old version, original canonical keys/values, independently decoded descriptor-bound typed key, KV or complete relation field values including exact primary. No caller row projection, no prospectively materialized bytes, no synthetic creation or ordinary DurableAttempt. The selected owner adapter validates completeness/current identity again before Model adoption; actual Native physical read/barrier and current Security remain separate owners. No serving, public release/receipt, activation, subsequent row admission or external durability qualification. Exact prior replay and intent retained for original-operation resolution; release of temporary charged copies checked, post-effect release uncertainty remains fenced.
**TEST-CD5A0AB73F8EC03C4BBE-R261-01 (design NotRun).** Selected actual post-stage owner host compares typed Catalog and Model to actual bytes and exact coordinates, changed/incomplete/duplicate physical input, cancellation, wrong permit/grant and resolved-only parent controls. Exact source/profile unit and linked actual execution evidence separately recorded; production, crash-qualified successor, ordinary publication and later stage remain NotRun.

**REQ-CD5A0AB73F8EC03C4BBE-R261-02.** For actual create inventory recovery the mutation target is reserved Catalog ObjectID 1; the allocated ObjectID is its canonical bytes-atom key, not the physical target. Reuse the established complete create-range owner verification on the actual current scan, prior F/E, original binding, exact canonical descriptor/request digest, reserved target, decoded allocated key and exact terminal. Reject substituting the allocated row object as the create mutation target. This is a correction of the initial selected recovery adapter, not a changed wire format or additional owner authority.

## R262 — retained full immutable roster, actual prefix and disposition
**REQ-CD5A0AB73F8EC03C4BBE-R262-01.** The exact original row Retirement static owner may transfer the prior verified intent and actual retained postimage into separate move-only RetainedPrivateImportPlan before physical/logical disposal completes. Verify same exact current Retirement permit, original and fresh runtime owner identities, legitimate exact Registry root/scope/provider/generation/child, settlement ID, full original basis and record, original Catalog terminal, actual current row terminal and independently observed full actual prefix. Prior row replay and key custody MUST be explicitly disposed; move the retained actual observation and entire original plan without cloning or reconstructing future intent. Preflight refusal retains both original slots; failed actual disposal fences remaining backing rather than reporting completion. This object cannot prove Retirement, release a StoreID claim, replace old Model/Native resources, or authorize future work. Unknown Drop latches and fences all retained nested plan/postimage charges; explicit checked diagnostic disposal is independent of Core authority.

**REQ-CD5A0AB73F8EC03C4BBE-R262-02.** Review only under fresh genuine current post-retirement disposition permit and exact retained old/fresh identity/root/terminal/child/settlement/basis/record plus independent current physical scan. Compare all original create/row identities and complete owner-reviewed preimage including every future canonical request and proposed coordinates. Require same exact physical context and observed full bytes/digest to the independently retained actual confirmed postimage; refuse alias, changed, incomplete/open/sealed/torn, foreign or overrun scan. Native/Platform still own independent actual physical provenance and current immutable custody. The typed prefix checker MUST reparse original retained base, independently verify all committed exact planned canonical insert-only operations in unchanged roster order, each exact TxID/key/digest/position/physical ordinal and complete outcome census; reject extra, missing at a claimed terminal, abort, reuse, incomplete, changed or unknown operation. Match exact final Core terminal coordinates/effect count and complete F/E/H. The pure helper supports N-entry committed prefixes; this selected actual gate currently recognizes only the single independently retired authentic row owner. Additional committed rows require separate later qualified dispatch/recovery/retirement, never inference from otherwise valid bytes. All counts and indices checked without arbitrary semantic limits. Retain no prospective bytes as actual evidence.

**REQ-CD5A0AB73F8EC03C4BBE-R262-03.** PrivateImportDisposition provides checked committed/total counts and current coordinates plus borrowed complete original roster and first remaining exact planned operation only inside permit/scan/plan lifetime. Complete is exact whole roster match, Remaining is exact unsubmitted immutable next request under current held gate, not unknown outcome absence, new writer or authority. A future scope revision/live authorization is independently supplied by the responsible owner, not inferred from persisted keys or an earlier actor/policy. Compare actual source/mapping independently via Backup; Core/Registry own disposition state and any future private transfer. No automatic retry, receipt or ordinary release. Contradiction must refuse and leave original Core claim fenced; a diagnostic result cannot discharge it.

**TEST-CD5A0AB73F8EC03C4BBE-R262-01 (design NotRun).** Synthetic two-stage owner-codec test exercises pure exact typed prefix checker partial/full, omitted/extra relative to known terminal, different TxID, incorrect effects, torn suffix, cancellation, and checked zero held after release. This is not actual physical evidence. Separate actual retired native row linked controls with one-stage and distinct two-stage immutable plans must demonstrate Complete/Remaining respectively, no second submission; test foreign/changed full basis, physical/authorization/unknown and one-use conditions. Actual local evidence separately registered; ordinary admission, next write and public release remain NotRun.

## R263 — retargeted exact first remaining private operation intent
**REQ-CD5A0AB73F8EC03C4BBE-R263-01.** Prepare a distinct fresh nonserving next-owner logical intent only through the genuine current Core PrivateNextOwnerPermit after exact selected prior Remaining disposition. Compare old create and retired first row identities including exact StoreID, Registry root/instance, previous and original provider/generation, complete scoped original operation keys/digests, actual prior F/E/H and physical pair/terminal, fresh distinct nonreused runtime owner and child, entire original S4 settlement/record/basis and exact Core-authorized canonical next record. Retained original complete plan bytes, operation roster and every typed request must be the same immutable plan previously reviewed. Independently obtain actual current complete prefix under Native/Platform current nonserving observation (physically separate backing); compare full bytes/digest and reparse exact entire actual typed committed prefix of the unchanged plan and original create. No prospective image substitutes for actual prior prefix. Require one genuine individually retired first row, checked complete-vs-Remaining count, exact first remaining planned original operation from index one, distinct TxID from original and retired op, exact same target key/digest/request, next F+1 and physical ordinal+1. Future scope and revision come only from independent current authorization, not inferred from persisted bytes. Core owns encoding and exact Registry comparison of the canonical next record; Transaction compares the typed original and retains the full exact Core record, never digest-only. Backup/Security independently compare source mapping and policy. Refusal before final successful prepare leaves original retained slot unchanged; after possible owner effect retain original evidence on unknown.

**REQ-CD5A0AB73F8EC03C4BBE-R263-02.** Reuse existing WAL owner encoder for selected range only. Derive descriptors independently from exact original create-only prefix; select exactly the first remaining canonical request; prefix bytes are unchanged actual current independent readback, not a recomputed prospective prior image. Encode one inert Begin/insert-only absent-base Put(s)/Commit at continued physical header/pair/ordinals and exact next TxID/digest/position, retain exact prospective full image and suffix boundary. Independently parse prospective full image and strictly verify full typed create plus all prior planned committed and this one proposed stage, including no duplicate keys and expected F/E/H. The new image is hypothetical and not itself actual durable terminal proof. No later planned stage encoded and no old prefix re-encoding. Recheck exact fresh current owner, actual prior prefix/typed roster, full retained basis/record and exact canonical next record before returning custody. Drop without known diagnostic disposal retains nested charges as unresolved, explicit checked diagnostic release cannot discharge selected Core/Registry claim, authorize write or imply ordinary admission. All old materialize_operations uses remain exact original range from create-only base; no altered wire format or arbitrary limit.

**TEST-CD5A0AB73F8EC03C4BBE-R263-01 (design NotRun).** Build selected pure two-stage hypothetical encoder regression and compare exact one-stage prefix/next suffix/full expected bytes, coordinates and digest to complete synthetic golden. Wrong current cut/empty range and previous full-prefix, malformed, cancellation and zero-resource controls. Previous independent scratch single+multiple full canonical image golden controls must still match byte-for-byte under original selectors. Separate actual fresh next-owner linked test compares exact actual retired F2/E1/H2 and unchanged prior physical prefix, typed exact next operation and only inert proposed F3/E1/H2; verify no second append and no ordinary owner. Current policy/physical/unknown and unauthorized next operation separately tested by respective owners. Actual execution evidence is separate; second append/barrier/Model/public production remains NotRun.

## R264 — exact selected second private dispatch and actual two-row replay
**REQ-CD5A0AB73F8EC03C4BBE-R264-01.** Under genuine separate fresh selected PrivateNextDispatchPermit only, use private shared exact checker for the previous qualification and this separate Prepared/DispatchPending permit (no caller-implementable view or ordinary DurableAttempt). Compare original create and previously independently retired first row, exact fresh runtime owner/previous/original Registry roots, scope, provider/generation, settlement, child, complete original reviewed basis/record and exact canonical next-record bytes, independent actual prior physical context and full observed prefix/digest, complete typed original create plus exact previously committed row, one retired committed stage, exact total immutable original plan and selected second unsubmitted original operation. A fresh current dispatch lineage comes from Core; no prior permit reuse. Prepared exposes only borrowed immutable previously qualified next-only prospective suffix, matching exact already retained actual prefix plus next transaction identity/digest/request, F+1 and same original pair/header/continued ordinal. Refuse prospective-prefix backing as substitute for independent actual earlier read; refuse cancelled, wrong/missing/changed/stale/overrun/foreign or unknown input. No physical effect in Transaction preparation.

**REQ-CD5A0AB73F8EC03C4BBE-R264-02.** Actual independently observed postwrite scan MUST be verified only under exact genuine DispatchPending, after Native separately proves actual same-owner append and file barrier. Compare same immutable exact original typed roster and independently retained pre-effect actual scan, complete current unsealed/no-open scan, exact full observed bytes/digest versus hypothetical image (refuse same prospective backing and same old backing), same physical pair/header and complete exact second Commit TxID/digest/location/effect count, checked prior F+1 and ordinal+effect-count+2. Independently reparse complete actual create plus exact two committed row request preimages and every actual outcome/position/ordinal including the earlier row, no extra/duplicate/aborted/unresolved or substituted earlier operation; not only last terminal. Reuse complete original typed replay owner logic; retain actual complete afterimage, exact second key/binding, complete verified actual create+row outcome census, F/E/H, exact terminal coords as move-only PrivateFollowingStageReplayCandidate. No new Model installation, third operation or public receipt. Native/Platform own actual append/barrier and Security owns independent current policy. Static owner MUST retain the actual typed candidate through the final native/security/current Core gate and preserve its original custody on unknown (explicit retain_unresolved fences all nested replay/byte charges); checked diagnostic disposal does not settle Core claim/child, physical owner or public result. Resource cleanup checked on all temporary failure paths. Prior typed prefix checker now reuses the same exact owner to return verified census and explicitly release it for old diagnostic-only use; no changed old selector semantics or wire format.

**TEST-CD5A0AB73F8EC03C4BBE-R264-01 (design NotRun).** Pure complete two-stage roster control retains exact both typed committed outcomes and refuses altered earlier original operation despite exact final terminal, preserving prior cancellation/torn/duplicate/extent/zero-resource controls. This is synthetic logical replay only. Actual selected linked host must demonstrate one genuine separately qualified second append and barrier, exact independent current full readback/typed F3/E1/H2, prior prefix unchanged and no generated-image alias used as evidence; wrong phase/grant/operation, pre-effect cancellation/revoke and late policy unknown preserve correct physical effect and original held evidence. Actual local evidence separately registered. Post-second Model/Catalog adoption, further retirement, third dispatch, ordinary/public and production remain NotRun.
