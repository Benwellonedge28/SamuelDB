---
document_id: "SDB-DOC-E8B0A7A243090355BD50"
title: "Exact global top-k and identity-safe spatial join fragments"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/383-r057-fragment-and-merge-contract"
contract_level: 3
design_path: "docs/implementation/383-r057-fragment-and-merge-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F31","F41","F42","F46","F59","F77","F78","F83"]
prior_document_sha256: "a1ad572d26513aa091662ea9e090fd4a983f54a4dc8d3469342682e28b713783"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7005099b6d98b6edac07bb16c69f7e6c036bffb8e11d76fd81e5a9b8fb20d4a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Exact global top-k and identity-safe spatial join fragments

**Revision 057 candidate · F31/F41/F42/F46/F59/F77/F78/F83.** Refines [distributed queries](42-elastic-sharding-and-distributed-query.md), [vector candidate qualification](134-sdl-vector-candidate-index-and-qualification.md), [spatial coordinate evidence](147-sdl-sp1-index-and-coordinate-evidence.md), and [certified reads](311-distributed-and-science-evidence-reconciliation.md).

## Global top-k requires complete local proofs

Pin exact common authorized cut, disjoint authoritative fragment/range coverage, fixed predicate and k, and compare (exact score, globally unique canonical logical row key). Each eligible fragment returns qualified exact top min(k,n), where n is its local authorized count, plus exhaustion proof when fewer than k. Any omitted eligible row has at least k local predecessors in the shared total order; otherwise local proof is unqualified. Merge only one verified result per expected range, with identical replay idempotent and inconsistent/overlapping/missing evidence refusing exact completion. Approximate candidates cannot substitute. Fixture k=2, A=(1,id8),(2,id9), B=(2,id2),(3,id1) yields ids 8,2 regardless of arrival; missing B or stale overlapping ownership refuses.

## Boundary encounters do not duplicate spatial pairs

First inner join assigns each authorized logical left row one owner at the common cut. Right index/tiling deliveries are candidate multiset only and require qualified cross-region placement/transport. Verify conservative coverage of every required right region while retaining boundary-touch candidates. Deduplicate exact ordered pair (left ID,right ID) under left owner; then refine using current authorized exact geometry at the same cut. Different right identities with identical geometry remain distinct. An absent region proof, unqualified refinement or denied forwarding cannot yield an ordinary complete result. Fixture one right polygon crossing tile boundary appears twice and yields a single left-boundary pair. A second right ID with same shape yields a second pair. Missing required tile refuses rather than pretending no match.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L11: literal candidate | Review context |
| Does not own | L9: Boundary encounters do not duplicate spatial pairs | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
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
