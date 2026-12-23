---
document_id: "SDB-DOC-141B24990B0956CCF93C"
title: "Rust contract: crates/samueldb-stream/src/checkpoint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-stream/src/checkpoint.rs"
contract_level: 4
design_path: "crates/samueldb-stream/src/checkpoint.contract.md"
implementation_path: "crates/samueldb-stream/src/checkpoint.rs"
parent_contract: "docs/implementation/crates/stream.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-141B24990B0956CCF93C-9E73E878F3","REQ-141B24990B0956CCF93C-53D0C7ED15","REQ-141B24990B0956CCF93C-R154-01","REQ-141B24990B0956CCF93C-R154-02","REQ-141B24990B0956CCF93C-R193-01","REQ-141B24990B0956CCF93C-R195-01","REQ-141B24990B0956CCF93C-R196-01"]
test_ids: ["TEST-141B24990B0956CCF93C-2B1D6194EB","TEST-141B24990B0956CCF93C-6637840178","TEST-141B24990B0956CCF93C-616AA0FBA3","TEST-141B24990B0956CCF93C-R154-01","TEST-141B24990B0956CCF93C-R154-02","TEST-141B24990B0956CCF93C-R193-01","TEST-141B24990B0956CCF93C-R195-01","TEST-141B24990B0956CCF93C-R196-01"]
referenced_requirement_ids: ["F24","F34","F40"]
prior_document_sha256: "1dffbe6583f69fd6ab53a9460c46d35a376c01689482be17c0115ebffb4773c1"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0ff01b3db27d64ef0965207fcac5e9bd1ee97c986a292bc0719c2a57db7d2b96"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-141B24990B0956CCF93C-9E73E878F3","REQ-141B24990B0956CCF93C-53D0C7ED15"],"dependency":["TEST-141B24990B0956CCF93C-616AA0FBA3"],"verification":["TEST-141B24990B0956CCF93C-616AA0FBA3"]}}
paired_requirement_tests: [{"requirement":"REQ-141B24990B0956CCF93C-R154-01","test":"TEST-141B24990B0956CCF93C-R154-01","status":"NotRun"},{"requirement":"REQ-141B24990B0956CCF93C-R154-02","test":"TEST-141B24990B0956CCF93C-R154-02","status":"NotRun"},{"requirement":"REQ-141B24990B0956CCF93C-R193-01","test":"TEST-141B24990B0956CCF93C-R193-01","status":"NotRun"},{"requirement":"REQ-141B24990B0956CCF93C-R195-01","test":"TEST-141B24990B0956CCF93C-R195-01","status":"NotRun"},{"requirement":"REQ-141B24990B0956CCF93C-R196-01","test":"TEST-141B24990B0956CCF93C-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact injected owner progress port and STREAM2 active profile remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["STREAM1-STEP0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-stream/src/checkpoint.rs

**STREAM2 seam:** STREAM2 uses separately verified C1 progress and history evidence. It never assumes durable acknowledgement from an in-memory cursor. [Restart evidence](../../../docs/implementation/130-stream2-retention-and-recovery.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-stream/src/checkpoint.rs` · **Owner:** [stream authority](../../../docs/implementation/crates/stream.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F34](../../../docs/implementation/features/F34.md), [F40](../../../docs/implementation/features/F40.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized immutable point and durability/pins → checked generation/frontier

This file operates inside the stream boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Freeze scoped delivery progress and request checkpoint publication from the qualified CDC owner; source WAL replay authority remains separate.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unavailable/Corrupt on missing evidence

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interruption before authority publication retains previous verified view
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped offline and CDC continuity (R079)

Advance only through contiguous application-confirmed batches for exact stream generation; later confirmation 9 waits for 8. Resumption receives fresh transport grants, never restored old credits.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdvanceAcknowledgedProgress accepts trusted outstanding whole-batch identity, current session/ownership and permitted checkpoint profile. Validate exact acknowledgment against pending envelope before passing candidate to CDC checkpoint authority. For qualified durable progress, return success only after the independently ordered publish and barrier evidence; local acknowledgment is a distinct observation. A duplicate exact ACK resolves prior progress without moving twice; a receipt from an older lease cannot advance current cursor.

## Paired interface R091 · M11

[Integration rule M11](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m11) · [Counterpart](../../../crates/samueldb-sync/src/checkpoint.contract.md).

M11 stream-side guard paired with sync/src/checkpoint: accept scoped batch/stream generation and owner-approved durable proof or separate volatile ACK. A checkpoint proves only emitted subscription progress, not authoritative application of device-origin effects. Same displayed sequence in offline settlement cannot acknowledge a stream, even when both are transported over one channel.

## Implementation acceptance R097-STORAGE-26

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ACK-VS-PERSISTED-PROGRESS: acknowledge delivery transport while injecting store confirmation loss for exact scoped checkpoint, then reconnect. Transport may regain credit, but checkpoint progress cannot move until verified matching original publication. Hold required suffix and preserve operation identity; retry may prove same original checkpoint, never create success under a new projection/scope from observed message ordinal alone.

## End-to-end schedule R101-T02-3

[Implementation schedule T02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t02) · [Step 1](../../../crates/samueldb-stream/src/subscriber.contract.md#end-to-end-schedule-r101-t02-1) · [Step 2](../../../crates/samueldb-stream/src/delivery.contract.md#end-to-end-schedule-r101-t02-2). Documentary acceptance only; not executed.

T02 · Step 3 of 3. Positive submits only the observed bounded ACK to the authorized CDC owner for monotone checkpoint advancement, not a new local authority. Negative stores no unverified advancement; cancellation releases the stream's private holdings. If an ACK publication might itself have completed, resolve that same scoped decision before retrying rather than restoring a guessed position.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

In R101-T02 capture which owner, scope, generation and admitted delivery evidence the checkpoint proposal cites, then compare the authorized checkpoint store before/after restart. The observed c1 control can advance once only; an unverified c1 or an unresolved ACK publication can neither synthesize advancement nor blindly rewind a concurrently adopted checkpoint.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take exact live stream/projection/session binding and the observed qualified acknowledgment position separately from source log coordinates. Compare against the admitted frontier and submit only a valid monotone candidate to CDC, not an independent writer checkpoint. Unknown acknowledgement publication or incompatible scope cannot be translated into a fresh advertised frontier.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

An authenticated ACK for an actually delivered retained position may advance the authorized scoped checkpoint once and monotonically. A send callback or ACK from another definition must leave it unchanged, release attempt-only work and never resume newer source data. If checkpoint publication itself is uncertain, resolve the exact original decision under the same scope before either repeating or claiming no advancement.

## Master clause reconciliation R119 M36-023

[Pinned master clause M36-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2375-L2375) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m36-023). Reviewed-partial; design only, runtime NotRun.

A qualified stream checkpoint only describes progress for its exact definition and independently proved ACK, and cannot stand in for completed offline reconciliation. Two members of an OFF1 original group remain pending until full authorized original receipt, regardless of stream progress. These are separate retention/decision coordinates and cannot be coalesced by a generic progress handler.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Only qualified scoped STREAM2 checkpoint publication can claim monotone durable resume. Require actual matching application ACK plus independently observed durable slot, with interrupted ACK case retaining previous progress or uncertainty. Keep durable resume disabled if exact proof is unavailable; G1-V and local D1C results can't qualify a stream checkpoint.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Stream's allowed dependencies are protocol, core, resource, security and error, not CDC, transaction or WAL. Hand the candidate through existing injected composition/owner direction to CDC without compiling a reverse edge or owning storage formats. Absence of proved delivery or current authorization stops handoff; any outcome stays scope-limited and cannot infer transaction decision.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-ACKF09: While batch N is outstanding, submit an ACK naming the following boundary and then submit the actual permitted contiguous ACK for N. Use separately captured batch end coordinates to show the first cannot advance and the second reaches only the validated progress path. Record transport events separately from durable outcomes so ordinary streaming cannot masquerade as STREAM2.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L55: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R125 | Review section |
| Observability | L57: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-141B24990B0956CCF93C-9E73E878F3 | 14 | requirement_group |
| REQ-141B24990B0956CCF93C-53D0C7ED15 | 19 | requirement_group |
| TEST-141B24990B0956CCF93C-2B1D6194EB | 24 | evidence_group |
| TEST-141B24990B0956CCF93C-6637840178 | 57 | evidence_group |
| TEST-141B24990B0956CCF93C-616AA0FBA3 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/stream.md](../../../docs/implementation/crates/stream.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R088; L38: AdvanceAcknowledgedProgress accepts trusted outstanding whole-batch identity, current session/ownership and permitted checkpoint profile. Validate exact acknowledgment against pending envelope before passing candidate to CDC checkpoint authority. For qualified durable progress, return success only after the independently ordered publish and barrier evidence; local acknowledgment is a distinct observation. A duplicate exact ACK resolves prior progress without moving twice; a receipt from an older […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Freeze scoped delivery progress and request checkpoint publication from the qualified CDC owner; source WAL replay authority remains separate.; existing IDs REQ-141B24990B0956CCF93C-9E73E878F3, REQ-141B24990B0956CCF93C-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R126; L92: Stream's allowed dependencies are protocol, core, resource, security and error, not CDC, transaction or WAL. Hand the candidate through existing injected composition/owner direction to CDC without compiling a reverse edge or owning storage formats. Absence of proved delivery or current authorization stops handoff; any outcome stays scope-limited and cannot infer transaction decision.; existing IDs TEST-141B24990B0956CCF93C-616AA0FBA3 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R112; L74: An authenticated ACK for an actually delivered retained position may advance the authorized scoped checkpoint once and monotonically. A send callback or ACK from another definition must leave it unchanged, release attempt-only work and never resume newer source data. If checkpoint publication itself is uncertain, resolve the exact original decision under the same scope before either repeating or claiming no advancement. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R132; L98: R132-ACKF09: While batch N is outstanding, submit an ACK naming the following boundary and then submit the actual permitted contiguous ACK for N. Use separately captured batch end coordinates to show the first cannot advance and the second reaches only the validated progress path. Record transport events separately from durable outcomes so ordinary streaming cannot masquerade as STREAM2.; existing IDs TEST-141B24990B0956CCF93C-616AA0FBA3 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-141B24990B0956CCF93C-9E73E878F3, REQ-141B24990B0956CCF93C-53D0C7ED15 and existing verification identifiers TEST-141B24990B0956CCF93C-616AA0FBA3 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized frozen stream delivery progress and durability/pin evidence -> owner checkpoint publication request and observed disposition.

Controlling and related design paths: [stream.md](../../../docs/implementation/crates/stream.md) · [restart_resume.contract.md](restart_resume.contract.md) · [delivery.contract.md](delivery.contract.md).

### Normative behaviour and paired acceptance

**REQ-141B24990B0956CCF93C-R154-01.** Checkpoint requester MUST bind exact acknowledged progress and session scope; emitted-but-unacknowledged progress cannot be published as acknowledged.

**TEST-141B24990B0956CCF93C-R154-01 (NotRun; verifies REQ-141B24990B0956CCF93C-R154-01).** NotRun: Frame 16 emitted but last complete ACK 15; checkpoint candidate stays 15 and no owner request for acknowledged 16.

**REQ-141B24990B0956CCF93C-R154-02.** Checkpoint requester MUST resolve uncertain owner publication without locally declaring new durable progress.

**TEST-141B24990B0956CCF93C-R154-02 (NotRun; verifies REQ-141B24990B0956CCF93C-R154-02).** NotRun: Lose reply after checkpoint owner CAS; query same progress identity, do not overwrite prior verified view or advance again.

### Applicability and remaining decisions

Stream transport checkpoint requests use injected owner port; C1 and WAL authority remain CDC/source.

**Open before D4:** Actual owner handoff and interrupted publication evidence remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Translate only current complete delivery receipt to a progress intent for checkpoint owner. STREAM1 volatile resume and STREAM2 C1 durable progress remain distinct; no direct C1 file write from stream. Transport credit, send-completion and progress receipt have separate states.

Readiness: targeted design refinement only. Exact injected owner progress port and STREAM2 active profile remain open. No activation or implementation conformance is claimed.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md).

**REQ-141B24990B0956CCF93C-R193-01.** Stream checkpoint adapter MUST never treat credit replenishment or mere send completion as C1 advancement.

**TEST-141B24990B0956CCF93C-R193-01 (NotRun; verifies REQ-141B24990B0956CCF93C-R193-01).** Deliver batch B, receive extra byte/batch credit and disconnect without exact current receipt; no checkpoint call even if delivery succeeded, later resolution uses checkpoint owner.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact injected owner progress port and STREAM2 active profile remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Project only last accepted full-batch acknowledgement as volatile fixture frontier; repeat ACK idempotent, no C1 file or durable proof.

Scoped only to STREAM1-STEP0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [124-sdl-stream1-profile.md](../../../docs/implementation/124-sdl-stream1-profile.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-141B24990B0956CCF93C-R195-01.** Checkpoint view MUST distinguish volatile acknowledged frontier from durable progress.

**TEST-141B24990B0956CCF93C-R195-01 (NotRun; verifies REQ-141B24990B0956CCF93C-R195-01).** ST0-01 frontier changes on exact ACK only; no durable receipt.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-stream/src/checkpoint.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): STREAM1-STEP0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-141B24990B0956CCF93C-R196-01.** Preserve exact approved role crates/samueldb-stream/src/checkpoint.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-141B24990B0956CCF93C-R196-01 (NotRun; verifies REQ-141B24990B0956CCF93C-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-stream/src/checkpoint.contract.md membership and scope STREAM1-STEP0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-141B24990B0956CCF93C-R235-01.** Project only last accepted exact full-batch frontier, no durable checkpoint. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-141B24990B0956CCF93C-R235-01 (NotRun in design; verifies REQ-141B24990B0956CCF93C-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
