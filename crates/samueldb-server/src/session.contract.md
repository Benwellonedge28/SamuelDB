---
document_id: "SDB-DOC-D8BB895817AD7F4AF1D1"
title: "Rust contract: crates/samueldb-server/src/session.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/session.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/session.contract.md"
implementation_path: "crates/samueldb-server/src/session.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D8BB895817AD7F4AF1D1-9E73E878F3","REQ-D8BB895817AD7F4AF1D1-53D0C7ED15","REQ-D8BB895817AD7F4AF1D1-R154-01","REQ-D8BB895817AD7F4AF1D1-R154-02","REQ-D8BB895817AD7F4AF1D1-R193-01","REQ-D8BB895817AD7F4AF1D1-R195-01","REQ-D8BB895817AD7F4AF1D1-R196-01","REQ-D8BB895817AD7F4AF1D1-R235-01"]
test_ids: ["TEST-D8BB895817AD7F4AF1D1-2B1D6194EB","TEST-D8BB895817AD7F4AF1D1-AACBDF48C5","TEST-D8BB895817AD7F4AF1D1-B42D054B72","TEST-D8BB895817AD7F4AF1D1-R154-01","TEST-D8BB895817AD7F4AF1D1-R154-02","TEST-D8BB895817AD7F4AF1D1-R193-01","TEST-D8BB895817AD7F4AF1D1-R195-01","TEST-D8BB895817AD7F4AF1D1-R196-01","TEST-D8BB895817AD7F4AF1D1-R235-01"]
referenced_requirement_ids: ["F21","F24","F25","F26","P099"]
prior_document_sha256: "089e16b8e1185375c086e452351ed313a67f14ba1dd7b2c52182709ad005a87e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "79a8241d402f655151788f19fe8f94b2be5104d6eba44b302be45a32088fd353"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D8BB895817AD7F4AF1D1-9E73E878F3","REQ-D8BB895817AD7F4AF1D1-53D0C7ED15"],"dependency":["TEST-D8BB895817AD7F4AF1D1-B42D054B72"],"verification":["TEST-D8BB895817AD7F4AF1D1-B42D054B72"]}}
paired_requirement_tests: [{"requirement":"REQ-D8BB895817AD7F4AF1D1-R154-01","test":"TEST-D8BB895817AD7F4AF1D1-R154-01","status":"NotRun"},{"requirement":"REQ-D8BB895817AD7F4AF1D1-R154-02","test":"TEST-D8BB895817AD7F4AF1D1-R154-02","status":"NotRun"},{"requirement":"REQ-D8BB895817AD7F4AF1D1-R193-01","test":"TEST-D8BB895817AD7F4AF1D1-R193-01","status":"NotRun"},{"requirement":"REQ-D8BB895817AD7F4AF1D1-R195-01","test":"TEST-D8BB895817AD7F4AF1D1-R195-01","status":"NotRun"},{"requirement":"REQ-D8BB895817AD7F4AF1D1-R196-01","test":"TEST-D8BB895817AD7F4AF1D1-R196-01","status":"NotRun"},{"requirement":"REQ-D8BB895817AD7F4AF1D1-R235-01","test":"TEST-D8BB895817AD7F4AF1D1-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact typed parent/child session capability and policy epoch invalidation interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["SERVER-LIFE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-server/src/session.rs

**Revision 039 controlling candidate overlay:** [Profile decision](../../../docs/implementation/185-w1-authenticated-session-binding.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/session.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F26](../../../docs/implementation/features/F26.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated identity, negotiated transport/profile and bound tenant → scoped session state and expiry events

This file operates inside the server boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Never trust client tenant change without fresh binding; pin required negotiation, track streams/reservations, reauthorize at declared policy boundary and release exactly once on closure; durable truth outside session.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
SessionExpired; ScopeDenied; Unsupported; OutcomeUnknown.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reuse pooled transport after revoke or scope change: no old grant leaks, pending write receipt can still be resolved through separate authorized caller.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Frozen prepared invocations across catalog changes (R072)

Bind and Execute, if separately negotiated, exchange scoped opaque one-use ticket identity, not a durable retry key. Compare session/tenant, prepared incarnation and expected packet before reservation; cross-scope/unknown refuses without disclosure. Deallocate and reservation serialize in the handle authority; remote expiry cannot fabricate terminal abort.

## Generation-bound cancellation and effect resolution (R075)

Session generation close stops admission from that connection; delayed cancellation, duplicate frames and reused request numbers cannot target work in another incarnation. Retain bounded exact cancellation correlation while old admissions drain and avoid any release or retry stronger than owner proof.

## Service drain and separate restart readiness (R078)

An already authenticated session can receive original still-authorized response until the drain deadline. No new transaction, stream or scope extension is admitted. Renewed transport may not inherit the old draining session by session ID.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M29-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-010).

Authentication provider output is evidence submitted to security authority and cannot directly construct a ready session. A provider rotation with obsolete subject mapping or tenant generation refuses new binding; preserving a transport socket is not preserving identity.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**NarrowSession(verified bound session, new requested scope, fresh policy evidence) → scoped view or nondisclosing refusal.** Check immutable tenant/audience before intersecting permitted operations and trace the parent generation. Reducing to read-only yields a narrower view; asking to add a write scope requires independent authorization, not a session mutation. Dispose private evaluation context on refusal.

## Paired interface R090 · D07

[Integration rule D07](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d07) · [Counterpart](../../../crates/samueldb-server/src/admission.contract.md).

**D07 producer → Server Admission (crates/samueldb-server/src/admission.rs).** Supply narrowed current session view referencing parent generation, approved tenant/action subset and authorization expiry. Read-only narrowing cannot make a reusable write grant; drop temporary authorization evidence on refusal.

## Implementation acceptance R097-OPS-35

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D35.** Derive read-only view from authorized tenant T and verify write is rejected without altering parent state. Use same displayed subject in another tenant or reuse former generation on T: no scoped session view. All refused attempts release private evaluation context and leave owner resources unchanged.

## End-to-end schedule R099-O02-2

[Implementation schedule O02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o02) · [Step 1](../../../crates/samueldb-security/src/principal.contract.md#end-to-end-schedule-r099-o02-1) · [Step 3](../../../crates/samueldb-server/src/session_manager.contract.md#end-to-end-schedule-r099-o02-3). Documentary acceptance only; not executed.

**O02 · Narrow privileges.** Bind current subject evidence to tenant T and narrow to read-only at current policy epoch. Attempting to add write or swap tenant retains no new scope; failure cannot affect previously established parent context. Close temporary policy lease whether narrowing succeeds or not.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Session narrowing sign-off.** Compare authenticated parent tenant/generation to effective allowed child scope via independent operation-dispatch counts. Narrowing to read may route one allowed read; write or tenant expansion yields zero admission even with matching display identity. Retire narrowed lease without modifying parent permissions or inflight accepted effects.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** First verify bound protocol/session generation and current security PrincipalContext; intersect exact tenant/action restrictions before handing scoped Session view to request admission. Narrowing does not mint new authority and full authentication does not imply every route. Changed tenant, expired policy or stale generation refuses before dispatch with no ambient identity or unauthenticated fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Wrong tenant, revoked generation or attempted scope expansion refuses before owner admission and drops temporary scope refs with no effect. If policy narrows after an operation was accepted, current view cannot release old private result without fresh authorization or decide earlier effect. Reauthentication or narrower exact session can be requested explicitly, not inherited by display identity.

## Master clause reconciliation R119 M20-008

[Pinned master clause M20-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1062-L1062) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m20-008). Reviewed-partial; design only, runtime NotRun.

Treat tenant binding as immutable for a live session view. Tenant selection may narrow from a currently verified entitlement but may not retarget prior cursor, operation-credit or response references. Any new tenant requires independent binding and owner scope; same socket, reused label or role name confers neither access nor evidence that prior accepted writes moved.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Hosted Session authority is distinct from G1-V local typed synthetic identity and optional remote W1 codec readiness. Require independently proved current tenant/action narrowing, credential generation and replacement-session denial before advertising session-scoped use. Missing evidence yields no session grant and never falls back to display alias, unrelated tenant or unauthenticated operation.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Session creation/narrowing consumes verified protocol binding and current security authority through allowed server edges. No client, CLI, governance or registry import to expand tenant rights or reinterpret prior session. Missing confirmed scope/profile demands refusal, not stale-session reuse or implicit priority, and publication of readiness does not mint a Session.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Hosted narrowing worksheet.** From currently verified W1 principal/session scope admit a narrower same-tenant read view; independently observe one read context and no widened grant after trying write or cross-tenant mode. Stale parent generation produces refusal before owner reservation. Retain protected-scope fixture identifiers and admitted action count, not credentials or display values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R112 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L83: Failure decisions R116 | Review section |
| Serialization | L31: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R123 | Review section |
| Observability | L71: Implementation sign-off evidence R107 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D8BB895817AD7F4AF1D1-9E73E878F3 | 14 | requirement_group |
| REQ-D8BB895817AD7F4AF1D1-53D0C7ED15 | 19 | requirement_group |
| TEST-D8BB895817AD7F4AF1D1-2B1D6194EB | 24 | evidence_group |
| TEST-D8BB895817AD7F4AF1D1-AACBDF48C5 | 71 | evidence_group |
| TEST-D8BB895817AD7F4AF1D1-B42D054B72 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R087; L52: **NarrowSession(verified bound session, new requested scope, fresh policy evidence) → scoped view or nondisclosing refusal.** Check immutable tenant/audience before intersecting permitted operations and trace the parent generation. Reducing to read-only yields a narrower view; asking to add a write scope requires independent authorization, not a session mutation. Dispose private evaluation context on refusal. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Never trust client tenant change without fresh binding; pin required negotiation, track streams/reservations, reauthorize at declared policy boundary and release exactly once on closure; durable truth outside session.; existing IDs REQ-D8BB895817AD7F4AF1D1-9E73E878F3, REQ-D8BB895817AD7F4AF1D1-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R130; L106: **Dependency/authority guard:** Session creation/narrowing consumes verified protocol binding and current security authority through allowed server edges. No client, CLI, governance or registry import to expand tenant rights or reinterpret prior session. Missing confirmed scope/profile demands refusal, not stale-session reuse or implicit priority, and publication of readiness does not mint a Session.; existing IDs TEST-D8BB895817AD7F4AF1D1-B42D054B72 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R116; L88: **Failure decisions:** Wrong tenant, revoked generation or attempted scope expansion refuses before owner admission and drops temporary scope refs with no effect. If policy narrows after an operation was accepted, current view cannot release old private result without fresh authorization or decide earlier effect. Reauthentication or narrower exact session can be requested explicitly, not inherited by display identity. | Review applicability and completeness |
| Acceptance evidence | L108–114, Implementation evidence packet R134; L112: **Hosted narrowing worksheet.** From currently verified W1 principal/session scope admit a narrower same-tenant read view; independently observe one read context and no widened grant after trying write or cross-tenant mode. Stale parent generation produces refusal before owner reservation. Retain protected-scope fixture identifiers and admitted action count, not credentials or display values.; existing IDs TEST-D8BB895817AD7F4AF1D1-B42D054B72 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D8BB895817AD7F4AF1D1-9E73E878F3, REQ-D8BB895817AD7F4AF1D1-53D0C7ED15 and existing verification identifiers TEST-D8BB895817AD7F4AF1D1-B42D054B72 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Current authenticated identity, transport and tenant scope produce narrowly bound session lifecycle.

Controlling and related design paths: [server.md](../../../docs/implementation/crates/server.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-D8BB895817AD7F4AF1D1-R154-01.** MUST refuse tenant scope changes without fresh verified binding and reauthorize at declared policy boundaries

**TEST-D8BB895817AD7F4AF1D1-R154-01 (NotRun; verifies REQ-D8BB895817AD7F4AF1D1-R154-01).** NotRun: submit a replacement tenant identifier on existing credential scope and assert session cannot route to second tenant

**REQ-D8BB895817AD7F4AF1D1-R154-02.** MUST account and release stream reservations exactly once at close without interpreting closed session as definitive abort

**TEST-D8BB895817AD7F4AF1D1-R154-02 (NotRun; verifies REQ-D8BB895817AD7F4AF1D1-R154-02).** NotRun: close session with reserved stream and uncertain write then invoke duplicate closure; assert lease refunded once and write remains unresolved

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

A session view contains immutable parent transport binding, tenant, audience and current policy evidence. Narrowing computes allowed subset and creates bounded live view under same parent; expanding or changing tenant requires a fresh independent authorization. Revocation fences descendants independently of previous grant.

Readiness: targeted design refinement only. Exact typed parent/child session capability and policy epoch invalidation interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-D8BB895817AD7F4AF1D1-R193-01.** A narrowed session MUST never increase rights when another underlying role has changed or expired.

**TEST-D8BB895817AD7F4AF1D1-R193-01 (NotRun; verifies REQ-D8BB895817AD7F4AF1D1-R193-01).** Parent read/write narrowed to read; revoke parent, use saved narrowed view, then ask for write. Both denied without reusing old grant or crossing tenant.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact typed parent/child session capability and policy epoch invalidation interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Narrow read/write rights by exact current parent and policy, reject requested non-subset, no scope/tenant/epoch substitution.

Scoped only to SERVER-LIFE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [363-r054-connection-lifecycle-contract.md](../../../docs/implementation/363-r054-connection-lifecycle-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

**REQ-D8BB895817AD7F4AF1D1-R195-01.** Session model MUST never escalate narrowed rights or rebind foreign parent.

**TEST-D8BB895817AD7F4AF1D1-R195-01 (NotRun; verifies REQ-D8BB895817AD7F4AF1D1-R195-01).** SL0-02 read-only session write denied and old parent invalid.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-server/src/session.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SERVER-LIFE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D8BB895817AD7F4AF1D1-R196-01.** Preserve exact approved role crates/samueldb-server/src/session.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D8BB895817AD7F4AF1D1-R196-01 (NotRun; verifies REQ-D8BB895817AD7F4AF1D1-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-server/src/session.contract.md membership and scope SERVER-LIFE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-D8BB895817AD7F4AF1D1-R235-01: Finite fixture Read/Write bits and exact session identity, intersection only; no credentials or authorization minting.

TEST-D8BB895817AD7F4AF1D1-R235-01: SL0-02 read-only narrowed refuses write. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
