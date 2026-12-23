---
document_id: "SDB-DOC-EC267F3EF5151F219B34"
title: "Rust contract: crates/samueldb-recovery/src/redo.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/redo.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/redo.contract.md"
implementation_path: "crates/samueldb-recovery/src/redo.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EC267F3EF5151F219B34-813FFB0E44","REQ-EC267F3EF5151F219B34-6D2BA34116","REQ-EC267F3EF5151F219B34-R151-01","REQ-EC267F3EF5151F219B34-R151-02","REQ-EC267F3EF5151F219B34-R159-01","REQ-EC267F3EF5151F219B34-R160-01","REQ-EC267F3EF5151F219B34-R224-01"]
test_ids: ["TEST-EC267F3EF5151F219B34-A2E94225D0","TEST-EC267F3EF5151F219B34-8B424E012D","TEST-EC267F3EF5151F219B34-988B5DEC8E","TEST-EC267F3EF5151F219B34-R151-01","TEST-EC267F3EF5151F219B34-R151-02","TEST-EC267F3EF5151F219B34-R159-01","TEST-EC267F3EF5151F219B34-R160-01","TEST-EC267F3EF5151F219B34-R224-01"]
referenced_requirement_ids: ["F11","F19","F75","P099"]
prior_document_sha256: "3d90f9c908b110c2aacd6849ba16b91a894a7e09e299df65e1477c61abdba260"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1928f9cc4e2195d2b354ee58011d7e3def777a525d87894264b5608b925e7c2a"
paired_requirement_tests: [{"requirement":"REQ-EC267F3EF5151F219B34-R151-01","test":"TEST-EC267F3EF5151F219B34-R151-01","status":"NotRun"},{"requirement":"REQ-EC267F3EF5151F219B34-R151-02","test":"TEST-EC267F3EF5151F219B34-R151-02","status":"NotRun"},{"requirement":"REQ-EC267F3EF5151F219B34-R159-01","test":"TEST-EC267F3EF5151F219B34-R159-01","status":"NotRun"},{"requirement":"REQ-EC267F3EF5151F219B34-R160-01","test":"TEST-EC267F3EF5151F219B34-R160-01","status":"NotRun"},{"requirement":"REQ-EC267F3EF5151F219B34-R224-01","test":"TEST-EC267F3EF5151F219B34-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-recovery/src/redo.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-recovery/src/redo.rs` · **Owner:** [recovery authority](../../../docs/implementation/crates/recovery.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authoritative decisions and last applied frontier produce idempotently reconstructed state.

This file operates inside the recovery boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply ordered recorded effects including receipts once without invoking external adapters or host randomness.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ReplayConflict refuses divergent data at already applied coordinate.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Replay the same committed batch twice; exact rows, receipt and outbox identity remain unchanged.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Recovery boundary and independently checked evidence (R081)

Use a bounded stable order from verified decisions. Skip only an already applied identity with matching canonical effects and receipt proof, and preserve distinct abort evidence even with unchanged rows. A position-only marker with conflicting content cannot substitute for a prior application. Do not invoke provider-side compensating calls or externally dispatch outbox operations during reconstruction.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-041](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-041), [M14-044](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-044).

Replay only qualified ordered complete committed effects, plus eligible abort receipts without logical mutation; never recompute effects through a live query environment. A prior application marker conflicts if it has different exact scoped effect evidence. Keep the staged result isolated when terminal evidence diverges; duplicate identical replay must leave durable receipt and row counts unchanged.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input one authorized recorded decision and exact prior application evidence; output applied candidate effect and receipt proof or conflict. Reserve private staging before invoking owner application, compare scoped identity and canonical evidence for duplicate decisions, and avoid any external side effect. Discard uninstalled stage on mismatch. Reapplying exact recorded bytes is idempotent; equal logical coordinate with divergent scoped request evidence is not.

## Paired interface R091 · H11

[Integration rule H11](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h11) · [Counterpart](../../../crates/samueldb-wal/src/lib.contract.md).

H11 consumer of qualified WAL-derived decision only after owning replay/transaction authority validates it: use exact scoped life and identity, canonical effects and original receipt proof for ordered isolated apply. Reject divergent already-applied content, retain required resolution evidence and discard uninstalled private stage; never externally dispatch. Fixture structurally valid record from another admitted lineage does not mutate rows despite coordinate equality.

## Implementation acceptance R094-STORAGE-16

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate APPLY-ONCE: prove authoritative decision identity and contiguous applicable frontier, stage effects using owner semantics, compare duplicate identity/effects/receipt proof and install only qualified apply. Fixture inject crash after row image staging and before receipt/application confirmation: retry reconciles original operation, and an identical deterministic repeat cannot duplicate a row or receipt. A changed effect payload under same coordinate is conflict, not compensated output.

## End-to-end schedule R100-S08-3

[Implementation schedule S08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s08) · [Step 1](../../../crates/samueldb-checkpoint/src/lib.contract.md#end-to-end-schedule-r100-s08-1) · [Step 2](../../../crates/samueldb-recovery/src/recovery_state.contract.md#end-to-end-schedule-r100-s08-2). Documentary acceptance only; not executed.

S08 isolated apply, phase 3: consume only matching accepted decision scope in authorized attempt, apply deterministic recorded effects/receipt once, then stop before final readiness exposure. Repeat equal original decision in control to verify unchanged effect and receipt identity, and reject stale or differing locator from previous attempt even with expected row image. On refusal dispose only uninstalled private apply state after drain, without reclaiming selected-root evidence.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: qualified synthetic D1C redo fixture instruments actual owner apply invocations, receipt identity and any outward dispatch. Independent oracle records one committed decision and one abort-only terminal; repeat the exact accepted replay and separately offer divergent payload at same coordinate. Extra logical application, vanished abort receipt, external callback or permission to proceed on conflict are blockers; uninstalled staging may drain without discarding proof.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume exact scoped verified decisions from recovery replay/analysis plus transaction-owner application port; existing Catalog and StoragePort evidence stays bound to the admitted selected cut. Apply deterministic recorded effects once and report isolated frontier and original receipt proof, not Ready. An already applied coordinate with conflicting identity or an unproved terminal must stop, preserving source evidence rather than fresh query execution or outward replay.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: exact same already-applied decision with matching effects and receipt proof is idempotent; same coordinate with conflicting canonical evidence stops as damage rather than replacing installed data. Partial isolated apply is not readiness and does not rerun external intent. On ambiguity, preserve required typed input and original decision owner evidence; drain never-installed private stage only when safely detached.

## Master clause reconciliation R119 M39-116

[Pinned master clause M39-116](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2611-L2611) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-116). Reviewed-partial; design only, runtime NotRun.

Recovery idempotence is equivalence of exact scoped typed state, persistent receipts and externally effect-free replay, not just unchanged row count after rerun. Compare duplicate accepted unit against independently verified original canonical identity, exact terminal and already applied proof; divergent receipt/effect under a reused position is conflict. An isolated partial apply cannot be converted to known terminal or rerun arbitrary live query logic to reach matching rows.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: local D1C redo eligible only from qualified original ordered decisions through owning application port, with exact match on replayed identity/effects/receipt. Duplicate matching accepted evidence is idempotent but divergent proof or missing prior required unit blocks closure. Keep staged state isolated and requalify exact prefix through recovery owner; no outward dispatch, new logical decision or live-ready shortcut.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: use qualified recovery/WAL decisions and existing allowed transaction apply port, with catalog and storage-api scope facts. Do not import external adapters/outbox dispatch, native provider or live query engine to recalculate effects, nor infer a new decision to resolve incomplete history. Unverified identity or conflicting applied receipt blocks replay and preserves original source evidence.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet D1C-REPLAY-DUPLICATE-RECEIPT, NotRun: supply verified original applied decision then offer same accepted unit again and separately same coordinate with changed request/effect evidence. Independent oracle expects one effect and one original receipt for repeated identical case; different evidence is conflict, not correction/second application. Reviewer records ordered scope, original terminal and zero external dispatch even on cancellation around private application prepare.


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
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-recovery/src/redo.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L27: Recovery boundary and independently checked evidence (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EC267F3EF5151F219B34-813FFB0E44 | 12 | requirement_group |
| REQ-EC267F3EF5151F219B34-6D2BA34116 | 17 | requirement_group |
| TEST-EC267F3EF5151F219B34-A2E94225D0 | 22 | evidence_group |
| TEST-EC267F3EF5151F219B34-8B424E012D | 61 | evidence_group |
| TEST-EC267F3EF5151F219B34-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume one eligible authoritative recorded decision with exact scope, terminal identity, canonical request/effects, prior-application evidence and receipt facts; apply via transaction replay port into isolated candidate. Output matching application disposition or ReplayConflict.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [replay.contract.md](replay.contract.md) · [recovery_state.contract.md](recovery_state.contract.md) · [04-wal-and-local-commit.md](../../../docs/implementation/04-wal-and-local-commit.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [lib.contract.md](../../samueldb-wal/src/lib.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md).

### Normative behaviour and paired verification

**REQ-EC267F3EF5151F219B34-R151-01.** MUST apply complete recorded effects in stable verified order exactly once; validate exact predecessor and identity before apply. A duplicate application may be skipped only when canonical effects, scope and receipt proof match, never solely because logical position or TxID matches. Any conflicting duplicate blocks candidate readiness.

**TEST-EC267F3EF5151F219B34-R151-01 (NotRun; verifies REQ-EC267F3EF5151F219B34-R151-01).** At D1C cut 10, replay verified commit at terminal 92 with operation A and row value 8, then inject crash after private staged apply before confirmation. Rerun identical original decision, confirm one row/receipt effect after owner reconciliation. Substitute value 9 under same coordinate with otherwise valid payload; ReplayConflict and no candidate publication.

**REQ-EC267F3EF5151F219B34-R151-02.** MUST restore verified abort disposition and physical history without logical row/catalog advance; never recompute writes via current query, invoke external adapters or dispatch outbox deliveries during reconstruction. Budget refusal preserves required evidence and abandons only private uninstalled staging.

**TEST-EC267F3EF5151F219B34-R151-02 (NotRun; verifies REQ-EC267F3EF5151F219B34-R151-02).** From logical frontier 10/physical 90 apply verified abort at 91; verify receipt present, rows and catalog unchanged, physical evidence advances. Replay following commit 92 containing recorded effect and outbox identity with a live adapter that would duplicate delivery if invoked; adapter call count stays zero, canonical stored intent/receipt preserved once.

### Applicability and open decisions

Gated durable logical replay only; transaction owner decides/apply and provider supplies evidence. G1-V does not persist replay proof. Outbox delivery remains separate.

**Open before D4:** ReplayApply port and exact acknowledgement/dedup persistence evidence, fault harness, bounded order/accounting need qualified source.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Redo MUST bind a verified terminal unit to its original scope and apply it coherently at most once. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-EC267F3EF5151F219B34-R159-01.** Redo MUST bind a verified terminal unit to its original scope and apply it coherently at most once.

**TEST-EC267F3EF5151F219B34-R159-01 (NotRun; verifies REQ-EC267F3EF5151F219B34-R159-01).** P04 disconnect after known barrier before publication; replay twice produces one outcome and effect.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Redo MUST apply only a qualified terminal delta matching original mode-3 reservation identity; reservation replay only advances the allocation high-water, not rows or Catalog epoch. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-EC267F3EF5151F219B34-R160-01.** Redo MUST apply only a qualified terminal delta matching original mode-3 reservation identity; reservation replay only advances the allocation high-water, not rows or Catalog epoch.

**TEST-EC267F3EF5151F219B34-R160-01 (NotRun; verifies REQ-EC267F3EF5151F219B34-R160-01).** Replay a complete standalone reservation with no TxBegin twice on clean recovery fixtures; H becomes 2, no Catalog version and no terminal receipt.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev224 — D1C-ID1 checked recovery candidate

**REQ-EC267F3EF5151F219B34-R224-01.** Use exact checked reservation seed fields from WAL parser and typed original key binding through Transaction only. Actual record replay delegates scan/index to Transaction observe_scanned_record; no duplicated record interpretation, new ID/receipt or semantic descriptor mutation.

**TEST-EC267F3EF5151F219B34-R224-01 (verifies REQ-EC267F3EF5151F219B34-R224-01).** Standalone reservation exact H+1 and Transaction-owned original identity replay in external cross-owner fixture; durable row/application still held. Actual integrated evidence is recorded in the separate register.
