---
document_id: "SDB-DOC-AE3975A5BA046C9A50F1"
title: "Rust contract: crates/samueldb-server/src/session_manager.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/session_manager.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/session_manager.contract.md"
implementation_path: "crates/samueldb-server/src/session_manager.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AE3975A5BA046C9A50F1-813FFB0E44","REQ-AE3975A5BA046C9A50F1-6D2BA34116","REQ-AE3975A5BA046C9A50F1-R152-01","REQ-AE3975A5BA046C9A50F1-R152-02","REQ-AE3975A5BA046C9A50F1-R193-01","REQ-AE3975A5BA046C9A50F1-R195-01","REQ-AE3975A5BA046C9A50F1-R196-01","REQ-AE3975A5BA046C9A50F1-R235-01"]
test_ids: ["TEST-AE3975A5BA046C9A50F1-A2E94225D0","TEST-AE3975A5BA046C9A50F1-BD8C88C062","TEST-AE3975A5BA046C9A50F1-8FD252933C","TEST-AE3975A5BA046C9A50F1-R152-01","TEST-AE3975A5BA046C9A50F1-R152-02","TEST-AE3975A5BA046C9A50F1-R193-01","TEST-AE3975A5BA046C9A50F1-R195-01","TEST-AE3975A5BA046C9A50F1-R196-01","TEST-AE3975A5BA046C9A50F1-R235-01"]
referenced_requirement_ids: ["F21","F24","F25","F26"]
prior_document_sha256: "5416eb31f21cfe61881d315f9c5c222f0abcd64019a16306f93efa69eee8b4bc"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a21af12841b4fe7e6029f1851663b7337ea483e2a3e7b2af667995374478f3c3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-AE3975A5BA046C9A50F1-813FFB0E44","REQ-AE3975A5BA046C9A50F1-6D2BA34116"],"dependency":["TEST-AE3975A5BA046C9A50F1-8FD252933C"],"verification":["TEST-AE3975A5BA046C9A50F1-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-AE3975A5BA046C9A50F1-R152-01","test":"TEST-AE3975A5BA046C9A50F1-R152-01","status":"NotRun"},{"requirement":"REQ-AE3975A5BA046C9A50F1-R152-02","test":"TEST-AE3975A5BA046C9A50F1-R152-02","status":"NotRun"},{"requirement":"REQ-AE3975A5BA046C9A50F1-R193-01","test":"TEST-AE3975A5BA046C9A50F1-R193-01","status":"NotRun"},{"requirement":"REQ-AE3975A5BA046C9A50F1-R195-01","test":"TEST-AE3975A5BA046C9A50F1-R195-01","status":"NotRun"},{"requirement":"REQ-AE3975A5BA046C9A50F1-R196-01","test":"TEST-AE3975A5BA046C9A50F1-R196-01","status":"NotRun"},{"requirement":"REQ-AE3975A5BA046C9A50F1-R235-01","test":"TEST-AE3975A5BA046C9A50F1-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact session-ID nonreuse/lifetime and concurrent retirement scheme remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["SERVER-LIFE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-server/src/session_manager.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/session_manager.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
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

Unlist draining generation for new use while retaining accounting and late completion routes for old owners until quiescent. Reused transport IDs or live name aliases cannot map an old terminal callback into a new session.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ResolveSession(connection generation, correlation, current epoch) → active scoped session view or nondisclosing refusal.** Match manager lease and generation before extracting context. Deleting then recreating the same transport-visible key does not let queued old-generation work enter the new session. A live matching generation can route one request; revoked entry supplies no partial context.

## Paired interface R092 · U05

[Integration rule U05](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u05) · [Counterpart](../../../crates/samueldb-protocol/src/lib.contract.md).

**U05 consumer ← Protocol Library (crates/samueldb-protocol/src/lib.rs).** Match inert negotiated-shape evidence against current authenticated session and connection generation before producing scoped lookup. Recycled displayed session ID under generation B cannot authorize a queued generation-A frame. Drop bounded lookup references on mismatch and expose no current session metadata.

## Implementation acceptance R094-OPS-11

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**SERVER-A02.** Retire session key S bound to transport generation 3, create a new transport generation 4 carrying the same display key, then send the old queued exchange. Dispatch count for old item remains 0 and no metadata about new session is disclosed. A new correctly scoped generation-4 request can route once. Dispose lookup references on both paths.

## End-to-end schedule R099-O02-3

[Implementation schedule O02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o02) · [Step 1](../../../crates/samueldb-security/src/principal.contract.md#end-to-end-schedule-r099-o02-1) · [Step 2](../../../crates/samueldb-server/src/session.contract.md#end-to-end-schedule-r099-o02-2). Documentary acceptance only; not executed.

**O02 · Resolve live context.** Register only the approved narrowed binding for G; retire G and reuse displayed key under G+1 in negative fixture. Old queued exchange fails generation match before reaching owner; new matching read exchange may route once. Do not leak new session details or preserve stale refs.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Session replacement sign-off.** Observe owning session registry generation and connection/owner dispatch counters independently. Replace current key S carrying same external label under new generation, then deliver old queued exchange only within test fixture. Old dispatch count remains zero and no new session data disclosed; current authorized generation routes once, with stale references retired.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Receive independently scoped ready Session binding established after protocol negotiation and security authorization; register only exact connection generation, policy scope and lifetime. Return current bounded view to server admission, not transferable credentials. Retired generation or stale scope refuses even when display correlation matches; close leases without relocating requests to replacement sessions.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Stale transport generation or unknown scoped lookup returns nondisclosing refusal and no application handoff; release lookup state. Retiring a previously active session may close transport and reject new routes without deciding accepted earlier work. Replacement session must reauthenticate and resolve older authorized operation separately, not inherit grant or cursor from reused display key.

## Master clause reconciliation R120 M53-015

[Pinned master clause M53-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3053-L3053) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m53-015). Reviewed-partial; design only, runtime NotRun.

Database scope and session disposition expose neutral storage/transaction authority regardless of consumer brand. A Vimbai-originated client and unrelated consumer use the same effective profile reauthorization and identity binding; brand or configured application name is not a privilege. Session reuse must not convert a prior consumer's business identity into engine-level claims.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Hosted session management qualifies with optional W1 owner/scope, not G1-V local handles. Test retired generation and old exchange refusal, no leak after same display key reused and lease ownership at live route. Keep session routes disabled when evidence absent, independently requalify on epoch model/transport replacement, with no inherited grants by correlation ID.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Server may depend on protocol/security/core for same-generation request admission, not client, CLI or SDK to reconstruct remote scope or discover identity. Registry/display correlation is not authorization or terminal state. Stale/unsupported binding refuses before owner handoff and does not recover through forging a client-side context.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**W1 binding worksheet.** Owner session view admits current synthetic generation G under qualified context; replace with G+1 carrying same visible correlation and attempt stale queued item in isolated control. Check no dispatch/update or cross-scope details on stale item and independent cleanup counts. Observe one correctly authorized new generation request; no leap from parsed frame to active Session.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AE3975A5BA046C9A50F1-813FFB0E44 | 12 | requirement_group |
| REQ-AE3975A5BA046C9A50F1-6D2BA34116 | 17 | requirement_group |
| TEST-AE3975A5BA046C9A50F1-A2E94225D0 | 22 | evidence_group |
| TEST-AE3975A5BA046C9A50F1-BD8C88C062 | 55 | evidence_group |
| TEST-AE3975A5BA046C9A50F1-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: **ResolveSession(connection generation, correlation, current epoch) → active scoped session view or nondisclosing refusal.** Match manager lease and generation before extracting context. Deleting then recreating the same transport-visible key does not let queued old-generation work enter the new session. A live matching generation can route one request; revoked entry supplies no partial context. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check lengths/versions then authenticate/bind, consume credits, close lifecycle and preserve retry semantics; existing IDs REQ-AE3975A5BA046C9A50F1-813FFB0E44, REQ-AE3975A5BA046C9A50F1-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: **Dependency guard:** Server may depend on protocol/security/core for same-generation request admission, not client, CLI or SDK to reconstruct remote scope or discover identity. Registry/display correlation is not authorization or terminal state. Stale/unsupported binding refuses before owner handoff and does not recover through forging a client-side context.; existing IDs TEST-AE3975A5BA046C9A50F1-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: **Failure decisions:** Stale transport generation or unknown scoped lookup returns nondisclosing refusal and no application handoff; release lookup state. Retiring a previously active session may close transport and reject new routes without deciding accepted earlier work. Replacement session must reauthenticate and resolve older authorized operation separately, not inherit grant or cursor from reused display key. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: **W1 binding worksheet.** Owner session view admits current synthetic generation G under qualified context; replace with G+1 carrying same visible correlation and attempt stale queued item in isolated control. Check no dispatch/update or cross-scope details on stale item and independent cleanup counts. Observe one correctly authorized new generation request; no leap from parsed frame to active Session.; existing IDs TEST-AE3975A5BA046C9A50F1-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AE3975A5BA046C9A50F1-813FFB0E44, REQ-AE3975A5BA046C9A50F1-6D2BA34116 and existing verification identifiers TEST-AE3975A5BA046C9A50F1-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

An untrusted transport request is admitted only after bounded framing and current authenticated session binding. The session manager owns lifecycle and routing; transaction disposition remains the authoritative transaction owner’s outcome.

Related controlling paths: [server.md](../../../docs/implementation/crates/server.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).


**REQ-AE3975A5BA046C9A50F1-R152-01.** MUST refuse reuse of a session-local correlation identifier across different authenticated sessions as authority to access an earlier request or its response.

**TEST-AE3975A5BA046C9A50F1-R152-01 (NotRun; verifies REQ-AE3975A5BA046C9A50F1-R152-01).** NotRun: issue equal request identifiers on two authenticated sessions with distinct tenants and deliver an A response while B waits; verify B receives no inherited result.

**REQ-AE3975A5BA046C9A50F1-R152-02.** MUST close or cancel session resources without converting an independently established durable receipt into an abort; resolution requires the original scoped operation identity.

**TEST-AE3975A5BA046C9A50F1-R152-02 (NotRun; verifies REQ-AE3975A5BA046C9A50F1-R152-02).** NotRun: interrupt the server connection after durable commit and teardown session resources, then resolve under a compatible reconnect; assert preserved outcome and zero duplicated effects.

**Applicability:** Qualified server session and typed protocol profiles only; authentication enforcement is a consumed security boundary.

**Open before D4:** Concrete session state implementation, credit enforcement and transaction-resolution integration require conformance evidence; no new frame or transaction protocol is proposed.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Index live session by scope-qualified transport generation and opaque identity; replace/retire disproves prior handle, release manager entry only when its tracked descendants settle or retain explicit custody. Lookup returns no partial unauthorized context on stale/reused ID.

Readiness: targeted design refinement only. Exact session-ID nonreuse/lifetime and concurrent retirement scheme remain open. No activation or implementation conformance is claimed.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-AE3975A5BA046C9A50F1-R193-01.** Manager MUST not bind an old descendant or callback to replacement session sharing visible key.

**TEST-AE3975A5BA046C9A50F1-R193-01 (NotRun; verifies REQ-AE3975A5BA046C9A50F1-R193-01).** Retire S/gen1 with outstanding read, create S/gen2, then submit old gen1 cancellation/lookup. New session remains unaffected and old work tracked for cleanup.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact session-ID nonreuse/lifetime and concurrent retirement scheme remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Retire one current session once, replacement uses checked fresh generation; late old token cannot mutate new entry.

Scoped only to SERVER-LIFE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [363-r054-connection-lifecycle-contract.md](../../../docs/implementation/363-r054-connection-lifecycle-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

**REQ-AE3975A5BA046C9A50F1-R195-01.** Manager transition MUST reject retired-session callback without affecting replacement.

**TEST-AE3975A5BA046C9A50F1-R195-01 (NotRun; verifies REQ-AE3975A5BA046C9A50F1-R195-01).** SL0-02 stale S/c4 callback leaves S2/c5 unchanged.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-server/src/session_manager.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SERVER-LIFE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-AE3975A5BA046C9A50F1-R196-01.** Preserve exact approved role crates/samueldb-server/src/session_manager.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-AE3975A5BA046C9A50F1-R196-01 (NotRun; verifies REQ-AE3975A5BA046C9A50F1-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-server/src/session_manager.contract.md membership and scope SERVER-LIFE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-AE3975A5BA046C9A50F1-R235-01: Single parent-bound session with checked generation, one retire, no stale callback or escalation.

TEST-AE3975A5BA046C9A50F1-R235-01: SL0-02 retired c4 then c5 replacement. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
