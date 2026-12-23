---
document_id: "SDB-DOC-6A18CB77574FBD397254"
title: "Rust contract: crates/samueldb-query/src/execution/pipeline.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 14
package_revision: 217
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/pipeline.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/pipeline.contract.md"
implementation_path: "crates/samueldb-query/src/execution/pipeline.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6A18CB77574FBD397254-813FFB0E44","REQ-6A18CB77574FBD397254-6D2BA34116","REQ-6A18CB77574FBD397254-R153-01","REQ-6A18CB77574FBD397254-R153-02","REQ-6A18CB77574FBD397254-R164-01","REQ-6A18CB77574FBD397254-R165-01","REQ-6A18CB77574FBD397254-R167-01","REQ-6A18CB77574FBD397254-R170-01","REQ-6A18CB77574FBD397254-R171-01","REQ-6A18CB77574FBD397254-R172-01","REQ-6A18CB77574FBD397254-R189-01","REQ-6A18CB77574FBD397254-R192-01","REQ-6A18CB77574FBD397254-R194-01","REQ-6A18CB77574FBD397254-R216-01","REQ-6A18CB77574FBD397254-R217-01"]
test_ids: ["TEST-6A18CB77574FBD397254-A2E94225D0","TEST-6A18CB77574FBD397254-275DA258E8","TEST-6A18CB77574FBD397254-D309996E76","TEST-6A18CB77574FBD397254-R153-01","TEST-6A18CB77574FBD397254-R153-02","TEST-6A18CB77574FBD397254-R164-01","TEST-6A18CB77574FBD397254-R165-01","TEST-6A18CB77574FBD397254-R167-01","TEST-6A18CB77574FBD397254-R170-01","TEST-6A18CB77574FBD397254-R171-01","TEST-6A18CB77574FBD397254-R172-01","TEST-6A18CB77574FBD397254-R189-01","TEST-6A18CB77574FBD397254-R192-01","TEST-6A18CB77574FBD397254-R194-01","TEST-6A18CB77574FBD397254-R216-01","TEST-6A18CB77574FBD397254-R217-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "eeb8dd2038df79eb6bbe64bc9cfa5880d09ec279bfdbd7d877f8fcd942895f6b"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2801c2d443bf1e83d8c138766ac48a5a8dee24fa0db6578b97e324bbd0ff061b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6A18CB77574FBD397254-813FFB0E44","REQ-6A18CB77574FBD397254-6D2BA34116"],"dependency":["TEST-6A18CB77574FBD397254-D309996E76"],"verification":["TEST-6A18CB77574FBD397254-D309996E76"]}}
paired_requirement_tests: [{"requirement":"REQ-6A18CB77574FBD397254-R153-01","test":"TEST-6A18CB77574FBD397254-R153-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R153-02","test":"TEST-6A18CB77574FBD397254-R153-02","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R164-01","test":"TEST-6A18CB77574FBD397254-R164-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R165-01","test":"TEST-6A18CB77574FBD397254-R165-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R167-01","test":"TEST-6A18CB77574FBD397254-R167-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R170-01","test":"TEST-6A18CB77574FBD397254-R170-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R171-01","test":"TEST-6A18CB77574FBD397254-R171-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R172-01","test":"TEST-6A18CB77574FBD397254-R172-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R189-01","test":"TEST-6A18CB77574FBD397254-R189-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R192-01","test":"TEST-6A18CB77574FBD397254-R192-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R194-01","test":"TEST-6A18CB77574FBD397254-R194-01","status":"NotRun"},{"requirement":"REQ-6A18CB77574FBD397254-R216-01","test":"TEST-6A18CB77574FBD397254-R216-01","status":"Pass"},{"requirement":"REQ-6A18CB77574FBD397254-R217-01","test":"TEST-6A18CB77574FBD397254-R217-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
r217_evidence: {"scope":"Q0 original owner cooperative evaluator checkpoints and private candidate cleanup","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/execution/pipeline.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/pipeline.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped bounded input stream and attempt plan → private typed stage batch, matched coverage witness, or typed failure.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate stage, consume budget, preserve stable per-item identities and end-of-stream completeness

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Typed terminal failure; no partial successful outcome

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Cancel after first staged batch and test cleanup and retry identity
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## JPAR1 exact parallel equijoin (R065)

Produce role-qualified EOF/coverage witnesses and scan ordinals bound to one cut. Check source occurrences appear exactly once as eligible partition members or admitted NULL dispositions; distinguish a verified empty partition from a missing one. A skewed-partition tile closes only after every expected right page was authenticated and visited for its owning left page. Do not treat a manifest count or channel closure as visitation evidence.

## Cache generation and waiter ownership (R078)

A cache waiter gets a scoped outcome notification, not ownership of the producer's pin or artifact. On wake revalidate retained generation, manifest completeness and current release scope. Partial response or failed producer closes waiter path without exposing a duplicate fact or advancing cursor.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdmittedAttempt with expected partition/side roles and per-part ordered evidence; output private completion or typed incomplete result. Track expected role members independently of channel liveness, advance only on matching ordinal and scoped proof, and seal after every required member (including verified empty). Duplicate identical delivery does not advance twice; cancellation drains children and retains charges until leases return. Fixture: empty authenticated B closes A+B, but two identical A messages and silence from B do not.

## Paired interface R089 · Q08

[Integration rule Q08](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q08) · [Counterpart](../../../../crates/samueldb-query/src/execution/join.contract.md).

Q08 · Producer for join. Provide role-qualified EOF evidence and typed occurrence streams with expected partition/page ordinals under one attempt/cut. Satisfy each expected role exactly once, never translate channel closure into cover. Fixture: side A duplicated cannot compensate for side B missing; explicitly sealed empty B can close routing.

## Implementation acceptance R095-QUERY-13

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B13 closure roles under skew. Qualified JPAR1 sends completed L plus two right-page proof ordinals 0 and 1, with 1 verifiably empty. Confirm eligible pipeline closure. Replay duplicate 0 and omit 1 as control, refuse success even if channels disconnect cleanly; cancel/drain remaining leases before refund. Keep role/attempt/ordinal proof identity private and independently verifiable.

## End-to-end schedule R098-Q04-1

[Implementation schedule Q04](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q04) · [Step 2](../../../../crates/samueldb-query/src/execution/join.contract.md#end-to-end-schedule-r098-q04-2) · [Step 3](../../../../crates/samueldb-query/src/execution/operator.contract.md#end-to-end-schedule-r098-q04-3). Documentary acceptance only; not executed.

Q04/1 JPAR role coverage. Optional JPAR1 left same-key occurrences L1,L2; right page 0 contains R1, terminal page 1 is verified empty. Attach exact scope/cut, side/ordinal, coverage and occurrence identity to each witness. Control drop page 1 and replay page 0; not a completion even if producer closes channel. Cleanup retains pending exact lease until drained.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Record JPAR1 role/side/ordinal cover, certified empty terminal, completed task ordinals and actual returned leases. Compare against an independently enumerated manifest requiring right pages 0 and 1—even when 1 is empty—and inject duplication of 0 with missing 1. Closure signoff fails if channel exhaustion, buffer length or same-scope duplicate can replace the absent role, or if any held scope is refunded before drain.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Attach query-owned private stage to admitted plan, typed source roles, owner generations and independent cursor/proof contracts. As each source contributes, match expected role/ordinal at original cut and account actual resource ownership before producing stage completion. The result gate is downstream; channel close is not EOF. On missing mandatory part stop/drain, retaining charge until true release rather than moving to another source or publishing partial completion.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Each expected role can close once using matching authenticated scoped terminal, including verified empty role. Duplicated A or channel EOF cannot fill missing B; query refuses ordinary completion and drains exact owned workers. Retry only fresh admitted attempt with same qualified scope/coverage and actual returned resources, never reuse partial role parameters across attempt or instantly refund blocked I/O.

## Master clause reconciliation R119 M39-159

[Pinned master clause M39-159](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2666-L2666) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-159). Reviewed-partial; design only, runtime NotRun.

Bind budget reservations to query attempt generation, source roles and actual owned buffers, rather than estimated rows or channel lifetime. Release once using owner proof, including cancel-while-blocked paths. Private result stage cannot refund retained readers or advertise completed output until coverage and publication gates independently qualify it.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional native-parallel/JPAR-style stages; G1-V requires compatible safe ownership but does not imply a parallel worker stage graph. Require per-role/per-generation completeness and proven worker/accounting drain, including duplicate role and missing expected empty-page controls. While disabled no worker fork under typed call; incomplete scope cannot be normalized to EOF.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use owned execution stage contracts plus existing scoped resource/model/transaction/security evidence, not ambient channel/backend authority. Worker delivery moves private role data and typed coverage only; executor/gate decides final publication. Parent owns scheduling/drain, actual lease owner confirms refund. Missing mandatory ordinal or generation mismatch stops complete stage rather than synthesizing EOF based on channel state.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

For optional JPAR tiled flow require right roles page 0 containing R1 and page 1 authenticated empty terminal. Independent ordered role ledger validates [0,1]; duplicate 0 and closed channel cannot satisfy missing 1. Preserve evidence of item roles and worker/gate completion, with actual owned cleanup and no ordinary LEFT extension on the negative branch.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R086 | Review section |
| Concurrency | L27: JPAR1 exact parallel equijoin (R065) | Review section |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6A18CB77574FBD397254-813FFB0E44 | 12 | requirement_group |
| REQ-6A18CB77574FBD397254-6D2BA34116 | 17 | requirement_group |
| TEST-6A18CB77574FBD397254-A2E94225D0 | 22 | evidence_group |
| TEST-6A18CB77574FBD397254-275DA258E8 | 59 | evidence_group |
| TEST-6A18CB77574FBD397254-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R086; L40: Input AdmittedAttempt with expected partition/side roles and per-part ordered evidence; output private completion or typed incomplete result. Track expected role members independently of channel liveness, advance only on matching ordinal and scoped proof, and seal after every required member (including verified empty). Duplicate identical delivery does not advance twice; cancellation drains children and retains charges until leases return. Fixture: empty authenticated B closes A+B, but two ident […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate stage, consume budget, preserve stable per-item identities and end-of-stream completeness; existing IDs REQ-6A18CB77574FBD397254-813FFB0E44, REQ-6A18CB77574FBD397254-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R128; L94: Use owned execution stage contracts plus existing scoped resource/model/transaction/security evidence, not ambient channel/backend authority. Worker delivery moves private role data and typed coverage only; executor/gate decides final publication. Parent owns scheduling/drain, actual lease owner confirms refund. Missing mandatory ordinal or generation mismatch stops complete stage rather than synthesizing EOF based on channel state.; existing IDs TEST-6A18CB77574FBD397254-D309996E76 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: Each expected role can close once using matching authenticated scoped terminal, including verified empty role. Duplicated A or channel EOF cannot fill missing B; query refuses ordinary completion and drains exact owned workers. Retry only fresh admitted attempt with same qualified scope/coverage and actual returned resources, never reuse partial role parameters across attempt or instantly refund blocked I/O. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R133; L100: For optional JPAR tiled flow require right roles page 0 containing R1 and page 1 authenticated empty terminal. Independent ordered role ledger validates [0,1]; duplicate 0 and closed channel cannot satisfy missing 1. Preserve evidence of item roles and worker/gate completion, with actual owned cleanup and no ordinary LEFT extension on the negative branch.; existing IDs TEST-6A18CB77574FBD397254-D309996E76 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6A18CB77574FBD397254-813FFB0E44, REQ-6A18CB77574FBD397254-6D2BA34116 and existing verification identifiers TEST-6A18CB77574FBD397254-D309996E76 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped bounded input and attempt plan → private batch plus matching completeness witness.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [operator.contract.md](operator.contract.md) · [executor.contract.md](executor.contract.md).

### Normative behaviour and paired acceptance

**REQ-6A18CB77574FBD397254-R153-01.** MUST preserve item identity and distinguish end-of-stream from missing coverage

**TEST-6A18CB77574FBD397254-R153-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R153-01).** NotRun: Drop one sequence identity then deliver final end marker; assert no successful complete witness.

**REQ-6A18CB77574FBD397254-R153-02.** MUST consume reservation before stage effects and stop on explicit resource failure

**TEST-6A18CB77574FBD397254-R153-02 (NotRun; verifies REQ-6A18CB77574FBD397254-R153-02).** NotRun: Reserve two stage items, attempt third under exhausted grant; verify typed failure and cleanup, not silent truncated success.

### Applicability and remaining decisions

Scoped operator stage orchestration, never final public authorization.

**Open before D4:** Real stage ledger/cleanup and end-of-stream verification remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

For this candidate stage batches are private and only one atomic result is transferred. Stage carries pinned snapshot, unique attempt, qualified scan coverage, private bounded ownership and terminal state. No replay of consumed prefix as visible result. Check reservation before allocation/copy; close owned child/cursor and establish complete/not-cancelled authority before final handoff.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [executor.contract.md](executor.contract.md).

**REQ-6A18CB77574FBD397254-R164-01.** Pipeline MUST not publish if scan ends with a hole, incorrect order, unknown terminal, failed cleanup or insufficient budget. Discard staging and release only attempt-owned resources exactly once; no side effect on the caller-owned read transaction.

**TEST-6A18CB77574FBD397254-R164-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R164-01).** NotRun: Reference source returns two rows followed by injected coverage failure instead of end witness; no partial result or count, cleanup once. With the same rows and witnessed clean end, complete stable result; failing final capacity still yields no batch.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

Use one linear owner continuation: initial private cursor, More replacing prior continuation, or independently confirmed Exhausted. Although internal pages can be empty after filtering, neither empty nor short is Exhausted. Attempt registration outlives drained cursor.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [executor.contract.md](executor.contract.md).

**REQ-6A18CB77574FBD397254-R165-01.** Pipeline MUST advance physical coverage on every qualified source page, including filtered-away pages, and verify exact exhaustion before the transaction finish call; never close the borrowed Read.

**TEST-6A18CB77574FBD397254-R165-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R165-01).** NotRun: Page1 all False, More page2 with True, then independent Exhausted: result from page2. Interrupt instead with empty More and missing completion: no result; ensure no empty success and child cleanup occurs once.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Keep a private observation sequence only: BeforeScan, More, FinalObserved, ClosePending or Drained, then one terminal handoff. These are explanatory labels, not new public types. A late or repeated final/page/close observation cannot change authoritative cursor or consume another resource grant. Validate each observation is from current owner attempt with expected ordinal before stage effects. Filtered zero-row pages are ordinary More. Keep no caller-facing continuation or partial output.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [executor.contract.md](executor.contract.md) · [cancellation.contract.md](../cancellation.contract.md) · [isolation.contract.md](../../../../tests/integration/isolation.contract.md).

**REQ-6A18CB77574FBD397254-R167-01.** MUST reject reordered, duplicate or wrong-attempt page/final/drain evidence before result publication.

**TEST-6A18CB77574FBD397254-R167-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R167-01).** Proposed NotRun: stage More, genuine Last, then a delayed repeated More and duplicated Drained. Emit at most one owner-qualified result; no additional cursor advance or resource refund. Substitute missing Last and require no result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Join traversal chronology: qualified left row → fresh qualified same-parent right child → complete right witness and drain → optional unmatched projection → next left → qualified left EOF/drain → one attempt finish. Private staging uses checked actual rows, pair evaluation/comparison and output grants, no product-sized allocation or skip based on result count. Retain evidence only within covered grants and use the owner attempt to witness each demanded traversal, not reconstruct a receipt from row count.

