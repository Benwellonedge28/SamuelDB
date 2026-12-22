---
document_id: "SDB-DOC-A273562D72E7FC15F5EA"
title: "SDL-SP1 exact spatial fixtures, failure cases and file plan"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/148-sdl-sp1-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/148-sdl-sp1-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "eb6991461c83f208578b3aac8dae079a293bab58deff1030493bc638956d0abb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "634ebfce6e8fdf91b60f3e46f48fa7aeb935845971c9d947494d28318b646cfa"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-SP1 exact spatial fixtures, failure cases and file plan

**Design-only reference fixtures.** Seed rational coordinates in synthetic planar space S version 1, ordered x/y and one registered unit. Each tuple shows bounds in exact coordinate domain; construct Points from x/y and Rectangles from xmin,ymin,xmax,ymax. Query reference rectangle `[-1,-1,1,1]` is closed and nondegenerate.

| ID | Shape | Eligibility |
|---:|---|---|
| -1 | Point (1,0) | granted; on boundary |
| 2 | Point (1 + 1/10^20, 0) | granted; just outside boundary |
| 3 | Rectangle (-2,-2,-1,-1) | granted; touches only at one corner |
| 4 | Rectangle (-1,-1,1,1) | granted; equal bounds |
| 5 | Rectangle (0,0,2,2) | granted; overlaps without containment |
| 6 | Point (0,0) | out of principal’s eligible scope |
| 7 | Rectangle (-1/2,-1/2,1/2,1/2) | granted; fully inside |

| Case | Request or condition | Expected |
|---|---|---|
| SP01 | INTERSECTS reference | `[-1, 3, 4, 5, 7]` |
| SP02 | CONTAINED_CLOSED reference | `[-1, 4, 7]` |
| SP03 | INTERSECTS reference, LIMIT 2 | `[-1, 3]` |
| SP04 | INTERSECTS reference AND id > 3 | `[4, 5, 7]` |
| SP05 | INTERSECTS reference, LIMIT 0 | `[]` |
| SP06 | INTERSECTS distant rectangle (9,9,10,10) | `[]` |
| SP07 | Just outside rational point compared to exact x=1 | `True` |
| SP08 | Corner touching rectangle intersects but is not contained | `(True, False)` |

## Required refusal and verification cases

| Test | Input | Assertion |
|---|---|---|
| SPN01 | Unknown space/version, axes reversed, or unit mismatch | Refuse before evaluation; no auto-transform. |
| SPN02 | Input rectangle has equal min/max on one axis, or reversed bounds | Invalid geometry. Cannot reinterpret as point or swap boundaries. |
| SPN03 | Stored required coordinate invalid, null or out-of-domain | Not false/no match; integrity or declared typed failure. |
| SPN04 | Out-of-scope point that satisfies both geometric predicates | Do not reveal it in output, exposed counts, or diagnostics. |
| SPN05 | Approximate index bounds exclude an exact boundary match | Disqualify exact indexed plan; fallback only to qualified complete exact scan or typed refusal. |
| SPN06 | Budget/cancel or provider failure before finishing requested result | No ordinary partially evaluated result, no claim of empty valid scope. |
| SPN07 | Principal loses rights to predicate geometry or implicit order key before publication | Refuse without data; even TOP/LIMIT 0 cannot bypass authorization. |
| SPN08 | User asks geographic distance, spatial join or CRS transform | Explicit unsupported profile, not naive planar distance or silently simplified predicate. |

## Additional planned source and companion paths

| Source path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/spatial.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md). Carry unbound geometry field, typed box parameter reference, admitted spatial operation tag, residual and projection. No CRS authority or coordinate conversion here. |
| `crates/languages/samueldb-sdl/src/parser/spatial.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md). Parse full opted-in SDL-SP1 statement with explicit predicate, typed parameter reference, scalar projection and optional cap. No geometry lookup or computation. |
| `crates/samueldb-query/src/execution/spatial_filter.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/spatial_filter.contract.md). Validate bound scoped geometry and exact space/axes, evaluate closed-bound predicates and residual, then publish ordered complete results under cap. |

Independently check rational boundary and integer-grid fixture behavior before using [SDL conformance](../../tests/integration/sdl_conformance.contract.md). Run actual provider snapshot/isolation and completeness checks later under the qualified spatial descriptor. No new crate, schema bytes, coordinate library or source implementation in this ZIP.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L47: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L47: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L1: SDL-SP1 exact spatial fixtures, failure cases and file plan | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: SDL-SP1 exact spatial fixtures, failure cases and file plan | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L39: Additional planned source and companion paths | Review section |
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
| Failure/recovery | L2–26, SDL-SP1 exact spatial fixtures, failure cases and file plan; L4: **Design-only reference fixtures.** Seed rational coordinates in synthetic planar space S version 1, ordered x/y and one registered unit. Each tuple shows bounds in exact coordinate domain; construct Points from x/y and Rectangles from xmin,ymin,xmax,ymax. Query reference rectangle `[-1,-1,1,1]` is closed and nondegenerate. | Review applicability and completeness |
| Acceptance evidence | L2–26, SDL-SP1 exact spatial fixtures, failure cases and file plan; L4: **Design-only reference fixtures.** Seed rational coordinates in synthetic planar space S version 1, ordered x/y and one registered unit. Each tuple shows bounds in exact coordinate domain; construct Points from x/y and Rectangles from xmin,ymin,xmax,ymax. Query reference rectangle `[-1,-1,1,1]` is closed and nondegenerate. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
