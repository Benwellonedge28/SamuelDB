---
document_id: "SDB-DOC-1A9686EB2F8D7C05B9DA"
title: "Rust contract: crates/samueldb-query/src/execution/spatial_join.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/spatial_join.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/spatial_join.contract.md"
implementation_path: "crates/samueldb-query/src/execution/spatial_join.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1A9686EB2F8D7C05B9DA-813FFB0E44","REQ-1A9686EB2F8D7C05B9DA-6D2BA34116","REQ-1A9686EB2F8D7C05B9DA-R153-01","REQ-1A9686EB2F8D7C05B9DA-R153-02","REQ-1A9686EB2F8D7C05B9DA-R193-01","REQ-1A9686EB2F8D7C05B9DA-R196-01","REQ-1A9686EB2F8D7C05B9DA-R197-01"]
test_ids: ["TEST-1A9686EB2F8D7C05B9DA-A2E94225D0","TEST-1A9686EB2F8D7C05B9DA-FEAEA5B23F","TEST-1A9686EB2F8D7C05B9DA-8FD252933C","TEST-1A9686EB2F8D7C05B9DA-R153-01","TEST-1A9686EB2F8D7C05B9DA-R153-02","TEST-1A9686EB2F8D7C05B9DA-R193-01","TEST-1A9686EB2F8D7C05B9DA-R196-01","TEST-1A9686EB2F8D7C05B9DA-R197-01"]
referenced_requirement_ids: ["F78"]
prior_document_sha256: "ac44047613f0e72e4f43905db308d33fc07a58e3644eb2a54c45ba52786207ea"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "12ae5f43ea36da83cacc5cde2407358ac48af4343c445446eba50a72a3ddd555"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1A9686EB2F8D7C05B9DA-813FFB0E44","REQ-1A9686EB2F8D7C05B9DA-6D2BA34116"],"dependency":["TEST-1A9686EB2F8D7C05B9DA-8FD252933C"],"verification":["TEST-1A9686EB2F8D7C05B9DA-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-1A9686EB2F8D7C05B9DA-R153-01","test":"TEST-1A9686EB2F8D7C05B9DA-R153-01","status":"NotRun"},{"requirement":"REQ-1A9686EB2F8D7C05B9DA-R153-02","test":"TEST-1A9686EB2F8D7C05B9DA-R153-02","status":"NotRun"},{"requirement":"REQ-1A9686EB2F8D7C05B9DA-R193-01","test":"TEST-1A9686EB2F8D7C05B9DA-R193-01","status":"NotRun"},{"requirement":"REQ-1A9686EB2F8D7C05B9DA-R196-01","test":"TEST-1A9686EB2F8D7C05B9DA-R196-01","status":"NotRun"},{"requirement":"REQ-1A9686EB2F8D7C05B9DA-R197-01","test":"TEST-1A9686EB2F8D7C05B9DA-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Spatial join exact predicate, multiplicity and shared snapshot profile"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-SP1-join-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-SP1-join-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/execution/spatial_join.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/spatial_join.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** [49-audit-work-packages](../../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F78](../../../../docs/implementation/features/F78.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed plan/criteria, permission context and snapshot → scoped bounded rows or derived candidates

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind policy+comparator first, use exact or declared approximation and supported ordering; indexes refine not authoritative

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported for incompatible operator/version, typed terminal failure on bounds

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare reference and optimized cases with hidden rows and cancellation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact planar predicates and noding (R078)

For segments require one authorized complete cut and exact CRS. Bounding-box overlap is candidate evidence only; (0,0)→(3,3) and (0,1)→(2,3) have overlapping bounds but are disjoint. No final match or absence from an unqualified bounding proof.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input EligibleJoinSides, shared exact planar descriptor and qualified predicate; output private pairs of authoritative scoped row occurrences. Check joint scope and candidate cover before exact refinement; preserve boundary semantics and occurrence identity, not just an overlap estimate. On incomplete side close both scopes without ordinary result. Fixture: one closed-touch pair retained by qualified intersects; unsupported CRS conversion refuses instead of treating missing comparability as disjoint.

## Paired interface R093 · Q21

[Integration rule Q21](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q21) · [Counterpart](../../../../crates/samueldb-index-spatial/src/lib.contract.md).

Q21 consumer of independently qualified spatial candidate hints. Validate role, coverage, exact reference space, and current authorization, then recheck true predicate before counting row pairs. Fixture: extent hit can fail exact residual; absent required source proof forces qualified reference or refusal, not dropped pair.

