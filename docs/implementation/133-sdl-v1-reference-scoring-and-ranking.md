---
document_id: "SDB-DOC-A45E62663DA8C4AA27C8"
title: "SDL-V1 exact distance, bounded ranking and result semantics"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/133-sdl-v1-reference-scoring-and-ranking"
contract_level: 3
design_path: "docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "154f0a95845055f5606a018342e888a8b199a63d7527a8c48c594e06ebe0df7f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c25d7d912b3589720f57caa8c5750ffb2ec377b21f715f3123d9da29ee888244"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-V1 exact distance, bounded ranking and result semantics

**Design only.** The authoritative typed row snapshot, predicate, descriptor and authorization are established by [SDL-V1 binding](132-sdl-v1-exact-vector-profile.md). A vector index cannot substitute its own committed state or scoreboard.

## Exact squared Euclidean reference

For declared N coordinates and stored vector x and target q, evaluate sum over i=0..N−1 of (x[i]−q[i])² using the same exact scalar domain as their components. Start with the canonical zero of that domain. Use the [exact numeric kernels](86-g1v-exact-numeric-kernels.md) for fallible subtraction, multiplication, addition and comparison. Check shape/cardinality and types before operations. Reduce/normalize the output in the declared domain, not using square root, reciprocal, normalization to unit norm, float accumulator or default scale. Squared Euclidean distance is labelled distinctly from Euclidean distance; a nonzero score does not automatically have a finite decimal square root.

Apply authorization and WHERE to eligible rows at the pinned snapshot. Read all qualifying scores before an exact success except a proven bound covering omitted candidates in a separately qualified plan. Canonical pair order is (exact score ascending, declared unique primary identity key ascending under its typed comparator). This comparator—not iteration order, estimated score, encoded byte ordering or projection—is the tie break. Rightful ties remain distinct. Use bounded max-heap of up to k candidate ID/score tuples or a proven equivalent algorithm. Push while below k; compare new rank against worst and replace only if strictly better. Re-sort retained candidates ascending and retrieve authorized projections at the same snapshot.

## Budget, result and failure

- Reserve K storage and checked per-component work, intermediates, candidate scans, result bytes, time and retained snapshot. Compare long exponents and exact score domains using budgeted numerical kernels. Never allocate an entire Cartesian product or convert a huge decimal merely hoping arithmetic fits. If checked bounds or incremental charges refuse a candidate, complete exact output cannot be claimed. Release the private heap and buffered result.
- If fewer eligible rows exist than k after verified exhaustion, return all of them with ExactComplete and authorized typed fields; zero eligible is legitimate. Unknown coverage, invalid observed required rows, revoked access, provider/budget/cancel failure or incompatible embedding space returns typed refusal and no successful partial list. The result’s completeness applies to the requested top k at **that** authorized snapshot and metric, not every possible view.
- Persist no state in ordinary search. Successful exact distance values keep Integer/Decimal/Rational type if opted in; no JSON binary float default. Include safe result context (mode ExactComplete, metric version and effective requested scope) but no hidden candidate count, raw vector samples or unrelated scores. Scope and result budget are revalidated at the publication boundary. A paged stream, stale cached result, different distance function or approximate output cannot stand in for this profile.

Existing work seams: [vector values](../../crates/samueldb-model/src/vector/vector.contract.md), [metric](../../crates/samueldb-model/src/vector/metric.contract.md), [model embedding space](../../crates/samueldb-model/src/embedding_space.contract.md), [retrieval](../../crates/samueldb-query/src/retrieval.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L11: Budget, result and failure | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L11: Budget, result and failure | Review section |
| Recovery | L14: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L14: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | L12–20, Budget, result and failure; L14: - Reserve K storage and checked per-component work, intermediates, candidate scans, result bytes, time and retained snapshot. Compare long exponents and exact score domains using budgeted numerical kernels. Never allocate an entire Cartesian product or convert a huge decimal merely hoping arithmetic fits. If checked bounds or incremental charges refuse a candidate, complete exact output cannot be claimed. Release the private heap and buffered result. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
