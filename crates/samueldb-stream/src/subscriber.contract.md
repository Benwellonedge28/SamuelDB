---
document_id: "SDB-DOC-FB3CA94F0F8C84A08503"
title: "Rust contract: crates/samueldb-stream/src/subscriber.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-stream/src/subscriber.rs"
contract_level: 4
design_path: "crates/samueldb-stream/src/subscriber.contract.md"
implementation_path: "crates/samueldb-stream/src/subscriber.rs"
parent_contract: "docs/implementation/crates/stream.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FB3CA94F0F8C84A08503-813FFB0E44","REQ-FB3CA94F0F8C84A08503-6D2BA34116","REQ-FB3CA94F0F8C84A08503-R154-01","REQ-FB3CA94F0F8C84A08503-R154-02","REQ-FB3CA94F0F8C84A08503-R193-01","REQ-FB3CA94F0F8C84A08503-R195-01","REQ-FB3CA94F0F8C84A08503-R196-01"]
test_ids: ["TEST-FB3CA94F0F8C84A08503-A2E94225D0","TEST-FB3CA94F0F8C84A08503-FEAEA5B23F","TEST-FB3CA94F0F8C84A08503-8FD252933C","TEST-FB3CA94F0F8C84A08503-R154-01","TEST-FB3CA94F0F8C84A08503-R154-02","TEST-FB3CA94F0F8C84A08503-R193-01","TEST-FB3CA94F0F8C84A08503-R195-01","TEST-FB3CA94F0F8C84A08503-R196-01"]
referenced_requirement_ids: ["F24","F34","F40"]
prior_document_sha256: "621e9226dd4e8a9c325bf3c6db76da2cfbb1098a54d13c2cd40b4e4bd7dca425"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "379c0e21639e26fa5707b72b1ba11979dbdfca890053c365915251e8e543673a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-FB3CA94F0F8C84A08503-813FFB0E44","REQ-FB3CA94F0F8C84A08503-6D2BA34116"],"dependency":["TEST-FB3CA94F0F8C84A08503-8FD252933C"],"verification":["TEST-FB3CA94F0F8C84A08503-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-FB3CA94F0F8C84A08503-R154-01","test":"TEST-FB3CA94F0F8C84A08503-R154-01","status":"NotRun"},{"requirement":"REQ-FB3CA94F0F8C84A08503-R154-02","test":"TEST-FB3CA94F0F8C84A08503-R154-02","status":"NotRun"},{"requirement":"REQ-FB3CA94F0F8C84A08503-R193-01","test":"TEST-FB3CA94F0F8C84A08503-R193-01","status":"NotRun"},{"requirement":"REQ-FB3CA94F0F8C84A08503-R195-01","test":"TEST-FB3CA94F0F8C84A08503-R195-01","status":"NotRun"},{"requirement":"REQ-FB3CA94F0F8C84A08503-R196-01","test":"TEST-FB3CA94F0F8C84A08503-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact credit event identity/validation, subscriber session and cancellation interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["STREAM1-STEP0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-stream/src/subscriber.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-stream/src/subscriber.rs` · **Owner:** [stream authority](../../../docs/implementation/crates/stream.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F34](../../../docs/implementation/features/F34.md), [F40](../../../docs/implementation/features/F40.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated subscription request and bounded credits → live scoped session with cancellation disposition.

This file operates inside the stream boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind session scope and projection before allowing credit, propagate cancellation and close all owned reservations once terminal state is reached.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidCredit or ScopeDenied opens no readable session and exposes no projected source details.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Cancel live subscription during delivery and verify one terminal disposition and complete release of transport reservations.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped offline and CDC continuity (R079)

Bound delivered-but-unacknowledged data independently of wire credit. Grant sequence is scoped to authenticated generation; exact replay no-op, divergent replay fails. Callback consumption does not certify durable apply.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AttachSubscriber takes verified current profile, immutable source/projection definition, allowed credit and exact resume basis. Authorize use before reserving credit, then pin scope and required extent; on failed attach unwind both without requesting hidden source facts. Two subscribers on same source with different projection version cannot interchange ACK identities. On lease replacement old ACK is refused even when logical delivery batch identifier is stable.

## Paired interface R091 · M10

[Integration rule M10](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m10) · [Counterpart](../../../crates/samueldb-cdc/src/retention.contract.md).

M10 producer for cdc/src/retention: request exact current subscription definition, profile/resume kind, current policy/lease and required retained extent before exposing readable stream. Missing extent or unauthorized projection leaves no active lease, and retaining an existing stream does not grant currently revoked emission. Never convert STREAM1 acknowledgment into durable STREAM2 recovery evidence.

## Implementation acceptance R095-ROOT-22

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-22. Bind two eligible subscriptions to same scope and snapshot with different selected projection digests, then try to acknowledge B using A's delivered correlation. Refuse before checkpoint advance and release only resources of attempted ACK, not the already-admitted subscriber. Under exact same-stream/lease and authorized proof, eligible ACK advances no more than the accepted whole batch.

## End-to-end schedule R101-T02-1

[Implementation schedule T02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t02) · [Step 2](../../../crates/samueldb-stream/src/delivery.contract.md#end-to-end-schedule-r101-t02-2) · [Step 3](../../../crates/samueldb-stream/src/checkpoint.contract.md#end-to-end-schedule-r101-t02-3). Documentary acceptance only; not executed.

T02 · Step 1 of 3. Under a separately qualified STREAM2 profile, open one authenticated subscription for tenant A and projection P with one negotiated credit. A different projection's credit is rejected before transport admission. Capture the original session/generation and whether its sole item was offered.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Replay R101-T02 with one scoped credit and a same-tenant different-projection credit. Observe underlying queue occupancy before any write, and check entitlement through actual session creation rather than response shape. Different-projection credit cannot reserve one item; denial must release only its own temporary allocation and not consume the valid session's grant.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require currently authenticated principal, exact stream projection and independently accepted bounded credit before creating scoped session state. Link cancel/expiry ownership first, then return session and credit only to the exact public stream consumer. Foreign projection credit, mismatched session or unavailable bound must not start a producer or disclose private projection metadata.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A current exact stream definition and lawful credit can open its own bounded subscription. Invalid credit, stale authorization or another projection's scope refuses without exposing source details or spending the good session's reservation. A replacement subscription needs current credentials and granted demand; an old callback or cursor is not construction authority.

## Master clause reconciliation R118 M14-052

[Pinned master clause M14-052](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L764-L764) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-052). Reviewed-partial; design only, runtime NotRun.

Only the separately qualified and explicitly chosen projection can use its declared delivery consistency. Bind projection, session and current policy before offering any bounded credit. A late projection or differently scoped token cannot silently degrade storage or transaction isolation, and an eventually observed feed never certifies the authoritative store's latest decision.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

A later scoped subscription requires current authorized definition, independent bounded credit and control where foreign projection cannot schedule work. If stale authority can create session grants or reveal data scope, leave this capability closed. Even a correct token parser or generic G1-V read proof is not stream admission evidence.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use the permitted core/protocol identity and request shape, and resource/security owners' current credit and scoped admission, before constructing subscription state. Do not import a query provider or storage/CDC implementation to widen projections or open an independent read view. A foreign projection, stale grant or missing definition refuses without a session or disclosed source facts.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-SUBF06: In an admitted whole-batch credit session, grant a budget just below one authorized batch charge, then exactly its required charge. The independent batch size ledger predicts no partial advance and then one eligible transfer. Cancel while the outstanding batch remains unacknowledged; retain session permit deltas, cancel ordering and unchanged acknowledged cursor.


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
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L95: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FB3CA94F0F8C84A08503-813FFB0E44 | 12 | requirement_group |
| REQ-FB3CA94F0F8C84A08503-6D2BA34116 | 17 | requirement_group |
| TEST-FB3CA94F0F8C84A08503-A2E94225D0 | 22 | evidence_group |
| TEST-FB3CA94F0F8C84A08503-FEAEA5B23F | 55 | evidence_group |
| TEST-FB3CA94F0F8C84A08503-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/stream.md](../../../docs/implementation/crates/stream.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: AttachSubscriber takes verified current profile, immutable source/projection definition, allowed credit and exact resume basis. Authorize use before reserving credit, then pin scope and required extent; on failed attach unwind both without requesting hidden source facts. Two subscribers on same source with different projection version cannot interchange ACK identities. On lease replacement old ACK is refused even when logical delivery batch identifier is stable. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bind session scope and projection before allowing credit, propagate cancellation and close all owned reservations once terminal state is reached.; existing IDs REQ-FB3CA94F0F8C84A08503-813FFB0E44, REQ-FB3CA94F0F8C84A08503-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Use the permitted core/protocol identity and request shape, and resource/security owners' current credit and scoped admission, before constructing subscription state. Do not import a query provider or storage/CDC implementation to widen projections or open an independent read view. A foreign projection, stale grant or missing definition refuses without a session or disclosed source facts.; existing IDs TEST-FB3CA94F0F8C84A08503-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A current exact stream definition and lawful credit can open its own bounded subscription. Invalid credit, stale authorization or another projection's scope refuses without exposing source details or spending the good session's reservation. A replacement subscription needs current credentials and granted demand; an old callback or cursor is not construction authority. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: R132-SUBF06: In an admitted whole-batch credit session, grant a budget just below one authorized batch charge, then exactly its required charge. The independent batch size ledger predicts no partial advance and then one eligible transfer. Cancel while the outstanding batch remains unacknowledged; retain session permit deltas, cancel ordering and unchanged acknowledged cursor.; existing IDs TEST-FB3CA94F0F8C84A08503-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-FB3CA94F0F8C84A08503-813FFB0E44, REQ-FB3CA94F0F8C84A08503-6D2BA34116 and existing verification identifiers TEST-FB3CA94F0F8C84A08503-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authenticated scoped projection subscription and bounded credit grant -> session with terminal/cancel disposition.

Controlling and related design paths: [stream.md](../../../docs/implementation/crates/stream.md) · [stream.contract.md](stream.contract.md) · [publisher.contract.md](publisher.contract.md).

### Normative behaviour and paired acceptance

**REQ-FB3CA94F0F8C84A08503-R154-01.** Subscriber MUST validate scope/projection and credit before opening readable session.

**TEST-FB3CA94F0F8C84A08503-R154-01 (NotRun; verifies REQ-FB3CA94F0F8C84A08503-R154-01).** NotRun: Provide valid authentication for scope A and projection for B; no session or projected source details returned.

**REQ-FB3CA94F0F8C84A08503-R154-02.** Subscriber MUST cancel and release only its reservations exactly once even if delivery callback arrives concurrently.

**TEST-FB3CA94F0F8C84A08503-R154-02 (NotRun; verifies REQ-FB3CA94F0F8C84A08503-R154-02).** NotRun: Cancel while second frame in flight, race terminal callback; one terminal/resource settlement and no unrelated session refund.

### Applicability and remaining decisions

Subscriber owns admission/session transport, not CDC cursor, writer or historical completeness.

**Open before D4:** Credit accounting and cancel races remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Admission binds requested filter/projection and scope, session generation, bounded control and data credit. A duplicate credit event cannot mint additional budget without valid current sequence/identity; ending session retires only its owned reservation, not CDC pin or other subscriber's allowance.

Readiness: targeted design refinement only. Exact credit event identity/validation, subscriber session and cancellation interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md).

**REQ-FB3CA94F0F8C84A08503-R193-01.** Subscriber MUST distinguish own control/credit lifecycle from source-progress disposition and reject cross-session reuse.

**TEST-FB3CA94F0F8C84A08503-R193-01 (NotRun; verifies REQ-FB3CA94F0F8C84A08503-R193-01).** Subscriber A ends, delayed credit for A arrives under B on same source. B credit unchanged and A cleanup not repeated; source progress independently unchanged.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact credit event identity/validation, subscriber session and cancellation interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Own fixture credit grant/ACK admission bound to exact current lease and caps; credits never replenish by ACK. Repeat exact last accepted ack unchanged.

Scoped only to STREAM1-STEP0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [124-sdl-stream1-profile.md](../../../docs/implementation/124-sdl-stream1-profile.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-FB3CA94F0F8C84A08503-R195-01.** Subscriber transition MUST reject cap overflow and foreign/stale receipt atomically.

**TEST-FB3CA94F0F8C84A08503-R195-01 (NotRun; verifies REQ-FB3CA94F0F8C84A08503-R195-01).** ST0-02 overflow unchanged; ST0-01 ACK leaves credit10/0, duplicate Existing.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-stream/src/subscriber.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): STREAM1-STEP0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [stream.md](../../../docs/implementation/crates/stream.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-FB3CA94F0F8C84A08503-R196-01.** Preserve exact approved role crates/samueldb-stream/src/subscriber.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-FB3CA94F0F8C84A08503-R196-01 (NotRun; verifies REQ-FB3CA94F0F8C84A08503-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-stream/src/subscriber.contract.md membership and scope STREAM1-STEP0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-FB3CA94F0F8C84A08503-R235-01.** Exact current lease credit caps and checked atomic increment; current outstanding ACK only, exact last duplicate Existing, no replenishment. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-FB3CA94F0F8C84A08503-R235-01 (NotRun in design; verifies REQ-FB3CA94F0F8C84A08503-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
