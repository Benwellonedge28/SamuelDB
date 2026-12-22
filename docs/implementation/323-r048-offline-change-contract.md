---
document_id: "SDB-DOC-E2272BEDA262284A3FE4"
title: "Offline inbox, causal settlement and edge identity"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/323-r048-offline-change-contract"
contract_level: 3
design_path: "docs/implementation/323-r048-offline-change-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F21","F30","F34","F35","F61"]
prior_document_sha256: "19a4ea22fc8bc8cb5fe8e10624c2cd93ffa5b98aea4b3eb508619f0f555c9322"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3ec756edf12e1d5709e564e58de25ce2037a47c8c6120a27a72a358ad13dcdf4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Offline inbox, causal settlement and edge identity

**Revision 058:** [Scoped design refinement](390-r058-offline-settlement-contract.md); applies only to the named candidate profiles.

**Revision 048 candidate · F21/F30/F34/F35/F61.** Refines [sync and CDC](13-sync-cdc-and-ingestion.md), [bounded reconnect](201-offline-bounded-reconnect.md), [conflict resolution](226-p082-offline-conflict-resolution.md), and [re-enrollment](228-p084-device-revocation-reenrollment.md).

## Inbound batches are distinct from provisional work

In one local transaction install a complete authorized source-commit batch into the base, record stable event/digest deduplication, and advance its contiguous signed resume coordinate. Acknowledge sender only after qualified local durability. A repeated batch validates old identity/digest before no-op; divergent bytes refuse and invalidate the stream position. Keep immutable outbox and provisional projection separate: matching inbound values do not accept pending local operations. During bootstrap stage a new base and switch only after complete finish proof; invalidate stale compare contexts, retain pending bytes and original identities. Fixture: crash before and after commit/ACK and replay, yielding no skipped or duplicate effect. A partial reseed leaves the prior projection and pending edit intact.

## A finished delivery is not necessarily an accepted dependency

ConflictRecorded labels a terminal delivery receipt without effect acceptance. Dependency satisfaction requires exact Accepted evidence for the previously named predecessor identity and intended effect digest. In first profile admit backward references within the same origin incarnation only. An authoritative conflict or rejection yields terminal BlockedDependency without effects; uncertainty keeps the dependent pending, and the transport prefix never skips uncertainty. A reviewed successor, rebase or discard cannot satisfy the original reference; create an explicit linked new identity/binding. Fixture: 1 conflicts, 2 depends on 1, and 3 is independent. Durable statuses for 1 and 2 can permit progressing to 3, but a replacement for 1 can never cause old 2 to apply.

## Device credentials confer no peer authority

Different credential audiences, trust and typed identities apply to EdgeDevice and ReplicaPeer, even when hosted together and raw hardware IDs match. Edge negotiation admits only qualified Sync/CDC scopes, never votes, peer snapshots or learner rights; refuse role mismatch before modifying term, storage or membership. A deliberate colocated learner enrolls independently using a distinct replica identity and verified replication state, with no votes until explicit qualification/promotion. Revoking an edge does not edit consensus membership. Fixture: edge credential replay as peer fails before changing term; independently enrolled learner begins without imported cache or outbox and has weight zero.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L15: Device credentials confer no peer authority | Review section |
| Does not own | L15: Device credentials confer no peer authority | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L11: A finished delivery is not necessarily an accepted dependency | Review section |
| Data model | L9: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L13: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | L13: literal candidate | Review context |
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
