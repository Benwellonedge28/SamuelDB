---
document_id: "SDB-DOC-105EF459F72E788B6874"
title: "Serializable views, document index states and deferred evaluation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/331-r049-model-and-exact-values-contract"
contract_level: 3
design_path: "docs/implementation/331-r049-model-and-exact-values-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F14","F15","F38","F45"]
prior_document_sha256: "01bf29bba68c7228fec8a20dfcaf69b525aa81934a48c83906094abdca766bad"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "40f45766f186269c6cd4bd2cfbba70d85e6e48cffc68d7b4e792f5f58bb83ce6"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Serializable views, document index states and deferred evaluation

**Revision 049 candidate · F14/F15/F38/F45.** Refines [logical views](master-subdesigns/M09-relational-logical-views.md), [document indexes](master-subdesigns/M09-document-schema-and-path-indexes.md), [symbolic conformance](master-subdesigns/M10-symbolic-evaluation-and-numeric-conformance.md) and [numeric error precedence](308-numeric-error-and-scale-reconciliation.md).

## Atomic view dependency graph

VIEW1 stages definition and replacement edges keyed by stable ViewID. Serialize dependency edits on a catalog dependency generation for this first profile. Under one generation traverse the complete reachable candidate graph within budget, including nodes with empty adjacency. Publish replacement definition and edges in the same catalog transaction only if generation matches and no cycle exists. Otherwise return conflict, cycle, or resource refusal without modifying old graph. Rename preserving ID keeps edges. Fixture concurrent A→B and B→A from an empty graph allows at most one publication; a fresh attempt against the committed graph detects the cycle.

## Posting absence is not document absence

DOCIDX1 pins literal member versus array-position segments, scalar domain, comparator and document revision/cut. Emit one posting per present non-null typed scalar leaf with comparator key, stable document ID and revision. Absent/short array, wrong container, Null and wrong scalar domain publish no posting; separate live schema validation may instead reject the write. Qualify same-cut exact scalar equality/ranges only; IS NULL/ABSENT and unsupported paths use independently qualified scan or refuse. No negative inference from incomplete or filtered postings. For MEMBER(p)/INDEX(0), documents with [null], [], {"0":5} and [5] under p produce only the last posting and preserve authoritative null/missing distinctions.

## Deferred exact arithmetic

DEFER1 admits only a closed exact typed binding set matching the pinned canonical DAG. Validate bindings before evaluation. Traverse required children left-to-right in postorder over the already qualified canonical DAG; memoize successful same-invocation nodes by canonical node ID only. Charge before each node, observe cancellation at safe points, return the first admitted operation failure, and publish only a complete value. No residual publication or mutation; retries start a new invocation. Comparing operand order never promises preservation across a different explicitly approved canonicalization. In a noncommutative root SUB, a left divide by zero returns the established InvalidValue/division_by_zero reason when admitted. Swapping in a first operand whose work is exhausted yields ResourceExhausted instead; neither emits a partial value.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L15: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Dependencies | L5: Atomic view dependency graph | Review section |
| Data model | L11: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L11: literal candidate | Review context |
| Traceability | L1: Serializable views, document index states and deferred evaluation | Review section |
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
