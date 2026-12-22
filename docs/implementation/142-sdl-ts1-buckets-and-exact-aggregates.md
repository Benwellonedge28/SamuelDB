---
document_id: "SDB-DOC-B5CA4AFABE1638962892"
title: "SDL-TS1 exact bucket arithmetic and reductions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates"
contract_level: 3
design_path: "docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "185888e4587fba751fac2a686b3584e83b4ba532f2a7a61a1cb3eb7932f4fa42"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4fc4337c5ca4dd543cf17b5519aa9f1e9d9df2008bd2566c0a6780267ad4093d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-TS1 exact bucket arithmetic and reductions

All input timestamps are exact typed integral ticks x in one axis. Work with checked, budgeted arbitrary-precision integers. Given origin o and positive width w, define bucket index k = floor((x−o)/w), start b = o+k×w, end e=b+w. Use existing truncating division and remainder: when x−o is negative and remainder nonzero, decrement the truncated quotient by one. This is mathematical floor, not sign-agnostic truncation or machine-word timestamp arithmetic. At x=b the row belongs in that bucket; at x=e it belongs in the next. Never infer a calendar month or DST behavior from a fixed tick width.

## Requested range and output

- Require start ≤ end. A zero-length request is an empty typed result only after complete binding and authorization, no scanning. Filter authoritative samples in the requested half-open `[start,end)` range, excluding samples at end. If INCLUDE EMPTY is enabled, enumerate the exact bounded bucket set intersecting the request: k(first start) through k(end−1) for nonempty discrete ranges. The nominal interval and its clipped intersection (`max(b,start)`, `min(e,end)`) are both output; clipping never expands scan scope. Gapped source coverage is not an empty interval.
- Without INCLUDE EMPTY, emit a bucket only if at least one authorized record survives WHERE; with it emit every intersecting bucket backed by complete eligible coverage, even when no authorized row passes. Require policy for observable population/count; authorized emptiness is not a claim about private/unauthorized samples. Compare cardinality of requested buckets against effective resource grants before allocating, then charge rows, accumulators, order computation and output. Do not return partial output when requested scope exceeds policy.
- Sample identity is immutable and unique inside the series. Multiple distinct samples sharing the same tick all contribute; identical repeated sample identity in a required complete source is invalid, not deduplicated arbitrarily. The reference reduction visits ascending (event tick, stable typed sample key) within the pinned authorized result. Nonmatching rows do not contribute to COUNT_ROWS; filtering is complete before reduction. Other plan orders must check type/error and authorization parity, not merely algebraic associativity.

| Aggregate | Exact output | Treatment of NULL and empty input |
|---|---|---|
| COUNT_ROWS | arbitrary-precision nonnegative Integer | Count every included row, including nullable value fields. Empty result count is 0. |
| COUNT_VALUES(v) | arbitrary-precision nonnegative Integer | Count only authorized present, non-null values of the declared field. Null-only/empty count is 0. |
| SUM(v) | same Integer/Decimal/Rational domain as v | Accumulate exact values with existing checked kernels. Ignore NULL. If no contributing value, return typed Null, not zero. |
| MIN(v), MAX(v) | same admitted ordered scalar numeric domain | Use exact declared comparator; ignore NULL. If none, typed Null. No lexicographic CV1 shortcut. |

A stored missing required sample slot or invalid comparator is an integrity/error case, not ordinary NULL or empty. An exact sum of opposing non-null values is numeric zero, distinct from typed Null even if display formatting collapses them. Include sample counts when authorized to distinguish no rows vs only NULL, do not attach inaccessible raw input values or outside-window metadata. Emit buckets in ascending nominal start before projection; no silent unit rounding, approximate reduction or reorder under the exact contract.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L3: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L3: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L7: literal candidate | Review context |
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
