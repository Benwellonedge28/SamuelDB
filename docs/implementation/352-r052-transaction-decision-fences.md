---
document_id: "SDB-DOC-FAE9BB5E7E8005F4BBD7"
title: "Local decision evidence and transaction lifecycle fences"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/352-r052-transaction-decision-fences"
contract_level: 3
design_path: "docs/implementation/352-r052-transaction-decision-fences.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F04","F11","F12","F13","F15","F56","F76"]
prior_document_sha256: "2c0992677311afa63ded60c9c0e35a198b31669c2a2937ea7bf2fc33aa337b14"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0362fc1c0fd929a6746a3f22febd7e10ff6faf0499e8313ed8987baf648e6234"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Local decision evidence and transaction lifecycle fences

**Revision 056:** [Scoped design refinement](379-r056-replicated-authority-contract.md); applies only to the named candidate profiles.

**Revision 052 candidate · F04/F11/F12/F13/F15/F56/F76.** Refines [WAL and commit](04-wal-and-local-commit.md), [terminal outcome format](56-terminal-outcome-and-wal-decision-format.md), [barrier protocol](90-d1c-genesis-rotation-and-ack.md) and [savepoints](271-p024-savepoint-resource-release.md). No new persisted record layout or D1C feature is assigned.

## Barrier proof and restart publication

Bind append attempt to qualified store/writer incarnation, immutable member, exact terminal physical ordinal and end offset, and admitted digest. A returned barrier covers only terminals whose complete ends lie in its proven prefix on that exact member and fence. Current authority checks at receipt publication still apply. A batch barrier through offset 160 covers A ending 160, not B at 220; completion from a retired writer cannot authorize new-fence receipts. Recovery may independently attest and resolve exact proven bytes, never reexecute the effect.

Publish verified recovered catalog, rows and authorized outcome view coherently. Before installation the affected store stays not-ready, never old-schema success or synthetic NotAdmitted. Fixture durable Create followed by reply loss and torn later data transaction: two staged restarts recover the same single catalog epoch step and no later row effects. A retained result exists only where the profile supports replayable DDL; otherwise compare internal verified decision evidence.

## Worker fences and savepoint identity

Bind private staging completion to root incarnation, live statement ordinal and monotonic worker generation. Cancel/rollback detaches invalidated staging and changes generation under the same root serialization that admits merge or seals. A late completion cannot publish deltas or release transferred reservations twice. Cancellation after root seal does not establish abort and must resolve original scoped operation. Savepoint tokens are scoped, nonreused marker ordinals, not names or offsets. Remaining target stays valid after rollback; released/deleted markers never revive. Fixture recreate S at identical offset, then deliver stale worker and old RollbackTo: neither affects live staging.

## Result rows are separate from a terminal receipt

When a qualified future SQL profile exposes RETURNING, explicit transaction rows are provisional and scoped to root/statement/overlay; they cannot become a committed change feed. Autocommit publishes only after durable local application and current authorization. Same-key resolution returns original receipt; it can return original rows only with separately admitted atomic retained payload, otherwise ResultNotRetained. Never rerun a mutation or reread replacement values. Fixture original x=2 reply lost, later x=3: original resolution never returns 3 as the prior result. No RETURNING is introduced to typed D1C.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: Local decision evidence and transaction lifecycle fences | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L1: Local decision evidence and transaction lifecycle fences | Review section |
| Testing | L1: Local decision evidence and transaction lifecycle fences | Review section |
| Acceptance criteria | L1: Local decision evidence and transaction lifecycle fences | Review section |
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