Controlling design references: [102-sqlj1-join-execution-and-order.md](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [join.contract.md](join.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md).

**REQ-6A18CB77574FBD397254-R170-01.** Pipeline MUST treat empty More and failed or ambiguous drain as different from exact exhaustion; any incomplete demanded traversal causes no output and one attempt-owned cleanup, never End of the borrowed parent.

**TEST-6A18CB77574FBD397254-R170-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R170-01).** NotRun: For left A get right More with zero admitted rows then a late real match; scan to EOF, do not emit synthetic A early. Lose the final drain acknowledgement for left B: no successful batch and preserve existing cleanup ownership.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Stage route for this independently selected candidate: owner reference scan → qualified policy/field-use barrier → private aggregate reduction → checked original exhaustion/drain → one attempt finish. Empty page is not EOF and no row-count/listing fallback. Work, arithmetic scratch and retained output require existing checked grants before allocation, releasing candidate-only on refusal.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [87-g1v-resources-errors-and-cv1.md](../../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [aggregation.contract.md](aggregation.contract.md).

**REQ-6A18CB77574FBD397254-R171-01.** Pipeline MUST track covering terms and terminal witness independently of aggregate values; partial/unknown EOF or ambiguous drain produces typed failure and no result, not a successful all-Null/zero row.

**TEST-6A18CB77574FBD397254-R171-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R171-01).** NotRun: First page contains only Null, second contains i=5 after empty More. Complete scan yields count2/nonnull1/SUM5. Lose EOF or drain despite same in-memory running values; nothing published.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Route original one-relation reference scan, typed group and operand barrier, private budgeted ordered-vector reducer, independent source Exhausted+Drained, owner transfer. Growth, shift, compare, operand validation and arithmetic are safe-point phases outside owner publication guard. Candidate backing is already complete/charged before guard, no allocation/closure/destructor under it.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md) · [aggregation.contract.md](aggregation.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-6A18CB77574FBD397254-R172-01.** Pipeline MUST discard unpublished private state and dispose exact retained tickets under one cleanup owner on refusal, including after total order observed or when a newly reserved allocation never admitted.

**TEST-6A18CB77574FBD397254-R172-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R172-01).** NotRun: Second ascending insertion caused actual backing capacity to exceed held ticket. Refuse and release private backing and ticket exactly once, no fallback to sort/spill. In successful run then deny final fence; no output or fallible operation under guard.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

