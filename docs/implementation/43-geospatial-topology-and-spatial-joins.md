---
document_id: "SDB-DOC-CA9BFA243E3F431D3D75"
title: "Geospatial geometry, topology and qualified spatial joins"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/43-geospatial-topology-and-spatial-joins"
contract_level: 3
design_path: "docs/implementation/43-geospatial-topology-and-spatial-joins.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F41","F59","F68","F78"]
prior_document_sha256: "51f094570f94c9bf7a489a9d777f9ee7277b4e024bf8cc2db2f1714920a4900a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "99cd12a10770513bc8718c63b629ed28c40b250809471930ad4f0b423aec9ebe"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Geospatial geometry, topology and qualified spatial joins

**Revision 078:** [Exact planar segments](../../crates/samueldb-model/src/spatial/geometry.contract.md) distinguish geometric intersections from independently admitted topology.

**Revision 048:** [Scoped design refinement](324-r048-specialty-model-contract.md); this takes precedence for its named first profiles only.
**F78; G6 after F41/F59/F68.** The prior spatial profile admits same-CRS points and bounding boxes. Add lines/polygons, relationship topology and explicit spatial joins. See [PostGIS geometry intersection semantics](https://postgis.net/docs/ST_Intersects.html) and [topology reference](https://postgis.net/docs/Topology.html) as comparison inputs, not compatibility claims.
 
GeometryDescriptor = CRS ID and version, axis order, dimensions, coordinate/numeric context, planar/geodesic class and empty/invalid policy. V1 reference supports finite points, lines, simple validated polygons/holes in planar 2D same CRS, no implicit projection. Validate ring closure, nonzero simple oriented rings (normalize representation without changing geometry), no unintended self-crossing or holes outside outer ring; report Unsupported for profiles requiring robust behavior not qualified. Geography/ellipsoid metric optional later with named engine/version, coverage and precision/error tolerance. Explicit CRS transform records source/target, axis mapping, transformation pipeline/grid version and qualified tolerance; never assume x/y vs lat/lon. Geospatial indexes provide conservative candidates via extents; exact predicate/refinement is authoritative. Inclusive intersects covers boundary touch; contains/covers distinguish boundary explicitly; disjoint case complement only inside same valid input model. Guard invalid, empty and degenerate geometry behavior with explicit typed results. Stable spatial joins use authorized snapshots, no direct index bypass. For planar reference use robust exact orientation/rounding context where needed; geodesic distance never mislabeled as planar or universally exact.
 
Topology edges and nodes use shared constraint/catalog layer, directed adjacency and typed references with scope. Splits/merges are ordinary atomic scoped transactions with explicit geometry validity and affected-edge graph; temporal joins can combine qualified overlapping valid intervals. Place bounds around complexity, candidate count and exact arithmetic. Spatial indexing/query never drops precision for performance. Provenance and exact geometry/CRS metadata survive archive or report not lossless.
 
**C-78:** touching boundary vs strictly inside, polygon holes and self-crossing rejection, exact join parity with full scan, mismatched CRS/axis or units fail, geographic antimeridian/geodesic unsupported until alternate profile, edge split leaves connected topological relations after crash, denied counterpart not disclosed by bounding boxes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L8: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L8: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L8: literal candidate | Review context |
| Errors | L8: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L6: literal candidate | Review context |
| Observability | L8: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L8: literal candidate | Review context |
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
