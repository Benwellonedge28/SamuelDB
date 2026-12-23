---
document_id: "SDB-DOC-8376544A4CF5AF4F07C7"
title: "Rust contract: crates/samueldb-query/src/execution/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 14
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/mod.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/mod.contract.md"
implementation_path: "crates/samueldb-query/src/execution/mod.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8376544A4CF5AF4F07C7-813FFB0E44","REQ-8376544A4CF5AF4F07C7-6D2BA34116","REQ-8376544A4CF5AF4F07C7-R153-01","REQ-8376544A4CF5AF4F07C7-R153-02","REQ-8376544A4CF5AF4F07C7-R164-01","REQ-8376544A4CF5AF4F07C7-R170-01","REQ-8376544A4CF5AF4F07C7-R171-01","REQ-8376544A4CF5AF4F07C7-R172-01","REQ-8376544A4CF5AF4F07C7-R189-01","REQ-8376544A4CF5AF4F07C7-R192-01","REQ-8376544A4CF5AF4F07C7-R194-01","REQ-8376544A4CF5AF4F07C7-R216-01","REQ-8376544A4CF5AF4F07C7-R219-01","REQ-8376544A4CF5AF4F07C7-R220-01","REQ-8376544A4CF5AF4F07C7-R220-02","REQ-8376544A4CF5AF4F07C7-R221-JOIN-01"]
test_ids: ["TEST-8376544A4CF5AF4F07C7-A2E94225D0","TEST-8376544A4CF5AF4F07C7-55116AEEF9","TEST-8376544A4CF5AF4F07C7-765BC025D7","TEST-8376544A4CF5AF4F07C7-R153-01","TEST-8376544A4CF5AF4F07C7-R153-02","TEST-8376544A4CF5AF4F07C7-R164-01","TEST-8376544A4CF5AF4F07C7-R170-01","TEST-8376544A4CF5AF4F07C7-R171-01","TEST-8376544A4CF5AF4F07C7-R172-01","TEST-8376544A4CF5AF4F07C7-R189-01","TEST-8376544A4CF5AF4F07C7-R192-01","TEST-8376544A4CF5AF4F07C7-R194-01","TEST-8376544A4CF5AF4F07C7-R216-01","TEST-8376544A4CF5AF4F07C7-R219-01","TEST-8376544A4CF5AF4F07C7-R220-01","TEST-8376544A4CF5AF4F07C7-R220-02","TEST-8376544A4CF5AF4F07C7-R221-JOIN-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "161c0cb16a5746003e6e9d3dee4690efaabc7c6fb1e553671bf1bd3bd38fa416"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ee43a190ff3d9ed74915beaca507e07725ab1df590efbe1411212e3c6a6bcae7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-8376544A4CF5AF4F07C7-813FFB0E44","REQ-8376544A4CF5AF4F07C7-6D2BA34116"],"dependency":["TEST-8376544A4CF5AF4F07C7-765BC025D7"],"verification":["TEST-8376544A4CF5AF4F07C7-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-8376544A4CF5AF4F07C7-R153-01","test":"TEST-8376544A4CF5AF4F07C7-R153-01","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R153-02","test":"TEST-8376544A4CF5AF4F07C7-R153-02","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R164-01","test":"TEST-8376544A4CF5AF4F07C7-R164-01","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R170-01","test":"TEST-8376544A4CF5AF4F07C7-R170-01","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R171-01","test":"TEST-8376544A4CF5AF4F07C7-R171-01","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R172-01","test":"TEST-8376544A4CF5AF4F07C7-R172-01","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R189-01","test":"TEST-8376544A4CF5AF4F07C7-R189-01","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R192-01","test":"TEST-8376544A4CF5AF4F07C7-R192-01","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R194-01","test":"TEST-8376544A4CF5AF4F07C7-R194-01","status":"NotRun"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R216-01","test":"TEST-8376544A4CF5AF4F07C7-R216-01","status":"Pass"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R219-01","test":"TEST-8376544A4CF5AF4F07C7-R219-01","status":"Pass"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R220-01","test":"TEST-8376544A4CF5AF4F07C7-R220-01","status":"Pass"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R220-02","test":"TEST-8376544A4CF5AF4F07C7-R220-02","status":"Pass"},{"requirement":"REQ-8376544A4CF5AF4F07C7-R221-JOIN-01","test":"TEST-8376544A4CF5AF4F07C7-R221-JOIN-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/execution/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/mod.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for query; bind declared sibling modules (aggregation, distributed, executor, filter, incremental_view, join, operator, pipeline, recursive, sort and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact observations and bounded native execution (R082)

Expose a scoped execution request from an already-bound authorized plan with declared output class, cancellation owner and grant. Keep private worker handles, fragment callbacks and validator intermediates out of public re-exports; merely importing a module cannot obtain backend resources. Fixture: failed grant does not launch any local or remote worker; unsupported operator refuses rather than using a looser generic executor.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input BoundPrivatePlan and execution-owner grant; output bounded attempt handle with privately staged result and typed terminal status. Resolve operator profile and capture cancellation/budget before allocating workers; final gate remains centralized. A closed worker channel isn't verified completion. Fixture: aborted attempt emits terminal failure and releases only its own children, never reusing buffers still leased.

## Paired interface R093 · Q20

[Integration rule Q20](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q20) · [Counterpart](../../../../crates/samueldb-query/src/lib.contract.md).

Q20 producer of private execution result evidence for query façade. Supply qualified attempt outcome and scope plus ownership-complete lease status; no direct result release bypassing caller gate. Fixture: authenticated complete private rows are eligible for publication; private cancellation or missing mandatory proof produces no ordinary result.

## Implementation acceptance R097-QUERY-12

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D12 verified empty and abrupt worker stop. Qualified private attempt with complete, authenticated zero-row terminal produces scoped successful empty envelope after admission gate. Control abrupt worker close with same apparent zero rows but no terminal evidence cannot use channel closure as EOF. Verify no public completed status, ensure worker lease cleanup and release only genuinely freed reservations.

## End-to-end schedule R102-Q04-3

[Implementation schedule Q04](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q04) · [Step 1](../../../../crates/samueldb-query/src/execution/recursive.contract.md#end-to-end-schedule-r102-q04-1) · [Step 2](../../../../crates/samueldb-query/src/execution/aggregation.contract.md#end-to-end-schedule-r102-q04-2). Documentary acceptance only; not executed.

Q04 role 3. Central owner routes and gates G and N by attempt, scope, operator and completion class, not just frontier value or terminal labels. Baseline admits each successful envelope independently; in interleaved failure schedule N's rejected cross-attempt EOF does not cancel G or leak N's private rows. Preserve gate receipts separately from actual drain/refund evidence; no graph-and-aggregate composition capability added.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Run concurrent private G graph and N aggregation attempts and record stage/owner generations, typed role cover, ordinary envelope dispositions and separately measured drained workers. Independent owner map requires each matched proof and completion class only for own attempt. Acceptance fails if G's EOF closes N, one refusal clears the other lease, or released-resource evidence is inferred from requested cancellation.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Expose the owner-controlled private attempt boundary over existing plan, resource, authorization and read-scope abstractions. Pin or validate caller handle before admission, allocate only charged private stages, and return scoped completion to authorized publication owner. Channel closure, absent proof or stale worker generation never produces ordinary success; retained owner resources release from verified quiescence, not module teardown or scheduler escape route.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A matching attempt generation and fully verified qualified scoped stage can submit private completion to owner gate. Other-attempt proof, cancellation before gate or unresolved child resource yields no standard success; drain only matching attempt and preserve other owners' budgets. Retry only newly admitted scopes/generation after cleanup permits; no forced task removal, completion inference from channel closure or cross-attempt refund.

## Master clause reconciliation R119 M39-160

[Pinned master clause M39-160](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2667-L2667) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-160). Reviewed-partial; design only, runtime NotRun.

Cancellation owner signals only exact active generation and fences any new result publication within that qualified scope. Cleanup may arrive late only against retained lease ownership, and terminated response does not imply actual resource disposal. Already admitted output cannot be recast as recalled, nor may a stale cancellation transition affect successor attempt.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Needed for optional typed query executor variants after G1-V embedded baseline, not proof that default G1-V needs query worker graph. Require per-attempt exact role closure, scoped owner release and measurable resource cleanup with cross-generation and stale terminal controls. While gated refuse planner-driven execution rather than running unqualified worker paths; first-cut caller typed reference operations retain their own owner.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Construct private attempts through query's approved typed plan/resource/transaction/security ports, not server or storage engine implementation import. Dispatcher owns stage routing and scoped cleanup, existing policy and transaction owners retain authorization and effect decisions. Missing owner/generation or closure refuses ordinary completion; teardown does not fabricate resource returns while another worker holds an active lease.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Use independent graph closure attempt G and exact aggregate attempt N with distinct generations but similar empty terminal labels. Reference owner map predicts G proof never covers N, N's failed stage never cancels or frees G. Preserve actual generation/role routing decisions, live publication record per attempt and physical drain counters, distinguishing closed channel from qualified completion.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8376544A4CF5AF4F07C7-813FFB0E44 | 12 | requirement_group |
| REQ-8376544A4CF5AF4F07C7-6D2BA34116 | 17 | requirement_group |
| TEST-8376544A4CF5AF4F07C7-A2E94225D0 | 22 | evidence_group |
| TEST-8376544A4CF5AF4F07C7-55116AEEF9 | 55 | evidence_group |
| TEST-8376544A4CF5AF4F07C7-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Input BoundPrivatePlan and execution-owner grant; output bounded attempt handle with privately staged result and typed terminal status. Resolve operator profile and capture cancellation/budget before allocating workers; final gate remains centralized. A closed worker channel isn't verified completion. Fixture: aborted attempt emits terminal failure and releases only its own children, never reusing buffers still leased. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for query; bind declared sibling modules (aggregation, distributed, executor, filter, incremental_view, join, operator, pipeline, recursive, sort and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-8376544A4CF5AF4F07C7-813FFB0E44, REQ-8376544A4CF5AF4F07C7-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Construct private attempts through query's approved typed plan/resource/transaction/security ports, not server or storage engine implementation import. Dispatcher owns stage routing and scoped cleanup, existing policy and transaction owners retain authorization and effect decisions. Missing owner/generation or closure refuses ordinary completion; teardown does not fabricate resource returns while another worker holds an active lease.; existing IDs TEST-8376544A4CF5AF4F07C7-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A matching attempt generation and fully verified qualified scoped stage can submit private completion to owner gate. Other-attempt proof, cancellation before gate or unresolved child resource yields no standard success; drain only matching attempt and preserve other owners' budgets. Retry only newly admitted scopes/generation after cleanup permits; no forced task removal, completion inference from channel closure or cross-attempt refund. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: Use independent graph closure attempt G and exact aggregate attempt N with distinct generations but similar empty terminal labels. Reference owner map predicts G proof never covers N, N's failed stage never cancels or frees G. Preserve actual generation/role routing decisions, live publication record per attempt and physical drain counters, distinguishing closed channel from qualified completion.; existing IDs TEST-8376544A4CF5AF4F07C7-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8376544A4CF5AF4F07C7-813FFB0E44, REQ-8376544A4CF5AF4F07C7-6D2BA34116 and existing verification identifiers TEST-8376544A4CF5AF4F07C7-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Feature-qualified sibling operator declarations → execution namespace, not a runtime action.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [executor.contract.md](executor.contract.md) · [operator.contract.md](operator.contract.md).

### Normative behaviour and paired acceptance

**REQ-8376544A4CF5AF4F07C7-R153-01.** MUST expose the reviewed execution stable surface without private validator/provider reexports

**TEST-8376544A4CF5AF4F07C7-R153-01 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R153-01).** NotRun: Inspect compile-time public API; validator/provider handles remain inaccessible while qualified executor boundary is visible.

