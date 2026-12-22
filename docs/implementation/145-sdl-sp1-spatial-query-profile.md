---
document_id: "SDB-DOC-1BD4DD6B5BE53AEB1B89"
title: "SDL-SP1: exact local point and rectangle queries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/145-sdl-sp1-spatial-query-profile"
contract_level: 3
design_path: "docs/implementation/145-sdl-sp1-spatial-query-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F41","F78","F83"]
prior_document_sha256: "930f0563ab8b42173c5bb40408cd942f2714e61456c6b7c73a9a4a58de53e347"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d2e89e60aa3a6e77654c5b133e8fb435bdb670a96a74d76006a9d922ea3e2395"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-SP1: exact local point and rectangle queries

**Revision 032 candidate · F41/F78/F83 · design only.** First SDL spatial profile: exact predicates over one authorized spatial collection in one immutable local snapshot. Requires a separately qualified spatial provider; D1C relational/KV, SDL-V1 vector search and SDL-G1 graph traversal do not imply it. This is planar geometry with explicit reference frames, not global geography, routing, generalized topology, device location acquisition or geocoding.

```text
read = FROM SPATIAL ident WHERE ident (INTERSECTS | CONTAINED_CLOSED) param
       [AND "(" bool_expr ")"] SELECT ident {"," ident} [LIMIT unsigned] [";"] EOF
```

Use SDL-0 lexical types and accounting. Field before predicate must be one declared typed geometry field; exactly one typed Rectangle parameter is required. Predicate-dependent rights are checked even if geometry is not projected. The optional residual uses only authorized scalar fields and SDL-0 predicates; no second spatial clause, downcasting, dynamic CRS name, external service lookups, transforms, spatial joins, wildcard or geometry-producing functions. The first profile projects scalar fields only; exposing typed geometry is a separately admitted value/transport path. Unique output field IDs, stable ascending typed primary key, exact EOF and explicit unsupported grammar. LIMIT 0 still binds all capability and rights before yielding no rows.

## Geometry and reference binding

| Accepted shape | Rule |
|---|---|
| Stored Point | Exact `(x,y)`, two present coordinates, declared planar space and axis order. |
| Stored Rectangle | Exact `(xmin,ymin,xmax,ymax)` in one space, strict min < max on each coordinate. Rectangle bounds are closed. |
| Query Rectangle | Same type/domain/order/unit/space version as descriptor, required nonempty intervals; bind before scan. |

Field may admit Point, Rectangle or a descriptor-version-pinned union of exactly those; qualified validation checks each live geometry. Initial shape field is required/non-null. Coordinates have one homogeneous exact Integer, Decimal or Rational domain; no floats, implicit promotion, coordinate swap, normalization/projection or longitude wrap. Descriptor identifies a declared Cartesian reference space, version, axis order and versioned units, not just a printable CRS name. Compatibility is exact match. Code-like coordinate space labels in examples are synthetic, not a claim of an authority-defined CRS.

Example: `FROM SPATIAL parcels WHERE footprint INTERSECTS $box SELECT id, label LIMIT 20`. Host supplies an exact planar rectangle with matching typed descriptor; no external map or location service is called. [OGC Simple Feature Access](https://www.ogc.org/standards/sfa/) is precedent for attaching reference systems to geometries; SDL-SP1 is a narrower native profile, not OGC conformance.

[Exact predicate rules](146-sdl-sp1-predicates-order-and-absence.md) govern touching edges and exact result semantics. [Index and CRS limits](147-sdl-sp1-index-and-coordinate-evidence.md) prohibit weakening exactness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L20: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L10: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L10: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L10: literal candidate | Review context |
| Errors | L10: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Observability | L24: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L24: literal candidate | Review context |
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
