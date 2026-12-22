---
document_id: "SDB-DOC-E218EEA9DA110F003A20"
title: "Canonical polygon, tensor shapes and retrieval recall"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/324-r048-specialty-model-contract"
contract_level: 3
design_path: "docs/implementation/324-r048-specialty-model-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F08","F41","F42","F43","F78","F84"]
prior_document_sha256: "c01e2d4fc94f8cd0f79116e0100ac1852e882e36c36eb8902874d39b85da501d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a1de541a96edf72a34d694a8e00f7ede5639d9eabdfd00821b398d98ef96447e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Canonical polygon, tensor shapes and retrieval recall

**Revision 048 candidate · F08/F41/F42/F43/F78/F84.** Refines [geospatial topology](43-geospatial-topology-and-spatial-joins.md), [tensor shape design](master-subdesigns/M09-tensor-and-sparse-vector.md), [candidate qualification](134-sdl-vector-candidate-index-and-qualification.md), and [multimodal ANN](300-p093-approximate-crossmodal-retrieval.md).

## POLY1 planar exact boundaries

Admit exact planar rings under one pinned CRS and axis order. Constructors may remove one closing vertex equal to the first; strict canonical decoding rejects redundant closure. Require at least three distinct vertices, no repeated vertices, no nonadjacent intersections, and nonzero exact signed area. Normalize exterior counterclockwise and holes clockwise; rotate to numerically lexical smallest (x,y), sort holes by canonical ring bytes. Holes lie strictly inside, neither touch nor overlap each other or exterior, and do not nest. Boundary points, including interior ring boundaries, intersect and are covered but are not contained; points strictly in a hole have none of these relations. Resource exhaustion refuses without approximate semantics. Reversed or rotated input gives identical canonical bytes; collinear ring or hole touching outer wall fails.

## SHAPE1 constrained exact axes

Admit nonnegative exact integer dimensions, stable catalog SymbolIDs, equality, and closed range constraints scoped to one pinned descriptor and context. Unify equality components and intersect their ranges before allocation. Resolve assignments only from explicit bound values or singleton ranges; disagreeing assignments, empty intersections and out-of-range values are InvalidShape. Other unbound symbols may remain as inert metadata but prevent materialization; do not infer from element count, product zero or broadcasting. Count after resolution under checked resource policy; rank-zero scalar differs from resolved zero-sized tensor. Fixture: N=M, N∈[2,5], M∈[4,8] leaves [4,5] unresolved; N=4 assigns both, N=3 refuses. [0,N] cannot be used to avoid clearing the symbolic binding requirement.

## ANNQUAL1 short exact oracles

For k>0 under a pinned metric, visibility cohort, exact frontier and deterministic stable-ID tie order, define R as unique exact authorized top≤k; A is authorized approximate top≤k after deduplication, current scope check and exact rerank. For nonempty R score exact Rational |A∩R|/|R|. Empty R is separately counted and excluded; unknown scope, incomplete reference, timeout or incompatible metrics invalidate measurement, not silently remove a bad sample. Publish exact macro mean over defined samples (Unknown if none); it is cohort evidence, not a guarantee of individual recall. With k=5, R=[a,b] and A=[a], recall=1/2, and a second perfect sample yields macro recall 3/4.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L11: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L15: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L15: literal candidate | Review context |
| Testing | L13: ANNQUAL1 short exact oracles | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L11: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