**REQ-8376544A4CF5AF4F07C7-R153-02.** MUST leave unqualified optional execution capability disabled with no I/O on namespace import

**TEST-8376544A4CF5AF4F07C7-R153-02 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R153-02).** NotRun: Load minimal reviewed crate configuration without distributed/spatial operators qualified; verify no provider startup or implicit feature activation.

### Applicability and remaining decisions

Module façade; operator behavior remains in owned subordinate contracts.

**Open before D4:** Actual compile/API visibility and minimal feature closure remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

First internal reference-only G1-V read candidate selects executor, filter, operator, pipeline and policy_barrier under this existing module. It does not expose a frontend, parallel execution, storage provider, index, spill, sort, or RowStream as first API. Existing broader contracts remain intact but unselected.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [347-r051-query-engine-contract.md](../../../../docs/implementation/347-r051-query-engine-contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [executor.contract.md](executor.contract.md).

**REQ-8376544A4CF5AF4F07C7-R164-01.** The execution module MUST admit only an explicitly opted-in typed single-relation reference plan and reject any unsupported stage before snapshot/scan dispatch.

**TEST-8376544A4CF5AF4F07C7-R164-01 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R164-01).** NotRun: Request sort plus a supported filter; expect Unsupported and no reference scan, allocator publication, worker, or provider call.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 170 — SQL-J1 local exact reference join handoff

