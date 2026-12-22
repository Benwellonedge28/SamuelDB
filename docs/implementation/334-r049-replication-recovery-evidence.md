---
document_id: "SDB-DOC-0CDC3635EDD110599907"
title: "Replication observations and guarantee-preserving regional routing"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/334-r049-replication-recovery-evidence"
contract_level: 3
design_path: "docs/implementation/334-r049-replication-recovery-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F29","F30","F31","F32","F75"]
prior_document_sha256: "85324cecf67eae18649c55fabc4c13f059f5733b426307e34fad70127e03ec0c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "91effccb2596a62f252f49910b4d0057521b025f4f5bf3c6b0bb548dd22ad7c4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Replication observations and guarantee-preserving regional routing

**Revision 056:** [Scoped design refinement](378-r056-replica-read-contract.md); applies only to the named candidate profiles.

**Revision 049 candidate · F29/F30/F31/F32/F75.** Refines [distributed strategies](master-subdesigns/M19-distributed-strategy-profiles.md), [regional recovery](40-resilience-scrub-repair-and-dr.md), [placement](276-p029-geo-placement-enforcement.md) and [membership rule](315-r047-transaction-recovery-contract.md).

## Advisory failure observations

Each observer admits an authenticated bounded challenge scoped to observer incarnation, peer incarnation, nonce and local monotonic deadline. Start Unknown on restart. Only an authenticated reply matching the current challenge before deadline marks Responsive; a policy-defined count of missed fresh challenges yields Suspect. Late or wrong-incarnation replies do not clear missing evidence. Failure observations do not vote, advance term, grant a lease or edit membership. Fixture delayed nonce 7 from the old peer cannot clear the new incarnation's Unknown state during nonce 8.

## Separate durable and applied lag

One fresh exchange compares sampled leader commit index H in a named group/incarnation/term/configuration against authenticated follower evidence at the same basis. Follower reports greatest proven contiguous durable and applied prefix indices bounded by H, never substitutes its raw uncommitted log tail. Require 0≤applied≤durable≤H and evidence for matching prefixes. Publish separate entry gaps H−durable and H−applied. Expiration, incompatible coordinate, incomplete proof or invalid ordering yields Unknown, never zero or a synthetic estimate in milliseconds. Neither gap grants strong read authority. Fixture H=100, durable=98 and applied=95 gives 2 and 5; last-incarnation evidence refuses.

## Regional preference cannot weaken consistency

Pin one catalog, policy and scope basis. Before sending payload filter candidates by transport/artifact policy, endpoint identity, required guarantee and minimum coordinate capability. Rank by explicit requested region order then stable peer ID. Default false for inter-region fallback: check only the first requested region in that case; when enabled, consider remaining requested allowed regions. Health may remove candidates, never relax policy, freshness or guarantee. Revalidate authority before publication; unavailable never exposes a prohibited route. Fixture A first only stale, B next strong allowed, C fastest prohibited: strong without fallback refuses; with fallback contacts only B. A policy change blocks stale results even if the prior route completed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L17: literal candidate | Review context |
| Invariants | L1: Replication observations and guarantee-preserving regional routing | Review section |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L7: Advisory failure observations | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L9: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | L8–11, Advisory failure observations; L10: Each observer admits an authenticated bounded challenge scoped to observer incarnation, peer incarnation, nonce and local monotonic deadline. Start Unknown on restart. Only an authenticated reply matching the current challenge before deadline marks Responsive; a policy-defined count of missed fresh challenges yields Suspect. Late or wrong-incarnation replies do not clear missing evidence. Failure observations do not vote, advance term, grant a lease or edit membership. Fixture delayed nonce 7 fr […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
