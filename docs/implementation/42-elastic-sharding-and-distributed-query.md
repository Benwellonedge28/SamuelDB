---
document_id: "SDB-DOC-CAE80613D5E29DC05A6A"
title: "Elastic sharding, placement and distributed query"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/42-elastic-sharding-and-distributed-query"
contract_level: 3
design_path: "docs/implementation/42-elastic-sharding-and-distributed-query.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F29","F33","F75","F77"]
prior_document_sha256: "137dfe541ebceeb1fcaa61c527d9603e519a73de0ba2d06044bd222f6dd7a912"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "74b52c033d49c79e19c5ac9af854541f46f83877ce1462994a487d859daf4b32"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Elastic sharding, placement and distributed query

**Revision 057:** [Scoped design refinement](383-r057-fragment-and-merge-contract.md); applies only to the named candidate profiles.

**Revision 053:** [Scoped design refinement](360-r053-distributed-depth-contract.md); applies only to the named candidate profiles.
**F77; G6 after F29–F33 and F75.** Existing contracts define consensus, epoch fencing and distributed decisions. This profile adds automatic plans, split/merge operations and qualified parallel query. Do not conflate node discovery with membership; new nodes are untrusted until scoped authentication, allowed placement, verified snapshot/log and authorized introduction.
 
## Control plane and topology
ShardMap metadata identifies disjoint typed key intervals [low,high), tenant/key/placement context, group+epoch, qualified consistency class and authoritative owner. Plan split/merge/move after measured load/skew, policy constraints, expected key distribution, capacity and reversible target feasibility. Decide only with matching topology/placement epochs. In first automatic mode enable independently per tenant/profile, bounds/hysteresis/cooldowns, one controlled transition per intersecting range and manual override. Dry-run estimates copy bytes, latency/quorum impact and potential outage; no hidden global throughput promise. Split: take verified snapshot, copy each candidate range, replay both relevant progress streams through common F, pin all required history, fence old ranges and publish destination mapping transactionally. Merge: require contiguous equal-policy ranges with compatible membership/keys/snapshot; validate coverage no overlap/gap, resolve outstanding prepared work and fence sources before one new map epoch. Movement/scale down never removes the last qualified copy. Abort only before commit or via verified newer migration, never by re-enabling old authority behind stale map.
 
Read program carries requested topology, versioned typed plan, source/shard frontiers, precision/collation/security and declared aggregation scope. Coordinator pushes only equivalent authorized fragments, tracks anti-dup replay identity and applies exact merge by stable key or profile ordering. Strong distributed reads require qualified coherent common frontier; otherwise state per-shard snapshots explicitly or reject. Partial results are terminally marked and off for money/integrity workflows. Cross-region writes use declared F33 interface only; partitions don't switch automatically to eventual semantics for authorized writes. Region choices apply to replicas, spill, backup and staging, not just home shard. Logical schema and driver contracts persist when moving qualified profiles; report unsupported provider capabilities.
 
**C-77:** hotspot transient vs sustained trigger, split two queues with commit at fence, merge preserving exact contiguous keys, stale routed mutation refusal, region/residency denial, node discovery not authorization, parallel aggregate parity and loss of required shard cannot look complete. Test elastic downsize cannot violate quorum or backup pins.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L6: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L6: literal candidate | Review context |
| Observability | L6: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | L9: literal candidate | Review context |
| Traceability | L11: literal candidate | Review context |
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
