---
document_id: "SDB-DOC-D496DC63DCABC3119AB2"
title: "Transaction, storage and replication telemetry evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/341-r050-operator-evidence-contract"
contract_level: 3
design_path: "docs/implementation/341-r050-operator-evidence-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F11","F26","F29","F56","F75"]
prior_document_sha256: "c3d488b6df0c6ead025a8965cb5771fdb65706d8329a4f06a43ced562a41993c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a298675443961b82789756538aab8aaa3b7e95f0f6f6402bd079722c5a71b639"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Transaction, storage and replication telemetry evidence

**Revision 057:** [Scoped design refinement](386-r057-cluster-operator-contract.md); applies only to the named candidate profiles.

**Revision 050 candidate · F11/F26/F29/F56/F75.** Refines [observability](../operations/OBSERVABILITY.md), [transaction execution](72-d1c-transaction-execution.md), [checkpoint and restart](57-restart-checkpoint-and-durability-evidence.md), [metric registry](310-client-stream-and-telemetry-reconciliation.md) and [replication evidence](334-r049-replication-recovery-evidence.md).

## Do not count observations as proofs

Local attempt terminal metrics count a named process/attempt transition. A distinct local durable-decision counter increments only on that authority's first observed new completed persistence transition with a typed Commit/Abort. Receipt lookup, retransmission, recovery replay and follower apply never increment it. Label process epoch, and do not compare or aggregate as an exact decision ledger across crash boundaries. A crash may lose the metric even though independently verifiable persisted evidence remains. Disconnect never counts as durable abort. Fixture a locally committed write loses reply before restart; query receipt recovers it, but recovery and duplicate lookups leave new-process counter unchanged.

## Checkpoints and local errors

Checkpoint status Verified/Unknown/Unsupported is separate from optional age; age requires a same-process monotonic measurement from successful authoritative checkpoint publication, unless an explicitly qualified equivalent profile is introduced. Failed barriers do not reset age, and recovered existence after restart without comparable clock evidence is not age zero. Count each first observed typed provider failure by bounded operation and stage per attempt, not by number of log lines. Do not attach path, customer, account or row values. Fixture failed directory flush leaves previous publication age; restart clears age while valid restored checkpoint can still be Verified.

## Export sampled lag without invented duration

Reuse the R049 authenticated sample basis and report separate commit-to-durable and commit-to-applied entry gaps; expiry or incomparable lineage yields Unknown with no value. No duration from index delta, and detailed node/scope data require explicit authorization separate from bounded global metric labels. Fixture source 110 and applied 105 on matched lineage yields five positions; same numbers across term or incarnation mismatch expose no lag value and cannot qualify a strong read.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L15: Export sampled lag without invented duration | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L17: literal candidate | Review context |
| Errors | L11: Checkpoints and local errors | Review section |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | L1: Transaction, storage and replication telemetry evidence | Review section |
| Testing | L1: Transaction, storage and replication telemetry evidence | Review section |
| Acceptance criteria | L1: Transaction, storage and replication telemetry evidence | Review section |
| Traceability | L9: literal candidate | Review context |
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
