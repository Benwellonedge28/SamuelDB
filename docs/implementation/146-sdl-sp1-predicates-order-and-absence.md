---
document_id: "SDB-DOC-4DC5B52CF32B0163C02A"
title: "SDL-SP1 exact boundary predicates and results"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/146-sdl-sp1-predicates-order-and-absence"
contract_level: 3
design_path: "docs/implementation/146-sdl-sp1-predicates-order-and-absence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "98c779d9b281da493c12584f50df30808a44c89a6ab45acac09a82bf6e3934e7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "abc0ce5a7caa853de9be6bfad877857ac4e666274118fd3f0ac509a169db30b8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-SP1 exact boundary predicates and results

Points and rectangle bounds use exact authored scalar comparisons in one planar axis/unit domain. No epsilon, box widening for non-index evaluation, tolerance-based “touch” or float projection. An initial rectangle can be expressed symbolically as the product of two closed intervals. A point is a singleton inside this predicate math, not a degenerate Rectangle encoded by setting min=max.

| Case | Exact predicate |
|---|---|
| Point INTERSECTS query rectangle | xmin ≤ x ≤ xmax and ymin ≤ y ≤ ymax. Boundary counts as intersection. |
| Rectangle INTERSECTS query rectangle | On each axis, max(lower bounds) ≤ min(upper bounds); require both axes. Shared borders and corners count, even without positive overlap area. |
| Point CONTAINED_CLOSED query rectangle | Same inclusion predicate as Point INTERSECTS; on-boundary point qualifies. |
| Rectangle CONTAINED_CLOSED query rectangle | Both stored intervals lie inside the corresponding closed query intervals; inclusive for exact equality/shared border. A rectangle merely touching from outside does not satisfy containment. |

All comparisons consume exact numeric comparator/shape grants; the predicate itself need not subtract or multiply huge coordinates. [PostGIS ST_Intersects](https://postgis.net/docs/ST_Intersects.html) is precedent for geometry intersection meaning at least one common point. `CONTAINED_CLOSED` is an explicit native name for this restricted predicate, not general OGC WITHIN/TOUCHES behavior. No geodesic semantics or area/distance computation.

## Reference evaluation

1. Resolve object, geometry field, projection and residual fields by authorized IDs in a pinned snapshot. Scope-check right to use geometry predicate, order keys and each returned field. For a denied field do not reveal that it exists. Unsupported rights transformations, incomplete authorized visibility or stale scope are a refusal; do not substitute Null or false predicate for access denial.
2. Validate typed query rectangle, immutable descriptor and provider before scanning. For eligible stored rows validate geometry domain, type, reference space and bounds exactly. Corrupt/ambiguous required spatial rows encountered on the authoritative execution path are integrity failures, not false/no-match, automatically swapped coordinates, coerced empty shapes or zero area.
3. Walk authoritative rows in ascending typed primary key, test the exact spatial predicate then optional residual using SDL’s typed filter. Only TRUE passes. LIMIT restricts output after both filters, not rows scanned, not a promise to stop candidate verification at an unsafe boundary. Complete eligible coverage is required through the chosen stopping point; clean EOF is distinct from unavailable coverage. Never use bounding candidates as final results unchecked.
4. Private buffered projection publishes only on complete permitted outcome; budget, invalid read, cancel or scope change before that point returns no ordinary partial rows. Result indicates exact predicate/space version and scoped snapshot evidence, not an assertion about world coordinates, pre-snapshot history or unrequested shapes. No mutations or geometry writes.

Seams: [geometry](../../crates/samueldb-model/src/spatial/geometry.contract.md), [coordinate domain](../../crates/samueldb-model/src/spatial/coordinate.contract.md) and [query validation](../../crates/samueldb-query/src/validation.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L1: SDL-SP1 exact boundary predicates and results | Review section |
| Requirements | L17: literal candidate | Review context |
| Invariants | L18: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L16: literal candidate | Review context |
| Interfaces | L18: literal candidate | Review context |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L19: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L16: literal candidate | Review context |
| Recovery | L19: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L16: literal candidate | Review context |
| Observability | L19: literal candidate | Review context |
| Testing | L18: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L19: literal candidate | Review context |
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