First sqlj1-local execution adds exactly selected existing execution/join.rs over inherited SQL0/Q0 execution leaves. Generic execution module must not expose new result streams, index selects, temporary storage or parallel join paths.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [102-sqlj1-join-execution-and-order.md](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [join.contract.md](join.contract.md).

**REQ-8376544A4CF5AF4F07C7-R170-01.** Default/inherited Q0 source closure MUST NOT activate join; local opt-in execution must add only the selected existing join leaf.

**TEST-8376544A4CF5AF4F07C7-R170-01 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R170-01).** NotRun: Check proposed without opt-in and with local join cell. Inject spill/sort or JPAR1 role and refuse scope/graph qualification.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Exact Query execution source delta is existing execution/aggregation.rs only. Reuse inherited mod/executor/operator/pipeline/policy_barrier and existing Q0 cursor ownership; filter remains inherited but not selected by this candidate. Group/parallel/spill/join/sort and broader syntax stay disabled independently.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [executor.contract.md](executor.contract.md) · [aggregation.contract.md](aggregation.contract.md).

**REQ-8376544A4CF5AF4F07C7-R171-01.** Execution module MUST require independent opt-in, not activate aggregates in original Q0, SQL0, SDL0 or join path, or consult unselected reducer.

**TEST-8376544A4CF5AF4F07C7-R171-01 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R171-01).** NotRun: Request SUM from baseline Q0 without aggregation selection: Unsupported; verify opt-in never pulls join, sort, spill or PAR-LOCAL-AGG1 stages.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 selects the same existing aggregation.rs and existing inherited Q0 reference pipeline; no further source module beyond that already identified for AGG0. Separate variant and feature; no Q0/AGG0 behavior changes and no selecting sort, join, spill, parallel or hash index. Filter stays inherited in base but not dispatched.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [executor.contract.md](executor.contract.md) · [aggregation.contract.md](aggregation.contract.md).

