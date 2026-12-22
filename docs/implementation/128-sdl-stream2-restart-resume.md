---
document_id: "SDB-DOC-9E39F384415DB0518FCD"
title: "SDL-STREAM2: restart-safe subscriptions over sealed history"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/128-sdl-stream2-restart-resume"
contract_level: 3
design_path: "docs/implementation/128-sdl-stream2-restart-resume.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9E39F384415DB0518FCD-R166-01"]
test_ids: ["TEST-9E39F384415DB0518FCD-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "e95cc4a10710316afdb6300fb0f65a91bd9187d386b645bd3dbc7c1198f522dd"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "98ceadb210085186b8fcbb03beb38d5472e74f2450083c61ad04e10d6cd4fd6d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-9E39F384415DB0518FCD-R166-01","test":"TEST-9E39F384415DB0518FCD-R166-01","status":"NotRun"}]
---

# SDL-STREAM2: restart-safe subscriptions over sealed history

**Revision 071:** The [private scan cursor](../../crates/samueldb-cdc/src/cursor.contract.md) may cross positively evidenced nonmatches; the [published checkpoint](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md) cannot advance without a complete visible ACK. Filtered history does not invent an external progress mode. Fixture: ACK A, then three valid nonmatches, then crash; reopen from A and rescan. A fourth commit with missing preimage is Gap, not a fourth nonmatch.

**Revision 058:** [Scoped design refinement](391-r058-subscription-depth-contract.md); applies only to the named candidate profiles.

**Revision 028 proposal · design only.** SDL-STREAM2 adds separately gated, local durable acknowledgement to [SDL-STREAM1](124-sdl-stream1-profile.md). It requires a qualified D1C source, admitted [B1](76-d1c-backup-cut-and-publication.md) + [H1](93-d1c-h1-archive-coverage.md) sealed history, exact scoped before/after projection, and a separately qualified [CDC progress store](129-c1-checkpoint-format-and-publication.md). It is archive-paced, not real-time unsealed-WAL CDC, network failover, or exactly-once processing. STREAM1 remains process-local; its volatile ACK cursors cannot be promoted into this profile.

## Host API and authority

| Operation | Rule |
|---|---|
| Enroll | Explicit host operation with current authorization, a particular independently trusted verified B1 base, fixed subscription definition, scoped retention policy, and fresh nonreused SubscriptionID. First checkpoint is the B1 cut, not whichever state the producer currently has. No initial snapshot. |
| Attach or reopen | Validate stable SubscriptionID, saved definition, current authorization/epochs, admitted checkpoint generation and exact source coverage. Open a fresh exclusive ephemeral delivery lease over that durable record. Streaming grammar does not accept raw resume token bytes, paths, absolute positions or unauthenticated credentials. |
| Deliver | Verify eligible batches from H1 extending the bound B1. Return one authorized ordered batch at a time using [STREAM1 image/credit semantics](125-sdl-stream1-change-semantics.md). Stable batch identity identifies redelivery; live delivery receipt is bound to this process lease only. |
| Acknowledge | Verify the sole outstanding delivery receipt and expected generation. Advance through that complete visible batch only after checkpoint bytes and containing namespace are durably published. Return separately scoped durable progress receipt, not proof of a consumer’s side effects. |
| ResolveProgress | Re-authorize and verify checkpoint by trusted SubscriptionID when acknowledgement is uncertain or process restarts. Return exact committed acknowledged position/generation, or explicit unknown/gap/denied. Rebuild stream state from verified checkpoint; do not reuse an old session receipt. |
| End or retire | End the ephemeral consumer without changing saved progress. An authorized durable retirement uses a new tombstone generation; resume rejects. Do not silently re-create the same ID on missing files. |

Use the same pure transition projection as STREAM1: match pre/post values exactly; expose whole authorized committed batches, no abort-only row event, no provisional changes. In STREAM2, source evidence is captured earlier into a complete, verified immutable extent before it becomes deliverable. Opening with an absent extent leaves a valid bounded waiting state at its B1 base; it does not silently select a newer B1. Host must explicitly select this profile; no fallback START NOW or conversion of process-local cursor on restart.

## Source evidence and stable identity

Plan identifies one fixed source/object and immutable definition fingerprint from the checked binder (profile, canonical predicate incl. typed parameters, projection, exact value semantics and declared metadata); current scope is checked independently. Fixture fingerprints may be supplied as known test inputs, not identity authorization. Store both the anchored B1 binding and approved catalog/policy epochs. If required epochs or definition change, reject/re-enroll under a new identity rather than reinterpret earlier matching. Storage of authoritative definition metadata is via an approved protected or synthetic host configuration; checkpoint does not contain source text, credentials or row data. A recomputed hash alone is not proof of scope.

A visible batch’s stable identity is H(c1-batch, StoreID + TenantID + SubscriptionID + definition D32 + exact 16-byte WriterID + u64 file ObjectID + u64 Commit ordinal + u64 commit position). H uses the existing domain-separated SHA-256 construction from [H1](94-d1c-h1-binary-extent.md), u64 little endian. Terminal is validated within the full trusted sealed object. IDs cannot be reused in the same lineage. Duplicate redelivery can change session receipt without changing batch ID. Do not expose internal positions or unrelated hidden counts without authorization. Logical stream is **at-least-once within verified coverage** conditional on delivery/resume continuing; it does not promise progress while disconnected, outside retention or when a provider has not completed qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L24: literal candidate | Review context |
| Ownership | L9: Host API and authority | Review section |
| Does not own | L9: Host API and authority | Review section |
| Requirements | L20: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L24: literal candidate | Review context |
| Interfaces | L9: Host API and authority | Review section |
| Behaviour | L24: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L20: literal candidate | Review context |
| Determinism | L24: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L20: literal candidate | Review context |
| Errors | L24: literal candidate | Review context |
| Recovery | L26: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L20: literal candidate | Review context |
| Observability | L22: Source evidence and stable identity | Review section |
| Testing | L22: Source evidence and stable identity | Review section |
| Acceptance criteria | L22: Source evidence and stable identity | Review section |
| Traceability | L22: Source evidence and stable identity | Review section |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [130-stream2-retention-and-recovery.md](130-stream2-retention-and-recovery.md).

**REQ-9E39F384415DB0518FCD-R166-01.** STREAM2 resume MUST use scoped acknowledged logical projection coverage; reserve-only WAL movement cannot advance exposed logical event acknowledgement, and archive validity is not evidence of external receipt.

**TEST-9E39F384415DB0518FCD-R166-01 (NotRun; verifies REQ-9E39F384415DB0518FCD-R166-01).** NotRun: At logical commit position 2 add reserve-only record and restart; retained acknowledgement does not move, no row change or external receipt emitted.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
