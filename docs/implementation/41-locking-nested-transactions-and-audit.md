---
document_id: "SDB-DOC-7DCF562A65150A5AFD0E"
title: "Pessimistic concurrency, closed nesting and transaction audit"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/41-locking-nested-transactions-and-audit"
contract_level: 3
design_path: "docs/implementation/41-locking-nested-transactions-and-audit.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F33","F76"]
prior_document_sha256: "fcd0ae34b328e61818b88016f023473fc064ea23ae7ae5334b258ea2374230bb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7a608b077e9459fa19d7e99368fdd2084b561a0bd7425c8f72cc117b160b892"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Pessimistic concurrency, closed nesting and transaction audit

**Revision 050:** [Scoped design refinement](340-r050-transaction-boundary-contract.md); this takes precedence for its named first profiles only.
**F76; G6.** G2 serialized optimistic validation remains the reference. This profile adds pessimistic locking and closed nested transactions; it does not let a nested child commit independently. See [local commit](04-wal-and-local-commit.md) and [distributed transactions](12-replication-and-placement.md). PostgreSQL's [explicit locking and deadlock documentation](https://www.postgresql.org/docs/current/explicit-locking.html) informs the test model, not drop-in syntax.
 
A request explicitly selects Optimistic or PessimisticQualified. Snapshot mode remains coherent MVCC plus validation of conflicting writes/constraints and is not serializable. Serializable covers protected predicates and phantom conflicts, with coarse whole-object lock/dependency when exact range cannot be proven. Shared/exclusive locks scoped by tenant, object, sorted key/range, profile and transaction root. Acquire in declared canonical order when possible, count waits and reservations and respect cancellation/deadline. Track wait-for edges keyed to current transaction generation and lock epoch; a bounded detector validates a cycle under coordinator/fenced authority before choosing an uncommitted abortable victim, using policy class then youngest order and typed ID tie-break. Never abort irrevocable or possibly committed/prepared participant merely on timeout; if cycles cannot safely be resolved, stop new reservations/escalate and keep outcomes recoverable. Snapshot and lock pins expire only with explicit policy/cancel state.
 
Closed nesting uses RootTx and typed child scopes with offsets and staged write/intent sets. ChildCommit merges its changes into parent's staged snapshot, never durable publication. ChildAbort drops only child effects and conservatively retains relevant read dependencies. Parent decides all nested and multi-model effects together. Nested scope with remote effect or independent external call rejects. Savepoints remain lightweight offsets and don't create new commit authorities. Root outcome record includes authorized participants, staged affected scope, cancellation phase, commit frontier and immutable scoped audit/receipt coverage. A long-running transaction receives resource lease/expiry and explicit what-can-still-commit status. Idempotency uses core scope and cannot skip authorization. Independent prepared distributed decisions follow F33, never local victim rollback.
 
**C-76:** deterministic deadlock victim and prevention under lock ordering, optimistic/pessimistic history equivalence where advertised, predicate/phantom test, nested abort/merge then parent abort, root cancellation after durable commit, long transaction resource expiry and prepared participant not aborted by local timeout. Treat partition/quorum loss separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Ownership | L6: literal candidate | Review context |
| Does not own | L6: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L6: literal candidate | Review context |
| Dependencies | L6: literal candidate | Review context |
| Data model | L6: literal candidate | Review context |
| Interfaces | L6: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: Pessimistic concurrency, closed nesting and transaction audit | Review section |
| Scalability | L6: literal candidate | Review context |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L6: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L4: literal candidate | Review context |
| Observability | L8: literal candidate | Review context |
| Testing | L4: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Pessimistic concurrency, closed nesting and transaction audit | Review section |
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