**REQ-8376544A4CF5AF4F07C7-R172-01.** Execution scope MUST refuse GROUP0 from baseline or global-only capability and never approximate group order via an unselected operator.

**TEST-8376544A4CF5AF4F07C7-R172-01 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R172-01).** NotRun: Start global-only and request grouping; Unsupported with no ordered-vector allocation or reference scan. In grouped candidate verify no sort or SQL/SDL branch compiled by this selection.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

Dispatch only explicitly qualified Q0-ORDER1 to existing executor, original filter/policy pipeline and private sort leaf. No implicit pull of optimizer, grouping, join, spilling or parallel sort. Preserve baseline selection and scope by requiring distinct request before operator creation.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [pipeline.contract.md](pipeline.contract.md) · [sort.contract.md](sort.contract.md).

**REQ-8376544A4CF5AF4F07C7-R189-01.** Execution module MUST expose the selected private leaf only for the independently admitted ordered candidate.

**TEST-8376544A4CF5AF4F07C7-R189-01 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R189-01).** O-34: ordinary Q0 request cannot construct sort leaf; proposed isolated ordered control does not construct aggregation or join.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [sort.contract.md](sort.contract.md).

**REQ-8376544A4CF5AF4F07C7-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-8376544A4CF5AF4F07C7-R192-01 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Do not open query scan execution tree or select any new operator module for K1; native point route only.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](../validation.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-8376544A4CF5AF4F07C7-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-8376544A4CF5AF4F07C7-R194-01 (NotRun; verifies REQ-8376544A4CF5AF4F07C7-R194-01).** Observe zero scan child registrations and no document/sort module selection.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-8376544A4CF5AF4F07C7-R216-01.** Select only fixed executor, policy barrier, reference pipeline, private filter and projection stages. No alternate executor, spill, sorting, join or generic user callback.

**TEST-8376544A4CF5AF4F07C7-R216-01 (Pass; verifies REQ-8376544A4CF5AF4F07C7-R216-01).** Exact selected Query package compiles under q0-reference; all eleven Query unit cases passed.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 219 — typed AGG0 approved owner interface

**REQ-8376544A4CF5AF4F07C7-R219-01.** Expose the private aggregation module only under agg0-global and reuse existing executor role. No source-count, parallel, optimizer, alternate scanner or authority seam is added; existing filter/pipeline/ordinary projection roles unchanged.

**TEST-8376544A4CF5AF4F07C7-R219-01 (Pass; verifies REQ-8376544A4CF5AF4F07C7-R219-01; local scope).** Locked aggregate feature build and source inventory capture distinguish the additional aggregation path from ordinary Q0 and SQL0.

Pass: actual locked offline x86_64 Query compilation/dep-info under ordinary Q0 (15 paths) and AGG0 (16 paths) differs by only execution/aggregation.rs. Existing Q0 13 tests, SQL0 21 tests and AGG0 23 tests passed.

This is the narrow approved typed local global aggregate cell. Broader GROUP0, parallel, spill, SQL/SDL aggregate, durable and hosted evidence remain separate.


## Revision 220 — exact GROUP0 narrow typed owner handoff

**REQ-8376544A4CF5AF4F07C7-R220-01.** Only agg0-global or agg0-grouped select the existing private aggregation module. Shared exact reducer arithmetic and structural binding are reusable internal code, not shared authority or a common publication route. Global-only/Grouped-only evaluator, request and result types remain separate; no separate sort, hash, parallel, spill or hidden frontend module.

**TEST-8376544A4CF5AF4F07C7-R220-01 (Pass; verifies REQ-8376544A4CF5AF4F07C7-R220-01; scoped).** Actual rustc dep-info independently captured 15 ordinary and 16 GROUP0 paths, only aggregation.rs added; ordinary Q0 13, AGG0 23+1 compile-fail, SQL0 21 and SDL0 16 local Query regression units passed.

Broader grouped SQL/SDL, window, sorting, spill, remote/durable, parallel and hosted CI/release remain separately gated.


## Revision 220 — selected Q0-ORDER1 fixed measured permutation implementation

**REQ-8376544A4CF5AF4F07C7-R220-02.** The closed execution module tree MUST add only private execution/sort.rs under q0-order1; the typed aggregate leaf and SQL/SDL paths retain their own opt-ins. No spill or optimizer selected.

**TEST-8376544A4CF5AF4F07C7-R220-02 (Pass; verifies REQ-8376544A4CF5AF4F07C7-R220-02, selected Query scope only).** Selected q0-order1 compile and all-target Clippy passed; exact independent selected graph will be captured by workspace verification.

No wider ordering capability, durable/remote provider, hosted CI or repository publication follows from this evidence. Prior broad historical maturity/runtime status unchanged.


## Revision 221 — exact local SQL-J1 owner integration

**REQ-8376544A4CF5AF4F07C7-R221-JOIN-01.** Select the existing private join.rs role only under sqlj1-local, using existing shared expression kernels and SQL lexer/parser/binder source positions. No separate provider, extra language or optimizer module, parallel, sort/hash/index/spill or global aggregate execution implied.

**TEST-8376544A4CF5AF4F07C7-R221-JOIN-01 (Pass; verifies REQ-8376544A4CF5AF4F07C7-R221-JOIN-01; local scope).** Actual Rust dependency info exactly 22 Query source files vs 15 Q0, added six SQL roles and one join.rs. Separate base Q0/SQL0/SDL0/AGG0/GROUP0/ORDER1 regression units pass.

Broader SQL-J1 ORDER/LIMIT, cross model, remote/durable, optimizer, partial outputs and hosted publication/CI remain separately gated.


## Rev236 — exact selected fixture source

**REQ-8376544A4CF5AF4F07C7-R236-01.** Select only exact approved fixture roles under separate default-off features, preserve existing Q0 and optional execution graph. Existing actual provider, authorization and release scopes held independently.

**TEST-8376544A4CF5AF4F07C7-R236-01 (NotRun in design; verifies REQ-8376544A4CF5AF4F07C7-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.


## Revision 237 — Selected native reference candidate

Select remaining eight independent exact fixture profiles; no new ordinary source paths outside the authorized role sets. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-8376544A4CF5AF4F07C7-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-8376544A4CF5AF4F07C7-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
