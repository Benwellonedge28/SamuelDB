---
document_id: "SDB-DOC-F45C4486DFC67395A9F0"
title: "Transaction read pins, deadlock arbitration and constraint publication"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/340-r050-transaction-boundary-contract"
contract_level: 3
design_path: "docs/implementation/340-r050-transaction-boundary-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F12","F13","F15","F76"]
prior_document_sha256: "14d523e824848bd610fdf5c558f59d89392bc0197ad39884f51d83285de5c38a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8fc703f1584d4b1c0d0ba52d4593fd7bf5a43c96bb2b3daa28cd3236782cbb1c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Transaction read pins, deadlock arbitration and constraint publication

**Revision 051:** [Scoped design refinement](345-r051-foundation-bindings.md); applies only to the named first profiles.

**Revision 050 candidate · F12/F13/F15/F76.** Refines [read isolation](master-subdesigns/M14-read-isolation-profiles.md), [nested transaction locking](41-locking-nested-transactions-and-audit.md), [victim choice](272-p025-deadlock-victim-decisions.md) and [catalog constraints](06-catalog-schema-and-constraints.md).

## Deadlock is a checked authority transition

Build exact wait edges from one lock-table generation, including earlier incompatible queued requests only when the admitted fairness policy actually blocks the waiter. Apply the prevailing victim priority order: lowest protection, newest admission ordinal and canonical ID tie break as already specified. Under the single transaction/lock arbitration point revalidate all cycle edges and the victim's ActiveAbortable state. Atomically mark AbortRequested before commit admission can win; release locks only upon definitely aborted outcome. A stale graph or uncertain decision never qualifies. Fixture cycle dissolves, T2 enters DecisionPending before detector acts: no abort; a truly recreated cycle can abort one eligible victim once.

## First statement scheduling and cut timing

Repeatable Read acquires a pin atomically with successful Begin, even when empty; Read Committed pins at each admitted read statement, never parse or queue time. First profiles admit one live statement ordinal per transaction; concurrent overlap is StatementBusy. Same-statement paging and resumptions keep the original pin; retry after seal does not reexecute that ordinal. Release on closure or qualified expiration, not before downstream operation completes. With Begin at 10, commit 11 before statement one and commit 12 mid-page, RR sees 10 twice; RC sees 11 on all first pages and 12 on the second statement.

## Restrict parent comparison-key changes

Under [FK1](338-r050-model-operator-contract.md) compare authoritative final tuples; a parent primary comparison-key UPDATE is delete-old plus insert-new in one staged view. Check that no non-exempt child still points to old key using scoped complete reverse index or a qualified exact scan with conservative relation predicate protection. A miss in an unqualified index does not establish absence. Retargeting the child in the same root succeeds independent of staging order; a concurrent reader/writer path creating an orphan conflicts. Cascade is explicitly unsupported in this bounded profile and never silently converted to RESTRICT.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L7: Deadlock is a checked authority transition | Review section |
| Does not own | L7: Deadlock is a checked authority transition | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L9: literal candidate | Review context |
| Integration | L13: literal candidate | Review context |
| Concurrency | L1: Transaction read pins, deadlock arbitration and constraint publication | Review section |
| Scalability | L17: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L13: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L17: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L9: literal candidate | Review context |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
