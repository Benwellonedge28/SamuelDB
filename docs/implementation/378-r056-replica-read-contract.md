---
document_id: "SDB-DOC-76D86F5F8F0654ADEEBD"
title: "Exact follower reads, strong barriers and scoped reconnect hints"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/378-r056-replica-read-contract"
contract_level: 3
design_path: "docs/implementation/378-r056-replica-read-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F24","F25","F29","F30","F31","F32"]
prior_document_sha256: "f795766b3300908942dcdc06364bfceda71d97ce484d8b9b9b52df5582045433"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1b5470f06436fd80af4189b0b29f85a36f66cc387cf5dd2247f14b2fb7d80c45"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Exact follower reads, strong barriers and scoped reconnect hints

**Revision 071:** [Routing](../../crates/samueldb-distributed/src/routing.contract.md) and [query release](../../crates/samueldb-distributed/src/query.contract.md) explicitly distinguish live permission from retained exact data. Topology changes fence outstanding cursors; fresh history admission requires current exact source/coverage proof.

**Revision 056 candidate · F24/F25/F29/F30/F31/F32.** Refines [replication and read index](12-replication-and-placement.md), [retained distributed reads](273-p026-distributed-read-only.md), [membership](315-r047-transaction-recovery-contract.md), [regional routing](334-r049-replication-recovery-evidence.md) and [same-store commit floor](353-r052-durable-client-compatibility.md).

## Strong reads require current proof and applied state

Leader first proves a committed entry in its current term, then captures commit index B and issues a unique read context bound to group/incarnation, term, applicable configuration and B. Count distinct eligible current acknowledgers for only this nonce; joint configuration requires both qualified majorities under the governing rule. Wait until verified applied≥B, pin exact qualified view at B, and recheck authority and policy before release. If history at B is not retained or term/quorum/config changes, return typed unavailable instead of choosing another mode. Fixture old heartbeat ACKs cannot satisfy nonce; receipt through B without apply through B is not enough.

## Stale follower reads are exact and explicit

ReplicaSnapshot(group,retained_cut) requests an exact retained read point only after router and policy qualify the replica. Prove current group/store incarnation, logically applied prefix at that cut and schema binding; independently reauthorize result. No cursor moves to newer point, restarts in a new incarnation, or advertises strong read. Durable-but-unapplied log and lag metrics grant no visibility. Fixture applied 98/durable 100, request 97 yields exact old row if retained; request 99 refuses. Strong read cannot silently fall back to this option.

## Redirect is not execution permission

A redirect only hints an allowed destination identity under authenticated origin, cluster/incarnation, group, routing epoch and requested profile. Resolve through independently admitted topology, verify placement and current destination identity and open a fresh authenticated channel for the same supported capability; don't forward application credentials to a supplied arbitrary endpoint. Bound retries and repeated route tuples; if unqualified refuse without weakening consistency. After possible mutation dispatch only original scoped Resolve is authorized by reconnect, not a second write. Fixture stale former leader redirects protected read into prohibited region: don't send data or credentials. An allowed redirect after reply loss resolves existing receipt only.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Exact follower reads, strong barriers and scoped reconnect hints | Review section |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L17: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | L13: literal candidate | Review context |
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
