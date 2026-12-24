---
document_id: "SDB-DOC-AF97EE88174756010420"
title: "Rust contract: crates/samueldb-stream/src/publisher.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-stream/src/publisher.rs"
contract_level: 4
design_path: "crates/samueldb-stream/src/publisher.contract.md"
implementation_path: "crates/samueldb-stream/src/publisher.rs"
parent_contract: "docs/implementation/crates/stream.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AF97EE88174756010420-9E73E878F3","REQ-AF97EE88174756010420-53D0C7ED15","REQ-AF97EE88174756010420-R154-01","REQ-AF97EE88174756010420-R154-02","REQ-AF97EE88174756010420-R193-01","REQ-AF97EE88174756010420-R195-01","REQ-AF97EE88174756010420-R196-01"]
test_ids: ["TEST-AF97EE88174756010420-2B1D6194EB","TEST-AF97EE88174756010420-722E1AEF94","TEST-AF97EE88174756010420-97D40E00E0","TEST-AF97EE88174756010420-R154-01","TEST-AF97EE88174756010420-R154-02","TEST-AF97EE88174756010420-R193-01","TEST-AF97EE88174756010420-R195-01","TEST-AF97EE88174756010420-R196-01"]
referenced_requirement_ids: ["F07","F24","F34","F40","P090"]
prior_document_sha256: "16f35c4e4aa4e97b9e3634582d891e3b1a7871d904e4977d08d4d78b78d0f57d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f90d9bac530a095bdf9bb9669a89ab5e0c22dcc1664cc8f3c6b96ff4ead619ef"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-AF97EE88174756010420-9E73E878F3","REQ-AF97EE88174756010420-53D0C7ED15"],"dependency":["TEST-AF97EE88174756010420-97D40E00E0"],"verification":["TEST-AF97EE88174756010420-97D40E00E0"]}}
paired_requirement_tests: [{"requirement":"REQ-AF97EE88174756010420-R154-01","test":"TEST-AF97EE88174756010420-R154-01","status":"NotRun"},{"requirement":"REQ-AF97EE88174756010420-R154-02","test":"TEST-AF97EE88174756010420-R154-02","status":"NotRun"},{"requirement":"REQ-AF97EE88174756010420-R193-01","test":"TEST-AF97EE88174756010420-R193-01","status":"NotRun"},{"requirement":"REQ-AF97EE88174756010420-R195-01","test":"TEST-AF97EE88174756010420-R195-01","status":"NotRun"},{"requirement":"REQ-AF97EE88174756010420-R196-01","test":"TEST-AF97EE88174756010420-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact credit counter representation and output transfer/cancel synchronization remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["STREAM1-STEP0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-stream/src/publisher.rs

**Revision 044 P090:** [Candidate refinement](../../../docs/implementation/266-p090-publisher-delivery-receipts.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-stream/src/publisher.rs` · **Owner:** [stream authority](../../../docs/implementation/crates/stream.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F34](../../../docs/implementation/features/F34.md), [F40](../../../docs/implementation/features/F40.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped stream handle, typed frame and current credits → emitted frame with stream ordering or withheld result.

This file operates inside the stream boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Reauthorize before emission, reserve row/byte credit and queue space, consume credit on delivery, and preserve commit ownership outside the transport.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CreditExhausted or PolicyRevoked produces no excess frame or hidden count disclosure.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** With one granted frame and two queued frames emit only one, then revoke policy and verify later grant cannot release the second.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped offline and CDC continuity (R079)

A retry reuses original immutable event and payload digest subject to current qualified destination grant. Revoked uncertain send must not resend; separately bounded terminal control credit cannot carry rows or projection payloads.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input scoped subscriber session generation, bounded credits and next verified batch; output leased batch offer with stable delivery identity or paused status. Reserve before enqueue and retain outstanding proof independent of socket lifetime; transport send only consumes transport credit, not durable ledger state. A duplicate send after reconnect uses same admitted identity where replay qualifies; failure cannot drop the batch and assume subscriber committed.

## Paired interface R090 · F07

[Integration rule F07](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f07) · [Counterpart](../../../crates/samueldb-cdc/src/cursor.contract.md).

F07 producer for cdc/src/cursor: emit scoped successful delivery observation with exact envelope identity/batch coordinate after consuming present credit; transport submission without complete delivery proof is not cursor authority. Fixture available credit admits A, insufficient credit with pending B emits no progress for B even if earlier historical data exists. Session generation accompanies each observation.

## Implementation acceptance R097-STORAGE-28

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate OUTSTANDING-BATCH-CREDIT: grant one offer slot, lose socket after complete send but before qualified receipt, then replenish transport credit on new session. Replay original batch identity where authorized, not a fresh visible effect. Delivery grant exhaustion pauses; it never confirms earlier receipt. Drain old wire buffers and preserve receipt obligation until exact successor resolution or explicit allowed bootstrap.

## End-to-end schedule R098-T06-1

[Implementation schedule T06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t06) · [Step 2](../../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#end-to-end-schedule-r098-t06-2) · [Step 3](../../../crates/samueldb-stream/src/restart_resume.contract.md#end-to-end-schedule-r098-t06-3). Documentary acceptance only; not executed.

T06 · Step 1 of 3, reserve scoped delivery. Freeze subscriber definition and grant for one authorized envelope at cut D; stage bytes while policy current. Revoke required scope before publication hook: observe no deliverable frame or forged Exit. Positive current-policy branch delivers exact authorized frame once under stable delivery identity and owns credits until its declared completion boundary.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T06 pause after reserving one exact subscriber credit but before external publication and change current policy generation. Capture the sink's actual observation, remaining owned credit and subscriber-visible data separately. Negative must not write an envelope or affect another session's allowance. Stable control can emit exactly the eligible envelope without certifying downstream application.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume the current authorized stream definition and actual owner-bound credit before qualifying a bounded envelope from the source owner. Freeze its scope, recheck authority prior to send, and give delivery the scoped ordered item without inventing a receipt. Revocation or lost credit closes only private staging; it cannot advance the owner checkpoint.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

With current projection entitlement and exact available credit, the owner can offer one eligible event. Revocation or stale generation before the send gate has no public envelope; an interrupted send after the gate is not proved delivery. Release owned queue state but leave lawful delivery/checkpoint evidence untouched; retry according to original session scope and its permitted replay rules.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Recheck required projection authority and owner-scoped demand immediately before offering the complete bounded batch. A transport buffer or initial acceptance is not the publication witness. If scope changes before the gate, close only private attempt state; like-for-like replay requires a lawful session's authorized retained source position rather than a new effect.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

For later qualified feeds observe actual scoped credit and checked disclosure just before send, with negative revocation after reservation. No emitted stale envelope or inappropriate released foreign credit is allowed. Leave publication stopped if the send witness is missing; requalify the particular stream owner without claiming downstream application or durable ACK.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use scoped protocol delivery, security's current disclosure gate and resource-owned credit immediately before handing over an envelope. Publisher does not depend directly on storage or transaction or infer post-send application. Missing credit or a changed authority generation blocks send and releases only its private holds; the consumer's downstream effect, if any, is outside publication proof.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Reserve one delivery credit for a valid scoped envelope and pause before authorized send; revoke policy at the pause in a control. Successful control-free send consumes at most one credit; revoked path emits nothing and returns only its attempt's owned hold while leaving foreign credits unchanged. Retain revoke/send ordering, credit ledger, actual emitted envelopes and no claim of downstream effect.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R115 | Review section |
| Serialization | L49: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R125 | Review section |
| Observability | L57: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AF97EE88174756010420-9E73E878F3 | 14 | requirement_group |
| REQ-AF97EE88174756010420-53D0C7ED15 | 19 | requirement_group |
| TEST-AF97EE88174756010420-2B1D6194EB | 24 | evidence_group |
| TEST-AF97EE88174756010420-722E1AEF94 | 57 | evidence_group |
| TEST-AF97EE88174756010420-97D40E00E0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/stream.md](../../../docs/implementation/crates/stream.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R086; L38: Input scoped subscriber session generation, bounded credits and next verified batch; output leased batch offer with stable delivery identity or paused status. Reserve before enqueue and retain outstanding proof independent of socket lifetime; transport send only consumes transport credit, not durable ledger state. A duplicate send after reconnect uses same admitted identity where replay qualifies; failure cannot drop the batch and assume subscriber committed. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Reauthorize before emission, reserve row/byte credit and queue space, consume credit on delivery, and preserve commit ownership outside the transport.; existing IDs REQ-AF97EE88174756010420-9E73E878F3, REQ-AF97EE88174756010420-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R130; L92: Use scoped protocol delivery, security's current disclosure gate and resource-owned credit immediately before handing over an envelope. Publisher does not depend directly on storage or transaction or infer post-send application. Missing credit or a changed authority generation blocks send and releases only its private holds; the consumer's downstream effect, if any, is outside publication proof.; existing IDs TEST-AF97EE88174756010420-97D40E00E0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R115; L74: With current projection entitlement and exact available credit, the owner can offer one eligible event. Revocation or stale generation before the send gate has no public envelope; an interrupted send after the gate is not proved delivery. Release owned queue state but leave lawful delivery/checkpoint evidence untouched; retry according to original session scope and its permitted replay rules. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R134; L98: Reserve one delivery credit for a valid scoped envelope and pause before authorized send; revoke policy at the pause in a control. Successful control-free send consumes at most one credit; revoked path emits nothing and returns only its attempt's owned hold while leaving foreign credits unchanged. Retain revoke/send ordering, credit ledger, actual emitted envelopes and no claim of downstream effect.; existing IDs TEST-AF97EE88174756010420-97D40E00E0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AF97EE88174756010420-9E73E878F3, REQ-AF97EE88174756010420-53D0C7ED15 and existing verification identifiers TEST-AF97EE88174756010420-97D40E00E0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped stream handle, typed frame and valid current credits -> emitted frame or withheld disposition with exact order.

Controlling and related design paths: [stream.md](../../../docs/implementation/crates/stream.md) · [delivery.contract.md](delivery.contract.md) · [subscriber.contract.md](subscriber.contract.md).

### Normative behaviour and paired acceptance

**REQ-AF97EE88174756010420-R154-01.** Publisher MUST reserve all required credit dimensions and not emit an oversized atomic batch partially.

**TEST-AF97EE88174756010420-R154-01 (NotRun; verifies REQ-AF97EE88174756010420-R154-01).** NotRun: Grant sufficient row credits but insufficient byte credit for whole batch; no partial frame and accounting unchanged.

**REQ-AF97EE88174756010420-R154-02.** Publisher MUST recheck policy/lease before queued frame release even if earlier credit was approved.

**TEST-AF97EE88174756010420-R154-02 (NotRun; verifies REQ-AF97EE88174756010420-R154-02).** NotRun: Queue frame under valid scope then revoke projection before release; no payload or count leakage and unused reservation returned.

### Applicability and remaining decisions

Publisher controls transport only, not commit, source retention or external processing.

**Open before D4:** Actual credit arithmetic and revocation-race evidence remains NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Prepare one authorized frame privately, obtain both current grants and frozen session identity, then revalidate authorization and transfer once. Grant replenishment checked against admitted bound with no wrap; charge actual admitted wire octets and batch. Do not hold owner gate while executing arbitrary sink callback.

Readiness: targeted design refinement only. Exact credit counter representation and output transfer/cancel synchronization remain open. No activation or implementation conformance is claimed.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md).

**REQ-AF97EE88174756010420-R193-01.** Publisher MUST not send data after credit overflow or scope revocation wins before frame transfer.

**TEST-AF97EE88174756010420-R193-01 (NotRun; verifies REQ-AF97EE88174756010420-R193-01).** At byte grant upper admitted bound request extra 1, then separately revoke during prepared-frame wait. Neither failure publishes frame or consumes fresh credit; private custody settles once.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact credit counter representation and output transfer/cancel synchronization remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Check exact scope/generation, predecessor, one outstanding and both credits before whole batch debit; no partial delivery or overflow.

Scoped only to STREAM1-STEP0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [124-sdl-stream1-profile.md](../../../docs/implementation/124-sdl-stream1-profile.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-AF97EE88174756010420-R195-01.** Publisher reference MUST atomically debit only one complete admitted batch.

**TEST-AF97EE88174756010420-R195-01 (NotRun; verifies REQ-AF97EE88174756010420-R195-01).** ST0-01 71 pauses at credit70/1, 60 succeeds with 10/0.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-stream/src/publisher.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): STREAM1-STEP0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-AF97EE88174756010420-R196-01.** Preserve exact approved role crates/samueldb-stream/src/publisher.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-AF97EE88174756010420-R196-01 (NotRun; verifies REQ-AF97EE88174756010420-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-stream/src/publisher.contract.md membership and scope STREAM1-STEP0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-AF97EE88174756010420-R235-01.** Whole correct-current batch delivery only after predecessor, independent authorization/coverage, exact byte/batch credits and checked serial; debit once and preserve old on refusal. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-AF97EE88174756010420-R235-01 (NotRun in design; verifies REQ-AF97EE88174756010420-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
