---
document_id: "SDB-DOC-5451A38DF7863AE3064A"
title: "M19: Routing strategies, replica modes and cluster control"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M19-distributed-strategy-profiles"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M19-distributed-strategy-profiles.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-5451A38DF7863AE3064A-E1F46BF1B7"]
referenced_requirement_ids: []
prior_document_sha256: "7afcc7e3b277d2a2173cc92ac78dae2dc70fd4ce04fb96b4fbe0f6591ccded3a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ac0ec5adf905652fe26ca925172bc065531d74cc1de8b77ae6a34188838b21e0"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-5451A38DF7863AE3064A-E1F46BF1B7"]}}
---

# M19: Routing strategies, replica modes and cluster control

**Revision 053:** [Scoped design refinement](../360-r053-distributed-depth-contract.md); applies only to the named candidate profiles.

**Revision 049:** [Scoped design refinement](../334-r049-replication-recovery-evidence.md); this takes precedence for its named first profiles only.

**Proposed supplement; retain G4/G5/G6 gates.** [Replication and placement](../12-replication-and-placement.md), [elastic topology](../42-elastic-sharding-and-distributed-query.md) and [recovery](../40-resilience-scrub-repair-and-dr.md) remain authority. Reuse planned distributed, replication, cluster and governance contracts; Safe Rust only.

## Strategy authority
RoutingProfile binds strategy/version, canonical typed-key codec, scope/placement constraints, manifest digest, map epoch and deterministic parameters; owner lookup returns an admitted writer group and epoch, not an authority grant. Range uses half-open comparator bounds; key-based binds explicit typed key ownership; stable hash uses attested algorithm/version and manifest partition mapping; consistent hash uses ordered ring tokens, explicit wraparound and stable tie rules; time routes by specified effective/recorded clock domain, unit and closure/boundary regime; geography filters admitted placement before deterministic routing, never using IP or locale as permission. Custom providers are isolated, deterministic, declared and qualified under extension policy. All profiles refuse ambiguous overlaps, gaps in required coverage, incompatible codec/epochs, illegal region, unknown time version and untrusted or failed provider. No change to mapping from runtime node discovery. Changing partition function is a staged copy/catch-up/fence/publish transition, not reinterpretation of existing rows.

## Replica and control workflow
Primary/follower and multi-replica topologies distinguish voting, nonvoting catch-up and archival copies. A synchronous committed result counts only qualified durable voting proof. An async replica reports applied/sent coordinates, measured lag or Unknown, never stands in for quorum, and cannot self-promote. Discovery or failure detector proposes observations only; authenticated approved membership and consensus issue authority. Rejoin state: Quarantined/Excluded → Reauthenticated → Stage verified same-incarnation state or approved fresh snapshot → CatchUp → Verify matching frontier → Learner/Current per membership decision. No dirty suffix repair of committed facts. Reconcile causal/source positions, not wall-clock drift. Route by authorized region and requested guarantee; if no eligible region, fail explicitly. Quorum partition denies strong writes/reads as specified rather than downgrading. Cluster admin supports scoped inspect, compare, plan, authorize, execute and verify with expected topology epochs and receipts; readiness cannot be configured by detector alone.

## Acceptance
Replay typed routing fixtures for each admitted strategy across two processes; hash ring wrap and time boundaries are stable after restart. Change an algorithm/placement epoch mid-move and reject stale writes. An unknown peer or timer must not vote, join or repair. Partition asynchronous follower, expose lag, verify it cannot certify commit or promote without separate recovery evidence. Corrupt a rejoining candidate, refuse until verified; test disallowed staging or fallback regions and a stale admin approval.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Scope | L10: literal candidate | Review context |
| Ownership | L9: Strategy authority | Review section |
| Does not own | L9: Strategy authority | Review section |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L7: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L12: Replica and control workflow | Review section |
| Algorithms | L10: literal candidate | Review context |
| State management | L10: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L10: literal candidate | Review context |
| Reliability | L13: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Persistence | L13: literal candidate | Review context |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | L10: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | L16: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L7: literal candidate | Review context |
| Testing | L15: Acceptance | Review section |
| Implementation plan | L12: Replica and control workflow | Review section |
| Acceptance criteria | L15: Acceptance | Review section |
| Traceability | L13: literal candidate | Review context |
| Design decisions | L13: literal candidate | Review context |
| Risks | L13: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L7: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-5451A38DF7863AE3064A-E1F46BF1B7 | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L16–19, Acceptance; L17: Replay typed routing fixtures for each admitted strategy across two processes; hash ring wrap and time boundaries are stable after restart. Change an algorithm/placement epoch mid-move and reject stale writes. An unknown peer or timer must not vote, join or repair. Partition asynchronous follower, expose lag, verify it cannot certify commit or promote without separate recovery evidence. Corrupt a rejoining candidate, refuse until verified; test disallowed staging or fallback regions and a stale  […]; existing IDs TEST-5451A38DF7863AE3064A-E1F46BF1B7 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
