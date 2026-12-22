---
document_id: "SDB-DOC-82BE34558C32841A4994"
title: "CDC resume, resnapshot and offline conflicts"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/34-cdc-resnapshot-and-offline-conflicts"
contract_level: 1
design_path: "docs/design/34-cdc-resnapshot-and-offline-conflicts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-82BE34558C32841A4994-R166-01"]
test_ids: ["TEST-82BE34558C32841A4994-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "7f18ff9d315847d70f178d90b157575de432ea5c6115849a48efd0a045e0394a"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "efe14a4426bf3c272b2ea37b36569bd21a05fdcf34040e6767035db864199dbe"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-82BE34558C32841A4994-R166-01","test":"TEST-82BE34558C32841A4994-R166-01","status":"NotRun"}]
---

# CDC resume, resnapshot and offline conflicts
**Status: proposed.** Streaming delivery never decides application side effects or monetary conflicts. See [PostgreSQL logical decoding](https://www.postgresql.org/docs/current/logicaldecoding-explanation.html) for reference on duplicate delivery and retention tradeoffs.
 
## CDC
Opaque cursor represents scoped subscription, authenticated tenant, stream/shard incarnation, schema/filters revision and record/commit frontier. Bind it to the authorized projection and allow reuse only for equivalent capability and policy. Establish a snapshot at S and log cursor just after S, with retention covering the crossover. Forward an intact committed batch and mark the cursor after filtering/transaction boundary. On disconnect, the replay may repeat a committed event. Acknowledged frontier from client must be monotone and verified but does not prove external effects or automatically consume outbox data. Bound each pin and stop a subscription with explicit resnapshot required on expiry, log gap, incompatible change or lost scope. Log compaction must respect the floor of live leases, not indefinitely preserve hoarded data.
 
## Offline
Device creates provisional identity scoped to tenant, actor and writer incarnation. Record verified operation digest, application schema, causal base, allowed capability and key/version context. On reconnect authorize the actual current scope and revalidate shape, invariants and conflict policy. Dispositions distinguish accepted once, duplicate of accepted, deterministic refusal, conflict requiring decision and unknown. Device preserves rejected history according to approved policy; live values resolve from authority plus pending changes, not fake always-synchronized balances. Extend convergent policies only to declared types; restricted data must preserve audit and require manual or explicit policy resolution.
 
## Evidence
Deliver snapshot and log independently then verify no gaps; kill reader before/after ACK and verify duplicate not loss. Evict expired subscriber with explicit error. Offline fixture should include divergent edits, stale schema, revoked user, duplicate resend and conflicting immutable ledger entries; no invisible merge or data disclosure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Scope | L5: literal candidate | Review context |
| Ownership | L8: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L5: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L8: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L5: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Privacy | L11: literal candidate | Review context |
| Errors | L8: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L5: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L5: literal candidate | Review context |
| Observability | L10: Evidence | Review section |
| Interoperability | L5: literal candidate | Review context |
| Compliance | L5: literal candidate | Review context |
| Testing | L10: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L10: Evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | L8: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L8: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | L5: literal candidate | Review context |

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


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [OFFLINE_SYNC.md](../distributed/OFFLINE_SYNC.md) · [09-sync-stream-ingestion.md](09-sync-stream-ingestion.md).

**REQ-82BE34558C32841A4994-R166-01.** MUST treat a resnapshot as a new authorized cut with independent reconciliation of still-pending originals. Never convert unknown accepted/rejected state to abort or silently combine an old checkpoint with a new schema.

**TEST-82BE34558C32841A4994-R166-01 (NotRun; verifies REQ-82BE34558C32841A4994-R166-01).** NotRun: An offline change remains unresolved when stream history expired; a newer snapshot with same displayed value does not prove that change applied. Hold original operation identity and require matched authority proof.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
