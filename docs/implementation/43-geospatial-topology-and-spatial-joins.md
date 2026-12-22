---
document_id: "SDB-DOC-CA9BFA243E3F431D3D75"
title: "Geospatial geometry, topology and qualified spatial joins"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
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
requirement_ids: ["REQ-CA9BFA243E3F431D3D75-R196-01"]
test_ids: ["TEST-CA9BFA243E3F431D3D75-R196-01"]
referenced_requirement_ids: ["F41","F59","F68","F78"]
prior_document_sha256: "51f094570f94c9bf7a489a9d777f9ee7277b4e024bf8cc2db2f1714920a4900a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8e994b49351d46fca739add59089cd61dfe9cd44f5c996051c52ac06236a856c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-CA9BFA243E3F431D3D75-R196-01","test":"TEST-CA9BFA243E3F431D3D75-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-SP1-join-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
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


## Revision 196 — Candidate design closure

QUERY-SP1-join-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Two complete finite synthetic collections under one explicitly supplied fixture descriptor basis, each with unique typed Integer primary key, compatible required non-null planar Integer point/closed rectangle geometry. Narrow join exact INTERSECTS for rectangles or point/rectangle (both point/point additionally exact coordinate equality only when explicitly admitted). Bind both field uses and ordered projection/roles under fixture scope even empty. Validate supplied geometry and same space/axes/version before iteration; use checked ordered nested loops left key ascending then right key ascending, evaluate exact model predicate or coordinate equality no transform. Preserve one output occurrence per qualifying pair even when projected values coincide; no outer join, hidden rows, approximate index, limit, grouping or new geometry generator. Work counts both full source validation and every tested pair; avoid precomputing Cartesian volume unchecked; stage complete ordered result and charge exact copy backing. Return no result on unsupported geometry/capacity/refusal. No live provider, cross-tenant join or topology authority.

Select separate default-off query-sp1-join-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/spatial_join.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [spatial_join.contract.md](../../crates/samueldb-query/src/execution/spatial_join.contract.md).

**REQ-CA9BFA243E3F431D3D75-R196-01.** The selected QUERY-SP1-join-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-CA9BFA243E3F431D3D75-R196-01 (NotRun; verifies REQ-CA9BFA243E3F431D3D75-R196-01).** Left key1 point(2,2), key2 point(0,0); right key10 rect[0,0,2,2], key11 rect[2,2,3,3]. Ordered intersects pairs (1,10),(1,11),(2,10). Duplicate projection preserved. Incompatible right CRS or invalid box aborts no result. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-SP1-join-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
