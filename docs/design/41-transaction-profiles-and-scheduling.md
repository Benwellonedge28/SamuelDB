---
document_id: "SDB-DOC-EDA0CA870A2A2206C14D"
title: "Transaction profiles, scheduling and nested scopes"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/41-transaction-profiles-and-scheduling"
contract_level: 1
design_path: "docs/design/41-transaction-profiles-and-scheduling.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "9a5917e4d25f2c1a3a8930ca53e16d81e7dc8c31a95f0d23a56b3431ded8679c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3ff73d16bbc34182c2272438eb0d34c0b66e96d984df277af9a57efb0869eaf7"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Transaction profiles, scheduling and nested scopes
**Status: proposed.** Separate scheduler policy from isolation authority. Begin with single-store Serializable and coherent snapshots; additional approaches carry their own verification.
 
## State and priority
A durable snapshot is a named read frontier; it may support long reads within explicit expiry and governance constraints. Writers track point/predicate versions plus catalog/policy context. Use explicit admission per tenant, queue caps, deadline and age. Use conservative conflict coverage on instrumented and fallback predicates. Retry after conflict with a new snapshot while preserving scoped business key and proving earlier outcome. A long-running transaction can enter draining/cancelled before decision; it cannot take authority after its session exits. Fair scheduling does not guarantee deadline or reduce checks; resource stress must not change snapshot semantics.
 
Local nested scopes use savepoints or staged children folded into parent transaction; aborting parent undoes all unpublished changes. A truly independent nested commit would publish even if parent fails, so it is explicitly outside the first profile. Batch atomicity means one transaction boundary or a separately qualified staged publish; streamed imports that expose multiple commits are not SQL atomic updates. Future pessimistic locking needs validated lock order or bounded deadlock detection, wait graph and documented victim rules; do not abort an already durable decision. Optimistic validations cover phantoms and schema changes.
 
## Evidence
Use [PostgreSQL isolation documentation](https://www.postgresql.org/docs/current/transaction-iso.html) for distinguishing read consistency and Serializable testing categories. Build local histories with overlapping range reads, write skew, duplicate uniqueness, conflicting schema/policy, delayed publication, cancel/savepoint and queue pressure. Prove scheduling cannot hide commit/conformance evidence or starve critical recovery indefinitely under the declared fairness model.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Transaction profiles, scheduling and nested scopes | Review section |
| Scope | L1: Transaction profiles, scheduling and nested scopes | Review section |
| Ownership | L5: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Definitions | L7: literal candidate | Review context |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L4: State and priority | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | L5: literal candidate | Review context |
| Recovery | L5: literal candidate | Review context |
| Persistence | L5: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L1: Transaction profiles, scheduling and nested scopes | Review section |
| Observability | L9: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L5: literal candidate | Review context |
| Testing | L9: Evidence | Review section |
| Implementation plan | L10: literal candidate | Review context |
| Acceptance criteria | L9: Evidence | Review section |
| Traceability | L10: literal candidate | Review context |
| Design decisions | L5: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L10: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
