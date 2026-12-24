---
document_id: "SDB-DOC-7E7A57759B5A48F853DC"
title: "Contract: crates/samueldb-query/src/execution/spatial_filter.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/spatial_filter.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/spatial_filter.contract.md"
implementation_path: "crates/samueldb-query/src/execution/spatial_filter.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7E7A57759B5A48F853DC-R153-01","REQ-7E7A57759B5A48F853DC-R153-02","REQ-7E7A57759B5A48F853DC-R193-01","REQ-7E7A57759B5A48F853DC-R196-01","REQ-7E7A57759B5A48F853DC-R197-01"]
test_ids: ["TEST-7E7A57759B5A48F853DC-5C612D50EF","TEST-7E7A57759B5A48F853DC-F9947EFA6D","TEST-7E7A57759B5A48F853DC-R153-01","TEST-7E7A57759B5A48F853DC-R153-02","TEST-7E7A57759B5A48F853DC-R193-01","TEST-7E7A57759B5A48F853DC-R196-01","TEST-7E7A57759B5A48F853DC-R197-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "9b24dcce28137cf276b1ca41491af41b422008390fd677177bc7e60f069c6bde"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5f6dbbccd1fe3a9ec54b654f5f1600505811619f9c64cf7adf83d981af301a2f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-7E7A57759B5A48F853DC-F9947EFA6D"],"verification":["TEST-7E7A57759B5A48F853DC-F9947EFA6D"]}}
paired_requirement_tests: [{"requirement":"REQ-7E7A57759B5A48F853DC-R153-01","test":"TEST-7E7A57759B5A48F853DC-R153-01","status":"NotRun"},{"requirement":"REQ-7E7A57759B5A48F853DC-R153-02","test":"TEST-7E7A57759B5A48F853DC-R153-02","status":"NotRun"},{"requirement":"REQ-7E7A57759B5A48F853DC-R193-01","test":"TEST-7E7A57759B5A48F853DC-R193-01","status":"NotRun"},{"requirement":"REQ-7E7A57759B5A48F853DC-R196-01","test":"TEST-7E7A57759B5A48F853DC-R196-01","status":"NotRun"},{"requirement":"REQ-7E7A57759B5A48F853DC-R197-01","test":"TEST-7E7A57759B5A48F853DC-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"SP1 exact geometry/provider and full release fence"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-SP1-filter-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-SP1-filter-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-query/src/execution/spatial_filter.rs

**Proposed Safe Rust source; not implemented.** Owner: query. [SDL-SP1](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Validate bound scoped geometry and exact space/axes, evaluate closed-bound predicates and residual, then publish ordered complete results under cap.

## Required acceptance
Corner/edge equality, wrong CRS, unauthorized geometry and index coverage failure match independent oracle or typed refusal.

## Query semantics and completion (R080)

Closed SDL-SP1 boxes [0,2]×[0,2] and [2,3]×[2,3] intersect at (2,2). An index candidate is not an exact residual result. Wrong axis or space edition refuses during binding even with LIMIT 0.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-132](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-132).

On optional spatial candidate adaptation qualify boundary closure and axis agreement, then preserve authoritative residual/policy checks. A closed query touching a shape at (1,1) cannot use an open-bound delegation as its complete candidate source because that would drop the boundary hit.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ExactPlanarRectangle, AdmittedGeometryRole and AuthenticatedCandidateSource; output exact authorized closed-predicate matches. Verify comparator/coordinate space and conservative cover, apply exact predicate and residual on eligible records, then fence release. Invalid shape or proof drops result and cursor. Fixture: rectangles touching at (2,2) intersect; swapped axis labels on same bytes refuse before matching.

## Paired interface R091 · J10

[Integration rule J10](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j10) · [Counterpart](../../../../crates/samueldb-index-spatial/src/lib.contract.md).

J10 consumer of spatial index evidence. Match qualified same-cut conservative cover and compare exact authorized predicates locally before result release. Missing cover requires qualified reference or explicit refusal. Fixture: bounding box hit may fail exact residual; exact closed contact can match and is not dropped under a closed query.

## Implementation acceptance R097-QUERY-14

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D14 closed boundary with zero-limit control. Qualified local SDL-SP1 authorized closed box [0,2]×[0,2] retains point (2,2) after exact residual. Swap to mismatching reference-axis role and use LIMIT 0; still reject at binding before scan rather than report successful empty. Record bound axes/space profile, typed result and zero seeks for refusal, close positive cursor normally.

## End-to-end schedule R099-Q05-3

[Implementation schedule Q05](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q05) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#end-to-end-schedule-r099-q05-1) · [Step 2](../../../../crates/samueldb-index-spatial/src/lib.contract.md#end-to-end-schedule-r099-q05-2). Documentary acceptance only; not executed.

Q05/3 true residual and complete release. Re-evaluate exact authorized predicate over same pinned coverage. Boundary point (2,2) can match, while unresolved proof forces qualified exact reference or refusal without rows. Current gate discards staged output on revoked policy. Capture coordinate descriptor, coverage and completed output identity without exposing denied geometry.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Under optional SDL-SP1 capture exact declared space/axes, authorized coverage, filter result and publisher state for closed [0,2]×[0,2] and point (2,2). Compare using independent exact inequalities, with no approximate epsilon. Control same payload under wrong axis role, invalid coverage and live revocation: result must not appear as complete or unproved empty; publication under stale evidence blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use qualified model geometry and authorized provider candidates only under exact matching reference-space roles and conservative same-cut coverage evidence. Recheck exact predicate and residual privately, then transfer complete typed outcome to ordinary executor gate. Unknown CRS/extent or no proven cover prevents candidate exclusion; same-cut authorized reference or refusal only, never direct spatial runtime dependency or silent reprojection.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Correct authorized exact planar descriptor and full cover may release point (2,2) for closed rectangle [0,2]×[0,2]. Same visible coordinates under wrong axes or an unproved required stripe cannot complete empty or approximate. Query discards residual/candidate scratch and may retry only with independent same-cut exact reference authority or corrected typed bind, not implicit reprojection or open-bound substitution.

## Master clause reconciliation R120 M16-015

[Pinned master clause M16-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L891-L891) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m16-015). Reviewed-partial; design only, runtime NotRun.

For a separately qualified scientific/spatial access candidate, require exact coordinate-system and typed measurement role, versioned unit/axes, immutable source coverage and conservative spatial summary before using it for exclusion. A field exchanging matching raw bounds across two scientific descriptors is incomparable without qualified conversion; local predicate correct for another reference does not permit candidate suppression.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later exact SDL-SP1 local planar profile. G1-V scalar values do not qualify shapes, CRS or spatial provider access. Need typed axis/space, exact closed-boundary oracle, complete covered candidate/refinement evidence plus release gate. While gated refuse spatial predicates with explicit unavailable, not axis coercion, open-bound approximation or unqualified index pruning.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Bind exact typed geometry under model/numeric/security interfaces and use conservative derived evidence only through admitted index/read port. Do not link GIS kernel/provider or transformation backend to rescue unsupported input. Query exact residual and release gate own result; wrong reference space, incomplete coverage or unsupported boundary semantics blocks candidate suppression or forces separate qualified reference.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For optional SDL-SP1 closed intersects at exact planar query [0,2]×[0,2], test boundary point (2,2), outside point (3,3), and same bytes under wrong axis order/version. Exact inequality oracle retains boundary, excludes outside, and refuses context mismatch before scan. Retain descriptor role, candidate/authoritative distinction and actual result/gated release; include no use of epsilon or ambient coordinate transform.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L79: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R129 | Review section |
| Requirements | L15: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L49: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R111 | Review section |
| Data model | L9: literal candidate | Review context |
| Interfaces | L21: Implementation handoff R087 | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L21: Implementation handoff R087 | Review section |
| Concurrency | L25: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L59: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L57: Failure decisions R113 | Review section |
| Recovery | L57: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L69: Release qualification relevance R125 | Review section |
| Observability | L45: Implementation sign-off evidence R103 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L15: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-7E7A57759B5A48F853DC-5C612D50EF | 45 | evidence_group |
| TEST-7E7A57759B5A48F853DC-F9947EFA6D | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R087; L26: Input ExactPlanarRectangle, AdmittedGeometryRole and AuthenticatedCandidateSource; output exact authorized closed-predicate matches. Verify comparator/coordinate space and conservative cover, apply exact predicate and residual on eligible records, then fence release. Invalid shape or proof drops result and cursor. Fixture: rectangles touching at (2,2) intersect; swapped axis labels on same bytes refuse before matching. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R129; L80: Bind exact typed geometry under model/numeric/security interfaces and use conservative derived evidence only through admitted index/read port. Do not link GIS kernel/provider or transformation backend to rescue unsupported input. Query exact residual and release gate own result; wrong reference space, incomplete coverage or unsupported boundary semantics blocks candidate suppression or forces separate qualified reference.; existing IDs TEST-7E7A57759B5A48F853DC-F9947EFA6D | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R113; L62: Correct authorized exact planar descriptor and full cover may release point (2,2) for closed rectangle [0,2]×[0,2]. Same visible coordinates under wrong axes or an unproved required stripe cannot complete empty or approximate. Query discards residual/candidate scratch and may retry only with independent same-cut exact reference authority or corrected typed bind, not implicit reprojection or open-bound substitution. | Review applicability and completeness |
| Acceptance evidence | L82–88, Implementation evidence packet R132; L86: For optional SDL-SP1 closed intersects at exact planar query [0,2]×[0,2], test boundary point (2,2), outside point (3,3), and same bytes under wrong axis order/version. Exact inequality oracle retains boundary, excludes outside, and refuses context mismatch before scan. Retain descriptor role, candidate/authoritative distinction and actual result/gated release; include no use of epsilon or ambient coordinate transform.; existing IDs TEST-7E7A57759B5A48F853DC-F9947EFA6D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized bound geometry and exact spatial coordinate descriptor → complete filtered rows.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [spatial_join.contract.md](spatial_join.contract.md) · [policy_barrier.contract.md](policy_barrier.contract.md).

### Normative behaviour and paired acceptance

**REQ-7E7A57759B5A48F853DC-R153-01.** MUST preserve closed-bound equality and exact coordinate identity

**TEST-7E7A57759B5A48F853DC-R153-01 (NotRun; verifies REQ-7E7A57759B5A48F853DC-R153-01).** NotRun: For box [0,2]×[0,2] test point (2,2) and (3,2); include corner and exclude outside; repeat different CRS with same coordinates and refuse.

**REQ-7E7A57759B5A48F853DC-R153-02.** MUST verify candidate cover rather than treating index absence as exclusion

**TEST-7E7A57759B5A48F853DC-R153-02 (NotRun; verifies REQ-7E7A57759B5A48F853DC-R153-02).** NotRun: Provider omits an authorized inside point; assert incomplete cover prevents ordinary exact result.

### Applicability and remaining decisions

Qualified exact spatial filtering, not CRS inference, provider storage or geometric authority definitions.

**Open before D4:** Independent exact geometry/provider oracle remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind exact predicate and closed geometry comparator up front; use verified scope and candidate coverage before refining. No hidden row or invalid geometry may appear as absent/false purely due to provider omission. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

**REQ-7E7A57759B5A48F853DC-R193-01.** Bind exact predicate and closed geometry comparator up front; use verified scope and candidate coverage before refining; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-7E7A57759B5A48F853DC-R193-01 (NotRun; verifies REQ-7E7A57759B5A48F853DC-R193-01).** Point on corner matches closed box; wrong-space geometry and missing candidate-tail proof cannot produce complete ordered output.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** SP1 exact geometry/provider and full release fence.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-SP1-filter-fixture: Evaluate approved exact geometry helper over complete supplied sorted fixture with required shape validation and optional scalar equality residual; cap after both predicates.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [146-sdl-sp1-predicates-order-and-absence.md](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-7E7A57759B5A48F853DC-R196-01.** This execution/spatial_filter role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-7E7A57759B5A48F853DC-R196-01 (NotRun; verifies REQ-7E7A57759B5A48F853DC-R196-01).** Same-space point and touching rectangle match intersection, only point contained; disjoint row omitted; wrong space/unknown coverage refuses instead of false. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-SP1-filter-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/spatial_filter.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-SP1-filter-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-7E7A57759B5A48F853DC-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/spatial_filter.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-7E7A57759B5A48F853DC-R197-01 (NotRun; verifies REQ-7E7A57759B5A48F853DC-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/spatial_filter.contract.md membership and scope QUERY-SP1-filter-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Use Model planar inclusive geometry helper, exact row identity inventory, typed residual and post-filter cap; all geometries checked. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-7E7A57759B5A48F853DC-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-7E7A57759B5A48F853DC-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