## Implementation acceptance R095-QUERY-17

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B17 paired exact proof. Qualified local planar optional join sees rectangle A [0,2]×[0,2] and B [2,4]×[2,4]; closed intersects yields one authorized occurrence pair. Require both source covers and exact axis version. Control remove B's mandatory cover or change its axis version; no ordinary empty/completed pair result. Record private matched pair identity under gate and close both cursors on failure.

## End-to-end schedule R102-Q03-3

[Implementation schedule Q03](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q03) · [Step 1](../../../../crates/samueldb-query/src/logical_plan.contract.md#end-to-end-schedule-r102-q03-1) · [Step 2](../../../../crates/samueldb-index-api/src/lib.contract.md#end-to-end-schedule-r102-q03-2). Documentary acceptance only; not executed.

Q03 role 3. Verify Q03 role-qualified cover, exact authorized geometry predicate and final release. Matching permitted corner pair yields one occurrence, not an approximate score. Corrupt/mismatched operand scope or lost required cover refuses ordinary completion and closes both owned cursors/private buffers. Preserve same-cut exact pair evidence without leaking denied neighboring objects.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Observe two operand role/cut witnesses and actual scoped pair identities plus owned cursor release. Independent integer rectangle oracle returns one closed-intersection pair for [0,2]×[0,2] and [2,3]×[2,3] at a shared corner, provided all cover and authorization are true. Candidate-bound match without exact refinement, missing side treated as empty, or swapped coordinate domain masquerading as matching cover blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume separately qualified left/right roles, typed axis/comparator and coherent read cover; privately exact-refine conservative pair candidates while preserving occurrence identities. Submit qualified bounded result only through query's ordinary authorization path. Absent required side or incompatible spatial semantics refuses or qualified original-cut reference; no cross-CRS approximation, treating no candidate proof as disjointness, or direct index/provider authority.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Verified same-space closed-contact pair can appear as an authorized occurrence after exact residual. If one side lacks required cover or stale axis descriptor, no normal pair/empty result; close both owned cursors and release private merge state after quiescence. Retry via separately admitted exact same-cut reference or explicit corrected same-profile source, not geom transformation or discarding uncertain right side.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep first qualified exact spatial join's candidate cover scoped to both role-specific geometry versions and comparison contexts. An extent witness may rule out a pair only under its conserved closed/open boundary rule; touching extents are retained where required and then exactly refined. Do not collapse parallel logical occurrences by equal geometry bytes or certify empty when a side's version coverage is missing.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later individually qualified exact-planar spatial join, not implied by SDL-SP1 single-source filter, SQL0 or G1-V. Require separate dual-source cut/role, conservative coverage with both sources and exact overlap pair parity. Requalify context/CRS changes. While gated no join/candidate path, no output shaped as ordinary empty from missing side and no forge of rectangle boundary rules.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use bound typed left/right geometry roles, approved exact computations and conservative shared-cut candidate witnesses from existing model/index-api/query ports. No direct spatial provider, coordinate service or remote discovery. Query verifies exact authorized pair before gate; missing proof on one operand never becomes disjointness or normal complete result, and cannot authorize coordinate reinterpretation.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Qualify optional exact same-space join with A square [0,2]×[0,2] and B [2,3]×[2,3], authorized coherent cut. Independent exact rectangular predicate yields one boundary-touch pair under closed intersects, none under strict interior predicate only if separately admitted. Losing B cover refuses complete result; retain pair/role witness, same-cut evidence and per-side actual cursor return, not just matching decoded extents.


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
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1A9686EB2F8D7C05B9DA-813FFB0E44 | 12 | requirement_group |
| REQ-1A9686EB2F8D7C05B9DA-6D2BA34116 | 17 | requirement_group |
| TEST-1A9686EB2F8D7C05B9DA-A2E94225D0 | 22 | evidence_group |
| TEST-1A9686EB2F8D7C05B9DA-FEAEA5B23F | 55 | evidence_group |
| TEST-1A9686EB2F8D7C05B9DA-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Input EligibleJoinSides, shared exact planar descriptor and qualified predicate; output private pairs of authoritative scoped row occurrences. Check joint scope and candidate cover before exact refinement; preserve boundary semantics and occurrence identity, not just an overlap estimate. On incomplete side close both scopes without ordinary result. Fixture: one closed-touch pair retained by qualified intersects; unsupported CRS conversion refuses instead of treating missing comparability as disj […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bind policy+comparator first, use exact or declared approximation and supported ordering; indexes refine not authoritative; existing IDs REQ-1A9686EB2F8D7C05B9DA-813FFB0E44, REQ-1A9686EB2F8D7C05B9DA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Use bound typed left/right geometry roles, approved exact computations and conservative shared-cut candidate witnesses from existing model/index-api/query ports. No direct spatial provider, coordinate service or remote discovery. Query verifies exact authorized pair before gate; missing proof on one operand never becomes disjointness or normal complete result, and cannot authorize coordinate reinterpretation.; existing IDs TEST-1A9686EB2F8D7C05B9DA-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: Verified same-space closed-contact pair can appear as an authorized occurrence after exact residual. If one side lacks required cover or stale axis descriptor, no normal pair/empty result; close both owned cursors and release private merge state after quiescence. Retry via separately admitted exact same-cut reference or explicit corrected same-profile source, not geom transformation or discarding uncertain right side. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: Qualify optional exact same-space join with A square [0,2]×[0,2] and B [2,3]×[2,3], authorized coherent cut. Independent exact rectangular predicate yields one boundary-touch pair under closed intersects, none under strict interior predicate only if separately admitted. Losing B cover refuses complete result; retain pair/role witness, same-cut evidence and per-side actual cursor return, not just matching decoded extents.; existing IDs TEST-1A9686EB2F8D7C05B9DA-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1A9686EB2F8D7C05B9DA-813FFB0E44, REQ-1A9686EB2F8D7C05B9DA-6D2BA34116 and existing verification identifiers TEST-1A9686EB2F8D7C05B9DA-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed compatible spatial plan, grants and snapshot → bounded authorized pairs.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [spatial_filter.contract.md](spatial_filter.contract.md) · [join.contract.md](join.contract.md).

### Normative behaviour and paired acceptance

**REQ-1A9686EB2F8D7C05B9DA-R153-01.** MUST bind permission and comparator before evaluating candidate relation

**TEST-1A9686EB2F8D7C05B9DA-R153-01 (NotRun; verifies REQ-1A9686EB2F8D7C05B9DA-R153-01).** NotRun: Request an exact overlap join between shapes with incompatible coordinate spaces; assert no geometry evaluation before refusal.

**REQ-1A9686EB2F8D7C05B9DA-R153-02.** MUST keep exact coverage distinct from declared approximate candidate mode

**TEST-1A9686EB2F8D7C05B9DA-R153-02 (NotRun; verifies REQ-1A9686EB2F8D7C05B9DA-R153-02).** NotRun: Omit a matching pair from index candidates; exact request cannot report normal complete join from that set.

### Applicability and remaining decisions

Spatial join execution, not coordinate registration or external provider activation.

**Open before D4:** Independent pair multiplicity and spatial coverage tests remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Require same qualified coordinate space and snapshot for both operand sets, including index refinement and occurrence multiplicity. Spatial candidates are not authoritative joined rows. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [49-audit-work-packages.md](../../../../docs/implementation/49-audit-work-packages.md) · [F78.md](../../../../docs/implementation/features/F78.md) · [RUST-CONTRACT-INDEX.md](../../../../docs/implementation/RUST-CONTRACT-INDEX.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-1A9686EB2F8D7C05B9DA-R193-01.** Require same qualified coordinate space and snapshot for both operand sets, including index refinement and occurrence multiplicity; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-1A9686EB2F8D7C05B9DA-R193-01 (NotRun; verifies REQ-1A9686EB2F8D7C05B9DA-R193-01).** Two equal-coordinate pairs from separate incompatible spaces refuse; same-space duplicate input occurrences remain separate where join semantics allow.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Spatial join exact predicate, multiplicity and shared snapshot profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-SP1-join-fixture: Bind exact two-role immutable fixture collections in same compatible declared planar context, run checked left-major exact nested-loop intersection, preserve occurrence identity and complete ordered output.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [43-geospatial-topology-and-spatial-joins.md](../../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-1A9686EB2F8D7C05B9DA-R196-01.** This execution/spatial_join role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-1A9686EB2F8D7C05B9DA-R196-01 (NotRun; verifies REQ-1A9686EB2F8D7C05B9DA-R196-01).** Touching corner yields both right matches for left key1, left key2 matches key10 only. Wrong context refuses before pair output; budget exhaustion after two matches returns no partial list. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-SP1-join-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/spatial_join.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-SP1-join-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1A9686EB2F8D7C05B9DA-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/spatial_join.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1A9686EB2F8D7C05B9DA-R197-01 (NotRun; verifies REQ-1A9686EB2F8D7C05B9DA-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/spatial_join.contract.md membership and scope QUERY-SP1-join-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Validate both complete declared roles and compatible exact Model space including empty sets, complete checked left-major nested loop with charged pair output. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-1A9686EB2F8D7C05B9DA-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-1A9686EB2F8D7C05B9DA-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
