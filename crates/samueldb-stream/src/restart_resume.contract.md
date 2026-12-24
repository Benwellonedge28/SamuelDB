---
document_id: "SDB-DOC-032433858AE35E8AB2DE"
title: "Contract: crates/samueldb-stream/src/restart_resume.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-stream/src/restart_resume.rs"
contract_level: 4
design_path: "crates/samueldb-stream/src/restart_resume.contract.md"
implementation_path: "crates/samueldb-stream/src/restart_resume.rs"
parent_contract: "docs/implementation/crates/stream.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-032433858AE35E8AB2DE-R154-01","REQ-032433858AE35E8AB2DE-R154-02","REQ-032433858AE35E8AB2DE-R165-01","REQ-032433858AE35E8AB2DE-R193-01","REQ-032433858AE35E8AB2DE-R195-01","REQ-032433858AE35E8AB2DE-R196-01","REQ-032433858AE35E8AB2DE-R196-02"]
test_ids: ["TEST-032433858AE35E8AB2DE-1F73B83A05","TEST-032433858AE35E8AB2DE-718F0724C7","TEST-032433858AE35E8AB2DE-R154-01","TEST-032433858AE35E8AB2DE-R154-02","TEST-032433858AE35E8AB2DE-R165-01","TEST-032433858AE35E8AB2DE-R193-01","TEST-032433858AE35E8AB2DE-R195-01","TEST-032433858AE35E8AB2DE-R196-01","TEST-032433858AE35E8AB2DE-R196-02"]
referenced_requirement_ids: ["F08"]
prior_document_sha256: "8eedf037bc2b89d5620d468a65cb053c4bc1fc2a0b589f8511877e0dcdfc1925"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e52ba6790c1d45693f409a46c52803c8be3b5ae31c9c0e95ab25bef630df56dc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-032433858AE35E8AB2DE-718F0724C7"],"verification":["TEST-032433858AE35E8AB2DE-718F0724C7"]}}
paired_requirement_tests: [{"requirement":"REQ-032433858AE35E8AB2DE-R154-01","test":"TEST-032433858AE35E8AB2DE-R154-01","status":"NotRun"},{"requirement":"REQ-032433858AE35E8AB2DE-R154-02","test":"TEST-032433858AE35E8AB2DE-R154-02","status":"NotRun"},{"requirement":"REQ-032433858AE35E8AB2DE-R165-01","test":"TEST-032433858AE35E8AB2DE-R165-01","status":"NotRun"},{"requirement":"REQ-032433858AE35E8AB2DE-R193-01","test":"TEST-032433858AE35E8AB2DE-R193-01","status":"NotRun"},{"requirement":"REQ-032433858AE35E8AB2DE-R195-01","test":"TEST-032433858AE35E8AB2DE-R195-01","status":"NotRun"},{"requirement":"REQ-032433858AE35E8AB2DE-R196-01","test":"TEST-032433858AE35E8AB2DE-R196-01","status":"NotRun"},{"requirement":"REQ-032433858AE35E8AB2DE-R196-02","test":"TEST-032433858AE35E8AB2DE-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact injected authenticated C1/source and retained history interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["STREAM1-STEP0: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-stream/src/restart_resume.rs

**Proposed Safe Rust source; not implemented.** Owner: stream. [SDL-STREAM2](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Use injected verified checkpoint and source ports to replace ephemeral lease, retain stable BatchID, and reject stale receipt or changed scope.

## Required acceptance
Replayed outstanding event may repeat with same BatchID; no restart fallback to NOW, no new direct CDC crate dependency.

## Private progress through filtered stream history (R071)

Restore public offsets solely from verified C1 at the last complete acknowledged visible batch. Rebuild private scan state by replaying retained seals; no synthetic cursor for filtered history. A covered later visible batch retains its stable ID across lease replacement; no counts for internal rescans.

## Scoped offline and CDC continuity (R079)

Distinguish explicit replay from existing cursor continuation. Missing or incompatible checkpoint cannot move to latest. Smaller new delivery budget may refuse, never truncate an atomic batch or skip a position.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input original durable cursor, new authorised session and retained required interval; output resumed exact replay or explicit bootstrap requirement. Re-authorize first, then requalify retained cursor boundaries and select earliest unconfirmed allowed batch; on failure unwind new session pins without rewriting original evidence. A lost socket ACK alone neither permanently loses nor confirms a delivered batch.

## Paired interface R090 · F08

[Integration rule F08](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f08) · [Counterpart](../../../crates/samueldb-cdc/src/checkpoint_format.contract.md).

F08 consumer of cdc/src/checkpoint_format: qualify original subscription authority, latest independently established progress and reachable B1/H1 with correct slot/cut ownership before attaching a durable lease. If later acknowledged C1 was independently established but corresponding slot/history is missing, fail gap rather than using older readable slot. Never initialize a new subscription from the old receipt after missing evidence.

## Implementation acceptance R094-ROOT-20

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-20. In qualified C1 fixture durable generation 7 names slot B at cutoff C; remove one mandatory H1 member while both slots remain structurally valid. Refuse ordinary resume rather than choose generation 6 from disk readability. Positive complete prefix + authorized scope and proof establishes exactly C; wrong subscription definition with same coordinates cannot resume.

## End-to-end schedule R098-T06-3

[Implementation schedule T06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t06) · [Step 1](../../../crates/samueldb-stream/src/publisher.contract.md#end-to-end-schedule-r098-t06-1) · [Step 2](../../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#end-to-end-schedule-r098-t06-2). Documentary acceptance only; not executed.

T06 · Step 3 of 3, qualify restart. Verify independently original winning C1 slot proof, definition and exact archive coverage before durable resume. If later acknowledged progress claimed but required history or slot evidence absent, refuse with named gap instead of falling back to old position. Positive verified restart resumes only after exact known cutoff under current scope; no repeated acknowledged batch appears as new committed effects.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T06 compare independent exact persisted C1 authority with current definition, scope, epoch and retained replay prefix before resuming. A policy change must not be bypassed by a byte-identical prior checkpoint. If the existing predecessor remains authorized, resume only that proved position; if not, preserve failure/resnapshot semantics and release new attempt resources without claiming data was delivered.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Before reopening, take verified winning checkpoint evidence from the authoritative CDC store, the exact retained source prefix and current subscriber definition/policy. Compare the original scope, generation and permitted resume epoch, then return only an accepted scoped session position or explicit resnapshot. A decodable but stale proof cannot open a source read or worker.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Exact winning authorized checkpoint and still-retained scope may resume the qualified session. Readable but stale or mismatched checkpoint refuses; when retained continuity is unavailable the profile's explicit resnapshot boundary applies. Release new attempt resources without rewriting old evidence; never advance to guessed latest source cut based on a byte-valid saved record.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Withhold restart until the verified winning checkpoint, exact active definition and retained authorized prefix agree. A prior position may be genuine but no longer permitted to resume after policy/projection changes. Take only the defined resnapshot or scoped refusal route; close new borrowed handles without rewriting an older original decision.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

STREAM2 readiness requires qualified winning C1 position, exact matching active scoped definition and retained prefix after actual interruption. Byte-valid stale or mismatched checkpoint must refuse or resnapshot under its proper contract. Keep automatic resume unavailable prior to that witness; local receipt proof never fills the gap.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep stream's allowed protocol/core/resource/security/error edges; durable slot and exact retained history belong to CDC/provider authority and arrive as qualified proof through the existing handoff, not a direct stream-to-CDC or stream-to-WAL import. Without current matching definition and exact coverage refuse reopen or require the declared resnapshot.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-RESUMEF08: Restart a qualified STREAM2 subscription with known durable C1 at C, while a newer suffix frame had been delivered but not sealed as ACKed. Compare the replay to independent retained history from C and show that an old lease’s late ACK cannot move the replacement. Retain old/new session scope, stable logical identity and verified winning C1, not a generation-only proof.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: Scoped offline and CDC continuity (R079) | Review section |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R128 | Review section |
| Requirements | L23: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R110 | Review section |
| Data model | L59: literal candidate | Review context |
| Interfaces | L19: Implementation handoff R086 | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L19: Implementation handoff R086 | Review section |
| Concurrency | L17: literal candidate | Review context |
| Scalability | L17: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R114 | Review section |
| Recovery | L55: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R123 | Review section |
| Observability | L43: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-032433858AE35E8AB2DE-1F73B83A05 | 43 | evidence_group |
| TEST-032433858AE35E8AB2DE-718F0724C7 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/stream.md](../../../docs/implementation/crates/stream.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R086; L24: Input original durable cursor, new authorised session and retained required interval; output resumed exact replay or explicit bootstrap requirement. Re-authorize first, then requalify retained cursor boundaries and select earliest unconfirmed allowed batch; on failure unwind new session pins without rewriting original evidence. A lost socket ACK alone neither permanently loses nor confirms a delivered batch. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R128; L78: Keep stream's allowed protocol/core/resource/security/error edges; durable slot and exact retained history belong to CDC/provider authority and arrive as qualified proof through the existing handoff, not a direct stream-to-CDC or stream-to-WAL import. Without current matching definition and exact coverage refuse reopen or require the declared resnapshot.; existing IDs TEST-032433858AE35E8AB2DE-718F0724C7 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R114; L60: Exact winning authorized checkpoint and still-retained scope may resume the qualified session. Readable but stale or mismatched checkpoint refuses; when retained continuity is unavailable the profile's explicit resnapshot boundary applies. Release new attempt resources without rewriting old evidence; never advance to guessed latest source cut based on a byte-valid saved record. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R132; L84: R132-RESUMEF08: Restart a qualified STREAM2 subscription with known durable C1 at C, while a newer suffix frame had been delivered but not sealed as ACKed. Compare the replay to independent retained history from C and show that an old lease’s late ACK cannot move the replacement. Retain old/new session scope, stable logical identity and verified winning C1, not a generation-only proof.; existing IDs TEST-032433858AE35E8AB2DE-718F0724C7 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified checkpoint/source ports, new scoped lease and retained interval -> resume original replay or explicit bootstrap requirement.

Controlling and related design paths: [stream.md](../../../docs/implementation/crates/stream.md) · [checkpoint.contract.md](checkpoint.contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [checkpoint_format.contract.md](../../samueldb-cdc/src/checkpoint_format.contract.md).

### Normative behaviour and paired acceptance

**REQ-032433858AE35E8AB2DE-R154-01.** Restart MUST refuse missing later independently established acknowledged frontier rather than accept older readable slot.

**TEST-032433858AE35E8AB2DE-R154-01 (NotRun; verifies REQ-032433858AE35E8AB2DE-R154-01).** NotRun: Later checkpoint generation has accepted ACK but missing corresponding slot/history; older valid C1 remains readable; do not resume it as continuous.

**REQ-032433858AE35E8AB2DE-R154-02.** Restart MUST retain stable BatchID for outstanding visible batch across lease replacement, and refuse budget smaller than atomic batch instead of truncating.

**TEST-032433858AE35E8AB2DE-R154-02 (NotRun; verifies REQ-032433858AE35E8AB2DE-R154-02).** NotRun: Reconnect under reduced byte grant with entire outstanding batch retained; withhold/deny until qualified grant, same BatchID preserved.

### Applicability and remaining decisions

Uses supplied CDC/source ports without new CDC direct package edge; no fallback to NOW.

**Open before D4:** Latest-authority selection, retained-range verification and restart implementation remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [checkpoint.contract.md](checkpoint.contract.md) · [delivery.contract.md](delivery.contract.md).

**REQ-032433858AE35E8AB2DE-R165-01.** MUST resolve saved subscriber checkpoint and any uncertain delivery/effect by original scoped stable frame identity before replay and verify current lease. An output ACK not durably checkpointed does not establish recovery progress or authorize a new effect identity.

**TEST-032433858AE35E8AB2DE-R165-01 (NotRun; verifies REQ-032433858AE35E8AB2DE-R165-01).** NotRun: Deliver frame f and lose checkpoint reply; on reopen recover identical identity f or hold unknown. Revoke the lease during reconciliation and verify neither retransmission nor later frame existence is disclosed.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Reauthorize stored subscription scope and exact definition; resolve authoritative C1 generation and retention coverage before opening fresh lease. Rebuild private scan from verified public checkpoint; visible batch identity remains stable even though old lease receipt becomes invalid. Missing or later corrupted checkpoint cannot trigger NOW fallback.

Readiness: targeted design refinement only. Exact injected authenticated C1/source and retained history interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md).

**REQ-032433858AE35E8AB2DE-R193-01.** Restart MUST not advance public checkpoint over private-only scan or regenerate stable delivery identity from ephemeral lease.

**TEST-032433858AE35E8AB2DE-R193-01 (NotRun; verifies REQ-032433858AE35E8AB2DE-R193-01).** ACK A, scan hidden eligible nonmatches, deliver B but crash before ACK; reopen from verified A, rescan and emit same B ID with new receipt, unless missing extent then explicit gap.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact injected authenticated C1/source and retained history interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Same-process fresh fixture lease and verified retained-coverage marker may resume last acknowledged frontier; no durable restart or changed-incarnation fallback. Reset credits/outstanding and preserve logical BatchID on eligible redelivery.

Scoped only to STREAM1-STEP0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [124-sdl-stream1-profile.md](../../../docs/implementation/124-sdl-stream1-profile.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-032433858AE35E8AB2DE-R195-01.** Resume model MUST not use old lease receipt or move to NOW when coverage/identity changes.

**TEST-032433858AE35E8AB2DE-R195-01 (NotRun; verifies REQ-032433858AE35E8AB2DE-R195-01).** ST0-04 lease+1 same B accepted only new receipt, changed process refuses.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-stream/src/restart_resume.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): STREAM1-STEP0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-032433858AE35E8AB2DE-R196-01.** Preserve exact approved role crates/samueldb-stream/src/restart_resume.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-032433858AE35E8AB2DE-R196-01 (NotRun; verifies REQ-032433858AE35E8AB2DE-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-stream/src/restart_resume.contract.md membership and scope STREAM1-STEP0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. stream1-step0-reference -> tests/integration/subscription_restart.rs (relative ../../../tests/integration/subscription_restart.rs).

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [subscription_restart.contract.md](../../../tests/integration/subscription_restart.contract.md).

**REQ-032433858AE35E8AB2DE-R196-02.** crates/samueldb-stream/src/restart_resume.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-032433858AE35E8AB2DE-R196-02 (NotRun; verifies REQ-032433858AE35E8AB2DE-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/subscription_restart.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-032433858AE35E8AB2DE-R235-01.** Explicit fresh strictly newer same-process lease only after prior terminal and retained exact coverage/known history; reset credits/outstanding/last ACK; preserve frontier, never changed incarnation fallback. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-032433858AE35E8AB2DE-R235-01 (NotRun in design; verifies REQ-032433858AE35E8AB2DE-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
