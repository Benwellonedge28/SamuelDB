---
document_id: "SDB-DOC-F690E02E25E5B2871AF1"
title: "Scientific query provenance and representation boundaries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/151-sdl-scientific-provenance-and-next-gates"
contract_level: 3
design_path: "docs/implementation/151-sdl-scientific-provenance-and-next-gates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "895e355c7ad5b7731bfef686ab7b68f951342df4bd21e82fbce8922e55259b9e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8683bc425432ad4486201c701f26af429ad5a95bd23a753565c1175dfb4cf438"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Scientific query provenance and representation boundaries

**Design only.** [SDL-TENSOR1](149-sdl-tensor1-slice-profile.md) covers one exact dense array selection or reducer. Deterministic reproduction means more than applying the same text: it requires the same verified input scope, shape, values, units and exact ordered computation.

| Concern | SDL-TENSOR1 required evidence | Separate future work |
|---|---|---|
| Scientific input identity | Authorized immutable dataset/tensor ID, coherent snapshot and dtype/version, axis IDs/order, authorized measure/context and provenance references. | Cross-dataset joins, coordinate alignment, calibration changes, reproducible workflow/analysis definitions. |
| Units and scientific context | Apply operations within one qualified measurement identity; no implicit scale/axis transform. Restrict sums to additive quantities. | Explicit affine conversion, uncertainty propagation, measurement-calibration changes and dimensional algebra. |
| Dense vs sparse | Dense selected coordinates must be complete; missing is an integrity or coverage failure. | Sparse fill semantics (explicit zero, implicit association, missing or unknown), duplicate coordinates, versioned ordering, equivalence and independent proof. |
| Representation/portability | Use registered exact types and logical identities; chunk storage identity does not replace logical tensor meaning. | Interchange adapters such as NetCDF/HDF5/array formats with per-dtype provenance/round-trip rules. No native FFI unless separately outside approved SamuelDB scope; this design authorizes no shortcut around Safe Rust. |
| Accelerated or distributed computation | Reference exact reduction order, declared comparator and error/resource policy. | Qualification of precision, capability, stable ordering, complete partition coverage and no silent fallback. |
| Opaque scientific/hardware data | Storing a descriptor or blob is not running a scientific simulator or interpreting hardware behavior. | Explicit data profiles, pinned typed schemas, independent interchange evidence. Disallowed/unknown effects remain disabled. |

Shape/axis fields may themselves be sensitive. Authority must authorize the scope, selected dimension metadata and aggregate output independently. On export, ordinary JSON host floats, order changes, dropped units or rank erasure do not preserve exact scientific data. Preserve only approved metadata; redact withheld identities rather than silently claiming strict provenance. Incomplete axes or unavailable qualifiers fail exact result claims.

Use existing [scientific dataset](../../crates/samueldb-model/src/scientific/dataset.contract.md), [scientific provenance](../../crates/samueldb-model/src/scientific/provenance.contract.md), [measurement contexts](31-temporal-and-measurement-contexts.md), and [lossless interchange](22-lossless-interchange.md). Exact tensor slicing is a useful first operator, not acceptance evidence for matrix multiplication, symbolic algebra, sparse kernels, quantum simulation or arbitrary SDK behavior.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L14: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L14: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L1: Scientific query provenance and representation boundaries | Review section |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L1: Scientific query provenance and representation boundaries | Review section |
| Compatibility | L3: literal candidate | Review context |
| Observability | L16: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L16: literal candidate | Review context |
| Traceability | L16: literal candidate | Review context |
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
