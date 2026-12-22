---
document_id: "SDB-DOC-768A48278DB972FAF697"
title: "Coordinator home, enrollment drain and route-safe resolution"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/382-r057-cross-shard-transaction-contract"
contract_level: 3
design_path: "docs/implementation/382-r057-cross-shard-transaction-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F04","F23","F32","F33","F77"]
prior_document_sha256: "27bc9509c830fdde6e099622b0a2fe14ccb8c17189a1c8b9c3c5a3bbb3fd544a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "697e5077edabdc8fa62c42684a3eae4a566896bbd7cb13823006596b591c123d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Coordinator home, enrollment drain and route-safe resolution

**Revision 057 candidate · F04/F23/F32/F33/F77.** Refines [DT1](192-distributed-durable-decision-fencing.md), [participant recovery](193-distributed-participant-outcome-recovery.md), [membership takeover](216-p023-prepared-membership-takeover.md) and [reshape](275-p028-shard-split-merge.md).

## A redirect cannot change the decision authority

First profile binds each operation identity at admission to one catalog-authenticated commit-domain coordinator identity/incarnation plus exact request and participant-set digest. A leader or endpoint may change, but Begin and Resolve must target the same logical home under independently verified authority. Router hints never license selecting a new owner by nearest region, trial fan-out or previously responsive participant. After possibly dispatched work with an unverified or unreachable home return Unknown and preserve original resolution identity; don't submit a new Begin. Fixture leader of C changes while P and Q prepare; C2 in a delayed redirect has no right to perform new admission. Valid successor of C resolves the existing result.

## Drain enrollment, not just prepared intents

Durable Begin records dependencies on exact range ownership generations before prepare. The first profile uses the authoritative indexed coordinator ledger under the same commit-domain ordering to freeze old-generation enrollment and enumerate all references through a committed fence, including transactions not yet prepared on that shard. No delayed old-map Begin can enter after the cut. Require authoritative terminal results for all dependencies and completion/retention evidence for applicable effects before cutover. Never edit participant sets or route old work to new owner to finish preparation. A delayed prepare rejected after local fence proves only local non-admission, not global abort. Fixture pause after Begin before B prepare, try to move B: late prepare cannot admit, move waits for actual coordinated terminal evidence, and unavailable coordinator leaves state UNKNOWN rather than authorizing publication.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: A redirect cannot change the decision authority | Review section |
| Does not own | L5: A redirect cannot change the decision authority | Review section |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
