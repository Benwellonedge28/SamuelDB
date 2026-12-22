---
document_id: "SDB-DOC-5BFD735C67D228442681"
title: "SDL-STREAM1 credit, acknowledgement and explicit gaps"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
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
requirement_ids: ["REQ-5BFD735C67D228442681-R195-01"]
test_ids: ["TEST-5BFD735C67D228442681-R195-01"]
referenced_requirement_ids: []
prior_document_sha256: "43cd74d1d132f05b9959400a6bb6ebdbce81cdb4e2aeab637df5401801606619"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b703bb69e3a4cc311644a0fc9f18b7139f1947654d5f95efa075fe20e1c58772"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-5BFD735C67D228442681-R195-01","test":"TEST-5BFD735C67D228442681-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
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


## Revision 195 — Candidate design closure

### Proposed STREAM1-STEP0: Process-local single-outstanding-batch stream credit, delivery, acknowledgement and lifecycle reference transitions
Pure deterministic in-process fixture state: immutable Scope {store,source,subscription,process-incarnation,policy epoch,definition D32}, nonreused fixture LeaseID u64, credit caps bytes/batches u64, held available credits u64, state Open or Terminal(reason), last acknowledged frontier and optional last ack receipt, optional outstanding batch. Batch descriptor = logical BatchID D32, exact predecessor and next frontier u64, declared projected-image+envelope charged byte size u64, exact LeaseID and monotone delivery serial u64; synthetic authorization and coverage markers supplied by fixture (not actual evidence). At Grant increment checked byte and batch counts independently; over cap/overflow reject atomically unchanged. Deliver only if Open, current scope/lease, no outstanding, markers true, expected predecessor equals acknowledged frontier, next>predecessor, enough bytes and one batch and next serial representable; otherwise unchanged Pause/Refused/Gap/Exhausted. Subtract exact costs once and record outstanding/receipt. No auto-refill on acknowledgement. ACK exact current outstanding receipt and binding clears outstanding and sets frontier to its next; exact repeat of current last accepted receipt returns Existing unchanged, old or wrong receipt refused, not grant. Pause for missing credit no debit and no partial batch. Close/Cancel/Revoke/Gap event chooses Terminal once, no later event overwrites it; dispose simulated outstanding, retain acknowledged frontier; state transition returns explicit release intent only, no actual pins/backing. Reconnect is independent explicit fresh same-process fixture lease with matching scope and retained exact coverage marker; clone frontier and no credit, no outstanding, same logical redelivered BatchID after source reconstruction. Previous lease cannot ack; if prior unknown history or changed incarnation returns Gap/Refused, no NOW or old checkpoint conversion. Only STREAM1 process-local pure fixture transition; STREAM2 C1/wire credit/accounting, real authority and external effects excluded. Use scalar typed fixture state passed by value, no dynamic collection. No actual conditional async network or publication; real scheduling and cancellation gates separate. All inputs admitted and metered under existing Resource work grant; atomically return new immutable candidate only after full step and resource check. Work bounded fixed per event; no arbitrary semantic batch count limit.

### Selected roles and dependency closure
The proposed selector stream1-step0-reference is default off; exact selected stream roles: lib.rs, stream.rs, publisher.rs, delivery.rs, subscriber.rs, checkpoint.rs, restart_resume.rs. Normal direct edges stream→Resource and stream→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 22 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
ST0-01 caps bytes100/batches2, grant70/1, deliver batch size71 pauses unchanged; size60 succeeds, credit10/0, outstanding one. ACK current receipt moves frontier, credits remain10/0; repeat Existing. ST0-02 grant overflow u64/max or beyond cap rejects without mutating other dimension; stale policy lease refuses. ST0-03 cancel before deliver chooses terminal, next deliver unchanged; deliver then cancel discards fixture outstanding/holds frontier. End vs cancel only first terminal persists. ST0-04 frontier40, outstanding B(40→41) delivered but lease closes, reattach exact same process/scope with lease+1 and retained coverage, frontier40 credits0, new B receipt same BatchID; old ACK refuses. Changed source/incarnation or missing retained coverage -> refusal/gap not NOW.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [stream.md](crates/stream.md) · [Cargo.toml.contract.md](../../crates/samueldb-stream/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-stream/src/lib.contract.md) · [stream.contract.md](../../crates/samueldb-stream/src/stream.contract.md) · [publisher.contract.md](../../crates/samueldb-stream/src/publisher.contract.md) · [delivery.contract.md](../../crates/samueldb-stream/src/delivery.contract.md) · [subscriber.contract.md](../../crates/samueldb-stream/src/subscriber.contract.md) · [checkpoint.contract.md](../../crates/samueldb-stream/src/checkpoint.contract.md) · [restart_resume.contract.md](../../crates/samueldb-stream/src/restart_resume.contract.md) · [124-sdl-stream1-profile.md](124-sdl-stream1-profile.md) · [125-sdl-stream1-change-semantics.md](125-sdl-stream1-change-semantics.md) · [128-sdl-stream2-restart-resume.md](128-sdl-stream2-restart-resume.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-5BFD735C67D228442681-R195-01.** STREAM1-STEP0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-5BFD735C67D228442681-R195-01 (NotRun; verifies REQ-5BFD735C67D228442681-R195-01).** STREAM1-STEP0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
