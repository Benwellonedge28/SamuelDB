---
document_id: "SDB-DOC-6D126CC36EDB4D3CB599"
title: "Rust contract: crates/samueldb-distributed/src/transaction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/transaction.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/transaction.contract.md"
implementation_path: "crates/samueldb-distributed/src/transaction.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6D126CC36EDB4D3CB599-813FFB0E44","REQ-6D126CC36EDB4D3CB599-6D2BA34116","REQ-6D126CC36EDB4D3CB599-R154-01","REQ-6D126CC36EDB4D3CB599-R154-02","REQ-6D126CC36EDB4D3CB599-R193-01","REQ-6D126CC36EDB4D3CB599-R195-01","REQ-6D126CC36EDB4D3CB599-R196-01"]
test_ids: ["TEST-6D126CC36EDB4D3CB599-A2E94225D0","TEST-6D126CC36EDB4D3CB599-4F0E64211D","TEST-6D126CC36EDB4D3CB599-765BC025D7","TEST-6D126CC36EDB4D3CB599-R154-01","TEST-6D126CC36EDB4D3CB599-R154-02","TEST-6D126CC36EDB4D3CB599-R193-01","TEST-6D126CC36EDB4D3CB599-R195-01","TEST-6D126CC36EDB4D3CB599-R196-01"]
referenced_requirement_ids: ["F31","F32","F33"]
prior_document_sha256: "fb033214eca8e98c75f8a856af9cc269c6c67a364c6dc79b7d03d26be3ca1787"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "471cf99ea4fef26d8109f5fec978251bfe881bc8d454f837e81980ada84963e1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6D126CC36EDB4D3CB599-813FFB0E44","REQ-6D126CC36EDB4D3CB599-6D2BA34116"],"dependency":["TEST-6D126CC36EDB4D3CB599-765BC025D7"],"verification":["TEST-6D126CC36EDB4D3CB599-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-6D126CC36EDB4D3CB599-R154-01","test":"TEST-6D126CC36EDB4D3CB599-R154-01","status":"NotRun"},{"requirement":"REQ-6D126CC36EDB4D3CB599-R154-02","test":"TEST-6D126CC36EDB4D3CB599-R154-02","status":"NotRun"},{"requirement":"REQ-6D126CC36EDB4D3CB599-R193-01","test":"TEST-6D126CC36EDB4D3CB599-R193-01","status":"NotRun"},{"requirement":"REQ-6D126CC36EDB4D3CB599-R195-01","test":"TEST-6D126CC36EDB4D3CB599-R195-01","status":"NotRun"},{"requirement":"REQ-6D126CC36EDB4D3CB599-R196-01","test":"TEST-6D126CC36EDB4D3CB599-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact coordinator/participant state machine durable codecs and receipt representation remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["DT1-LEDGER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/transaction.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/transaction.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized operation set, partition map and qualified consistency request → ordered participant plan and scoped receipt result.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve declared spans, reserve canonical lock order, stage each prepare durably and apply only the verified common coordinator decision.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
UnsupportedConsistency, IndeterminateSpan or OutcomeUnknown never yields partial commit success.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Retry after one shard prepared and the reply was lost, then verify the participant remains prepared until the authoritative outcome resolves.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Distributed decision and application evidence (R078)

Apply receipts may update materialization status without changing terminal decision. Verify participant identities and coverage against frozen writer set; duplicate evidence from A cannot replace B. Expose decision known and everyone applied independently.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input DT1 participant prepare request, current scope/fence and exact local effect/validation witnesses; output one durable prepare reference or typed pre-effect refusal. Reserve and attach private intents under original operation, bind canonical digest and prove durable prepare before acknowledging. A conflicting retry cannot replace the prepared scope. Release scratch on prepare failure but hold any uncertain escrow until qualified decision resolution; deadline expiry never releases an established prepare.

## Paired interface R089 · T09

[Integration rule T09](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t09) · [Counterpart](../../../crates/samueldb-distributed/src/recovery.contract.md).

T09 producer for samueldb-distributed/src/recovery: freeze exact participant roster and original intent before eligible prepared effects, and expose authoritative terminal proof distinct from complete participant application. One valid decision proof can accompany zero, partial or all applications; it cannot itself certify visibility at all participating shards. Fixture both participants prepared, commit authoritative, one applied.

## Implementation acceptance R096-ROOT-18

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C18. Freeze participant roster A/B and prepare digest each. Receive two independent attestations for A, none B. Exact decision request refuses or remains pending as selected authority defines; do not interpret transport progress as commit or synthesize abort. Positive proofs for A and B allow original decision separately from applied closure; missing B application still blocks complete strong read.

## End-to-end schedule R102-T04-2

[Implementation schedule T04](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t04) · [Step 1](../../../crates/samueldb-resource/src/lib.contract.md#end-to-end-schedule-r102-t04-1) · [Step 3](../../../crates/samueldb-transaction/src/lib.contract.md#end-to-end-schedule-r102-t04-3). Documentary acceptance only; not executed.

T04 · Step 2 of 3. With both reservations in the positive control resolve canonical spans and enroll both under the same decision authority. In the interruption variant acquire two verified prepares, then lose the coordinator decision lookup before public completion. Missing proof cannot permit local one-participant commit or presumed abort; retain the intentional protections.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

In R102-T04 identify one enrolled transaction, two exact participants, their separate physical prepare witnesses and original coordinator result if it becomes available. Interrupt the decision lookup. Show OutcomeUnknown behavior and continuing prepared-state protections independently at both participants; one local prepare, timeout or lost reply never passes as terminal evidence.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Enroll exact participants and retain their individual physical prepare witnesses, then require the coordinator authority's original terminal decision before releasing prepared protections or delivering a settled participant result. Missing decision produces OutcomeUnknown while preserving each participant's protection. A timeout, one local Prepare or transport acknowledgement cannot substitute for terminal authority.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

When both exact participants and original authority qualify, admit only the declared enrolled set. If spans can't be resolved before effects, refuse and unwind privately admitted work; after prepare with missing common result, preserve enrolled proof and return the documented unresolved disposition. No one-participant success or silent consistency downgrade; retry is original scoped resolution until authority gives a definitive result.

## Master clause reconciliation R118 M19-053

[Pinned master clause M19-053](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1045-L1045) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-053). Reviewed-partial; design only, runtime NotRun.

When unavailable qualified coordination prevents a common decision, restrict progress and return typed scoped unresolved evidence after eligible Prepare rather than claiming a cross-region write succeeded while partitioned. Separately qualified weaker behaviors must be explicit. A successful operation in one participant cannot downgrade the guarantees of the original distributed request.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

DT1 remains separately qualified after underlying local correctness and actual admitted participant authority, with exact canonical enrollment and verified common terminal protocol. An interrupted decision or incomplete participant evidence cannot pass distributed release. Keep held prepares and return unresolved as required; no auto-retry under stronger or weaker topology.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use allowed transaction, cluster, replica, security and foundational interfaces for enrollment, decisions and proof. Do not add direct WAL, storage-native, recovery or query dependencies to force a global outcome from one participant's lower-level history. Missing exact authoritative span or decision keeps staged protections and denies terminal success.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DT03: Force the original commit response to be lost after durable DT1 decision but before B applies. Resolve by the original scoped identity and request digest, proving the same decision only; then query applied status separately. An altered digest cannot create a second decision. Retain both owner receipts and the independent expected effect timeline.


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
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L27: Distributed decision and application evidence (R078) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6D126CC36EDB4D3CB599-813FFB0E44 | 12 | requirement_group |
| REQ-6D126CC36EDB4D3CB599-6D2BA34116 | 17 | requirement_group |
| TEST-6D126CC36EDB4D3CB599-A2E94225D0 | 22 | evidence_group |
| TEST-6D126CC36EDB4D3CB599-4F0E64211D | 55 | evidence_group |
| TEST-6D126CC36EDB4D3CB599-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input DT1 participant prepare request, current scope/fence and exact local effect/validation witnesses; output one durable prepare reference or typed pre-effect refusal. Reserve and attach private intents under original operation, bind canonical digest and prove durable prepare before acknowledging. A conflicting retry cannot replace the prepared scope. Release scratch on prepare failure but hold any uncertain escrow until qualified decision resolution; deadline expiry never releases an establis […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Resolve declared spans, reserve canonical lock order, stage each prepare durably and apply only the verified common coordinator decision.; existing IDs REQ-6D126CC36EDB4D3CB599-813FFB0E44, REQ-6D126CC36EDB4D3CB599-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Use allowed transaction, cluster, replica, security and foundational interfaces for enrollment, decisions and proof. Do not add direct WAL, storage-native, recovery or query dependencies to force a global outcome from one participant's lower-level history. Missing exact authoritative span or decision keeps staged protections and denies terminal success.; existing IDs TEST-6D126CC36EDB4D3CB599-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: When both exact participants and original authority qualify, admit only the declared enrolled set. If spans can't be resolved before effects, refuse and unwind privately admitted work; after prepare with missing common result, preserve enrolled proof and return the documented unresolved disposition. No one-participant success or silent consistency downgrade; retry is original scoped resolution until authority gives a definitive result. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: R133-DT03: Force the original commit response to be lost after durable DT1 decision but before B applies. Resolve by the original scoped identity and request digest, proving the same decision only; then query applied status separately. An altered digest cannot create a second decision. Retain both owner receipts and the independent expected effect timeline.; existing IDs TEST-6D126CC36EDB4D3CB599-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6D126CC36EDB4D3CB599-813FFB0E44, REQ-6D126CC36EDB4D3CB599-6D2BA34116 and existing verification identifiers TEST-6D126CC36EDB4D3CB599-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized operation set, partition map and qualified consistency to participant plan/receipt.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [coordinator.contract.md](coordinator.contract.md) · [recovery.contract.md](recovery.contract.md).

### Normative behaviour and paired acceptance

**REQ-6D126CC36EDB4D3CB599-R154-01.** Participant enrollment MUST bind exact operation set and qualified routing epoch before prepare.

**TEST-6D126CC36EDB4D3CB599-R154-01 (NotRun; verifies REQ-6D126CC36EDB4D3CB599-R154-01).** NotRun — Prepare at epoch 20 for A,B; operation plan revises participant to C; old receipts cannot complete new plan.

**REQ-6D126CC36EDB4D3CB599-R154-02.** In-doubt transaction MUST keep prepared protections until authoritative resolution.

**TEST-6D126CC36EDB4D3CB599-R154-02 (NotRun; verifies REQ-6D126CC36EDB4D3CB599-R154-02).** NotRun — A prepared, B response unknown; retry with same T and no decision proof cannot release A or create fresh T.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Admission binds immutable coordinator and all range enrollments before preparing. Represent prepare, decision, participant application and caller receipt separately. Commit decision cannot be changed by partial application; resolve retries under original operation/digest and never substitute per-shard successes for global proof.

Readiness: targeted design refinement only. Exact coordinator/participant state machine durable codecs and receipt representation remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md).

**REQ-6D126CC36EDB4D3CB599-R193-01.** Distributed transaction MUST preserve one global decision through interrupted partial participant application.

**TEST-6D126CC36EDB4D3CB599-R193-01 (NotRun; verifies REQ-6D126CC36EDB4D3CB599-R193-01).** Commit known for P,Q; P applies and Q loses response. Report global committed disposition only under permitted owner proof and track unresolved Q apply, never submit second mutation or claim whole application complete.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact coordinator/participant state machine durable codecs and receipt representation remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Keep global terminal decision, local prepare and separate verified application coverage distinct; no actual apply. Commit without matching local prepare integrity fault; Abort tombstones delayed prepare.

Scoped only to DT1-LEDGER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [192-distributed-durable-decision-fencing.md](../../../docs/implementation/192-distributed-durable-decision-fencing.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-6D126CC36EDB4D3CB599-R195-01.** DT1 transition reference MUST preserve immutable terminal outcome independent of partial apply and duplicate evidence.

**TEST-6D126CC36EDB4D3CB599-R195-01 (NotRun; verifies REQ-6D126CC36EDB4D3CB599-R195-01).** DTM-02/03 terminal Commit with only P applied reports partial; exact duplicate no effect.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/transaction.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DT1-LEDGER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6D126CC36EDB4D3CB599-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/transaction.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6D126CC36EDB4D3CB599-R196-01 (NotRun; verifies REQ-6D126CC36EDB4D3CB599-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/transaction.contract.md membership and scope DT1-LEDGER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-6D126CC36EDB4D3CB599-R235-01.** Exact original participant local Prepared and terminal event comparison; Abort tombstone blocks delayed matching prepare, commit requires matching durable prepare. Separate complete application coverage, no actual effects. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-6D126CC36EDB4D3CB599-R235-01 (NotRun in design; verifies REQ-6D126CC36EDB4D3CB599-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
