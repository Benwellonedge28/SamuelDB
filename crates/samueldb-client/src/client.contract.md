---
document_id: "SDB-DOC-0CC884B91FDB82034948"
title: "Rust contract: crates/samueldb-client/src/client.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-client/src/client.rs"
contract_level: 4
design_path: "crates/samueldb-client/src/client.contract.md"
implementation_path: "crates/samueldb-client/src/client.rs"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0CC884B91FDB82034948-9E73E878F3","REQ-0CC884B91FDB82034948-53D0C7ED15","REQ-0CC884B91FDB82034948-R154-01","REQ-0CC884B91FDB82034948-R154-02","REQ-0CC884B91FDB82034948-R193-01","REQ-0CC884B91FDB82034948-R195-01","REQ-0CC884B91FDB82034948-R196-01","REQ-0CC884B91FDB82034948-R235-01"]
test_ids: ["TEST-0CC884B91FDB82034948-2B1D6194EB","TEST-0CC884B91FDB82034948-0D13250ACB","TEST-0CC884B91FDB82034948-E5D679EA71","TEST-0CC884B91FDB82034948-R154-01","TEST-0CC884B91FDB82034948-R154-02","TEST-0CC884B91FDB82034948-R193-01","TEST-0CC884B91FDB82034948-R195-01","TEST-0CC884B91FDB82034948-R196-01","TEST-0CC884B91FDB82034948-R235-01"]
referenced_requirement_ids: ["F24","F25","F54","P061","P099"]
prior_document_sha256: "ebce9e4c55cd54e27f9cc74a94a2f71a92bb0dfbe9df0c7a25f9b48a8fb4320a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5e53067039a4440b48348cf4997d943809920e72685d7d876e6f3dd514e71f98"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0CC884B91FDB82034948-9E73E878F3","REQ-0CC884B91FDB82034948-53D0C7ED15"],"dependency":["TEST-0CC884B91FDB82034948-E5D679EA71"],"verification":["TEST-0CC884B91FDB82034948-E5D679EA71"]}}
paired_requirement_tests: [{"requirement":"REQ-0CC884B91FDB82034948-R154-01","test":"TEST-0CC884B91FDB82034948-R154-01","status":"NotRun"},{"requirement":"REQ-0CC884B91FDB82034948-R154-02","test":"TEST-0CC884B91FDB82034948-R154-02","status":"NotRun"},{"requirement":"REQ-0CC884B91FDB82034948-R193-01","test":"TEST-0CC884B91FDB82034948-R193-01","status":"NotRun"},{"requirement":"REQ-0CC884B91FDB82034948-R195-01","test":"TEST-0CC884B91FDB82034948-R195-01","status":"NotRun"},{"requirement":"REQ-0CC884B91FDB82034948-R196-01","test":"TEST-0CC884B91FDB82034948-R196-01","status":"NotRun"},{"requirement":"REQ-0CC884B91FDB82034948-R235-01","test":"TEST-0CC884B91FDB82034948-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact public route selector and local/remote supported profile closure remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CLIENT-EXCHANGE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-client/src/client.rs

**Revision 045 P061:** [Candidate refinement](../../../docs/implementation/289-p061-rust-sdk-lifecycle.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-client/src/client.rs` · **Owner:** [client authority](../../../docs/implementation/crates/client.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Untrusted typed wire frame/session request → scoped exchange, route or response

This file operates inside the client boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## First embedded caller excludes this transport seam (R060)

G1-V has no network connection, request retry key, session establishment or pool. Consumer uses scoped core facade directly. If a future local convenience facade is qualified it only wraps the admitted core handle and reports existing capabilities; it cannot add durability, remote identity, SQL/SDL or fallback to a different profile. Separate tests require requested W1 or explicit SQL0/SDL-0 capabilities to fail before provider admission in the G1-V-only host, not merely omit them from the returned set.

## Service drain and separate restart readiness (R078)

Explicit Close reports bounded local Closed/DrainPending, with authorized unresolved handles if supported, never that the remote process stopped. Dropping a client releases local handle ownership without requesting an engine abort or writer fence.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M28-003](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m28-003), [M28-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m28-005).

Studio or Workbench uses authority-projected results through qualified client scopes; the client does not interpret a UI mode as permission. Persist notebook text and prior results only under explicit data policy. Loading a saved notebook must not execute its statements or trust recorded credentials.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-004](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-004), [M53-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-007).

Submit typed relational unique-constraint changes and writes under the chosen database's schema revision. Engine validates uniqueness atomically; client lookup is advisory only. Two clients racing to insert the same qualifying key must not each synthesize success from a local absence check.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ChooseClientRoute(explicit deployment kind, operation capability, qualified endpoint) → direct call context or remote route or refusal.** Match requested mode before owner connection acquisition. G1-V direct read invokes no networking; requesting a W1-only endpoint with G1-V rejects without constructing a connection or changing durability expectations.

## Paired interface R091 · K04

[Integration rule K04](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k04) · [Counterpart](../../../crates/samueldb-config/src/defaults.contract.md).

**K04 consumer ← Config Defaults (crates/samueldb-config/src/defaults.rs).** Treat DefaultProfileSeed only as input to effective configuration; dispatch requires independently admitted capabilities for the requested route. G1-V direct execution must open no socket. Asking a default-only seed to connect remotely refuses before connection lease.

## Implementation acceptance R096-OPS-07

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C07.** Build explicit G1-V direct config and run authorized typed local read without dispatching through W1. Request a remote-only capability with the same effective configuration: refusal precedes socket creation; no downgrade, remote probing or fabricated durable receipt. Count zero remote connection attempts and no leaked local view after either fixture.

## End-to-end schedule R100-O02-2

[Implementation schedule O02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o02) · [Step 1](../../../crates/samueldb-client/src/lib.contract.md#end-to-end-schedule-r100-o02-1) · [Step 3](../../../sdks/rust/src/lib.contract.md#end-to-end-schedule-r100-o02-3). Documentary acceptance only; not executed.

**O02 · Select.** Match explicit G1-V direct route to admitted config and capabilities. A direct read can acquire a local lease; a remote-only W1 demand on the embedded configuration may not connect or fallback. Discard input reservation if no qualified route.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Route signoff.** Correlate fixture profile attestation with records at actual direct-call entry and network factory. Confirm one scoped local read and zero socket factory invocations for qualified G1-V, then submit equivalent request naming an unavailable W1 capability and verify zero owner calls in a separate control. Resource owner must show both call leases retired; a mocked route label is insufficient.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Select explicitly admitted core DatabaseHandle for direct G1-V versus separately qualified client-owned ClientSession over protocol for remote work; use the exact typed request projection before invoking the given owner. Return owner's scoped result without translating transport success into durability. If mode lacks a qualified route, refuse before session/cursor acquisition, with no automatic endpoint or durability change.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unqualified remote/durable request under explicit G1-V direct is unsupported before session/factory creation; retire request scratch without widening tenant, profile or network mode. If a direct scoped call succeeds but projection cannot represent its exact output, refuse local projection without classifying owner rollback. Retry only supported presentation or a separately authorized owner operation, never implicit switching.

## Master clause reconciliation R118 M15-012

[Pinned master clause M15-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L802-L802) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-012). Reviewed-partial; design only, runtime NotRun.

For an SDK query, bind the scoped authenticated exchange, explicit negotiated request/profile and declared parameters before sending any operation. A client-side builder or known query syntax cannot create server binding or result-release authority. Report server-qualified results only; unsupported features or disconnected outcome are not empty success.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Direct typed route can be in G1-V where explicitly admitted; remote ClientSession route requires separate W1/owner evidence. Before advertising either, test actual dispatch choice, scoped handle retirement and unsupported-mode refusal, not just public type presence. When missing route proof, return unsupported and do not connect, swap to embedded, or promote durability.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** client owns route selection using admitted core DatabaseHandle or client ClientSession over qualified protocol, with typed and resource edges. Do not introduce config/server/security or storage implementation dependencies to promote mode or infer authority. Missing explicit supported route refuses before I/O; no automatic local/remote, durability or tenant change.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Admit direct scoped read and explicitly try remote-only/W1 request on the same G1-V context. Independent core owner trace shows one local read and no second dispatch; endpoint counters stay zero. Save route/profile digest, both typed results and scope-release accounting, marking W1 unrun, not transport qualified by a passing rejection.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-002

**Sdk g1 rational.**

- **Input and exact expected result:** Explicit local G1-V request returns exact Rational 1/3; compare typed pair (1,3) independently, not decimal text. Exact decimal projection of same rational is NonTerminating in admitted conversion, never 0.333333 unless an independently qualified rounded operation was explicitly requested.
- **Scope, failure and reviewer evidence:** Decline unsupported output adapter or underbudget conversion before exposing value; hold the original owner result as typed. Log only counters and outcome class, zero sockets or fallback dialect.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L85: Failure decisions R114 | Review section |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L97: Release qualification relevance R122 | Review section |
| Observability | L73: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0CC884B91FDB82034948-9E73E878F3 | 14 | requirement_group |
| REQ-0CC884B91FDB82034948-53D0C7ED15 | 19 | requirement_group |
| TEST-0CC884B91FDB82034948-2B1D6194EB | 24 | evidence_group |
| TEST-0CC884B91FDB82034948-0D13250ACB | 73 | evidence_group |
| TEST-0CC884B91FDB82034948-E5D679EA71 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L50–55, Implementation handoff R087; L54: **ChooseClientRoute(explicit deployment kind, operation capability, qualified endpoint) → direct call context or remote route or refusal.** Match requested mode before owner connection acquisition. G1-V direct read invokes no networking; requesting a W1-only endpoint with G1-V rejects without constructing a connection or changing durability expectations. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Check lengths/versions then authenticate/bind, consume credits, close lifecycle and preserve retry semantics; existing IDs REQ-0CC884B91FDB82034948-9E73E878F3, REQ-0CC884B91FDB82034948-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R128; L108: **Dependency guard:** client owns route selection using admitted core DatabaseHandle or client ClientSession over qualified protocol, with typed and resource edges. Do not introduce config/server/security or storage implementation dependencies to promote mode or infer authority. Missing explicit supported route refuses before I/O; no automatic local/remote, durability or tenant change.; existing IDs TEST-0CC884B91FDB82034948-E5D679EA71 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R114; L90: **Failure decisions:** Unqualified remote/durable request under explicit G1-V direct is unsupported before session/factory creation; retire request scratch without widening tenant, profile or network mode. If a direct scoped call succeeds but projection cannot represent its exact output, refuse local projection without classifying owner rollback. Retry only supported presentation or a separately authorized owner operation, never implicit switching. | Review applicability and completeness |
| Acceptance evidence | L110–115, Implementation evidence packet R131; L114: **First-build evidence:** Admit direct scoped read and explicitly try remote-only/W1 request on the same G1-V context. Independent core owner trace shows one local read and no second dispatch; endpoint counters stay zero. Save route/profile digest, both typed results and scope-release accounting, marking W1 unrun, not transport qualified by a passing rejection.; existing IDs TEST-0CC884B91FDB82034948-E5D679EA71 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0CC884B91FDB82034948-9E73E878F3, REQ-0CC884B91FDB82034948-53D0C7ED15 and existing verification identifiers TEST-0CC884B91FDB82034948-E5D679EA71 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped client session operation lifecycle, negotiated transport and authority outcomes.

Controlling and related design paths: [client.md](../../../docs/implementation/crates/client.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-0CC884B91FDB82034948-R154-01.** MUST hold server-authorized scope and operation identity independent from connection-local correlation and refuse unknown result as ordinary success

**TEST-0CC884B91FDB82034948-R154-01 (NotRun; verifies REQ-0CC884B91FDB82034948-R154-01).** NotRun: drop transport after server records a submitted operation; assert caller receives UnknownOutcome before resolver evidence

**REQ-0CC884B91FDB82034948-R154-02.** MUST ensure local close or cancellation releases client resources without mutating durable operation status

**TEST-0CC884B91FDB82034948-R154-02 (NotRun; verifies REQ-0CC884B91FDB82034948-R154-02).** NotRun: drop client session while a verified receipt remains buffered elsewhere; assert local handles released and no abort instruction generated

### Applicability and remaining decisions

Only the existing client owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Route selection captures explicit deployment kind, requested capability and qualified endpoint at call admission, not based on fastest available socket. A stale or changed capability during request preparation invalidates route before send; once handed to transport, retain original operation identity and treat delivery independently.

Readiness: targeted design refinement only. Exact public route selector and local/remote supported profile closure remain open. No activation or implementation conformance is claimed.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-0CC884B91FDB82034948-R193-01.** Client routing MUST not silently convert local/direct request into network retry or retry under a changed durability profile.

**TEST-0CC884B91FDB82034948-R193-01 (NotRun; verifies REQ-0CC884B91FDB82034948-R193-01).** Construct local G1-V query with a remote W1 endpoint present; force local unavailable before execution. Return unavailable without network checkout; equivalent explicitly selected W1 request remains independently negotiable.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact public route selector and local/remote supported profile closure remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Route must match explicit requested direct/remote kind, profile and scope; no fallback or discovery.

Scoped only to CLIENT-EXCHANGE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [353-r052-durable-client-compatibility.md](../../../docs/implementation/353-r052-durable-client-compatibility.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](../../../docs/implementation/378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-0CC884B91FDB82034948-R195-01.** Route fixture MUST prohibit silent direct→remote fallback.

**TEST-0CC884B91FDB82034948-R195-01 (NotRun; verifies REQ-0CC884B91FDB82034948-R195-01).** CE0-01 local unavailable does not choose remote.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-client/src/client.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLIENT-EXCHANGE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0CC884B91FDB82034948-R196-01.** Preserve exact approved role crates/samueldb-client/src/client.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0CC884B91FDB82034948-R196-01 (NotRun; verifies REQ-0CC884B91FDB82034948-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-client/src/client.contract.md membership and scope CLIENT-EXCHANGE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-0CC884B91FDB82034948-R235-01: Match exact explicit Direct/Remote route, profile, target scope and endpoint against permitted fixture; never network fallback.

TEST-0CC884B91FDB82034948-R235-01: CE0-01 Direct vs Remote exact selection. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
