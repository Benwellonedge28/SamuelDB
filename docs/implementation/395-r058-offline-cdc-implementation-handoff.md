---
document_id: "SDB-DOC-1A463C1D54D137DC42A1"
title: "Eighth implementation handoff: durable change feed and offline reconciliation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/395-r058-offline-cdc-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/395-r058-offline-cdc-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F14","F21","F23","F34","F35","F36","F56"]
prior_document_sha256: "affe5fce6609e1e7f49fe88f324c9644bc353e8f118cf1f5118991c303ed9ce9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0de65fe89009764a7eeae25aea0547ae0a1b3f9ab4d07ed5f90f386a3d0efdb3"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Eighth implementation handoff: durable change feed and offline reconciliation

**Revision 086:** [Optional-profile fixtures](417-r086-optional-profile-implementation-handoff.md#tests) distinguish scoped resume, acknowledged delivery, receipt lookup and terminal state.

**Revision 058 candidate · F14/F21/F23/F34/F35/F36/F56.** Builds on the [local durable path](355-r052-durable-implementation-handoff.md), [first server](368-r054-first-server-handoff.md) and [data movement](374-r055-recovery-and-movement-handoff.md). First deployable slice is independently scoped to one authoritative stream, one explicitly enrolled offline device and a separately named local provisional profile. Cross-domain atomic feeds, third-party delivery and production policy demand independent evidence.

| Work unit | Existing planned sources | Required exit evidence |
|---|---|---|
| Capture committed changes | [Change feed](../../crates/samueldb-cdc/src/change_feed.contract.md), [CDC durable checkpoint](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md), [local decision](352-r052-transaction-decision-fences.md) | Data effects and intent originate in one qualified commit; aborted or uncertain effects cannot appear as committed. Scope authorized projections of exact verified coordinates. |
| Snapshot and delivery | [Cursor](../../crates/samueldb-cdc/src/cursor.contract.md), [publisher](../../crates/samueldb-stream/src/publisher.contract.md), [credit/resume](126-sdl-stream1-credit-resume-and-gaps.md) | Pin snapshot plus required suffix, verify complete boundary before activation, separate transport credit/ACK from durable application. Gap never becomes an apparently complete stream. |
| Offline replay and settlement | [Offline](../../crates/samueldb-sync/src/offline.contract.md), [reconcile](../../crates/samueldb-sync/src/reconciliation.contract.md), [schema sync](../../crates/samueldb-sync/src/schema_sync.contract.md), [inbox/cause rules](323-r048-offline-change-contract.md) | Retain immutable provisional group and original digest across reconnect. Reauthorize exact scope before replay; combine accepted effects with one terminal group result or leave scope provisional/blocked. Do not redecorate a local write as accepted CDC. |
| Inspect and repair | [Sync checkpoint](../../crates/samueldb-sync/src/checkpoint.contract.md), [restart/resume](../../crates/samueldb-stream/src/restart_resume.contract.md) and [delivery receipts](266-p090-publisher-delivery-receipts.md) | Audit each immutable proof within authorized scope. Rebootstrap after retention gap without silently accepting provisional edits, replaying external effects or treating logged-in status as lifetime permission. |

## First evidence sequence

1. After an acknowledged publish, crash before client or device records receipt. Replay exact identity and prove unchanged cumulative effects and once-applied device inbox, with no external delivery promise.
2. Pin exact baseline S, perform delete/create and visible-to-hidden transitions while bootstrap runs. Expose baseline and successor batches only under the selected verified terminal markers and current rights. Incomplete snapshot leaves old base/offline drafts distinct; ask for a new qualifying cut only through existing scope rules.
3. Interrupt a debit/credit atomic offline group before complete settlement, and deliver only a member receipt. Neither member becomes authoritative; original group remains unresolved until valid proof, after which both settle at one boundary.
4. Validate lost retention, expired grant, schema mismatch and false cumulative ACK cases independently. No silent last-write-wins for sensitive/model-undefined fields. No new planned Rust paths, implementation code or live endpoint action.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L19: literal candidate | Review context |
| Interfaces | L1: Eighth implementation handoff: durable change feed and offline reconciliation | Review section |
| Behaviour | L19: literal candidate | Review context |
| Integration | L1: Eighth implementation handoff: durable change feed and offline reconciliation | Review section |
| Concurrency | L17: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: literal candidate | Review context |
| Security | L17: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L14: First evidence sequence | Review section |
| Testing | L14: First evidence sequence | Review section |
| Acceptance criteria | L14: First evidence sequence | Review section |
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
| Scope/interface | L2–14, Eighth implementation handoff: durable change feed and offline reconciliation; L8: &#124; Work unit &#124; Existing planned sources &#124; Required exit evidence &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
