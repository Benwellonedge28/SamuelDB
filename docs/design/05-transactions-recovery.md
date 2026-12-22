---
document_id: "SDB-DOC-47C3B9E7422DCCCBC0D0"
title: "ACID transactions, WAL, MVCC, checkpoint and recovery"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/05-transactions-recovery"
contract_level: 1
design_path: "docs/design/05-transactions-recovery.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "5f38a65ebcf0bb86e41394001f4dccfd10bbebca7ed9a48cd4e11e0584bed66a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "93898516314e4f611a41fb4222d7d2f401a212330ac2b127ac1ad383555c3912"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# ACID transactions, WAL, MVCC, checkpoint and recovery
**Status: proposed.** Transaction controls outcome/visibility, WAL orders durable records, recovery reconstructs the committed state without invoking application logic.

## Local algorithm and invariants
Take a coherent snapshot and record observed versions, predicates/ranges, writes and schema epoch. First write coordinator serializes validation through publication. Detect conflicting intervening changes and phantoms, including constraint and catalog changes. Track the whole object conservatively if a predicate cannot be instrumented; otherwise reject Serializable. Snapshot is an explicitly weaker mode. Read-only snapshot uses one consistent coordinate. Savepoints revert staged changes; they do not commit.
 
Stage mutations, constraint evidence and transaction audit/outbox facts. Append records and a commit marker with digest and last sequence; sync through marker before publishing visibility or durable acknowledgment. A cut after sync but before response yields an unknown outcome: client resolves by transaction receipt or scoped idempotency key. Store request digest and reject different payload under a reused key. Define a retention horizon; expiry is not permission to retry blindly. Cancel before decision may abort; after a decision, cancel waiting only. Limit snapshot age with a typed error and never reap pinned versions silently.

Recovery validates manifest and required prefix, applies complete checksum-valid committed batches above checkpoint, and ignores only an incomplete uncommitted tail. A required prefix gap or invalid commit marker fails closed. Replaying twice produces the same visible state. Checkpoint retains durable outcome/index/cursor information; truncate only after every relevant backup, replica, CDC and reader pin releases.
 
## Evidence
Use serial history oracles, write skew/phantom/lost update and DDL tests; inject faults before and after each barrier. Test key reuse, ambiguous outcomes, checkpoint interruption, repeated replay and backwards compatibility. Separate process-crash results from OS and power-loss evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | L4: Local algorithm and invariants | Review section |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L4: Local algorithm and invariants | Review section |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L5: literal candidate | Review context |
| Algorithms | L4: Local algorithm and invariants | Review section |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L5: literal candidate | Review context |
| Reliability | L7: literal candidate | Review context |
| Recovery | L1: ACID transactions, WAL, MVCC, checkpoint and recovery | Review section |
| Persistence | L1: ACID transactions, WAL, MVCC, checkpoint and recovery | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L12: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Evidence | Review section |
| Traceability | L7: literal candidate | Review context |
| Design decisions | L7: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
