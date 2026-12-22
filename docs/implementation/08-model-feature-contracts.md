---
document_id: "SDB-DOC-80655105BE7E2B216A30"
title: "Feature contracts for universal data models"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/08-model-feature-contracts"
contract_level: 3
design_path: "docs/implementation/08-model-feature-contracts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "e1b0a0ce35f6dc3f358be348a650807a1171b61391be2512be05a7d63009edcc"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2c06845445ce20b832814c76e02fe88af0992701bedf30b04102610247e6966a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Feature contracts for universal data models

**Revision 082:** [Document path typing](../../crates/samueldb-model/src/document/path.contract.md), [model descriptor](../../crates/samueldb-model/src/model_descriptor.contract.md) and [opaque adapter boundaries](../../crates/samueldb-model/src/adapter.contract.md) distinguish replaceable projections from logical identity.
**Owner:** model with schema/query/security. **Prerequisite:** catalog snapshots and exact types. Rows specify a complete first subprofile, not guaranteed support for all variants. Implement through the one transaction API; every cross-model operation is atomic only within a declared commit domain.
 
| Model | Objects and operations | Rules and required fixture |
|---|---|---|
| Relational (G2) | Typed immutable FieldID descriptors and tuple key; insert/select/update/delete | Constraints from 06, sequence of staged changes in one transaction. Test duplicate concurrent key and unknown/null filters. |
| KV (G2) | Schema key+value, Get/Put/Delete/CompareAndSet/Range | CAS compares visible committed version at validation, not current cache. Distinguish absent, explicit null, tombstones; test stale expected version and ordered range endpoints [lower,upper). |
| Document (G6) | CV1 map, collection descriptor, get/replace/patch/filter | Patch path is UTF-8 JSON Pointer style with documented escapes; array insert/remove index checked; opaque missing field distinct. Whole-document write conflict at first implementation. Test remove vs null, duplicate key and concurrent patch. |
| Graph (G6) | Node and directed typed edge IDs with namespace/tenant plus explicit endpoint integrity | BFS reference traversal with bounded visited (node,stage) set, reproducible neighbor order by edge ID when ordered. Restrict delete by default; when caller explicitly requests cascade, include authorized edge deletes in one mutation. Test cyclic traversal, denied cross-tenant endpoint, cascade crash/rollback. |
| Time series/event (G6) | Event time, source/key/sequence, observed commit, payload, precision+time zone schema | Admit out-of-order subject to policy, dedupe stable id, version window rule; emit late corrections separately, never edit timeliness evidence. Test fall-back hour normalization, duplicates and source restart. |
| Bitemporal (G6) | Stable logical identity, valid interval, recorded position, supersession | Use 06 visibility; compare only compatible time precision/time zones. Test before/after correction. |
| Spatial (G6) | CRS ID/version, geometry kind and ordered coordinate tuple | Reference first: finite same-CRS planar point and bounding-box predicates with inclusive boundary for Intersects, no implicit projection. Typed support for polygons after topology checks. Test empty/intersections/unsupported cross-CRS. |
| Vector (G6) | Element domain, immutable dimension, metric, embedding-model ID | Exact first: squared L2 for declared exact domain, stable key tie; cosine only after explicit zero-norm/rounded context, ANN separate. Test dimension, zero norm and filter-before-output. |
| Tensor/scientific (G6) | Shape, row-major layout default, element type and ChunkRef, optional units/uncertainty | Checked dimension products, explicit dtype no silent downcast. Scalar rank zero distinct from empty. Test shape mismatch, forged array size and exact scientific transport. |
| Custom/specialist (G6) | Registered type ID, versioned codec, equality/optional comparator, declared bounds and schemas | Quantum/HDL/neuro/robotics are representation-only, not execution. Validate manifest provenance and opaque transport, deny operator unless installed and authorized. |
 
Model operator registration uses qualified data operations and named comparator semantics; unknown mandatory tags reject. Explicit runtime policies control limits, not fixed model-specific data-count ceilings. Export exact typed values for every model before publishing production capability. Test cross-model staged rows+graph/document/link where supported and verify all-or-none WAL outcome.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L4: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L4: literal candidate | Review context |
| Data model | L1: Feature contracts for universal data models | Review section |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L19: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L4: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L4: literal candidate | Review context |
| Errors | L19: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L19: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Feature contracts for universal data models | Review section |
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
