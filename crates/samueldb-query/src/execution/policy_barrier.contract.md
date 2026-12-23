---
document_id: "SDB-DOC-072A5DC4B8A7992343B1"
title: "Contract: crates/samueldb-query/src/execution/policy_barrier.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/policy_barrier.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/policy_barrier.contract.md"
implementation_path: "crates/samueldb-query/src/execution/policy_barrier.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-072A5DC4B8A7992343B1-R152-01","REQ-072A5DC4B8A7992343B1-R152-02","REQ-072A5DC4B8A7992343B1-R164-01","REQ-072A5DC4B8A7992343B1-R165-01","REQ-072A5DC4B8A7992343B1-R167-01","REQ-072A5DC4B8A7992343B1-R170-01","REQ-072A5DC4B8A7992343B1-R171-01","REQ-072A5DC4B8A7992343B1-R172-01","REQ-072A5DC4B8A7992343B1-R189-01","REQ-072A5DC4B8A7992343B1-R192-01","REQ-072A5DC4B8A7992343B1-R194-01","REQ-072A5DC4B8A7992343B1-R216-01","REQ-072A5DC4B8A7992343B1-R240-01"]
test_ids: ["TEST-072A5DC4B8A7992343B1-94D5D9F4B6","TEST-072A5DC4B8A7992343B1-F64E85B391","TEST-072A5DC4B8A7992343B1-R152-01","TEST-072A5DC4B8A7992343B1-R152-02","TEST-072A5DC4B8A7992343B1-R164-01","TEST-072A5DC4B8A7992343B1-R165-01","TEST-072A5DC4B8A7992343B1-R167-01","TEST-072A5DC4B8A7992343B1-R170-01","TEST-072A5DC4B8A7992343B1-R171-01","TEST-072A5DC4B8A7992343B1-R172-01","TEST-072A5DC4B8A7992343B1-R189-01","TEST-072A5DC4B8A7992343B1-R192-01","TEST-072A5DC4B8A7992343B1-R194-01","TEST-072A5DC4B8A7992343B1-R216-01","TEST-072A5DC4B8A7992343B1-R240-01"]
referenced_requirement_ids: []
prior_document_sha256: "6925fe18bfc1455be5a32b58f3e0c04a05ebbb9595369d54c8e8ebcd46c46967"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "35ca5bef8a06d71c5757c78b69a49f6aef7d0b7e47b61c91597b9ed766a3c38d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-072A5DC4B8A7992343B1-F64E85B391"],"verification":["TEST-072A5DC4B8A7992343B1-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-072A5DC4B8A7992343B1-R152-01","test":"TEST-072A5DC4B8A7992343B1-R152-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R152-02","test":"TEST-072A5DC4B8A7992343B1-R152-02","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R164-01","test":"TEST-072A5DC4B8A7992343B1-R164-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R165-01","test":"TEST-072A5DC4B8A7992343B1-R165-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R167-01","test":"TEST-072A5DC4B8A7992343B1-R167-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R170-01","test":"TEST-072A5DC4B8A7992343B1-R170-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R171-01","test":"TEST-072A5DC4B8A7992343B1-R171-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R172-01","test":"TEST-072A5DC4B8A7992343B1-R172-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R189-01","test":"TEST-072A5DC4B8A7992343B1-R189-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R192-01","test":"TEST-072A5DC4B8A7992343B1-R192-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R194-01","test":"TEST-072A5DC4B8A7992343B1-R194-01","status":"NotRun"},{"requirement":"REQ-072A5DC4B8A7992343B1-R216-01","test":"TEST-072A5DC4B8A7992343B1-R216-01","status":"Pass"},{"requirement":"REQ-072A5DC4B8A7992343B1-R240-01","test":"TEST-072A5DC4B8A7992343B1-R240-01","status":"NotRun"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Contract: crates/samueldb-query/src/execution/policy_barrier.rs

**Proposed Safe Rust source, not implemented.** Owner: query. [Profile](../../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [Publication fence](../../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Preserve row authorization and field-use rights before user operators and masking. Qualify or refuse plan pushdown.

## Required acceptance
A06–A08; unauthorized data cannot affect masked output or outer join.

## Query semantics and completion (R080)

Keep filter, order and disclosure permission distinct when the qualified policy separates them. A mask does not grant access to its unmasked input. Ordering by the denied original is refused even if the only output is a mask.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QualifiedFieldUseGrant, RowEvidence and private output; output admitted authorized projected envelope only through live gate. Distinguish predicate/order/disclosure rights, evaluate on authorized values, then compare current grant and cancellation against publication under the gate. Refusal discards all buffered envelope bytes. Fixture: masked visible label may publish; no hidden raw-field order grant cannot be repaired merely by masking projected output.

## Paired interface R090 · C09

[Integration rule C09](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c09) · [Counterpart](../../../../crates/samueldb-query/src/execution/filter.contract.md).

C09 producer for execution/filter. Pass only authorized row and predicate-use view plus immutable grant basis; masking permission is not raw-field predicate permission. Reject before evaluating user expressions if the use is denied. Fixture: a hidden row capable of raising a domain error never invokes user predicate, while fully admitted row proceeds.

## Implementation acceptance R095-QUERY-12

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B12 abort atomic release. Stage a bounded private read envelope under qualified AUTH1. Run two deterministic schedules using same buffer: revoke then gate gives no visible rows; gate then revoke permits only already admitted envelope bytes. Record fence order and live output grant, discard private buffer if revoke wins, and never portray queued bytes as recalled.

## End-to-end schedule R098-Q06-2

[Implementation schedule Q06](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q06) · [Step 1](../../../../crates/samueldb-query/src/execution/media_read.contract.md#end-to-end-schedule-r098-q06-1) · [Step 3](../../../../crates/samueldb-query/src/lib.contract.md#end-to-end-schedule-r098-q06-3). Documentary acceptance only; not executed.

Q06/2 live fence. Consume Q06 scoped read envelope, verify current role/fact generation and compare revoke order against gate. Revocation winning before gate discards all bytes, not just a slice; gate winning places only bounded authorized two-byte envelope into release. Record monotone scope/generation order, avoid exposing hidden content/dimensions through failure.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Across two scheduled fence orders record live policy/fact generations, approved exact extent, immutable enqueue event and whether query bytes ever left the private buffer. Independent event-order oracle expects two authorized bytes when enqueue wins and zero when revocation wins. Partial revoked result, hidden diagnostics or pretending to retract admitted bytes invalidates signoff irrespective of later successful cleanup.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume security-owned authorization evidence and transaction read scope, with query owning only the dispatch/release invocation. Enforce authorized field-role view before user operator access and apply the live publication ordering after private buffering. Refuse stale role facts, unsafe pushdown or unresolved scope; do not manufacture a copied grant, expose raw unauthorized field as NULL, or let the transport override denial.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

If scoped gate wins before live revocation, publication owner may admit only the already verified bounded envelope and cannot claim to recall its queued bytes. If revocation/fact mismatch wins, discard private envelope atomically without trying weaker projection, cached row replay or new grant by inference. Release owned buffer and gate resources according to actual ownership in either order.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Read release couples exact immutable envelope with the authoritative live grant check and scoped queue credit in one owner-controlled admission. A favorable preliminary filter does not survive later denial by relabeling the same buffered result as cached output. If revocation orders first, all unadmitted bytes are discarded; if admission orders first, only that bounded envelope may reach delivery, never new pages or irrevocable access.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

AUTH1 live grant/publication later separate scope; G1-V still requires local synthetic principal/handle scope and LV5 before/after coherent-root cancellation proof, not remotely administered live policy. A live-policy release requires measured revoke-before versus gate-before bounded-results ordering and scoped cleanup. Until qualified refuse live protected publication; do not assert equivalent policy on basis of first-profile fixture grants.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Depend on security's typed scope facts and transaction read context through existing allowlist, not a private policy engine or gateway-granted bypass. Query owns staging and gate invocation while security/coordinator owns actual authorization order; transport cannot decide data release. Stale or absent authority drops private envelope, no attempt to regain access via optimizer/filter rule.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Later AUTH1 read-publication profile uses independently ordered observed revoke-first and gate-first events over one qualified private envelope. Reference race schedule allows no ordinary bytes when revoke wins and admits only bounded original envelope when gate wins. Capture actual queue bytes and grant/pin cleanup without claiming recall; G1-V only needs its local typed scope and coherent volatile-owner cancellation evidence, not this remotely versioned grant test.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L37: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R126 | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L25: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L43: literal candidate | Review context |
| Security | L1: Contract: crates/samueldb-query/src/execution/policy_barrier.rs | Review section |
| Errors | L51: Failure decisions R112 | Review section |
| Recovery | L51: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R122 | Review section |
| Observability | L39: Implementation sign-off evidence R107 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-072A5DC4B8A7992343B1-94D5D9F4B6 | 39 | evidence_group |
| TEST-072A5DC4B8A7992343B1-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input QualifiedFieldUseGrant, RowEvidence and private output; output admitted authorized projected envelope only through live gate. Distinguish predicate/order/disclosure rights, evaluate on authorized values, then compare current grant and cancellation against publication under the gate. Refusal discards all buffered envelope bytes. Fixture: masked visible label may publish; no hidden raw-field order grant cannot be repaired merely by masking projected output. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R126; L74: Depend on security's typed scope facts and transaction read context through existing allowlist, not a private policy engine or gateway-granted bypass. Query owns staging and gate invocation while security/coordinator owns actual authorization order; transport cannot decide data release. Stale or absent authority drops private envelope, no attempt to regain access via optimizer/filter rule.; existing IDs TEST-072A5DC4B8A7992343B1-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R112; L56: If scoped gate wins before live revocation, publication owner may admit only the already verified bounded envelope and cannot claim to recall its queued bytes. If revocation/fact mismatch wins, discard private envelope atomically without trying weaker projection, cached row replay or new grant by inference. Release owned buffer and gate resources according to actual ownership in either order. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: Later AUTH1 read-publication profile uses independently ordered observed revoke-first and gate-first events over one qualified private envelope. Reference race schedule allows no ordinary bytes when revoke wins and admits only bounded original envelope when gate wins. Capture actual queue bytes and grant/pin cleanup without claiming recall; G1-V only needs its local typed scope and coherent volatile-owner cancellation evidence, not this remotely versioned grant test.; existing IDs TEST-072A5DC4B8A7992343B1-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Query receives immutable row evidence and qualified field-use grants, checks row/predicate/order/disclosure admission before user computation, and forwards only a bounded authorized output envelope through the live publication fence. Policy evaluation and grant issuance remain security authority.

Related controlling paths: [172-auth1-permission-and-policy-decision.md](../../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [174-auth1-live-revocation-and-publication.md](../../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [filter.contract.md](filter.contract.md).


**REQ-072A5DC4B8A7992343B1-R152-01.** MUST reject a denied predicate or ordering use before evaluating a protected raw value, even if the projected output would be masked; denied rows cannot contribute masked output or user-expression error effects.

**TEST-072A5DC4B8A7992343B1-R152-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R152-01).** NotRun: on a row whose hidden denominator is zero, attempt a hidden-field predicate and order while requesting only a masked label. Assert refusal before user evaluation, no denominator error, and no visible row/output from that request.

**REQ-072A5DC4B8A7992343B1-R152-02.** MUST atomically compare the current grant/fact epoch, verified expiry and cancellation at publication; revoke-before-gate discards the entire private envelope and gate-before-revoke admits only that bounded envelope.

**TEST-072A5DC4B8A7992343B1-R152-02 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R152-02).** NotRun: prepare a two-row buffered envelope under one AUTH1 grant, then run revocation before and after the same gate in separate controlled schedules. Assert respectively zero admitted bytes and only the originally bounded admitted bytes, never a second post-revoke batch or a promise to recall admitted data.

**Applicability:** Qualified AUTH1 read/publication boundary, not a general proof of policy correctness or guaranteed receipt access. Transport writes occur after the gate lock is released; a masking grant is not predicate, order or raw disclosure permission.

**Open before D4:** Real policy/transport queue integration, cancellation ordering and typed evidence remain unexecuted. Review pushdown parity with hidden-row and outer-join tests before qualifying any substitute.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

The first reference-only read inherits the explicit caller-bound G1-V read authorization model, not AUTH1 activation. Query does not compute the backing authorization policy or grant data capabilities. Require original scope and referenced-field permission before filtering, projection or diagnostics; recheck publish eligibility via existing owner seam. Scope unavailable is refusal, not an empty relation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [347-r051-query-engine-contract.md](../../../../docs/implementation/347-r051-query-engine-contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [filter.contract.md](filter.contract.md).

**REQ-072A5DC4B8A7992343B1-R164-01.** Barrier MUST make inaccessible fields/rows unavailable to the user operators and diagnostics and withhold final output if current authoritative publish eligibility cannot be established.

**TEST-072A5DC4B8A7992343B1-R164-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R164-01).** NotRun: One inaccessible row contains a predicate-error-triggering value. Verify neither predicate-error nor row existence is disclosed; injected publication refusal after authorized rows are staged yields no batch, not a successful zero-row result.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

Bind field use and order-key rights for the complete plan, even guarded branches; runtime short-circuit only controls evaluating already admitted expressions. Publication is transaction-owner gate, not a cached earlier per-row authorization.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [validation.contract.md](../validation.contract.md).

**REQ-072A5DC4B8A7992343B1-R165-01.** Barrier MUST not substitute admission or prior row checks for live final owner check and MUST refuse an inaccessible field even on statically unvisited predicate branch.

**TEST-072A5DC4B8A7992343B1-R165-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R165-01).** NotRun: False AND hidden FieldId still refuses at bind before scan. In accepted plan revoke at finish after complete private scan; prior row permits do not expose data or diagnostics.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Policy qualification outside the owner gate determines which fields/operations may participate, not whether final bytes are releasable. Observe owner-fenced exact current local scope at final transfer; stale/no atomic guard refuses, not a second callback/recheck. A detached static authorization match is not a live order witness. No policy or caller callbacks under gate.

Controlling design references: [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [executor.contract.md](executor.contract.md) · [isolation.contract.md](../../../../tests/integration/isolation.contract.md).

**REQ-072A5DC4B8A7992343B1-R167-01.** MUST distinguish initial field authorization from same-owner live scope gate and refuse stale or detached release.

**TEST-072A5DC4B8A7992343B1-R167-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R167-01).** Proposed NotRun: authorized projection is fully assembled and drained; owner invalidation wins before transfer. Verify zero payload or metadata leak, single cleanup and no separate callback while gate locked.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

First local join requires independently per-role field-use rights under one original live scope before either scan, including two source PK ordering rights, equality, ON residual, projection and WHERE, even guarded references. Self-join identifiers are role-qualified despite same relation; no wider auth. Final release owner gate rechecks role scopes once atomically.

Controlling design references: [102-sqlj1-join-execution-and-order.md](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [join.contract.md](join.contract.md).

**REQ-072A5DC4B8A7992343B1-R170-01.** Barrier MUST withhold both role access and all final output on failed scope/authorization and cannot leak opposite role row count, existence or private predicate error.

**TEST-072A5DC4B8A7992343B1-R170-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R170-01).** NotRun: Left authorizes, right denies; zero scans and no diagnostic discloses right rows. Both admitted, revoke right before finish of fully staged pairs: no result and previously existing Q0 behavior unchanged.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

COUNT(*) requires authorized relation row/cardinality and ordering-key use, but does not authorize payload field exposure or evaluating inaccessible fields. COUNT(field)/SUM(field) independently require their exact bound field-use rights for each requested operand. In current G1-V candidate inherit original admitted Read scope, do not invent row-policy execution authority from aggregate thresholds.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [aggregation.contract.md](aggregation.contract.md).

**REQ-072A5DC4B8A7992343B1-R171-01.** Barrier MUST refuse before scanning when required cardinality/order/operand use is unauthorized, and withhold batch if final authority lost; do not leak hidden aggregate values via failure diagnostics.

**TEST-072A5DC4B8A7992343B1-R171-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R171-01).** NotRun: Allow COUNT(*) and ordering but deny operand i. COUNT(*) can count only qualified visible rows without touching i in reducer; COUNT(i) or SUM(i) refuses before scanning. With both initially allowed, inject final owner denial and verify no aggregate row.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Group key can reveal value and membership, so require admitted explicit group-key use/output rights before reading it, plus relation/cardinality, stable scan PK order and requested reducer operands. Field restrictions remain independent even if arithmetic would mask hidden values or yield zero. No AUTH1 or broad disclosure capability introduced.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [aggregation.contract.md](aggregation.contract.md).

**REQ-072A5DC4B8A7992343B1-R172-01.** Barrier MUST reject scope unavailable before data exposure and rely on the existing original-scope final fence; do not substitute prior visible counts or empty grouping for revoked authority.

**TEST-072A5DC4B8A7992343B1-R172-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R172-01).** NotRun: Caller can COUNT(*) globally yet cannot view sensitive proposed group key g. Grouped request refuses before scanning; no keys/count or existence leaked. With g initially allowed, revoke before final transfer and verify no batch.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

In Q0-ORDER1 the existing policy barrier must authorize use of rank and implicit primary-key tie order in addition to ordinary projected fields and filter. Keep bound original generation in the private attempt; no row observation before all requested authority, no exposure of hidden ranking values through ordinary diagnostics. Recheck final scope through Core; do not invent replacement sanitized sorting.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [statement.contract.md](../statement.contract.md) · [capability.contract.md](../../../samueldb-core/src/capability.contract.md) · [authorization.contract.md](../../../samueldb-security/src/authorization.contract.md).

**REQ-072A5DC4B8A7992343B1-R189-01.** Policy barrier MUST authorize ranking use and inherited row visibility before source observation.

**TEST-072A5DC4B8A7992343B1-R189-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R189-01).** O-36: same projected labels with denied implicit primary order grant; refuse before any comparator or scan.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [sort.contract.md](sort.contract.md).

