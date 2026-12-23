---
document_id: "SDB-DOC-2A81C69060586241E743"
title: "Rust contract: crates/samueldb-transaction/src/deadlock.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 222
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/deadlock.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/deadlock.contract.md"
implementation_path: "crates/samueldb-transaction/src/deadlock.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2A81C69060586241E743-9E73E878F3","REQ-2A81C69060586241E743-53D0C7ED15","REQ-2A81C69060586241E743-R150-01","REQ-2A81C69060586241E743-R150-02","REQ-2A81C69060586241E743-R193-01","REQ-2A81C69060586241E743-R196-01","REQ-2A81C69060586241E743-R197-01","REQ-2A81C69060586241E743-R222-01"]
test_ids: ["TEST-2A81C69060586241E743-2B1D6194EB","TEST-2A81C69060586241E743-C5E10E3BB0","TEST-2A81C69060586241E743-431DB88930","TEST-2A81C69060586241E743-R150-01","TEST-2A81C69060586241E743-R150-02","TEST-2A81C69060586241E743-R193-01","TEST-2A81C69060586241E743-R196-01","TEST-2A81C69060586241E743-R197-01","TEST-2A81C69060586241E743-R222-01"]
referenced_requirement_ids: ["F76","P025","P099"]
prior_document_sha256: "535c75aa52f9ee33c6e8db0a29205d8ffcacca9ebddd8168f684c9ecc75339a1"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b28aba8633263d7f778f91346c755d376f1c53315dbccd915004c52d4f726c83"
paired_requirement_tests: [{"requirement":"REQ-2A81C69060586241E743-R150-01","test":"TEST-2A81C69060586241E743-R150-01","status":"NotRun"},{"requirement":"REQ-2A81C69060586241E743-R150-02","test":"TEST-2A81C69060586241E743-R150-02","status":"NotRun"},{"requirement":"REQ-2A81C69060586241E743-R193-01","test":"TEST-2A81C69060586241E743-R193-01","status":"NotRun"},{"requirement":"REQ-2A81C69060586241E743-R196-01","test":"TEST-2A81C69060586241E743-R196-01","status":"NotRun"},{"requirement":"REQ-2A81C69060586241E743-R197-01","test":"TEST-2A81C69060586241E743-R197-01","status":"NotRun"},{"requirement":"REQ-2A81C69060586241E743-R222-01","test":"TEST-2A81C69060586241E743-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"LOCK-VICTIM1 exact owner graph source, bounded traversal interface/failure vocabulary and approved module composition still held."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held."}
approved_design_scopes: ["TX-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-transaction/src/deadlock.rs

**Revision 045 P025:** [Candidate refinement](../../../docs/implementation/272-p025-deadlock-victim-decisions.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/deadlock.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F76](../../../docs/implementation/features/F76.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped current wait-for graph and abort eligibility produce validated victim proposal.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Recheck cycle generation and choose only qualified abortable victim under declared deterministic policy.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
NoSafeVictim leaves prepared, durable and uncertain participants untouched.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Break one edge before validation; no transaction is aborted using the stale cycle.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Fenced shared-to-exclusive lock conversion (R076)

For conversion use all other incompatible holders plus only effective fairness-queue blockers. Record exact wait nonce and blocker generation in cycle proof; edge endpoint equality after reopening is not freshness. Revalidate the existing victim priority order, active abortability and identical cycle under arbitration before requesting abort.

## Transaction ownership, identities and staged resource lifetimes (R081)

Classify a victim proposal as provisional until the coordinator rechecks every blocking edge under one current arbitration view. If an edge disappears after one grant/cancel, discard the proposal even when its chosen victim is still active. A failed proposal does not release any lock or recursively terminate another root; rescan qualified waits with bounded work.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-106](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-106).

Record scoped wait edges under current lock-owner generation and recheck a full proposed cycle before selecting a victim under the qualified policy. If cancellation removes one edge before action, discard the obsolete proof; unsigned waits from another policy scope cannot nominate a victim or alter grants.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under separately qualified LOCK-VICTIM1, equal priority T1/T2 hold incompatible resources and wait on each other, with T2 later admission. Pause after detection; remove T2 wait and create a fresh wait with same endpoints but changed nonce before current arbitration. Old proof cannot abort T2. Fresh verified cycle may select T2 only after rechecking active abortability, then durable/volatile outcome follows exactly admitted mode before lock release. If all enrolled victims are prepared, NoSafeVictim preserves waits/locks and does not leak identities.

## Paired interface R092 · R06

[Integration rule R06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r06) · [Counterpart](../../../crates/samueldb-error/src/error_category.contract.md).

R06 producer for error/src/error_category: provide wait graph detection as a proposal and immutable owner resolution separately. Only qualified coordinator rechecking current scoped edges can declare victim outcome. Fixture one edge disappears before arbitration; no victim, grant release or definitive terminal deadlock effect follows.

## Implementation acceptance R095-ROOT-14

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-14. For separately admitted lock-based profile, orchestrate A waiting on B and B waiting on A, then cancel B at the boundary between detection and victim arbitration. Old cycle is no longer proof; rescan and require no second victim and no double grant return. Positive persist a current cycle through coordinator compare and record exactly one permitted victim. Single-writer embedded modes are not evidence of deadlock detector functionality.

## End-to-end schedule R099-T04-2

[Implementation schedule T04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t04) · [Step 1](../../../crates/samueldb-resource/src/priority.contract.md#end-to-end-schedule-r099-t04-1) · [Step 3](../../../crates/samueldb-transaction/src/rollback.contract.md#end-to-end-schedule-r099-t04-3). Documentary acceptance only; not executed.

T04 · Step 2 of 3. Observe exact scoped cycle, pause before current-state arbitration, then cancel B through its own qualified pre-effect removal. Old cycle evidence is stale; reject proposal without changing A scope. Positive retained cycle with all edges still present allows the coordinator to nominate one eligible victim; priority isn't a terminal decision.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record R099-T04's exact original waits and the current verified cycle at arbitration, using the qualified optional lock-based profile only. Remove B through normal cancellation and prove old victim proposal is inert by comparing both owners before and after; separately maintain a cycle and see one eligible nomination. A stale edge producing even a private rollback blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wire only after the optional lock owner provides eligible waits and transaction state supplies live holder identity. Build the bounded cycle privately, then revalidate exact waits at victim arbitration before proposing one scoped victim to rollback. Missing or vanished waits invalidate the proposal rather than authorizing cleanup from an old graph; a nomination itself releases no lock or grant.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Current complete bounded wait-cycle evidence can nominate one still eligible owner through qualified arbitration; disappeared edges, cancelled owners or epoch changes make the nomination inert. Either result leaves actual victim cleanup to rollback; no receipt or durable abort is invented. A later cycle needs a freshly captured exact wait graph, not resending the stale victim recommendation.

## Master clause reconciliation R117 M14-015

[Pinned master clause M14-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L713-L713) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-015). Reviewed-partial; design only, runtime NotRun.

Only a qualified lock-based mode supplies eligible owned wait edges. Observe bounded current waits scoped by incarnation, detect cycle and recheck affected edges against authoritative state before nomination. An obsolete observation cannot choose a victim or release locks; ordinary G1-V single-writer Busy is not a distributed wait graph.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Optional lock-based deadlock control only; ordinary G1-V Busy with one writer isn't a deadlock-policy proof. Verify current scoped waits and disappearance between nomination and arbitration. Missing owner-grounded wait evidence blocks this qualified release and leaves approved cancellation paths only; never terminate an unrelated or in-doubt transaction.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Only a separately qualified lock-owner path may supply open waits and current state to transaction arbitration. Priority and bounded counters from resource remain advisory to this decision; no direct cluster or transport scheduler can nominate a local victim. On stale cycle proof refuse arbitration without cleanup, leaving rollback authority scoped to actual victim.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet WAIT-CYCLE-VICTIM-FENCE, NotRun: only for separately qualified lock/conversion profile (not G1-V or first single-writer D1C), build reproducible wait cycle A→B→A, then release one scoped edge before owner arbitrates; matching current-edge control permits designated eligible proposal. Independent wait/abortability ledger must show stale case has no abort, unlocked grant or decision. Reviewer retains graph generation, wait identities and victim-proof recheck, including prepared/unknown roots as ineligible victims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R088 | Review section |
| Concurrency | L1: Rust contract: crates/samueldb-transaction/src/deadlock.rs | Review section |
| Scalability | L35: literal candidate | Review context |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | L77: literal candidate | Review context |
| Compatibility | L29: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2A81C69060586241E743-9E73E878F3 | 14 | requirement_group |
| REQ-2A81C69060586241E743-53D0C7ED15 | 19 | requirement_group |
| TEST-2A81C69060586241E743-2B1D6194EB | 24 | evidence_group |
| TEST-2A81C69060586241E743-C5E10E3BB0 | 67 | evidence_group |
| TEST-2A81C69060586241E743-431DB88930 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional LOCK-VICTIM1 local graph observation and deterministic victim proposal from current scoped waits/holders and eligible predecision state; serialized transaction authority records abort then cleanup.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [272-p025-deadlock-victim-decisions.md](../../../docs/implementation/272-p025-deadlock-victim-decisions.md) · [state.contract.md](state.contract.md) · [rollback.contract.md](rollback.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

### Normative behaviour and paired verification

**REQ-2A81C69060586241E743-R150-01.** MUST detect cycle using bounded generation-stamped exact wait identities and deterministic policy lowest priority, then newest admission ordinal, then lexicographically greatest canonical ID, only among abortable predecision roots. No eligible victim preserves waits/holds; prepared, decided, uncertain never selected.

**TEST-2A81C69060586241E743-R150-01 (NotRun; verifies REQ-2A81C69060586241E743-R150-01).** Under optional LOCK-VICTIM1 construct equal-priority T1 ordinal 9 and T2 ordinal 10 cycle; T2 eligible -> proposal; if T2 prepared and T1 eligible, select T1; both prepared -> NoSafeVictim/unresolved no cleanup. G1-V/D1C baseline never enables this path.

**REQ-2A81C69060586241E743-R150-02.** MUST revalidate exact current graph edges including nonce/generation and victim eligibility at serialized authority arbitration, then record definitive abort before eligible cleanup; stale graph proposal releases nothing. Refreshed same endpoints do not validate old nonce.

**TEST-2A81C69060586241E743-R150-02 (NotRun; verifies REQ-2A81C69060586241E743-R150-02).** Detect A→B→A; remove B edge and reintroduce identical endpoints under fresh nonce before arbitration. Old proposal inert; verify zero victim abort, untouched lock/hold counts. Fresh proof may nominate current eligible victim; only confirmed abort allows owner cleanup and scoped retryable Deadlock.

### Applicability and open decisions

LOCK-VICTIM1 separate optional profile; no distributed deadlock inference or priority ownership transfer. Resource scheduling advisory only.

**Open before D4:** Wait graph bounded traversal, exact owner generations, lock release and fault injection NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Optional LOCK-VICTIM1 candidate: traverse only a bounded, immutable owner-observed graph view using private checked visited/ancestor state. A graph-work grant stop is incomplete observation, never no-cycle. For a fully observed cycle, existing R150 priority/newest/canonical-ID rule applies to eligible predecision members only. Submit a proposal with exact edge identities/nonces and observed generations; owner arbitration alone may record abort and release.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [272-p025-deadlock-victim-decisions.md](../../../docs/implementation/272-p025-deadlock-victim-decisions.md) · [315-r047-transaction-recovery-contract.md](../../../docs/implementation/315-r047-transaction-recovery-contract.md).

**REQ-2A81C69060586241E743-R193-01.** Deadlock detector MUST distinguish an incomplete graph traversal from an observed acyclic graph and MUST NOT nominate a victim from incomplete evidence.

**TEST-2A81C69060586241E743-R193-01 (NotRun; verifies REQ-2A81C69060586241E743-R193-01).** Graph grant allows initial edges A→B and B→C but stops before inspecting C→A. Return incomplete and zero abort proposals. Fully admitted rerun sees cycle; same priority and newest ordinal eligible can be proposed, but replace one edge nonce before arbitration and require no abort.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** LOCK-VICTIM1 exact owner graph source, bounded traversal interface/failure vocabulary and approved module composition still held..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Admit complete immutable synthetic wait graph: sorted unique nonzero transaction IDs B16, priority integer (lower highest victim preference per R150), admission ordinal u64, eligibility explicit predecision or protected/uncertain, complete directed edge list (from,to,nonzero nonce B16,current graph generation), known vertices and unique edge identities. No self-wait in selected fixture (malformed); sort order by IDs/nonce validated, unknown owner evidence refuses. For each vertex v in canonical ID order run iterative DFS/BFS of outgoing edges, use paid V visited flags and V predecessor indices/queue, initialize from v with at least one edge, mark visited once, stop when edge leads back to v, retaining exact predecessor path and original edge nonce. Cyclic iff positive-length return path; no cycle from incomplete graph or work exhaustion. Collect eligible cyclic vertices (no protected/prepared/uncertain). Select deterministic lowest numeric priority, then newest (largest) admission ordinal, then lexicographically greatest canonical ID, per existing R150. If cyclic set nonempty but none eligible NoSafeVictim; fully complete no cycles NoCycle. Positive victim proposal includes one original valid witness cycle and exact complete graph/source generation; rewalk selected vertex deterministically with same complete original graph to obtain witness, no actual abort. Real owner must revalidate edge nonces and victim eligibility then record authoritative abort before cleanup; unavailable/stale stops. O(V*(V+E)) visits and fixed prepaid O(V) scratch+original/witness; charge before each observation; no recursion or partial NoCycle.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [272-p025-deadlock-victim-decisions.md](../../../docs/implementation/272-p025-deadlock-victim-decisions.md).

**REQ-2A81C69060586241E743-R196-01.** TX-PLAN-V1 MUST positively find exact cyclic eligible victim by existing deterministic priority on complete original graph, preserving witness identity and no actual abort.

**TEST-2A81C69060586241E743-R196-01 (NotRun; verifies REQ-2A81C69060586241E743-R196-01).** TP-02: A↔B same priority ordinal9/10→B; separate C→D acyclic ignored. If B protected choose A; both protected NoSafeVictim. Deny before observing B→A, no NoCycle. Replace nonce before owner arbitration means old proposal stale. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-transaction/src/deadlock.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): TX-PLAN-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-2A81C69060586241E743-R197-01.** Preserve exact approved role crates/samueldb-transaction/src/deadlock.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-2A81C69060586241E743-R197-01 (NotRun; verifies REQ-2A81C69060586241E743-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-transaction/src/deadlock.contract.md membership and scope TX-PLAN-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev222 — selected TX-PLAN-V1 implementation

**REQ-2A81C69060586241E743-R222-01.** The synthetic immutable graph carries complete source/generation, ascending exact vertex IDs and ordered edge tuples referencing only valid canonical vertex indices. Prepaid visited/predecessor and queue workspaces detect positive return paths by iterative breadth-first search. Deterministic eligible victim uses lowest numeric priority, highest admission ordinal and greatest ID. Original cycle edges with exact endpoint IDs, nonces and generation retained in reverse witness order. Any input or work refusal is an error, never NoCycle. Victim exact ID/source/generation and witness are immutable after creation, available via read-only accessors. Checked borrowed cancellation refuses before observations and final output. No live abort.

**TEST-2A81C69060586241E743-R222-01 (verifies REQ-2A81C69060586241E743-R222-01).** TP-02: cycle, protected/uncertain eligibility, acyclic complete graph, malformed/duplicate edges, incomplete and work refusal; resource settlement and exact witness roles. External owner/revalidation not in selected scope. Actual local execution evidence is tracked separately; whole-program and production acceptance remain NotRun.
