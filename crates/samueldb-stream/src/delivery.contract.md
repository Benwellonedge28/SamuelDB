---
document_id: "SDB-DOC-F9C0D6087239C3E40DF9"
title: "Rust contract: crates/samueldb-stream/src/delivery.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-stream/src/delivery.rs"
contract_level: 4
design_path: "crates/samueldb-stream/src/delivery.contract.md"
implementation_path: "crates/samueldb-stream/src/delivery.rs"
parent_contract: "docs/implementation/crates/stream.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F9C0D6087239C3E40DF9-9E73E878F3","REQ-F9C0D6087239C3E40DF9-53D0C7ED15","REQ-F9C0D6087239C3E40DF9-R154-01","REQ-F9C0D6087239C3E40DF9-R154-02","REQ-F9C0D6087239C3E40DF9-R193-01","REQ-F9C0D6087239C3E40DF9-R195-01","REQ-F9C0D6087239C3E40DF9-R196-01"]
test_ids: ["TEST-F9C0D6087239C3E40DF9-2B1D6194EB","TEST-F9C0D6087239C3E40DF9-74354F9D29","TEST-F9C0D6087239C3E40DF9-C887F60636","TEST-F9C0D6087239C3E40DF9-R154-01","TEST-F9C0D6087239C3E40DF9-R154-02","TEST-F9C0D6087239C3E40DF9-R193-01","TEST-F9C0D6087239C3E40DF9-R195-01","TEST-F9C0D6087239C3E40DF9-R196-01"]
referenced_requirement_ids: ["F24","F34","F40"]
prior_document_sha256: "30c61c7812a443b0de03b9f3df1a324fb258a20b482bc5d336ce93db1d2876d9"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "81927540030ae4cee0d1f0ddb74c72e3edbc31bdf317ce3398ce09ca7ef75d44"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F9C0D6087239C3E40DF9-9E73E878F3","REQ-F9C0D6087239C3E40DF9-53D0C7ED15"],"dependency":["TEST-F9C0D6087239C3E40DF9-C887F60636"],"verification":["TEST-F9C0D6087239C3E40DF9-C887F60636"]}}
paired_requirement_tests: [{"requirement":"REQ-F9C0D6087239C3E40DF9-R154-01","test":"TEST-F9C0D6087239C3E40DF9-R154-01","status":"NotRun"},{"requirement":"REQ-F9C0D6087239C3E40DF9-R154-02","test":"TEST-F9C0D6087239C3E40DF9-R154-02","status":"NotRun"},{"requirement":"REQ-F9C0D6087239C3E40DF9-R193-01","test":"TEST-F9C0D6087239C3E40DF9-R193-01","status":"NotRun"},{"requirement":"REQ-F9C0D6087239C3E40DF9-R195-01","test":"TEST-F9C0D6087239C3E40DF9-R195-01","status":"NotRun"},{"requirement":"REQ-F9C0D6087239C3E40DF9-R196-01","test":"TEST-F9C0D6087239C3E40DF9-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact transport output gate and profile-specific atomic batch layout remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["STREAM1-STEP0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-stream/src/delivery.rs

**SDL-STREAM1 seam:** SDL-STREAM1 charges whole batches with one outstanding acknowledgement; reconnect may repeat a logical batch. No cursor advances on a guessed ACK and no per-reconnect charge is fabricated. [Profile contract](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-stream/src/delivery.rs` · **Owner:** [stream authority](../../../docs/implementation/crates/stream.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F34](../../../docs/implementation/features/F34.md), [F40](../../../docs/implementation/features/F40.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified transport frame, credit reference and scoped epoch → ordered send or resume disposition.

This file operates inside the stream boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Respect transport order and reauthorization without claiming source transaction commit or external exactly-once, and clean resources on interruption.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
DeliveryUnknown or PolicyRevoked preserves uncertainty instead of resending as a new external action.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lose transport after send and before recipient acknowledgement; expose unknown delivery or qualified replay, not a fabricated receipt.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Private progress through filtered stream history (R071)

An internally empty next scan does not produce a batch, grant credit, durable ACK or progress notification carrying hidden commit metadata. Report only supported wait, budget, end or qualified gap semantics. Do not mistake a heartbeat for authorization to retire replay coverage.

## Scoped offline and CDC continuity (R079)

Transport send, destination application and durable acknowledgement are distinct. Return buffer credit only on actual release; no retention progress without exact application ACK regardless of transport success.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input exact offered batch identity, current scoped grant and authenticated delivery evidence; output contiguous application-disposition advance only for the named profile. Compare digest, projection and generation before determining highest fully proved prefix; release temporary receipt payloads without advancing across holes. Evidence for batch 3 cannot confirm batch 2, and credit replenishment is never a receipt.

## Paired interface R089 · T12

[Integration rule T12](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t12) · [Counterpart](../../../crates/samueldb-cdc/src/durable_checkpoint.contract.md).

T12 consumer of samueldb-cdc/src/durable_checkpoint: distinguish sent, receiver-acknowledged transport, and confirmed durable subscription progress; accept matching scoped C1 result only from qualified owner. On lost new ACK delivery, resolve progress under the original subscription identity; never consume a different subscription or resume after a merely in-memory progress hint.

## Paired interface R093 · P06

[Integration rule P06](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p06) · [Counterpart](../../../crates/samueldb-stream/src/lib.contract.md).

P06 provider counterpart to stream/src/lib: match authenticated delivery evidence to offered identity, projection/session generation and qualifying contiguous scope before reporting disposition. Record partial proof privately without advancing across an unconfirmed gap; drop temporary decoding buffers without inventing acknowledgment. Fixture receipts for 1 and 3 cannot confirm through 3 until 2 is proved; a duplicate transport credit never supplies missing proof.

## Implementation acceptance R096-ROOT-23

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C23. Deliver one bounded authenticated batch under lease L; reconnect retaining eligible original stream/batch scope but acquire lease L2. Redeliver same logical batch as permitted; ACK for L cannot advance L2 while exact accepted under L2 advances once. Wrong projection with matching display cursor must fail and return only temporary ACK resources, never retire independent checkpoint dependencies.

## End-to-end schedule R101-T02-2

[Implementation schedule T02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t02) · [Step 1](../../../crates/samueldb-stream/src/subscriber.contract.md#end-to-end-schedule-r101-t02-1) · [Step 3](../../../crates/samueldb-stream/src/checkpoint.contract.md#end-to-end-schedule-r101-t02-3). Documentary acceptance only; not executed.

T02 · Step 2 of 3. Cut the transport after its one authorized item is offered but before delivery of the peer's application ACK is proved. Report delivery uncertainty, not a committed/acknowledged source position. For the control obtain the exact authenticated application ACK and recheck current scope. Release transport-owned reservations on termination without changing committed source history.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Observe R101-T02's exact last frame offered and the independent absence of application ACK before simulating the reply-loss boundary. Capture actual released transport resources after closure and compare with the durable checkpoint owner. An apparently healthy pipe or a transport-completed flag cannot advance durable progress or convert ambiguous delivery into a new external action.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take a qualified transport session, ordered private frame, live authorization and exact credit reference. Separate actual send attempt from application acknowledgment and return typed uncertainty when evidence is missing. Pass only proved delivery/acknowledgment facts to the appropriate session or checkpoint owner; a completed local write is not a transaction decision.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A current authorized frame with sufficient credit may be offered, not necessarily confirmed delivered or applied. If policy revokes before send, publish nothing and close that attempt's holds; if the reply is lost after handoff, preserve delivery uncertainty and do not issue a second external action solely from the transport error. Only exact later approved resume evidence can move scope-specific progress.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind actual offered frame to scoped session/credit before publication and distinguish an observed application ACK from transport completion. If a send may have escaped before interruption, retain uncertainty and original delivery identity. Do not certify application, issue fresh external actions or force checkpoint advancement based on clock timeout or buffer release.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

A later named authorized streaming profile needs real scoped demand and observations before/after actual transport handoff. An interrupted reply is not witnessed application ACK; no durable advance or new external effect follows solely from transport status. Keep named delivery gate closed until exact owner evidence, independent observer and safe cleanup agree.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the existing protocol, core, resource, security and error boundaries; transport is an injected higher-level role under profile qualification, not a new direct platform/WAL/transaction dependency within stream. Separate actual handoff and scoped application acknowledgment. Missing owner ACK cannot trigger a guessed checkpoint or a new business action.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-DELIVERF07: Hold an outstanding authorized batch B, drop transport after only a permitted send attempt without a verified ACK, and reconnect within retained scope. Retain two session traces showing the same logical B identity when repeat is allowed and unchanged acknowledged progress before a valid ACK; a test sink counting attempts must not double as evidence for exactly-once external delivery.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R125 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F9C0D6087239C3E40DF9-9E73E878F3 | 14 | requirement_group |
| REQ-F9C0D6087239C3E40DF9-53D0C7ED15 | 19 | requirement_group |
| TEST-F9C0D6087239C3E40DF9-2B1D6194EB | 24 | evidence_group |
| TEST-F9C0D6087239C3E40DF9-74354F9D29 | 67 | evidence_group |
| TEST-F9C0D6087239C3E40DF9-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/stream.md](../../../docs/implementation/crates/stream.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: Input exact offered batch identity, current scoped grant and authenticated delivery evidence; output contiguous application-disposition advance only for the named profile. Compare digest, projection and generation before determining highest fully proved prefix; release temporary receipt payloads without advancing across holes. Evidence for batch 3 cannot confirm batch 2, and credit replenishment is never a receipt. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Respect transport order and reauthorization without claiming source transaction commit or external exactly-once, and clean resources on interruption.; existing IDs REQ-F9C0D6087239C3E40DF9-9E73E878F3, REQ-F9C0D6087239C3E40DF9-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: Use the existing protocol, core, resource, security and error boundaries; transport is an injected higher-level role under profile qualification, not a new direct platform/WAL/transaction dependency within stream. Separate actual handoff and scoped application acknowledgment. Missing owner ACK cannot trigger a guessed checkpoint or a new business action.; existing IDs TEST-F9C0D6087239C3E40DF9-C887F60636 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R114; L84: A current authorized frame with sufficient credit may be offered, not necessarily confirmed delivered or applied. If policy revokes before send, publish nothing and close that attempt's holds; if the reply is lost after handoff, preserve delivery uncertainty and do not issue a second external action solely from the transport error. Only exact later approved resume evidence can move scope-specific progress. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R132; L108: R132-DELIVERF07: Hold an outstanding authorized batch B, drop transport after only a permitted send attempt without a verified ACK, and reconnect within retained scope. Retain two session traces showing the same logical B identity when repeat is allowed and unchanged acknowledged progress before a valid ACK; a test sink counting attempts must not double as evidence for exactly-once external delivery.; existing IDs TEST-F9C0D6087239C3E40DF9-C887F60636 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F9C0D6087239C3E40DF9-9E73E878F3, REQ-F9C0D6087239C3E40DF9-53D0C7ED15 and existing verification identifiers TEST-F9C0D6087239C3E40DF9-C887F60636 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified frame and scoped current epoch with credit -> ordered send, authorized replay or explicit unknown delivery.

Controlling and related design paths: [stream.md](../../../docs/implementation/crates/stream.md) · [publisher.contract.md](publisher.contract.md) · [stream.contract.md](stream.contract.md).

### Normative behaviour and paired acceptance

**REQ-F9C0D6087239C3E40DF9-R154-01.** Delivery MUST distinguish send completion, recipient ACK and external effect acknowledgment.

**TEST-F9C0D6087239C3E40DF9-R154-01 (NotRun; verifies REQ-F9C0D6087239C3E40DF9-R154-01).** NotRun: Transport writes successfully but disconnect before recipient ACK; expose delivery uncertainty without claiming external processing.

**REQ-F9C0D6087239C3E40DF9-R154-02.** Delivery MUST reauthorize replay against original stable frame identity and current lease; never dispatch with newly invented external effect identity.

**TEST-F9C0D6087239C3E40DF9-R154-02 (NotRun; verifies REQ-F9C0D6087239C3E40DF9-R154-02).** NotRun: After reconnect under revoked scope, retry outstanding frame; no external send and original uncertain disposition preserved.

### Applicability and remaining decisions

Delivery is transport only; committed source and external effect semantics are not owned.

**Open before D4:** Wire send/cancel and failure outcome tests remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Debit both byte and batch before data frame custody transfer; if canceled before transfer, dispose private prepared frame and refund reservation once; after transfer, send disposition/cleanup and ACK remain independent. W1 charges serialized 20-byte header plus payload; no truncating atomic batch to fit credit.

Readiness: targeted design refinement only. Exact transport output gate and profile-specific atomic batch layout remain open. No activation or implementation conformance is claimed.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md).

**REQ-F9C0D6087239C3E40DF9-R193-01.** Stream delivery MUST not fragment one logical eligible batch into a false complete acknowledgment when bounded frame budget refuses.

**TEST-F9C0D6087239C3E40DF9-R193-01 (NotRun; verifies REQ-F9C0D6087239C3E40DF9-R193-01).** Prepared 32-octet data frame under 31 byte credit plus one batch fails with no transfer. At sufficient credit, cancel after transfer; do not mark delivery acknowledged and settle custody exactly once.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact transport output gate and profile-specific atomic batch layout remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Build fixed synthetic batch receipt binding original logical BatchID, frontier, lease and checked serial; use no actual sink or W1 encoding.

Scoped only to STREAM1-STEP0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [124-sdl-stream1-profile.md](../../../docs/implementation/124-sdl-stream1-profile.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-F9C0D6087239C3E40DF9-R195-01.** Delivery model MUST distinguish new attempt receipt from stable batch identity.

**TEST-F9C0D6087239C3E40DF9-R195-01 (NotRun; verifies REQ-F9C0D6087239C3E40DF9-R195-01).** ST0-04 same BatchID under new lease, changed receipt, no automatic ACK.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-stream/src/delivery.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): STREAM1-STEP0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F9C0D6087239C3E40DF9-R196-01.** Preserve exact approved role crates/samueldb-stream/src/delivery.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F9C0D6087239C3E40DF9-R196-01 (NotRun; verifies REQ-F9C0D6087239C3E40DF9-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-stream/src/delivery.contract.md membership and scope STREAM1-STEP0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-F9C0D6087239C3E40DF9-R235-01.** Exact scope/lease/serial/logical batch/frontier/byte fixed receipt, no transport. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-F9C0D6087239C3E40DF9-R235-01 (NotRun in design; verifies REQ-F9C0D6087239C3E40DF9-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
