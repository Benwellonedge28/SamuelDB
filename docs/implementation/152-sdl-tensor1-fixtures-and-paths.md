---
document_id: "SDB-DOC-343B400146CCA88CECFE"
title: "SDL-TENSOR1 fixtures, refusals and planned paths"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/152-sdl-tensor1-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/152-sdl-tensor1-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "57ff26b06bf2332c6d6bad4c44a0a53ac450d313ab0509882774bd8c1da83213"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c8c3a843056b2cc882d3841ca14c4b0b9cc069cecb6ec1ca0b1a71f7c8ebf51c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-TENSOR1 fixtures, refusals and planned paths

**Design only.** Synthetic `samples` tensor has shape [3,4] with row-major Decimal values:

| Axis 0 | Axis 1 indexes 0, 1, 2, 3 |
|---:|---|
| 0 | 0.1, 0.2, 0.3, 0.4 |
| 1 | 1, 2, 3, 4 |
| 2 | -1.25, -2.25, -3.25, -4.25 |

The unit is a qualified additive context, not a built-in interpretation of arbitrary units. Axis cell values are exact. Example `FROM TENSOR samples SLICE [0:3:2,1:4:2] RETURN VALUES`.

| Case | Read or condition | Exact reference result |
|---|---|---|
| T01 | [0:3:2,1:4:2] RETURN VALUES | shape [2,2]; [0.2, 0.4, -2.25, -4.25] |
| T02 | same selection, REDUCE SUM | Decimal -5.9 |
| T03 | same selection, REDUCE MIN / MAX | Decimal -4.25 / Decimal 0.4 |
| T04 | same selection, REDUCE COUNT | Integer 4 |
| T05 | [3:3,0:4] RETURN VALUES | shape [0,4]; empty, rank retained |
| T06 | same empty selection, REDUCE SUM / COUNT | typed Null / Integer 0 |
| T07 | [0:1,0:4:3] RETURN VALUES | shape [1,2]; [0.1, 0.4] |
| T08 | shape [10^60,0,10^60], full valid slice under admitted descriptor | selected cardinality exactly 0 without product allocation; descriptor/resource validation still required |

| Case | Refusal or transition | Required behavior |
|---|---|---|
| TN01 | b beyond L, a>b, zero step, negative index or illegal axis count | InvalidSlice or UnsupportedProfile, no clamp or prefix execution. |
| TN02 | Empty first axis, invalid later axis bound | Still refuse invalid bound; zero shape cannot mask input validation. |
| TN03 | One required component/chunk is missing or duplicated | No exact complete result, not zero-fill or COUNT based solely on shape. |
| TN04 | Conflicting units/axes, non-additive measurement SUM or explicit Null in required dense cells | Declared semantic/coverage refusal, never reinterpret. |
| TN05 | Huge selected cardinality beyond work/output grant | ResourceExhausted before unchecked multiplication or allocation. |
| TN06 | Provider yields tiles out of order or references a different snapshot | Use qualified bounded reorder only when exact coverage is established, otherwise refuse. |
| TN07 | Scope restricted on any selected region, including marked private metadata | No incomplete aggregate and no otherwise leaking shape or coordinate; use nondisclosing policy. |
| TN08 | Cancel after staging partial values or accumulator | Discard incomplete output, release reservations/pins; no stored mutation. |
| TN09 | Request sparse fill, broadcasting, growing arrays, approximate products or hardware simulation | Separate feature gates, not a hidden conversion or wider runtime profile. |

| Source path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/tensor_slice.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md). Carry unbound tensor identity, ordered literal range/stride steps and explicit output mode; no codec assumptions or mutable read authority. |
| `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md). Parse bounded SDL-TENSOR1 slice grammar to EOF. Verify syntax and version, not private axis lengths or time-dependent catalogue details. |
| `crates/samueldb-query/src/execution/tensor_slice.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/tensor_slice.contract.md). Bind checked scoped shape, enumerate canonical typed coverage and fold exact reductions or buffer a bounded complete selection. |

Use existing [shape/model interoperability](../../tests/integration/model_interoperability.contract.md), [numeric roundtrip](../../tests/integration/numeric_roundtrip.contract.md) and [SDL conformance](../../tests/integration/sdl_conformance.contract.md). A typed reference result verifies the example mathematics only. Qualify storage, resource behavior and scoped engine results separately.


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
| Data model | L42: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L42: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L1: SDL-TENSOR1 fixtures, refusals and planned paths | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: SDL-TENSOR1 fixtures, refusals and planned paths | Review section |
| Acceptance criteria | L42: literal candidate | Review context |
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
| Failure/recovery | L2–45, SDL-TENSOR1 fixtures, refusals and planned paths; L4: **Design only.** Synthetic `samples` tensor has shape [3,4] with row-major Decimal values: | Review applicability and completeness |
| Acceptance evidence | L2–45, SDL-TENSOR1 fixtures, refusals and planned paths; L4: **Design only.** Synthetic `samples` tensor has shape [3,4] with row-major Decimal values: | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
