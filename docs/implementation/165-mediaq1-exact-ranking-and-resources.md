---
document_id: "SDB-DOC-BDE70C50CE058E871D7B"
title: "MEDIAQ1 exact reference ranking and budgets"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/165-mediaq1-exact-ranking-and-resources"
contract_level: 3
design_path: "docs/implementation/165-mediaq1-exact-ranking-and-resources.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "14ed8a696062a1f64bb488d550a84869e43ca1f4218e73d3e24bf3f9319c518a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4c4ad5108d8745eedca41cdf31e738a8af1c9f18dcbbef28f0d47b11f1149592"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# MEDIAQ1 exact reference ranking and budgets

Use a coherent pinned catalog, data and derived-slot snapshot. Authorize each member's search visibility and each requested lane before evaluating it. Admit only independently authorized lanes; an absent, withdrawn, unreviewed (when not eligible), or denied lane contributes nothing. An otherwise eligible revision can still match through another independently permitted lane. For a visible and authorized slot, missing bytes, corrupt schema/digest, inconsistent versions or incomplete coverage proof for the authoritative enumeration fail the query; never silently skip an integrity failure as ordinary absence. A recorded extraction coverage gap is not an enumeration gap; the stored text can match, but no claim about unobserved media is made.

1. **Text order:** Score = number of distinct query terms found at least once. Count only occurrences wholly inside one authorized eligible segment of the exact stored representation. Do not concatenate spans separated by a coverage or policy boundary; a match cannot cross a segment boundary. Multiple occurrences and overlapping authorized segments do not increase a term's weight. Text score 0 is not a text-lane candidate. Sort decreasing score, then ascending canonical revision key.
2. **Vector order:** Compare eligible embeddings by increasing exact squared L2 as in [SDL-V1](133-sdl-v1-reference-scoring-and-ranking.md); tie by ascending canonical revision key. Each eligible vector candidate joins the list even if its distance is large. Threshold semantics are not part of this edition.
3. **Publication order:** For one lane, return its order. For two lanes, union both complete ordered lists and sum one exact rational contribution `1/(offset + one_based_rank)` per list membership. Absent lane contributes zero. This profile fixes the protocol version's offset at 60, not a capacity limit. Sort decreasing sum, then by lexicographic comparison of each canonical opaque `(AssetID, RevisionID)` component in that order. No iteration-order dependence. Apply TOP only after fusion. This is a deterministic adaptation of [reciprocal rank fusion](https://cormack.uwaterloo.ca/cormack/cormacksigir09-rrf.pdf) using a particular local policy-filtered universe, not an accuracy claim about any modality.
4. **Exact arithmetic:** Use shared checked arbitrary-precision Integer and Rational operations and limb accounting. Compare fractions by exact cross products, not by decimal rendering or machine floats. Counter growth and exact comparator work are charged to the existing resource service.

Reference plans use a complete, scoped snapshot enumeration. Top-K per lane then fusion is not equivalent; completeness proof must cover the exact scoped collection and slot values before early termination is admissible. V1 starts with a full linear enumeration and stable sorting; no index is required. Qualify optional cached masks/indexes separately or bypass them. Charge cardinality, policy evaluations, scalar comparison work, vector operations, provenance reads, rational carries, sorting, memory, and serialization before release. Choose a deterministic full in-memory plan for the initial edition; no implicit spill, truncated membership, rank rounding or hidden fallback under budget exhaustion. A qualified spill plan may be added under separate custody and equivalence tests. No caller-visible partial results or per-lane progress.

Permission filtering precedes both rank assignment and fusion, so a denied item cannot push a visible candidate down a lane. A corrupted authorized slot is an integrity error; unavailable policy is a query failure, not permission to silently use older grants. Cancellation before response admission yields no result. Storage traversal order or score ties cannot change output IDs or order.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L3: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L3: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L12: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L10: literal candidate | Review context |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L1: MEDIAQ1 exact reference ranking and budgets | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L10: literal candidate | Review context |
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