**REQ-072A5DC4B8A7992343B1-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-072A5DC4B8A7992343B1-R192-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Current native Core/Transaction fence governs point release; prebind permit not final authorization. Query barrier cannot act as second decision.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](../validation.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-072A5DC4B8A7992343B1-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-072A5DC4B8A7992343B1-R194-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R194-01).** Revoke after binder before owner selection: no ordinary result, zero Query result transfers.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-072A5DC4B8A7992343B1-R216-01.** Do not substitute structural layout, primary declaration or caller intent for policy. This stage runs after actual Transaction/Security barrier. It checks original structural layout and primary role, never reruns a detached authorization as final release or invokes a callback under Core gate.

**TEST-072A5DC4B8A7992343B1-R216-01 (Pass; verifies REQ-072A5DC4B8A7992343B1-R216-01).** Observed q0_scan_and_all_main_without_q0_policy_are_denied, q0_projection_does_not_imply_predicate_authority, q0_predicate_does_not_imply_primary_order_authority, plus post-drain close/clock controls. Query retains structural plan only; actual authorization and final invalidation checks are external owner gates.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 240 — Narrow historical point design boundary

**REQ-072A5DC4B8A7992343B1-R240-01.** Proposed historical point path uses original Security HistoricalPointPermit prelookup and postdescriptor exact ID/type check, revalidate before private preparation, final Core shared gate policy/source/cancel state. No old synthetic Boolean/BASE fixture or current-only check-before-return race. Query cannot mint release witness or publicly move ordinary result. Core typed revoke and transfer serialized; original source drain/pin retained.

**TEST-072A5DC4B8A7992343B1-R240-01 (NotRun; verifies REQ-072A5DC4B8A7992343B1-R240-01).** Deterministic revoke/cancel/invalidate/close winner prevents transfer, result-first winner moves original ticket once; foreign/stale witness cannot release; known cleanup measurable, uncertain fences.

Controlling proposal: [Temporal master](../../../samueldb-temporal/SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