Ordered-cell pipeline retains existing Q0 barrier, source validation and filtering, then one bounded owned staging phase. On complete original scan and drain, freeze accepted count; sort only staged data; prepare complete charged projection; ask original final gate once. Each stage has one owner-local refusal and cleanup path; do not replay or independently reopen source after private staging failure.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [policy_barrier.contract.md](policy_barrier.contract.md) · [executor.contract.md](executor.contract.md) · [sort.contract.md](sort.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md).

**REQ-6A18CB77574FBD397254-R189-01.** Pipeline MUST require exact original source closure before reference permutation and separate its transfer from completed computation.

**TEST-6A18CB77574FBD397254-R189-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R189-01).** O-35: a valid staged prefix with undisposed source child blocks the next stage and cannot return output.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [sort.contract.md](sort.contract.md).

**REQ-6A18CB77574FBD397254-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-6A18CB77574FBD397254-R192-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

No independent Query pipeline/result publication. Native charged result transfers once via Core, parse/bind scratch disposed separately.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](../validation.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-6A18CB77574FBD397254-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-6A18CB77574FBD397254-R194-01 (NotRun; verifies REQ-6A18CB77574FBD397254-R194-01).** One successful native transfer and zero pipeline transfers; failed point releases no partial rows.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-6A18CB77574FBD397254-R216-01.** Reserve checked finite backing from the exact owner-provided inventory cardinality, not a semantic row cap. Charge outer result metadata even for genuinely zero source rows. Consume restricted rows in original scanner order, settle each row-reference backing before another source access, track observed cardinality without substituting count for authoritative EOF/drain. Failure releases only own private result; owner separately drains and Core alone publishes.

**TEST-6A18CB77574FBD397254-R216-01 (Pass; verifies REQ-6A18CB77574FBD397254-R216-01).** execution::pipeline::tests::empty_candidate_keeps_positive_metadata_charge passed; empty output retains exact positive metadata, insufficient metadata budget refuses, exact restoration. Full scanner closure and release acceptance are separate owner/host tests.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## R217 — Cooperative original-attempt cancellation boundary

**REQ-6A18CB77574FBD397254-R217-01.** Query MUST ask the existing Transaction-owned scanner checkpoint before reading the inventory cardinality for result staging or acquiring result backing, after each lending row has been explicitly settled before appending a detached prepared projection, and after exact EOF/cardinality completion immediately before returning private candidate staging. The checkpoint is an observation of the original attempt; it creates no cancellation permit, substitutes no recorded flag, opens no second scanner, and does not decide whether a release won. If a checkpoint refuses after row preparation, dispose all detached projected scalar and row tickets through the canonical checked Transaction cleanup, then discard all prior private result backing. Cleanup failure supersedes the ordinary refusal. No prefix, cursor, or result is returned. A cancellation arriving during the pure computation of one row is cooperatively observed at the next specified safe point; no arbitrary asynchronous interruption or maximum cancellation latency is asserted. The actual pre-registered move-only cancellation permit and atomic winner are Core-owned, and the independent Transaction scanner owns physical source drain.

**TEST-6A18CB77574FBD397254-R217-01 (Pass; verifies REQ-6A18CB77574FBD397254-R217-01).** Observed native unit cases passed: owner_checkpoint_refusal_precedes_candidate_reservation uses a refusal-only test scanner with zero resource grant and panic controls on bound/source access; owner_checkpoint_refusal_discards_detached_projection prepares a real charged private text projection, injects cancellation at the checkpoint, and checks original value and complete held-quantity restoration. All 13 Query unit cases and strict full dependency Clippy passed on the selected local Q0 graph. Actual cancellation authority/race and final release outcomes require separate real host/Core evidence. Document-wide statuses remain unchanged.
