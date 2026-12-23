---
document_id: "SDB-DOC-C86358FA2E863C2D6078"
title: "Rust contract: crates/samueldb-server/src/connection.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/connection.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/connection.contract.md"
implementation_path: "crates/samueldb-server/src/connection.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C86358FA2E863C2D6078-813FFB0E44","REQ-C86358FA2E863C2D6078-6D2BA34116","REQ-C86358FA2E863C2D6078-R154-01","REQ-C86358FA2E863C2D6078-R154-02","REQ-C86358FA2E863C2D6078-R193-01","REQ-C86358FA2E863C2D6078-R195-01","REQ-C86358FA2E863C2D6078-R196-01","REQ-C86358FA2E863C2D6078-R235-01"]
test_ids: ["TEST-C86358FA2E863C2D6078-A2E94225D0","TEST-C86358FA2E863C2D6078-55116AEEF9","TEST-C86358FA2E863C2D6078-83E15902D6","TEST-C86358FA2E863C2D6078-R154-01","TEST-C86358FA2E863C2D6078-R154-02","TEST-C86358FA2E863C2D6078-R193-01","TEST-C86358FA2E863C2D6078-R195-01","TEST-C86358FA2E863C2D6078-R196-01","TEST-C86358FA2E863C2D6078-R235-01"]
referenced_requirement_ids: ["F21","F24","F25","F26"]
prior_document_sha256: "dd2cd4e7f8fa6f495dd2fb5ff98f2d1bdc5c6f3dee8c15c4f66b7abdd659893c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a447cf10c74684e7063fe66d98d99ea9c48f911f9ee99ee48eaa163aa60b516c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C86358FA2E863C2D6078-813FFB0E44","REQ-C86358FA2E863C2D6078-6D2BA34116"],"dependency":["TEST-C86358FA2E863C2D6078-83E15902D6"],"verification":["TEST-C86358FA2E863C2D6078-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-C86358FA2E863C2D6078-R154-01","test":"TEST-C86358FA2E863C2D6078-R154-01","status":"NotRun"},{"requirement":"REQ-C86358FA2E863C2D6078-R154-02","test":"TEST-C86358FA2E863C2D6078-R154-02","status":"NotRun"},{"requirement":"REQ-C86358FA2E863C2D6078-R193-01","test":"TEST-C86358FA2E863C2D6078-R193-01","status":"NotRun"},{"requirement":"REQ-C86358FA2E863C2D6078-R195-01","test":"TEST-C86358FA2E863C2D6078-R195-01","status":"NotRun"},{"requirement":"REQ-C86358FA2E863C2D6078-R196-01","test":"TEST-C86358FA2E863C2D6078-R196-01","status":"NotRun"},{"requirement":"REQ-C86358FA2E863C2D6078-R235-01","test":"TEST-C86358FA2E863C2D6078-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact transport-generation lifetime, dispatch handoff and receipt-resolution interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["SERVER-LIFE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-server/src/connection.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/connection.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F26](../../../docs/implementation/features/F26.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Untrusted typed wire frame/session request → scoped exchange, route or response

This file operates inside the server boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check lengths/versions then authenticate/bind, consume credits, close lifecycle and preserve retry semantics

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput/Denied/Unsupported/UnknownOutcome according to phase

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lost connection after durable commit resolves original key without retry under new ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Service drain and separate restart readiness (R078)

Optional lifecycle hint is negotiated and carries no retry or replay right. Partial terminal frame on final close leaves original outcome unresolved. No reconnect to draining server generation converts uncertain submission to local refusal.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**BindExchange(connection generation, admitted frame, current session context, quota) → registered exchange or refusal.** Confirm framing and scoped state before registering live correlation; release reservations on end or disconnect. Same correlation on a different connection cannot cancel old work. A valid exchange closes its transport slot once without claiming cancellation of an owner-decided operation.

## Paired interface R089 · O01

[Integration rule O01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o01) · [Counterpart](../../../crates/samueldb-protocol/src/framing.contract.md).

**O01 consumer ← protocol Framing (crates/samueldb-protocol/src/framing.rs).** Accept inert complete frame plus current scoped session; check route, correlation and connection generation before creating exchange ownership. A previously complete frame on an unauthenticated or superseded connection yields no exchange and releases input reservation. Fixture: legal split frame enters only under current negotiated session and exactly once.

## Implementation acceptance R097-OPS-32

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D32.** Queued frame completes on connection generation G once; retire G and create a new socket reusing same correlation. Old frame cannot register on successor and must free staging. Count one exchange for valid G and zero for stale delivery; socket lifecycle events alone never decide the owner outcome.

## End-to-end schedule R101-O07-2

[Implementation schedule O07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o07) · [Step 1](../../../crates/samueldb-protocol/src/lib.contract.md#end-to-end-schedule-r101-o07-1) · [Step 3](../../../crates/samueldb-server/src/shutdown.contract.md#end-to-end-schedule-r101-o07-3). Documentary acceptance only; not executed.

**O07 · Acquire one exchange.** Compare actual session scope and transport generation before correlation registration. One matching exchange may hand off under quota; stale-generation message with reused correlation cannot reach new owner. After dispatch delivery loss, release transport slot without signing a terminal outcome.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Connection generation sign-off.** Inspect real correlation registry and owner dispatch counters separately. Deliver test response for closed generation G after current socket reuses display correlation; zero updates to successor exchange, no leak of previous-session data. Matching live frame resolves once and cleanup returns only its transport resources, not owner state.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Receive only complete inert protocol data plus independently current verified Session scope; compare connection generation, correlation and resource budget before constructing RequestRouter exchange. Owner decision arrives separately for protocol projection, and closing transport only retires its grants. Wrong generation or unnegotiated semantics refuses before dispatch without borrowing another session or changing unresolved owner state.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Frame with expired scope or stale correlation/generation refuses before exchange or owner dispatch, releasing frame/credit staging. If transport closes after accepted work, close exchange and its grants but retain separately knowable owner disposition; uncertainty is not abort. Fresh authorized route resolves original operation rather than reviving old correlation or retrying blindly.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/185-w1-authenticated-session-binding.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind live correlation and frame reservations to one exact negotiated session/connection generation before routing, never correlate checked owner results solely by visible request label. When exchange transport closes, retire its byte/credit state without changing accepted owner work. Replacement connection establishes independently qualified scopes and cannot consume another generation's queued result.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Hosted connection boundaries require optional W1 binding and qualified transport, not G1-V direct. Need real same-generation correlation, buffering cleanup and wrong-session control. If missing keep remote exchanges unavailable, no transport downgrade or client-socket cancellation implying owner abort. Requalify exact endpoint/session profile.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Server consumes declared protocol framing/session projection and security evidence through allowed scopes; client or registry cannot be imported to construct counterpart session or issue readiness. Transport retire operations affect connection accounting, not terminal effect. Stale generation or unknown current scope refuses without borrowing a replacement binding.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Remote exchange worksheet.** In separately qualified W1 fixture choose two sockets reusing visible request correlation but with distinct generations and sessions. Correct owner reply resolves only its original exchange; old generation reply presented to the second yields no update or app dispatch. Capture generation/correlation evidence, independent owner disposition and closure accounting; no assumption socket retire aborts active work.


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
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C86358FA2E863C2D6078-813FFB0E44 | 12 | requirement_group |
| REQ-C86358FA2E863C2D6078-6D2BA34116 | 17 | requirement_group |
| TEST-C86358FA2E863C2D6078-A2E94225D0 | 22 | evidence_group |
| TEST-C86358FA2E863C2D6078-55116AEEF9 | 55 | evidence_group |
| TEST-C86358FA2E863C2D6078-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: **BindExchange(connection generation, admitted frame, current session context, quota) → registered exchange or refusal.** Confirm framing and scoped state before registering live correlation; release reservations on end or disconnect. Same correlation on a different connection cannot cancel old work. A valid exchange closes its transport slot once without claiming cancellation of an owner-decided operation. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check lengths/versions then authenticate/bind, consume credits, close lifecycle and preserve retry semantics; existing IDs REQ-C86358FA2E863C2D6078-813FFB0E44, REQ-C86358FA2E863C2D6078-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: **Dependency/authority guard:** Server consumes declared protocol framing/session projection and security evidence through allowed scopes; client or registry cannot be imported to construct counterpart session or issue readiness. Transport retire operations affect connection accounting, not terminal effect. Stale generation or unknown current scope refuses without borrowing a replacement binding.; existing IDs TEST-C86358FA2E863C2D6078-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: **Failure decisions:** Frame with expired scope or stale correlation/generation refuses before exchange or owner dispatch, releasing frame/credit staging. If transport closes after accepted work, close exchange and its grants but retain separately knowable owner disposition; uncertainty is not abort. Fresh authorized route resolves original operation rather than reviving old correlation or retrying blindly. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: **Remote exchange worksheet.** In separately qualified W1 fixture choose two sockets reusing visible request correlation but with distinct generations and sessions. Correct owner reply resolves only its original exchange; old generation reply presented to the second yields no update or app dispatch. Capture generation/correlation evidence, independent owner disposition and closure accounting; no assumption socket retire aborts active work.; existing IDs TEST-C86358FA2E863C2D6078-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C86358FA2E863C2D6078-813FFB0E44, REQ-C86358FA2E863C2D6078-6D2BA34116 and existing verification identifiers TEST-C86358FA2E863C2D6078-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bound server connection transport lifecycle and typed messages with scoped ownership.

Controlling and related design paths: [server.md](../../../docs/implementation/crates/server.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-C86358FA2E863C2D6078-R154-01.** MUST validate lengths and selected version before expensive work and require authenticated scope before forwarding operation requests

**TEST-C86358FA2E863C2D6078-R154-01 (NotRun; verifies REQ-C86358FA2E863C2D6078-R154-01).** NotRun: deliver oversized frame and then unauthorized request through same test connection; assert no owner request accepted

**REQ-C86358FA2E863C2D6078-R154-02.** MUST release connection-owned stream resources on transport loss while retaining durable/uncertain owner state outside connection

**TEST-C86358FA2E863C2D6078-R154-02 (NotRun; verifies REQ-C86358FA2E863C2D6078-R154-02).** NotRun: interrupt connection with one read and one submitted write; assert read reservations released and operation resolution still uses original identity

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Connection state owns transport-generation correlation, not transaction terminal. Before forwarding request register unique live correlation; late callbacks after generation close cannot mutate next connection. On close release transport-only reservations; retain possible owner-dispatched work in authorized resolution context.

Readiness: targeted design refinement only. Exact transport-generation lifetime, dispatch handoff and receipt-resolution interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-C86358FA2E863C2D6078-R193-01.** Connection closure MUST not turn unresolved dispatch into abort or reuse its pending correlation.

**TEST-C86358FA2E863C2D6078-R193-01 (NotRun; verifies REQ-C86358FA2E863C2D6078-R193-01).** Generation 1 sends operation K on ID 3 then disconnects; generation 2 receives reused wire ID 3 while old callback arrives. Old callback ignored for new exchange; K remains separate unresolved.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact transport-generation lifetime, dispatch handoff and receipt-resolution interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Bind synthetic c-token to current startup and connection generation; stale accept/response cannot affect replacement. Disconnect classification depends handoff state.

Scoped only to SERVER-LIFE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [363-r054-connection-lifecycle-contract.md](../../../docs/implementation/363-r054-connection-lifecycle-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

**REQ-C86358FA2E863C2D6078-R195-01.** Connection reference MUST preserve generation fence and independent owner unknown.

**TEST-C86358FA2E863C2D6078-R195-01 (NotRun; verifies REQ-C86358FA2E863C2D6078-R195-01).** SL0-02 c4 callbacks ignored after c5, no old operation reassigned.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-server/src/connection.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SERVER-LIFE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C86358FA2E863C2D6078-R196-01.** Preserve exact approved role crates/samueldb-server/src/connection.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C86358FA2E863C2D6078-R196-01 (NotRun; verifies REQ-C86358FA2E863C2D6078-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-server/src/connection.contract.md membership and scope SERVER-LIFE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-C86358FA2E863C2D6078-R235-01: Exact startup/connection generation and opaque identity; disconnect immediately fences further candidate admission while uncertain exchange retained.

TEST-C86358FA2E863C2D6078-R235-01: SL0-02/04 replacement c5 and stale callback refusal. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
