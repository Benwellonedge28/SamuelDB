---
document_id: "SDB-DOC-6B97AA81EC8974821FBB"
title: "Spatial index evidence and later coordinate profiles"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/147-sdl-sp1-index-and-coordinate-evidence"
contract_level: 3
design_path: "docs/implementation/147-sdl-sp1-index-and-coordinate-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "f4be81a31bda3430a860c547295857b998e00767109c9d818c2bbf33c2842ed3"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c03b3a5df71ccb88df50c1a622c90c10d8c3ce12f7f0a0cbea26eb5b1c982fff"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Spatial index evidence and later coordinate profiles

**Revision 057:** [Scoped design refinement](383-r057-fragment-and-merge-contract.md); applies only to the named candidate profiles.

**Design boundary.** The [SDL-SP1 exact scan](146-sdl-sp1-predicates-order-and-absence.md) is the reference. An optional spatial index may reduce examination work, never decide visibility, authorize geometry, or change inclusive boundary rules. No physical index implementation or geography compatibility is qualified by this revision.

| Candidate feature | Qualification before use | Failure mode to rule out |
|---|---|---|
| Bounding index | Prove no false negatives for the permitted exact candidate scope (including boundaries), verify dataset/snapshot/descriptor identity, and refine candidates against authoritative geometry. If rounded index bounds exist, stored and query enclosures must conservatively contain the true bounds in the supported domain. | Interior-only overlap excludes edge-touch; narrow rounded enclosure misses just-inside rational values. |
| Candidate uniqueness and order | Verify or deduplicate exact canonical row identities from candidate enumeration and preserve typed primary key order before LIMIT. Bounded output grants still hold. | Duplicate index entries create duplicates in a row query; first k by index arrival differs from logical result. |
| Missing/stale index / coverage | Refuse index use or explicitly run the same qualified exact scan if available within grant; keep query status truthful. | Empty stale index returns a successful empty result; index presence treated as timeless backing proof. |
| Future spatial joins/topology | Record both roles on an authorized coherent snapshot, test shape validity and topological dimension, qualify exact predicates and duplicates/tie order against independent fixtures. | Bounding overlap stands in for polygon relation, face incidence, or cross-model evidence. |
| Future CRS transform/geography | Pin source and target definitions, version, exact units/axes and authorized transformation implementation. Declare exact vs error-bounded output, accepted area, canonical axis order, and any discontinuities or wrap. | Same dimension mistaken for same space; latitude/longitude automatically interpreted, inferred rounding changes boundary answers. |

SDL-SP1 requires exact matches over its declared planar space. No approved approximate/“best effort” access path can replace it. If a future transformation yields uncertainty at a geometric boundary, define an explicit ambiguous/approximate status or refuse to make an exact decision. Different geography/geometry semantics are separate capability profiles, not optimizer toggles. Package numerical tests must include exact values closer to a boundary than host float resolution. Geocoding, routing, spatial distance and polygon formats retain their own feature requirements. The existing [spatial index](../../crates/samueldb-index-spatial/src/lib.contract.md), [topology and spatial joins](43-geospatial-topology-and-spatial-joins.md) and [Safe Rust governance](52-safe-rust-and-contract-governance.md) still control qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L15: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L1: Spatial index evidence and later coordinate profiles | Review section |
| Testing | L1: Spatial index evidence and later coordinate profiles | Review section |
| Acceptance criteria | L1: Spatial index evidence and later coordinate profiles | Review section |
| Traceability | L1: Spatial index evidence and later coordinate profiles | Review section |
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
