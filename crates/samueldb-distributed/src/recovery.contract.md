---
document_id: "SDB-DOC-1E5E448A28B8672E1C41"
title: "Rust contract: crates/samueldb-distributed/src/recovery.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/recovery.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/recovery.contract.md"
implementation_path: "crates/samueldb-distributed/src/recovery.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1E5E448A28B8672E1C41-C6867AC191","REQ-1E5E448A28B8672E1C41-7DB322AFFE","REQ-1E5E448A28B8672E1C41-R152-01","REQ-1E5E448A28B8672E1C41-R152-02","REQ-1E5E448A28B8672E1C41-R165-01","REQ-1E5E448A28B8672E1C41-R193-01","REQ-1E5E448A28B8672E1C41-R195-01","REQ-1E5E448A28B8672E1C41-R196-01"]
test_ids: ["TEST-1E5E448A28B8672E1C41-1190F25CA0","TEST-1E5E448A28B8672E1C41-A7E75369AE","TEST-1E5E448A28B8672E1C41-73CFC5ACB1","TEST-1E5E448A28B8672E1C41-R152-01","TEST-1E5E448A28B8672E1C41-R152-02","TEST-1E5E448A28B8672E1C41-R165-01","TEST-1E5E448A28B8672E1C41-R193-01","TEST-1E5E448A28B8672E1C41-R195-01","TEST-1E5E448A28B8672E1C41-R196-01"]
referenced_requirement_ids: ["F31","F32","F33","P023"]
prior_document_sha256: "edd8663aa2bda98c3bb3dd59fccc3e70bd51d948da5929b55deee622eeb6de23"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6914ca379fa4ad896be9b376f5bf2cc3167a2d5b473e7e5960593faee6041ef0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1E5E448A28B8672E1C41-C6867AC191","REQ-1E5E448A28B8672E1C41-7DB322AFFE"],"dependency":["TEST-1E5E448A28B8672E1C41-73CFC5ACB1"],"verification":["TEST-1E5E448A28B8672E1C41-73CFC5ACB1"]}}
paired_requirement_tests: [{"requirement":"REQ-1E5E448A28B8672E1C41-R152-01","test":"TEST-1E5E448A28B8672E1C41-R152-01","status":"NotRun"},{"requirement":"REQ-1E5E448A28B8672E1C41-R152-02","test":"TEST-1E5E448A28B8672E1C41-R152-02","status":"NotRun"},{"requirement":"REQ-1E5E448A28B8672E1C41-R165-01","test":"TEST-1E5E448A28B8672E1C41-R165-01","status":"NotRun"},{"requirement":"REQ-1E5E448A28B8672E1C41-R193-01","test":"TEST-1E5E448A28B8672E1C41-R193-01","status":"NotRun"},{"requirement":"REQ-1E5E448A28B8672E1C41-R195-01","test":"TEST-1E5E448A28B8672E1C41-R195-01","status":"NotRun"},{"requirement":"REQ-1E5E448A28B8672E1C41-R196-01","test":"TEST-1E5E448A28B8672E1C41-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Persistent coordinator codec/fence and successor authority proof remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["DT1-LEDGER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/recovery.rs

**Revision 042 P023:** [Candidate refinement](../../../docs/implementation/216-p023-prepared-membership-takeover.md). Existing authority remains controlling.

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/recovery.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Prepared participant ledger, durable coordinator evidence and writer fences → resumable resolution or quarantined state.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Replay one verified decision against each prepared record and refuse to release the old authority merely because its response is unavailable.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
DecisionUnavailable or EvidenceMismatch retains prepared intent and does not manufacture an abort.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Restart after prepare, isolate coordinator quorum, and verify participants stay prepared; once matching decision returns, resolve exactly once.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Current governance at restore publication (R067)

Before assigning a governance-qualified derived restore, require the same sealed target and committed current-generation activation proof. Unknown, stale or unavailable decision never assigns a writer; restarting under a new namespace does not clear source holds. Existing profiles do not gain promotion rights.

## Per-source shard copy convergence (R077)

Restart privately from last verified per-source cursor after matching source/destination incarnations and plan identity. A missing no-effect proof or gap stalls. Do not relabel a partial stage under new topology or complete a merge from a larger unrelated source index.

## Distributed decision and application evidence (R078)

Before opening affected writes reconcile durable prepared inventory and replay-built intent table. Authenticated terminal coordinator receipt alone cannot recreate missing intent or attest application; quarantine inconsistent affected scope.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input original scoped decision locator, participant roster and qualified terminal evidence; output unresolved, decision recorded, or separately attested applied completion. Re-establish decision identity first, then enumerate applied proof for every promised writing participant and resume only missing verified work. Drop temporary probes on partition while preserving required intents and receipts. If A applied commit and B is missing, report recorded decision if proved, not all-effects complete or abort.

## Paired interface R089 · T09

[Integration rule T09](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t09) · [Counterpart](../../../crates/samueldb-distributed/src/transaction.contract.md).

T09 consumer of samueldb-distributed/src/transaction: resolve exact decided operation outside local transport, verify applicable participant-specific apply witnesses under admitted authority, and collect gap-free complete result evidence before declaring a strong cut. If one participant is missing, recover only its original eligible effect and report no ordinary complete state. No timeout or stale replacement can manufacture abort.

## Implementation acceptance R096-ROOT-19

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C19. For one operation verify original durable commit whose A apply receipt is present and B absent. Replay only original authorized B work under matching identity, retaining no duplicate A effects. Losing B reply after its durable apply keeps external completion unknown until exact proof read back; mismatch in original digest cannot count toward completed cut. Record decision and receipt/application evidence independently.

## End-to-end schedule R098-T04-3

[Implementation schedule T04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t04) · [Step 1](../../../crates/samueldb-distributed/src/routing.contract.md#end-to-end-schedule-r098-t04-1) · [Step 2](../../../crates/samueldb-distributed/src/coordinator.contract.md#end-to-end-schedule-r098-t04-2). Documentary acceptance only; not executed.

T04 · Step 3 of 3, distinguish applied from decided. Verify exact C decision and role-specific application from A and B. Delay B after legitimate decision: no complete strong view before required application proof. When eligible recovery finishes original effect once for B and verifies both participants, complete authorized cut may be released; no new proposal created from alternate D or a matching integer cursor.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T04 record complete verified decision evidence from C plus per-participant apply position after restoring access. Make one variant prove the decision but interrupt application to one participant; scoped disposition and applied coverage must remain separately observable. Unknown decision never becomes an old-log replay guess, and partial application never yields false aggregate success.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Once stable coordinator outcome lookup and participant-local persisted state are both available, resolve exact original operation and verify proof before any apply/release call. Return authoritative terminal evidence separately from each actual apply frontier. No coordinator proof yields unresolved status and retained prepare protection, not a synthesized abort or a new election from participant data.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Exact original common decision proof can authorize the appropriate participant recovery action and independent observation of application. If the decision is known but a participant has not applied, preserve their distinct facts rather than reporting complete application. If outcome evidence is missing, retain prepares and repeat scoped lookup to original authority, never presume abort or elect a substitute.

## Master clause reconciliation R118 M19-014

[Pinned master clause M19-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L983-L983) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-014). Reviewed-partial; design only, runtime NotRun.

Resume only against the original qualified coordinator outcome and participant evidence. A confirmed decision with missing application must not be reported as fully applied, and lost coordinator authority cannot be substituted by friendlier transport or observed local prepares. Retain exact in-doubt protections and release only scope-owned private buffers while seeking original resolution.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Distributed recovery is later than local D1C. Prove independently the original coordinator terminal record, per-participant apply status and retained protection at ambiguous restart. If one proof is missing, leave original operation unresolved and keep write eligibility fenced where required; never use successful local restart as distributed viability.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use qualified transaction disposition and replica/cluster evidence through existing allowed edges. Avoid a direct dependency on WAL or recovery internals to infer a common outcome from participant logs. Distributed orchestration can report confirmed decision and applied coverage separately; missing original proof retains exact prepare protections rather than declaring abort.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DT04: Restart a participant holding durable prepared intents without an authoritative terminal proof; then deliver matching authenticated abort from the qualified coordinator. The independent intent ledger shows no early release at timeout and exactly one cleanup on valid abort. Retain lookup history, prepared pin and fence evidence, and before/after effects.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-distributed/src/recovery.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L39: Distributed decision and application evidence (R078) | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L35: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1E5E448A28B8672E1C41-C6867AC191 | 16 | requirement_group |
| REQ-1E5E448A28B8672E1C41-7DB322AFFE | 21 | requirement_group |
| TEST-1E5E448A28B8672E1C41-1190F25CA0 | 26 | evidence_group |
| TEST-1E5E448A28B8672E1C41-A7E75369AE | 67 | evidence_group |
| TEST-1E5E448A28B8672E1C41-73CFC5ACB1 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R086; L48: Input original scoped decision locator, participant roster and qualified terminal evidence; output unresolved, decision recorded, or separately attested applied completion. Re-establish decision identity first, then enumerate applied proof for every promised writing participant and resume only missing verified work. Drop temporary probes on partition while preserving required intents and receipts. If A applied commit and B is missing, report recorded decision if proved, not all-effects complete  […] | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Replay one verified decision against each prepared record and refuse to release the old authority merely because its response is unavailable.; existing IDs REQ-1E5E448A28B8672E1C41-C6867AC191, REQ-1E5E448A28B8672E1C41-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: Use qualified transaction disposition and replica/cluster evidence through existing allowed edges. Avoid a direct dependency on WAL or recovery internals to infer a common outcome from participant logs. Distributed orchestration can report confirmed decision and applied coverage separately; missing original proof retains exact prepare protections rather than declaring abort.; existing IDs TEST-1E5E448A28B8672E1C41-73CFC5ACB1 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R114; L84: Exact original common decision proof can authorize the appropriate participant recovery action and independent observation of application. If the decision is known but a participant has not applied, preserve their distinct facts rather than reporting complete application. If outcome evidence is missing, retain prepares and repeat scoped lookup to original authority, never presume abort or elect a substitute. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R133; L108: R133-DT04: Restart a participant holding durable prepared intents without an authoritative terminal proof; then deliver matching authenticated abort from the qualified coordinator. The independent intent ledger shows no early release at timeout and exactly one cleanup on valid abort. Retain lookup history, prepared pin and fence evidence, and before/after effects.; existing IDs TEST-1E5E448A28B8672E1C41-73CFC5ACB1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1E5E448A28B8672E1C41-C6867AC191, REQ-1E5E448A28B8672E1C41-7DB322AFFE and existing verification identifiers TEST-1E5E448A28B8672E1C41-73CFC5ACB1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Consume original prepared transaction identity/digests, verified historical coordinator decision and certified ownership-transition evidence; produce idempotent resolution or quarantined unresolved work without manufacturing terminal state.

Related controlling paths: [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [transaction.contract.md](transaction.contract.md).


**REQ-1E5E448A28B8672E1C41-R152-01.** Recovery MUST preserve original transaction and prepare identities across membership takeover, validating terminal decision against historical enrolled participant identity rather than minting a replacement prepare receipt.

**TEST-1E5E448A28B8672E1C41-R152-01 (NotRun; verifies REQ-1E5E448A28B8672E1C41-R152-01).** NotRun — transaction T prepared under configuration C1 with prepare position 17 moves to C2 with verified transition frontier 25; replay the C1 coordinator commit twice and assert only the original T/17 is resolved once.

**REQ-1E5E448A28B8672E1C41-R152-02.** If independently required coordinator or transition evidence is missing, recovery MUST retain unresolved protection and prohibit conflicting admission; elapsed lease alone cannot justify abort or release.

**TEST-1E5E448A28B8672E1C41-R152-02 (NotRun; verifies REQ-1E5E448A28B8672E1C41-R152-02).** NotRun — prepared intent locks key K under C1, C2 takes over but loses the certified coordinator history; advance the local clock beyond the prior lease and request a conflicting write to K; assert quarantine/protection remains.

**Applicability:** P023 candidate membership takeover within qualified distributed transaction scope only; does not authorize cross-group transfer.

**Open before D4:** Exact certifying mechanism, fence persistence, and deployment qualification must be established in controlling contracts and tested before runtime exposure.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [coordinator.contract.md](coordinator.contract.md) · [transaction.contract.md](transaction.contract.md).

**REQ-1E5E448A28B8672E1C41-R165-01.** MUST distinguish an original coordinator decision from participant acknowledgments and preserve undecidable state when coordinator evidence is unavailable. Do not reconstruct commit from matching replies or assume abort when replies are missing.

**TEST-1E5E448A28B8672E1C41-R165-01 (NotRun; verifies REQ-1E5E448A28B8672E1C41-R165-01).** NotRun: Participant A reports applied and B is unreachable; authoritative decision is unavailable. Retain unknown/fenced logical transaction and do not generate any new effect or claim completion.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

On restart recover exact coordinator identity/participant set and original operation digest before selecting replay steps. If durable coordinator decision absent/unreachable, preserve prepared state, reservations/retention and unresolved classification. Do not manufacture abort by participant timeout or stale home endpoint.

Readiness: targeted design refinement only. Persistent coordinator codec/fence and successor authority proof remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md).

**REQ-1E5E448A28B8672E1C41-R193-01.** Recovery MUST distinguish unreachable original authority from affirmative durable global abort.

**TEST-1E5E448A28B8672E1C41-R193-01 (NotRun; verifies REQ-1E5E448A28B8672E1C41-R193-01).** Prepare P and Q, crash coordinator; P's intent persists, Q endpoint unavailable after restart. No presumed abort or unlock until exact qualified decision is recovered; do not Begin new operation.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Persistent coordinator codec/fence and successor authority proof remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Classify recovery state only from exact original home/operation/prepare and separately supplied terminal marker: unavailable leaves prepared unresolved, matching known decision routed to local transition, changed digest quarantines fixture.

Scoped only to DT1-LEDGER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [192-distributed-durable-decision-fencing.md](../../../docs/implementation/192-distributed-durable-decision-fencing.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-1E5E448A28B8672E1C41-R195-01.** Recovery model MUST never infer abort from absent/unreachable coordinator or expired lease.

**TEST-1E5E448A28B8672E1C41-R195-01 (NotRun; verifies REQ-1E5E448A28B8672E1C41-R195-01).** DTM-06 original prepared with unavailable C remains unresolved despite redirect, no new Begin.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/recovery.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DT1-LEDGER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1E5E448A28B8672E1C41-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/recovery.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1E5E448A28B8672E1C41-R196-01 (NotRun; verifies REQ-1E5E448A28B8672E1C41-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/recovery.contract.md membership and scope DT1-LEDGER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-1E5E448A28B8672E1C41-R235-01.** Unavailable/mismatched original home stays unresolved; wrong digest against original TxID is integrity fault, exact original terminal fixture comparison only. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-1E5E448A28B8672E1C41-R235-01 (NotRun in design; verifies REQ-1E5E448A28B8672E1C41-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
