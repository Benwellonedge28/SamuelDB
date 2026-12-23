---
document_id: "SDB-DOC-348763A646351F317DD9"
title: "Rust contract: crates/samueldb-stream/src/stream.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-stream/src/stream.rs"
contract_level: 4
design_path: "crates/samueldb-stream/src/stream.contract.md"
implementation_path: "crates/samueldb-stream/src/stream.rs"
parent_contract: "docs/implementation/crates/stream.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-348763A646351F317DD9-813FFB0E44","REQ-348763A646351F317DD9-6D2BA34116","REQ-348763A646351F317DD9-R154-01","REQ-348763A646351F317DD9-R154-02","REQ-348763A646351F317DD9-R193-01","REQ-348763A646351F317DD9-R195-01","REQ-348763A646351F317DD9-R196-01"]
test_ids: ["TEST-348763A646351F317DD9-A2E94225D0","TEST-348763A646351F317DD9-55116AEEF9","TEST-348763A646351F317DD9-83E15902D6","TEST-348763A646351F317DD9-R154-01","TEST-348763A646351F317DD9-R154-02","TEST-348763A646351F317DD9-R193-01","TEST-348763A646351F317DD9-R195-01","TEST-348763A646351F317DD9-R196-01"]
referenced_requirement_ids: ["F24","F34","F40"]
prior_document_sha256: "3c7cb4ae840b03d85c1683ac1078c72c3af33345d1ea1ddac5b80efa0eaa74ca"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dddf3c46b1560ec74917d3004e73303060af4db7693b3efb584fda8bf18c1dfd"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-348763A646351F317DD9-813FFB0E44","REQ-348763A646351F317DD9-6D2BA34116"],"dependency":["TEST-348763A646351F317DD9-83E15902D6"],"verification":["TEST-348763A646351F317DD9-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-348763A646351F317DD9-R154-01","test":"TEST-348763A646351F317DD9-R154-01","status":"NotRun"},{"requirement":"REQ-348763A646351F317DD9-R154-02","test":"TEST-348763A646351F317DD9-R154-02","status":"NotRun"},{"requirement":"REQ-348763A646351F317DD9-R193-01","test":"TEST-348763A646351F317DD9-R193-01","status":"NotRun"},{"requirement":"REQ-348763A646351F317DD9-R195-01","test":"TEST-348763A646351F317DD9-R195-01","status":"NotRun"},{"requirement":"REQ-348763A646351F317DD9-R196-01","test":"TEST-348763A646351F317DD9-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact terminal-selection concurrency primitive and owner/sink custody interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["STREAM1-STEP0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-stream/src/stream.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-stream/src/stream.rs` · **Owner:** [stream authority](../../../docs/implementation/crates/stream.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F34](../../../docs/implementation/features/F34.md), [F40](../../../docs/implementation/features/F40.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Stream state, scoped frame or close intent → legal monotone transition and bounded progress record.

This file operates inside the stream boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Permit Open, Draining and Terminal transitions once per current session, with explicit incomplete terminal when a promised frame cannot be produced.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ClosedStream or StreamIncomplete cannot appear as successful completed output.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Force error after one emitted batch and verify incomplete terminal exactly once, then late queued frames are rejected.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped offline and CDC continuity (R079)

Seal one terminal per generation. Late data after failure cannot publish, even with byte and message credit. Sending requires both predebits, underflow-safe and separately accounted.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdvanceStream accepts same-generation delivery event or explicit close/cancel; output one monotone state step and typed delivery status. Halt new offers on drain, complete or classify each already promised envelope, and release reservations only when child leases settle. Fixture EOF while a mandatory frame is still pending cannot produce normal successful terminal; repeat terminal notification must not release successor generation resources.

## Paired interface R092 · R11

[Integration rule R11](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r11) · [Counterpart](../../../crates/samueldb-cdc/src/change_record.contract.md).

R11 consumer of cdc/src/change_record: advance only after accepting the correct envelope type and current session/lease; a transport control frame or internal progress cannot be emitted as an ordinary data row. Fixture canceled stream has earlier accepted envelope followed by unproved required result; terminate with explicit incomplete outcome and no fabricated public completion.

## Implementation acceptance R097-STORAGE-29

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate SESSION-CANCEL-AND-LATE-COMPLETION: establish two successive streams with same displayed ID but distinct session generation. Cancel first while one worker active; delayed completion may drain first charge only, never advance second cursor or release second credits. A confirmed final status for matching session can finish that one. No delivery ACK from closed connection or successful worker cancellation alone.

## End-to-end schedule R102-T06-2

[Implementation schedule T06](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t06) · [Step 1](../../../crates/samueldb-stream/src/lib.contract.md#end-to-end-schedule-r102-t06-1) · [Step 3](../../../crates/samueldb-sync/src/lib.contract.md#end-to-end-schedule-r102-t06-3). Documentary acceptance only; not executed.

T06 · Step 2 of 3. Deliver the one scoped change batch in the stable control, then stop the negative control at transport reply loss. Record offered and positively acknowledged positions separately; if cleanup runs, retain only legally pinned durable evidence and release session-local queued work. Never infer that any offline action has been applied.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

In R102-T06 interrupt observed transport after offer but before verified application ACK. Capture offer, acknowledgment state and retained queue obligations separately. Confirm stream cleanup releases local buffers without losing qualified retention or changing the corresponding sync group. A successful transport callback or an empty queue is not proof of durable application.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume scoped subscription, current demand, verified source position and admitted delivery requirements. Keep offered and acknowledged progress distinct, then hand only eligible actual acknowledgment to checkpoint or resume. On closed or uncertain delivery release transient attempt-owned resources but retain legal pins; no source read or new effect can be inferred from a flushed frame.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A verified authorized application ACK may move stream progress within delivered coverage. If transport drops after offer, keep delivered, acknowledged and unknown facts separate, neither advancing durable progress nor claiming the peer saw nothing. Dispose only stream-local work; original retained positions and separately scoped OFF1 decisions are unchanged.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/124-sdl-stream1-profile.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep qualified delivery sessions separate from transactions and offline intent resolution. Reserve bounded credit before offering items and confirm legal acknowledgement before requesting eligible progress. A stopped session can close its local buffers without declaring data was never seen; a reused session reference never expands current entitlement or creates durable effect.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

The later named stream continuation needs independently observed offered, delivered and acknowledged positions, with exact cancellation and terminal semantics. A transport callback cannot prove previous visibility or settle OFF1 intent. Keep only legally proved progress and requalify with same-session and controlled failure evidence; do not block G1-V promotion merely because stream is disabled.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use protocol framing and core-scoped stream identity plus resource/security checks to keep offered, delivered and acknowledged progress separate. Do not import sync/transaction to resolve pending effects or treat socket callbacks as terminal receipts. Missing exact session and acknowledgement proof stops advancement; retain the last legally proved position without manufacturing an original-group outcome.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Offer event 8, allow one actual delivery and deliberately withhold application acknowledgement. The independently expected acknowledged frontier remains 7 although offered/delivered reach 8; an exact subsequent scoped ACK may advance to 8. Capture all three monotone positions plus cancel/gap behavior and verify a transport callback alone cannot clear offline pending work.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-348763A646351F317DD9-813FFB0E44 | 12 | requirement_group |
| REQ-348763A646351F317DD9-6D2BA34116 | 17 | requirement_group |
| TEST-348763A646351F317DD9-A2E94225D0 | 22 | evidence_group |
| TEST-348763A646351F317DD9-55116AEEF9 | 55 | evidence_group |
| TEST-348763A646351F317DD9-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/stream.md](../../../docs/implementation/crates/stream.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: AdvanceStream accepts same-generation delivery event or explicit close/cancel; output one monotone state step and typed delivery status. Halt new offers on drain, complete or classify each already promised envelope, and release reservations only when child leases settle. Fixture EOF while a mandatory frame is still pending cannot produce normal successful terminal; repeat terminal notification must not release successor generation resources. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Permit Open, Draining and Terminal transitions once per current session, with explicit incomplete terminal when a promised frame cannot be produced.; existing IDs REQ-348763A646351F317DD9-813FFB0E44, REQ-348763A646351F317DD9-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Use protocol framing and core-scoped stream identity plus resource/security checks to keep offered, delivered and acknowledged progress separate. Do not import sync/transaction to resolve pending effects or treat socket callbacks as terminal receipts. Missing exact session and acknowledgement proof stops advancement; retain the last legally proved position without manufacturing an original-group outcome.; existing IDs TEST-348763A646351F317DD9-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A verified authorized application ACK may move stream progress within delivered coverage. If transport drops after offer, keep delivered, acknowledged and unknown facts separate, neither advancing durable progress nor claiming the peer saw nothing. Dispose only stream-local work; original retained positions and separately scoped OFF1 decisions are unchanged. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Offer event 8, allow one actual delivery and deliberately withhold application acknowledgement. The independently expected acknowledged frontier remains 7 although offered/delivered reach 8; an exact subsequent scoped ACK may advance to 8. Capture all three monotone positions plus cancel/gap behavior and verify a transport callback alone cannot clear offline pending work.; existing IDs TEST-348763A646351F317DD9-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-348763A646351F317DD9-813FFB0E44, REQ-348763A646351F317DD9-6D2BA34116 and existing verification identifiers TEST-348763A646351F317DD9-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped state, frame or close intent -> legal monotone lifecycle transition and bounded progress.

Controlling and related design paths: [stream.md](../../../docs/implementation/crates/stream.md) · [delivery.contract.md](delivery.contract.md) · [subscriber.contract.md](subscriber.contract.md).

### Normative behaviour and paired acceptance

**REQ-348763A646351F317DD9-R154-01.** Stream lifecycle MUST emit exactly one appropriate terminal disposition per current session and distinguish incomplete from completed.

**TEST-348763A646351F317DD9-R154-01 (NotRun; verifies REQ-348763A646351F317DD9-R154-01).** NotRun: After partially emitted output, race cancel with producer error; exactly one permitted terminal, not complete success.

**REQ-348763A646351F317DD9-R154-02.** Stream lifecycle MUST reject late frames tied to prior session generation after terminal transition.

**TEST-348763A646351F317DD9-R154-02 (NotRun; verifies REQ-348763A646351F317DD9-R154-02).** NotRun: Reopen new session generation while previous producer callback arrives; old frame denied and new stream unaffected.

### Applicability and remaining decisions

Stream owns transport lifecycle only, not logical source completeness or persistence.

**Open before D4:** Concurrency/cancellation implementation and independent event trace remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

State machine allows Open→Draining→Terminal with generation fence and one terminal-selection event; partial output, incomplete input or source gap remains explicit. Delivery callbacks outside terminal gate may report whether bytes moved but cannot revise terminal cause or claim completion. Release competing cleanup outside gate with retained custody.

Readiness: targeted design refinement only. Exact terminal-selection concurrency primitive and owner/sink custody interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md).

**REQ-348763A646351F317DD9-R193-01.** Stream lifecycle MUST not allow two terminal selections or mutate terminal reason from late delivery callback.

**TEST-348763A646351F317DD9-R193-01 (NotRun; verifies REQ-348763A646351F317DD9-R193-01).** Cancel wins while queued end-of-source callback races; select cancellation once, late completion cannot replace it. Repeat with End first; cancellation does not rewrite end and resource settlement remains exactly once.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact terminal-selection concurrency primitive and owner/sink custody interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Own Open→Terminal first-event state reducer, later events cannot rewrite terminal, report bounded logical release intent separately.

Scoped only to STREAM1-STEP0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [124-sdl-stream1-profile.md](../../../docs/implementation/124-sdl-stream1-profile.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-348763A646351F317DD9-R195-01.** Lifecycle reference MUST select terminal once and leave acknowledged frontier unchanged by cleanup.

**TEST-348763A646351F317DD9-R195-01 (NotRun; verifies REQ-348763A646351F317DD9-R195-01).** ST0-03 cancel then End, terminal reason unchanged; no next delivery.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-stream/src/stream.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): STREAM1-STEP0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-348763A646351F317DD9-R196-01.** Preserve exact approved role crates/samueldb-stream/src/stream.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-348763A646351F317DD9-R196-01 (NotRun; verifies REQ-348763A646351F317DD9-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-stream/src/stream.contract.md membership and scope STREAM1-STEP0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-348763A646351F317DD9-R235-01.** Immutable fixture binding/caps/credits/terminal/frontier/receipt, metered event transition and first terminal reason with exact release intent, no owner operation. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-348763A646351F317DD9-R235-01 (NotRun in design; verifies REQ-348763A646351F317DD9-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
