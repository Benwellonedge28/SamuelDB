---
document_id: "SDB-DOC-3D343E75BB300AA946F5"
title: "Contract: crates/samueldb-query/src/execution/graph_match.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/graph_match.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/graph_match.contract.md"
implementation_path: "crates/samueldb-query/src/execution/graph_match.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3D343E75BB300AA946F5-R153-01","REQ-3D343E75BB300AA946F5-R153-02","REQ-3D343E75BB300AA946F5-R193-01","REQ-3D343E75BB300AA946F5-R196-01","REQ-3D343E75BB300AA946F5-R197-01"]
test_ids: ["TEST-3D343E75BB300AA946F5-C94C908085","TEST-3D343E75BB300AA946F5-BE83E8BDF5","TEST-3D343E75BB300AA946F5-R153-01","TEST-3D343E75BB300AA946F5-R153-02","TEST-3D343E75BB300AA946F5-R193-01","TEST-3D343E75BB300AA946F5-R196-01","TEST-3D343E75BB300AA946F5-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "a09c64de860ec3c8c43d5e744e87e0ad8bc374122d1ad131e330d7ddd66d7047"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e36361d3b7c544597dc6c3ba26024ecc87dcf770327d71830170b2e1a72b75b8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-3D343E75BB300AA946F5-BE83E8BDF5"],"verification":["TEST-3D343E75BB300AA946F5-BE83E8BDF5"]}}
paired_requirement_tests: [{"requirement":"REQ-3D343E75BB300AA946F5-R153-01","test":"TEST-3D343E75BB300AA946F5-R153-01","status":"NotRun"},{"requirement":"REQ-3D343E75BB300AA946F5-R153-02","test":"TEST-3D343E75BB300AA946F5-R153-02","status":"NotRun"},{"requirement":"REQ-3D343E75BB300AA946F5-R193-01","test":"TEST-3D343E75BB300AA946F5-R193-01","status":"NotRun"},{"requirement":"REQ-3D343E75BB300AA946F5-R196-01","test":"TEST-3D343E75BB300AA946F5-R196-01","status":"NotRun"},{"requirement":"REQ-3D343E75BB300AA946F5-R197-01","test":"TEST-3D343E75BB300AA946F5-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"G1 coherent graph view and exact edge/endpoint authorization"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-G1-edge-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-G1-edge-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-query/src/execution/graph_match.rs

**Proposed Safe Rust source; not implemented.** Owner: query. [SDL-G1 profile](../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Execute a bound one-edge pattern on an injected authorized, ordered graph view. Verify snapshot, endpoint visibility and exact property states, then buffer bounded output.

## Required acceptance
Hidden endpoints cannot appear as null rows. Parallel edges retain multiplicity; missing required endpoints fail rather than completing partial result.

## Exact recursive graph reachability (R074)

Maintain one-hop edge bag semantics independently of recursive reachability. A lowering may deduplicate authorized node identities only at the recursive operator, not silently collapse parallel edges or projections in one-hop matching.

## Query semantics and completion (R080)

One authorized self-loop is one edge occurrence with both aliases independently bound. Hidden endpoint cannot synthesize a NULL alias and verified integrity failure is not policy omission. Two parallel distinct edge IDs preserve occurrence count even with equal projections.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input PinnedGraphRead and BoundOneEdgePattern; output authorized qualifying edge occurrences in registered order. Enumerate exact directed eligible edges, validate each endpoint under the same view, bind predicate and projection, and retain multiplicity through the result cap. Close owned adjacency cursor on refusal. Fixture: two parallel edges with equal projection yield two rows; a physically missing required endpoint is not a successful synthetic NULL row.

## Paired interface R090 · C10

[Integration rule C10](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c10) · [Counterpart](../../../../crates/samueldb-query/src/execution/recursive.contract.md).

C10 controlling reference for execution/recursive. One-hop traversal regards authorized directed edge identities as occurrences, verifies endpoint view and preserves parallel edges; optional closure may reuse only compatible full adjacency/cover, not already limited visible projection. Fixture: two parallel edges produce two matches; partial one-hop LIMIT is not complete adjacency for recursion.

## Paired interface R093 · Q25

[Integration rule Q25](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q25) · [Counterpart](../../../../crates/samueldb-query/src/language/graph/mod.contract.md).

Q25 consumer of directed bound pattern. Match one authorized occurrence per verified edge identity at bound cut, respecting endpoint checks even when projection omits them. Fixture: two parallel approved edges produce two output occurrences; denied endpoint gives no synthetic placeholder or hidden count.

## Implementation acceptance R096-QUERY-15

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C15 self-loop is one occurrence. In qualified local SDL-G1, graph has approved node A and approved directed edge e A→A, both alias roles visible; exactly one edge match is expected even with equal endpoint identities. Replace endpoint coverage with authenticated-but-unqualified view or remove required same-cut proof; never synthesize NULL endpoint. Distinguish policy nonvisibility from integrity failure without leaking hidden IDs; record private edge occurrence/cut proof.

## End-to-end schedule R100-Q02-3

[Implementation schedule Q02](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q02) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#end-to-end-schedule-r100-q02-1) · [Step 2](../../../../crates/samueldb-query/src/language/graph/mod.contract.md#end-to-end-schedule-r100-q02-2). Documentary acceptance only; not executed.

Q02 role 3. At one verified pinned cut, return two approved occurrences, keep denied endpoint excluded without synthetic null/count, then apply live publication fence. Control physically missing required endpoint/proof refuses bounded completion; close adjacency cursor and discard staged rows. Evidence ties authorized stable edge occurrences and directed role cover to exact cut.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For opt-in SDL-G1 log exact approved edge occurrence IDs against directed roles and authorized pinned cut. Independently enumerate the fixture's parallel authorized edges, retaining two equal projections but excluding any denied endpoint. Failure if an unavailable mandatory endpoint proof becomes a match, successful synthetic NULL row, leaked diagnostic count, or a complete partial bag.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use the already admitted model graph view, ordered endpoint/edge handles and pinned scope, not direct index/storage/graph mutation implementation. Verify direction and complete authorized endpoints per occurrence, apply bound predicate and stage ordered bounded result for executor. Missing mandatory endpoint or unavailable adjacency proof refuses full output; do not synthesize NULLs or turn denied graph edge counts into diagnostic or empty claim.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Two authorized parallel edges under complete same-cut view remain two occurrences; a policy-hidden endpoint is excluded before user operators. Missing mandatory authoritative endpoint evidence is instead typed integrity/scope refusal with no synthetic NULL or complete partial bag. Close owned graph cursor on failure and allow only independently qualified exact-cut re-read, without revealing hidden endpoint identities or counts in diagnostic.

## Master clause reconciliation R120 M09-022

[Pinned master clause M09-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L386-L386) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-022). Reviewed-partial; design only, runtime NotRun.

Preserve edge occurrence identity and orientation through endpoint binding and result projection, independently of displayed property equality. For self-loops bind both alias roles to their shared node while retaining one edge occurrence; do not infer two because both endpoint positions are visited. Complete the bounded authorized result only after exact edge and endpoint proof roles agree at one cut.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later separately gated SDL-G1 one-edge local graph exact read, not G1-V primary-key relation/KV. Require authorized endpoints, directed edge proof, parallel duplicate occurrence/missing required endpoint controls and complete private release. While gated no graph dispatch, implied recursion or synthetic NULL for hidden endpoint; separately requalify all expanded traversal shapes.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use model-owned authorized graph read evidence and immutable typed bound roles supplied by query, not direct graph store or graph-specific policy subsystem. Query produces private one-hop occurrences, model retains edge/node semantics and transaction/catalog retain state effects. Wrong scope or mandatory missing endpoint proof blocks completed release and no synthetic alias or provider count may leak.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For opt-in SDL-G1 use directed e1,e2 A→B with same projected properties and e3 A→C with policy-hidden C. Independent authorized edge enumeration produces exactly two authorized occurrences, no NULL stand-in or denied counts. Reviewer records scoped edge/role cover and delivered occurrence multiplicity plus mandatory-missing-endpoint refusal; private fixture IDs stay synthetic and provenance retained only as authorized.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-018 · GraphPropertyState](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-018)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L59: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L79: Dependency and authority boundary R127 | Review section |
| Requirements | L9: literal candidate | Review context |
| Invariants | L41: literal candidate | Review context |
| Dependencies | L55: Build prerequisites and handoff R111 | Review section |
| Data model | L41: literal candidate | Review context |
| Interfaces | L19: Implementation handoff R087 | Review section |
| Behaviour | L23: literal candidate | Review context |
| Integration | L19: Implementation handoff R087 | Review section |
| Concurrency | L6: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L63: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L61: Failure decisions R113 | Review section |
| Recovery | L61: Failure decisions R113 | Review section |
| Serialization | L93: literal candidate | Review context |
| Compatibility | L73: Release qualification relevance R125 | Review section |
| Observability | L49: Implementation sign-off evidence R103 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-3D343E75BB300AA946F5-C94C908085 | 49 | evidence_group |
| TEST-3D343E75BB300AA946F5-BE83E8BDF5 | 85 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R087; L24: Input PinnedGraphRead and BoundOneEdgePattern; output authorized qualifying edge occurrences in registered order. Enumerate exact directed eligible edges, validate each endpoint under the same view, bind predicate and projection, and retain multiplicity through the result cap. Close owned adjacency cursor on refusal. Fixture: two parallel edges with equal projection yield two rows; a physically missing required endpoint is not a successful synthetic NULL row. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L80–85, Dependency and authority boundary R127; L84: Use model-owned authorized graph read evidence and immutable typed bound roles supplied by query, not direct graph store or graph-specific policy subsystem. Query produces private one-hop occurrences, model retains edge/node semantics and transaction/catalog retain state effects. Wrong scope or mandatory missing endpoint proof blocks completed release and no synthetic alias or provider count may leak.; existing IDs TEST-3D343E75BB300AA946F5-BE83E8BDF5 | Review applicability and completeness |
| Failure/recovery | L62–67, Failure decisions R113; L66: Two authorized parallel edges under complete same-cut view remain two occurrences; a policy-hidden endpoint is excluded before user operators. Missing mandatory authoritative endpoint evidence is instead typed integrity/scope refusal with no synthetic NULL or complete partial bag. Close owned graph cursor on failure and allow only independently qualified exact-cut re-read, without revealing hidden endpoint identities or counts in diagnostic. | Review applicability and completeness |
| Acceptance evidence | L86–91, Implementation evidence packet R132; L90: For opt-in SDL-G1 use directed e1,e2 A→B with same projected properties and e3 A→C with policy-hidden C. Independent authorized edge enumeration produces exactly two authorized occurrences, no NULL stand-in or denied counts. Reviewer records scoped edge/role cover and delivered occurrence multiplicity plus mandatory-missing-endpoint refusal; private fixture IDs stay synthetic and provenance retained only as authorized.; existing IDs TEST-3D343E75BB300AA946F5-BE83E8BDF5 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bound one-edge pattern plus scoped ordered graph view → private bounded edge occurrence bag.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [recursive.contract.md](recursive.contract.md) · [mod.contract.md](../language/graph/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-3D343E75BB300AA946F5-R153-01.** MUST retain distinct parallel edge occurrences and bind both aliases without collapsing them

**TEST-3D343E75BB300AA946F5-R153-01 (NotRun; verifies REQ-3D343E75BB300AA946F5-R153-01).** NotRun: Supply two authorized parallel edges e1/e2 with identical properties and endpoint keys; project equal values twice.

**REQ-3D343E75BB300AA946F5-R153-02.** MUST reject malformed required endpoint evidence without turning it into policy omission or NULL alias

**TEST-3D343E75BB300AA946F5-R153-02 (NotRun; verifies REQ-3D343E75BB300AA946F5-R153-02).** NotRun: Supply edge to absent required vertex under claimed complete cut; assert integrity failure, no synthesized row or ordinary completion.

### Applicability and remaining decisions

Qualified one-hop matching, not recursive reachability or owner topology mutation.

**Open before D4:** Exact graph provider and independent edge bag oracle remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Evaluate each directed edge with exact endpoint version evidence in same view; preserve parallel edge identities and multiplicity. Hidden endpoints are not represented by synthetic null rows. Buffer qualified projections privately. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [120-sdl-g1-property-graph-profile.md](../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-3D343E75BB300AA946F5-R193-01.** Evaluate each directed edge with exact endpoint version evidence in same view; preserve parallel edge identities and multiplicity; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-3D343E75BB300AA946F5-R193-01 (NotRun; verifies REQ-3D343E75BB300AA946F5-R193-01).** Two parallel A→B edges produce two matches; edge to inaccessible C emits no synthetic row; corrupt required endpoint triggers failure.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** G1 coherent graph view and exact edge/endpoint authorization.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-G1-edge-fixture: Verify admitted exact complete synthetic edge/endpoint extent and selected one-edge role bindings; visit typed EdgeID order and evaluate exact field equality then apply cap. Return duplicate-preserving ordered projection with explicit presence tags.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [122-sdl-g1-reference-execution-and-interop.md](../../../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](../language/graph/mod.contract.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**REQ-3D343E75BB300AA946F5-R196-01.** This execution/graph_match role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-3D343E75BB300AA946F5-R196-01 (NotRun; verifies REQ-3D343E75BB300AA946F5-R196-01).** Independent e01/e02 A→B produce two equal projected rows, cap1 returns e01 occurrence; no null placeholder for a malformed endpoint. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-G1-edge-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/graph_match.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-G1-edge-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3D343E75BB300AA946F5-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/graph_match.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3D343E75BB300AA946F5-R197-01 (NotRun; verifies REQ-3D343E75BB300AA946F5-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/graph_match.contract.md membership and scope QUERY-G1-edge-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Validate whole graph using Model incidence owner and exact independent IDs; resolve three roles, validate typed provided edge property states, ordered distinct occurrence output. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-3D343E75BB300AA946F5-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-3D343E75BB300AA946F5-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
