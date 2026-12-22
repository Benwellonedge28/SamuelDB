---
document_id: "SDB-DOC-3C2543BD6BD04AE7A318"
title: "Distributed transaction, placement and consistency profiles"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/33-distributed-consistency-and-transactions"
contract_level: 1
design_path: "docs/design/33-distributed-consistency-and-transactions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "5903cad9035a1d6bef2db215dfaf90cc5e832e6ff6b1e297f48653531ebcf70e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e3ab855274202ab4c28f2791d8c225be38262e06e1111943e7579fbc1ecf0f30"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Distributed transaction, placement and consistency profiles
**Status: proposed.** Qualify single-shard consensus before sharding or cross-shard transactions. Exact persistence and tenant authorization remain independent of topology.
 
| Mode | Authoritative read/write promise | On lost quorum |
|---|---|---|
| Single replicated shard | Fenced leader, quorum-confirmed read position applied locally, serialized commit effect | Reject strong operations; only opt-in labeled stale reads where admitted |
| Analytical snapshot | Explicit coherent frontier or a profile-labeled per-shard result, never silently choose between them | Refuse a required multi-shard snapshot or explicitly expose per-shard limitation |
| Cross-shard atomic | Future feature: one outcome across named participants with stated isolation | Prepared participants preserve intents until a replicated decision is known; resource pressure does not choose an outcome |
| Async projection | Labeled source position/lag and bounded retention, no current truth | Stale or unavailable according to profile |
| Offline writes | Device-local durability with provisional, accepted or rejected disposition | Not a quorum operation; never labeled globally committed |
 
## Candidate cross-shard contract
Coordinator assigns scope and transaction ID and replicates participant set/hashes. Participants validate under one qualified distributed concurrency method, persist prepared intents, and return bounded durable evidence. Coordinator persists one decision bound to those receipts; all commit participants use that exact decision. Participant failover resolves the same coordinator epoch. A coordinator can abort before it has committed, not invent an outcome after losing authority. If global serializability is required, the concurrency method must prevent cycles across shard interaction; 2PC supplies atomic decision but not isolation. Strict external real-time ordering requires a separate model and proof.
 
Epoch migration: stage snapshot to target, apply ordered catch-up, pause/fence source at a verified cut, reconcile locks/prepared requests, publish owner in metadata group. Target refuses stale routing/keys; logical exports and readers bind a declared frontier. A majority in one metadata group is not authority to overwrite data-group durable state. Region/residency checks include staging. Preserve one writer group even during failover or rebalancing.
 
## Evidence
Model concurrent prepare/decision, fail-stop coordinator, stale fencing, split or failed membership changes and unknown query frontier. Require single-group linearizable results under [Raft assumptions](https://web.stanford.edu/~ouster/cgi-bin/papers/raft-extended.pdf). Use the [Spanner paper](https://research.google/pubs/spanner-googles-globally-distributed-database/) to frame strict-order assumptions, not as evidence that this contract meets them.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Scope | L1: Distributed transaction, placement and consistency profiles | Review section |
| Ownership | L13: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L13: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L13: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L13: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L18: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L1: Distributed transaction, placement and consistency profiles | Review section |
| Observability | L17: Evidence | Review section |
| Interoperability | L13: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L17: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L17: Evidence | Review section |
| Traceability | L13: literal candidate | Review context |
| Design decisions | L13: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L18: literal candidate | Review context |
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
