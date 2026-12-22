---
document_id: "SDB-DOC-5BFD735C67D228442681"
title: "SDL-STREAM1 credit, acknowledgement and explicit gaps"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/126-sdl-stream1-credit-resume-and-gaps"
contract_level: 3
design_path: "docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "43cd74d1d132f05b9959400a6bb6ebdbce81cdb4e2aeab637df5401801606619"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "87eec810a010a0fb587092842b2905f3d6a29bd190ddd291f068f417c770f589"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-STREAM1 credit, acknowledgement and explicit gaps

**Revision 028 follow-on:** [STREAM2](128-sdl-stream2-restart-resume.md) is a distinct durable-ack design, not a restart guarantee for process-local STREAM1 cursors.

**Design only.** Initial subscription is a bounded, same-engine-incarnation lease. Durably committed source data does not make the consumer’s delivery, cursor or downstream side effects durable. [PostgreSQL logical decoding](https://www.postgresql.org/docs/18/logicaldecoding-explanation.html) is precedent for independent consumer progress and the need to tolerate redelivery; SDL-STREAM1 does not inherit PostgreSQL slots or wire formats.

## State, handles and ownership

| Operation or state | Required behavior |
|---|---|
| Open | Pin exact source/cut, scope, predicate/projection and policy epoch; initialize accepted acknowledgement to start cursor. One admitted consumer lease generation; no second simultaneous delivery authority for the same subscription. |
| GrantCredit | Caller supplies nonnegative incremental batch and byte credits under negotiated cap; require enough for the **whole next** authorized batch plus accounted envelope. Charge canonical projected image sizes and bounded metadata under declared profile; this is not a W1 codec or a guessed native memory size. |
| Deliver | Only after all event/authorization checks, consume credits once for this delivery attempt. Return one complete batch, with issued delivery receipt scoped to subscription generation, ordered batch identity and coverage. At most one unacknowledged batch in this candidate. |
| Acknowledge | Accept only the most recently delivered outstanding batch boundary under live lease. Return a trusted opaque checkpoint for resume **after** that full batch. Repeated ack of current frontier is safe/idempotent; an old/stale, foreign, forged or beyond-delivered acknowledgement cannot move the pin or claim receipt. |
| Pause or reconnect | Pause without publishing partial batches when out of credit. Same-process reconnect while the source retains required evidence may resume from last acknowledged boundary; if an unacknowledged batch survived as source truth, it may be delivered again with the same logical batch identity but a new delivery receipt. Credits belong to the current delivery generation; acknowledgement returns no automatic refill. |
| Close / revoke / gap | Close uses independent bounded terminal status, not data credit, and releases private pins and buffers. Revocation, stale scope/schema, expired retention, or failed continuity refuses ordinary delivery. Do not replace a failed resume with NOW or transparently reopen using older authorization. |

Cursor validation must bind StoreID/lineage, source/object, subscription ID, process incarnation, acknowledged coverage, filter/projection/descriptor fingerprint, policy epoch and authorized audience. For this candidate validation is via trusted opaque in-process handles (issued/registered by stream state), not caller-provided serialized offsets, unsigned strings, or “any position within a log”. Current bound scope is rechecked for cursor use. No durable cursor check is possible after the engine incarnation is lost unless a separately qualified receipt store/security profile exists. Acknowledging the last batch does not prove the consumer durably performed an external side effect.

## When retention or resources run out

Retain enough version and WAL history to reproduce projection from the acknowledged cursor, including predecessors for row transitions. Bound lease duration, retained bytes, pending batch and work independently; a stalled client cannot pin unbounded data. If policy permits release (expired or explicitly terminated lease), revoke ordinary resume and report ResnapshotRequired at next authorized attempt. Without independently verified remaining coverage, do not give the earliest replayable position as authorized data. React to a required batch larger than the qualified maximum with an explicit batch/resource failure; do not fragment a transaction or silently drop it. A grant below next batch size pauses rather than pre-consuming credit. Recovery, restart, backup archives and historical query scopes require separate CDC resume qualification, not inference from available sealed bytes.

Use [CDC cursor](../../crates/samueldb-cdc/src/cursor.contract.md), [CDC retention](../../crates/samueldb-cdc/src/retention.contract.md) and [stream delivery](../../crates/samueldb-stream/src/delivery.contract.md). No new protocol/wire, cross-process persistence or archive authority.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L18: literal candidate | Review context |
| Ownership | L7: State, handles and ownership | Review section |
| Does not own | L22: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L18: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L5: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L5: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L20: When retention or resources run out | Review section |
| Security | L18: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L22: literal candidate | Review context |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L18: literal candidate | Review context |
| Observability | L18: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L20: When retention or resources run out | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–20, State, handles and ownership; L10: &#124; Operation or state &#124; Required behavior &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L8–20, State, handles and ownership; L10: &#124; Operation or state &#124; Required behavior &#124; | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
