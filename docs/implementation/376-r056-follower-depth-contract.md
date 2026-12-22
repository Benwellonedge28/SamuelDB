---
document_id: "SDB-DOC-B4AADE1CE8D1F0F83213"
title: "Follower catch-up, comparable divergence and staged rejoin"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/376-r056-follower-depth-contract"
contract_level: 3
design_path: "docs/implementation/376-r056-follower-depth-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F29","F30","F31","F75"]
prior_document_sha256: "86c033b809a2c84188d71d95d3c881257dc8e0f9d283befeb392a8e5a9850ffd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3da929d3faecfb7557cc9196291e95b244fb4cdcaa54b36c2eddd6f61f65add4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Follower catch-up, comparable divergence and staged rejoin

**Revision 056 candidate · F29/F30/F31/F75.** Refines [replicated group](12-replication-and-placement.md), [repair evidence](253-p017-replica-repair-evidence.md), [group membership](315-r047-transaction-recovery-contract.md) and [regional resilience](40-resilience-scrub-repair-and-dr.md).

## One in-flight prefix probe per peer

Scope the first catch-up append to leader term/configuration, target peer incarnation, nonce, preceding index/term and greatest sent index. A matching durable ACK can raise verified match only monotonically and within that attempt's actual sent bound. Stale ACK/NACK or negative hints cannot certify durable match. Search only retained predecessors; if repair requires earlier compacted history, stage verified snapshot instead. A conflicting committed prefix is PrefixIntegrityFault, not permission to truncate. Fixture old nonce claiming index 52 after replacement probe is ignored; current proof capped at 49 advances only to 49; request crossing retained boundary 40 uses snapshot.

## Distinguish noncomparison from corruption

Verification binds same scope/incarnation/configuration, logical profile, exact committed cut, coverage and authenticated challenge identity. Stale or different coordinate yields NotComparable rather than divergence. Comparable matching logical evidence yields LogicalMatch even where valid protected physical bytes differ; check physical validity separately. Comparable complete authenticated logical mismatch quarantines affected copy. Do not select authoritative truth by voting on arbitrary bytes; repair needs independently established same-cut source meeting recovery/placement requirements. At cuts 40 and 41 differing digests are noncomparable; equal cut/logical root with differing valid envelopes still matches; differing qualified root at 40 blocks repair unless a proven source exists.

## Re-enrollment never comes from an old receipt

Record quarantined/learning state with fresh attempt identity before staging. Verify exact target peer and current group/configuration, qualify compatibility/placement, then atomically install full staged snapshot and required log/intents/outcome state. CatchUpVerified binds installed manifest and attempt; it grants no serving or vote rights by itself. Removed peer still requires separately authorized enrollment under current membership rules. Fixture fully staged at E, reboot under E+1: old install receipt cannot enable serving/vote; requalify preserved staged bytes under a new attempt or discard them.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L15: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L15: literal candidate | Review context |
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
