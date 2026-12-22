---
document_id: "SDB-DOC-A5A918E46296643DB0FA"
title: "P039: exact sparse COO tensors"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/255-p039-coo-sparse-tensor"
contract_level: 3
design_path: "docs/implementation/255-p039-coo-sparse-tensor.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F43","P039"]
prior_document_sha256: "72eb6491d9f341d4ade2571d3e5b954982073d080fe65e5c4125b82f4fa4c800"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "448c7f2dcdaa1705ec54b4e7a2dae0f746f9cfcc1eb2d941d7b55ac94f74a544"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P039: exact sparse COO tensors

**Revision 077:** [COO-RESHAPE1](../../crates/samueldb-model/src/tensor/shape.contract.md) is optional, preserves exact compatible fill semantics without densification, and [maps explicit coordinates by ordinal](../../crates/samueldb-model/src/tensor/sparsity.contract.md).

**F43 candidate.** Descriptor binds scope/revision, rank, ordered finite shape, exact element type, typed implicit fill and canonical axis order. COO chunk stores checked tuple count then exact index tuple and typed value per entry, strictly lexicographic ordinal coordinate. Reject duplicate/out-of-range coordinate, overlapping chunk key coverage, unsupported equality/fill, missing proof or oversized lengths. Rank zero has one potential cell at empty tuple, any zero-length axis has none. Exclude explicit values identical to fill under pinned exact equality; noncanonical encoders do not silently remove them.

A sparse slice validates half-open bounds against descriptor, pins revision, consumes exact contained coordinates and remaps in logical axes. Unstored coordinate returns fill, not Missing; this edition does not admit implicit Null. Sparse arithmetic only under a qualified exact operation whose fill function and output bounding behavior are explicit. No densification to validate; reserve count/shape/index work, emitted bytes and pinned lifetime. Publish through ordinary immutable chunk/descriptor authority.

Acceptance: exact rational sparse/dense parity; duplicates, shape overflow and zero-axis coordinates refuse; slicing gap preserves fill; cancel leaves no stale pin or incomplete export success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L5: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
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
