---
document_id: "SDB-DOC-6A7A25A0D779CEFC187F"
title: "Durable jobs and explicitly compensated workflows"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/30-durable-workflows-and-sagas"
contract_level: 3
design_path: "docs/implementation/30-durable-workflows-and-sagas.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F67"]
prior_document_sha256: "19856a75632eebd658f9ee7872cd213c2df352899a6261d5b124d2b0fbdf441c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "19fecba5d3c644b198734ac4285cb0ff97e3ec7583173ad94a587890d87d2371"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Durable jobs and explicitly compensated workflows
**Feature F67. Gate G6.** Controlled multi-step work over approved operations only. Use [durable commit and idempotency](04-wal-and-local-commit.md), [outbox/CDC](13-sync-cdc-and-ingestion.md) and [scope](09-security-and-crypto-profile.md). A workflow is not a database transaction across a third party. No arbitrary external APIs, free-form automation scripts or transferred real funds in this first profile.

## State and append-only events
JobDescriptor: scope, template/version digest, caller authorization reference, defined state graph, trigger window, queue/budget, object references and compensation policy. Run identity = template + trigger window or caller-supplied scoped operation key + stable digest. Step identity = run + stable step ID + logical attempt generation. Event log runs Pending→Leased→Running→Committed/Succeeded, FailedRetryable, FailedDefinite, WaitingForResolution or CancelRequested→Cancelled (only where compatible with durable effect). Run terminal states: Completed, Failed, Cancelled, Compensated or RequiresManualResolution. Pinned submitter policy is not future privilege: reauthorize each execution step and explicit external effect at its boundary. Store scheduled relative to named UTC instant or versioned recurrence with stable occurrence identity; wall clock wakes work, never decides commit.

An atomic transaction claims lease with increasing fencing epoch and visible expiry; workers check live fence immediately before local action. Worker crash allows expiry/reclaim when scope holds. Persist new event and local work/idempotency receipt atomically. Remote effect assembly uses durable outbox task + an approved adapter with documented idempotency key/outcome lookup; ordinary network failure can leave external effect unknown. If adapter cannot prove a duplicate is harmless or provide the earlier outcome, stop in WaitingForResolution; do not blindly retry. Do not infer real side effects from a scheduled or accepted lease. Bounded backoff uses profile max age, budget and expiry; terminal history surface is redacted and auditable.

Compensation is an explicit approved forward action linked to earlier receipt, never deletion or rollback of authoritative history. Workflow containing irreversible or regulated actions publishes the necessary gate before step execution. No default compensation revokes customer funds or backdates a ledger write. Cancellation stops new steps and propagates to allowed in-flight work; after commit it does not undo durable/external effect. Restore does not execute historical task events automatically; outbound dispatch resumes only after fencing old run and qualifying connector status.

**Acceptance A-67:** use synthetic import → validate → publish → record notification event; kill workers before/after claim/delivery, create lease steal, expired grants and duplicate trigger, then verify one scoped durable effect and audit linkage. Force unknown adapter outcome; stop for resolution rather than doing second notification/write. Replay and restore do not redispatch effects, and approved compensation preserves original receipt.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L2: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L1: Durable jobs and explicitly compensated workflows | Review section |
| Integration | L5: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: literal candidate | Review context |
| Security | L2: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L2: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: literal candidate | Review context |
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
