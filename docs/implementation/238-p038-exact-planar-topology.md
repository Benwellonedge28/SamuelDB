---
document_id: "SDB-DOC-6318F1C5007CFE462BE1"
title: "P038: exact planar topology and transactional adjacency"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/238-p038-exact-planar-topology"
contract_level: 3
design_path: "docs/implementation/238-p038-exact-planar-topology.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6318F1C5007CFE462BE1-R196-01"]
test_ids: ["TEST-6318F1C5007CFE462BE1-R196-01"]
referenced_requirement_ids: ["F41","P038"]
prior_document_sha256: "b11d5be739d7d8d57724561e932341357c7b9c353354f34f0a201ef86ea2e6e4"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a4cfbd38d2d0e80000f424c75292b1bc243a4e4508a25b8b56b937c779f1f8c4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-6318F1C5007CFE462BE1-R196-01","test":"TEST-6318F1C5007CFE462BE1-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-SP-NODE1-split-proposal-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
---

# P038: exact planar topology and transactional adjacency

**F41 candidate.** Bind exact coordinate type, finite planar CRS/version and axis order, authorized topology IDs and pinned cut. Admit straight segments/simple closed polygon rings; reject degenerate edges, self-crossing, ambiguous rings/holes, unsupported curves and incompatible CRS. Specify outer/hole roles so orientation does not silently invert interior; boundary is distinct from strict interior. Empty typed geometry differs from invalid geometry.

Use exact rational determinant orientation, bounding intervals and segment intersection; explicit on-segment test precedes ray parity classification, with half-open vertical crossings to count shared vertex once. Holes subtract interior but do not erase boundary. Conservative index candidates cannot authorize a face or substitute for exact proof. Splitting a shared edge stages both faces, edge identities and adjacency changes; require qualified scoped dependency closure and revalidate all affected topology constraints before atomic transaction. No silent rescaling, floating epsilon, projection or approximate fallback.

Fixtures: polygons touching at boundary intersect without interior overlap; point in hole is not covered; boundary point follows declared closed-cover rule; crash around shared edge split yields old or complete new topology. Denied neighbors cannot leak via extent counts.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L5: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L3: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L3: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L5: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Positive exact pure shared-edge interior split candidate only, narrow axis-aligned nondegenerate Integer planar segment A→C in one supplied compatible declared space/version/axes/unit and exact supplied complete incident face occurrence set. Geometry owner spatial/topology independently validates B strictly interior: horizontal A.y=C.y=B.y and min(A.x,C.x)<B.x<max(A.x,C.x); vertical symmetric; rejects diagonal/unsupported orientation, endpoint, different CRS or malformed adjacency. Verify target edge and endpoint IDs, supplied split node B identity and two distinct new edge fixture IDs do not alias existing IDs; actual owner-issued IDs remain transaction concern. Each supplied ordered incident face is closed under directed edge sequence: every edge's end equals next start identity including wrap; check exactly one occurrence of original edge per admitted face with orientation Forward or Reverse and matched face generation. Required actual complete dependency closure is not proven from inert fixture; this branch validates only supplied complete known fixture. Build orientation-specific incidence evidence in spatial/topology; spatial_topology mutation adapter consumes that proof privately and stages replacement A→B,B→C for forward face; reverse incidence traverses C→B,B→A with same edge identities reversed (no new reverse ID). Preserve unrelated occurrences and original face sequence order. Checked full candidate allocation/edge references, revalidate candidate face closure before returning all-or-nothing proposal. Do not mutate original faces/provider/index or publish; no general polygon interior proof, arbitrary noding, automatic catalog identity, topology authority duplication or atomic transaction effect. Real affected-edge/face completeness, permission and epoch CAS remain independent qualified owner gates.

Select separate default-off model-sp-node1-split-proposal-pure Model library branch. Exact unchanged native Model G1-V 13+73 transitive source roles; add only spatial/topology.rs, spatial_topology.rs and prior approved MODEL-SP1-box-pure model helper roles. Normal direct edges still types/schema/catalog/core/error; no direct numeric, new provider, transaction, external/build/dev or new target. Exact selected owner role inventory registered separately; actual build NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md) · [topology.contract.md](../../crates/samueldb-model/src/spatial/topology.contract.md) · [spatial_topology.contract.md](../../crates/samueldb-model/src/spatial_topology.contract.md) · [43-geospatial-topology-and-spatial-joins.md](43-geospatial-topology-and-spatial-joins.md).

**REQ-6318F1C5007CFE462BE1-R196-01.** The MODEL-SP-NODE1-split-proposal-pure helper MUST implement exact positive fixture behavior and preserve source identity, provenance and effect boundaries.

**TEST-6318F1C5007CFE462BE1-R196-01 (NotRun; verifies REQ-6318F1C5007CFE462BE1-R196-01).** Fixture A=(0,0),C=(4,0),B=(2,0), shared edge E forward on F1 and reverse on F2; supplied closed faces/maps qualified. Exact split witness, F1 replacement A→B→C, F2 C→B→A, unrelated references unchanged. B=C, other CRS, mismatched face generation or repeated edge occurrence rejects whole proposal; original faces unchanged. Governing profile compares complete immutable artifact and all negative controls. NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-SP-NODE1-split-proposal-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
