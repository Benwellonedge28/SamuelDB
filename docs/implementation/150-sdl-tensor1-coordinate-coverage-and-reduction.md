---
document_id: "SDB-DOC-6B17B56C9836A6699308"
title: "Tensor slice coverage, exact reductions and bounded reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction"
contract_level: 3
design_path: "docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "561250c971e3f5148b62f1513115730fc6bab0cb4540d621e5d7e89e2344ebfd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7ad69e4acbf4647bce7bb9af260d8eeb73e51b3ec9d240fe97bad5bdbea5a94d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Tensor slice coverage, exact reductions and bounded reads

**Revision 078:** [Scientific axis alignment](../../crates/samueldb-model/src/tensor/dimension.contract.md) is separately qualified and cannot silently reinterpret cells.

**Design only.** Bind using [SDL-TENSOR1](149-sdl-tensor1-slice-profile.md) then obtain the exact scoped descriptor and typed provider read port. Dense logical coordinates—not storage tile locations—define selected values. This does not establish a tensor file layout.

## Slice geometry

For each declared axis length L and slice (a,b,s), require 0 ≤ a ≤ b ≤ L and s>0. Never clamp. Selected count is 0 when a=b; otherwise `1 + floor((b−1−a)/s)`. Validate every axis first, including axes following an empty one. Preserve selected shape as ordered per-axis counts. If any axis count is zero, total elements are zero; do not multiply other counts first and produce spurious overflow. For nonempty slices, checked multiplication against the effective grant determines whether enumeration and output can fit. No fixed semantic dimension ceiling beyond representation/provider policy. Bounds are compared exactly before converting to host indices.

## Ordered read and verification

Generate selected logical coordinate tuples in row-major order (last axis fastest) with budgeted index arithmetic. The provider may supply tiled reads or a coordinate iterator, but it must attest authority, snapshot, typed element domain and complete coverage of all requested coordinates. Validate returned coordinate-to-value association, sorted order (or bounded safe reorder), no duplicate/missing tuples, shape and type. Reject inconsistent rank/axis descriptors and required corrupted chunks. No default zero, Null, backfilled or approximate samples. Scope changes or unrepresentable provider spans refuse before any result.

Read only the selected spans/tiles insofar as the admitted provider can prove exact access; full-source materialization is not required by the algorithm and may exceed policy. Any admitted tile must retain bounded working memory, checked decode, cancellation and correct byte order. Range failures, budget exhaustion, stale epoch or cancellation before publication release owned working memory and expose no successful partial result. Reading a complete selected slice can use bounded buffers while still returning a single complete array at the end.

| Reducer | Rule | Empty selection |
|---|---|---|
| COUNT | exact nonnegative Integer cardinality of verified authorized selection; provider count alone is not coverage if needed evidence is unknown | 0, dimensionless |
| SUM | checked exact fold in canonical coordinate order and unchanged admissible additive unit/domain; no implicit rescale or rounded float | typed Null of result domain, not numeric zero |
| MIN / MAX | exact declared versioned scalar comparator, within one qualified measurement identity | typed Null of result domain |
| RETURN VALUES | full typed result shape/axis order, coordinate provenance, same dtype and selected sample order | rank-preserved empty array |

Reduce without materializing full input via the established row-major visit and bounded accumulators. A Decimal or Rational accumulator can still exceed a work/size grant; fail rather than narrowing or changing summation order as an undisclosed fallback. A count-only optimization needs proof of required complete eligible coverage—not just multiplication of declared integers over absent/corrupted data. Aggregate result and array output remain in-process design, not an export, write acknowledgement or production scientific validation.

Use existing [tensor shape](../../crates/samueldb-model/src/tensor/shape.contract.md), [tensor value](../../crates/samueldb-model/src/tensor/tensor.contract.md), [exact arithmetic](86-g1v-exact-numeric-kernels.md) and [resource accounting](87-g1v-resources-errors-and-cv1.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L11: Ordered read and verification | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: literal candidate | Review context |
| Security | L13: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Ordered read and verification | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Tensor slice coverage, exact reductions and bounded reads | Review section |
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
| Acceptance evidence | L12–29, Ordered read and verification; L14: Generate selected logical coordinate tuples in row-major order (last axis fastest) with budgeted index arithmetic. The provider may supply tiled reads or a coordinate iterator, but it must attest authority, snapshot, typed element domain and complete coverage of all requested coordinates. Validate returned coordinate-to-value association, sorted order (or bounded safe reorder), no duplicate/missing tuples, shape and type. Reject inconsistent rank/axis descriptors and required corrupted chunks. N […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
