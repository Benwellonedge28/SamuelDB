---
document_id: "SDB-DOC-38D86233404F7F2ABEBB"
title: "Rust contract: crates/samueldb-server/src/listener.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/listener.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/listener.contract.md"
implementation_path: "crates/samueldb-server/src/listener.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-38D86233404F7F2ABEBB-813FFB0E44","REQ-38D86233404F7F2ABEBB-6D2BA34116","REQ-38D86233404F7F2ABEBB-R154-01","REQ-38D86233404F7F2ABEBB-R154-02","REQ-38D86233404F7F2ABEBB-R193-01","REQ-38D86233404F7F2ABEBB-R195-01","REQ-38D86233404F7F2ABEBB-R196-01","REQ-38D86233404F7F2ABEBB-R235-01"]
test_ids: ["TEST-38D86233404F7F2ABEBB-A2E94225D0","TEST-38D86233404F7F2ABEBB-55116AEEF9","TEST-38D86233404F7F2ABEBB-8FD252933C","TEST-38D86233404F7F2ABEBB-R154-01","TEST-38D86233404F7F2ABEBB-R154-02","TEST-38D86233404F7F2ABEBB-R193-01","TEST-38D86233404F7F2ABEBB-R195-01","TEST-38D86233404F7F2ABEBB-R196-01","TEST-38D86233404F7F2ABEBB-R235-01"]
referenced_requirement_ids: ["F21","F24","F25","F26"]
prior_document_sha256: "3550b999fe064bad30e6a11a19fcc3b0a54354496a4d9e8b76a3dd4fada39ef3"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "de56f5cd3f01549b396f1fd8fc4bf57e74acde95a9463b09074dd8846ed9aeaf"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-38D86233404F7F2ABEBB-813FFB0E44","REQ-38D86233404F7F2ABEBB-6D2BA34116"],"dependency":["TEST-38D86233404F7F2ABEBB-8FD252933C"],"verification":["TEST-38D86233404F7F2ABEBB-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-38D86233404F7F2ABEBB-R154-01","test":"TEST-38D86233404F7F2ABEBB-R154-01","status":"NotRun"},{"requirement":"REQ-38D86233404F7F2ABEBB-R154-02","test":"TEST-38D86233404F7F2ABEBB-R154-02","status":"NotRun"},{"requirement":"REQ-38D86233404F7F2ABEBB-R193-01","test":"TEST-38D86233404F7F2ABEBB-R193-01","status":"NotRun"},{"requirement":"REQ-38D86233404F7F2ABEBB-R195-01","test":"TEST-38D86233404F7F2ABEBB-R195-01","status":"NotRun"},{"requirement":"REQ-38D86233404F7F2ABEBB-R196-01","test":"TEST-38D86233404F7F2ABEBB-R196-01","status":"NotRun"},{"requirement":"REQ-38D86233404F7F2ABEBB-R235-01","test":"TEST-38D86233404F7F2ABEBB-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Actual safe transport and endpoint publication/withdrawal lease interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["SERVER-LIFE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-server/src/listener.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/listener.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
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

Withdraw traffic and stop accepting on drain, keeping previously admitted exchanges under their separate release fence. Delayed accept callback from old generation closes without qualifying another handshake or attaching to new listener.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**PublishEndpoint(startup generation, verified ready state, transport grants) → listener publication or refusal.** Check generation and exact permitted addresses before publish; accepted connections receive no ready session until separately authenticated. On successful bind and failed ready proof close/drain unpublished handles and never redirect to cleartext.

## Paired interface R090 · D01

[Integration rule D01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d01) · [Counterpart](../../../apps/samueldb-server/src/main.contract.md).

**D01 consumer ← Server Application (apps/samueldb-server/src/main.rs).** Match lifecycle generation and admitted bind set before publication, keeping any partial binds private. Valid proof publishes declared endpoints once; a grant for a different startup generation refuses and closes unused listeners without a fallback socket.

## Implementation acceptance R096-OPS-23

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C23.** Startup G supplies qualified bound address and live readiness evidence; one listener can become published. Supply G−1 proof while another socket is already bound privately: no listener becomes public and all partial state is closed without reassignment. Nothing qualifies a session absent its later independent authentication.

## End-to-end schedule R098-O02-2

[Implementation schedule O02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o02) · [Step 1](../../../apps/samueldb-server/src/main.contract.md#end-to-end-schedule-r098-o02-1) · [Step 3](../../../crates/samueldb-observability/src/health.contract.md#end-to-end-schedule-r098-o02-3). Documentary acceptance only; not executed.

**O02 · Bind.** Own at most two private listener handles under endpoint grants for G. Bind first, fail second in negative fixture, retire first and emit no ready listener set. Successful branch provides exact G-bound ready set; no bind retries on different address/transport.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Endpoint publication sign-off.** Correlate current startup-ready generation and exact transport grants with actual published endpoints and independent accept attempts. Inject second-bind failure or stale-ready proof; zero public accepts and private listener cleanup accounted. A bound socket alone cannot prove service readiness or authenticate a session.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Depend on previously qualified endpoint transport grants and current server ServiceState/recovery evidence before publishing any address. Successful exact setup transfers listeners to server lifecycle, not authenticated Session authority. Incomplete startup or incompatible transport closes private binds and leaves readiness absent; never fall back to another address, plaintext, or a durable profile not admitted.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Incomplete bind set or wrong startup generation leaves readiness unpublished and closes all unpublished listener handles. If a live listener later retires, stop new accepts; existing owner work remains separately governed and cannot be classified by socket closure. A restart requires fresh generation/current grants and no automatic plaintext or alternate bind fallback.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Opening a listener privately is only an intermediate effect; expose accept readiness after exact startup generation and qualified transport/custody scope agree at lifecycle publication. If one required bind fails roll back private publication preparation, not previously completed store recovery. No unsupported alternate bind, cleartext route or ready proof inherited from a predecessor.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Hosted endpoint publication is optional and excluded from G1-V. Require actual readiness and protected endpoint binding under qualified transport/custody evidence, with partial-bind failure showing no listener publication and all leases returned. If absent, keep endpoints disabled rather than use a weaker bind or expose readiness through successful recovery alone.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Server uses platform, config, protocol, recovery and security within allowed edges for listener readiness, not client/CLI/registry imports to infer connection grants or activate providers. Missing qualified startup generation/transport evidence keeps addresses unpublished and staged sockets closed. Opening transport alone cannot authenticate or admit application work.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Hosted listener worksheet.** In a separately qualified W1 hosting fixture, exact permitted endpoint and current startup generation publish one listener set after independently observed recovery/readiness proof. Fail the second private bind or present stale generation in separate run: zero publicly observed accepts, prior partial sockets disposed, and no altered transport mode. Retain endpoint class and teardown/admission counters, not unrelated deployment identity.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-38D86233404F7F2ABEBB-813FFB0E44 | 12 | requirement_group |
| REQ-38D86233404F7F2ABEBB-6D2BA34116 | 17 | requirement_group |
| TEST-38D86233404F7F2ABEBB-A2E94225D0 | 22 | evidence_group |
| TEST-38D86233404F7F2ABEBB-55116AEEF9 | 55 | evidence_group |
| TEST-38D86233404F7F2ABEBB-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: **PublishEndpoint(startup generation, verified ready state, transport grants) → listener publication or refusal.** Check generation and exact permitted addresses before publish; accepted connections receive no ready session until separately authenticated. On successful bind and failed ready proof close/drain unpublished handles and never redirect to cleartext. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check lengths/versions then authenticate/bind, consume credits, close lifecycle and preserve retry semantics; existing IDs REQ-38D86233404F7F2ABEBB-813FFB0E44, REQ-38D86233404F7F2ABEBB-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: **Dependency/authority guard:** Server uses platform, config, protocol, recovery and security within allowed edges for listener readiness, not client/CLI/registry imports to infer connection grants or activate providers. Missing qualified startup generation/transport evidence keeps addresses unpublished and staged sockets closed. Opening transport alone cannot authenticate or admit application work.; existing IDs TEST-38D86233404F7F2ABEBB-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: **Failure decisions:** Incomplete bind set or wrong startup generation leaves readiness unpublished and closes all unpublished listener handles. If a live listener later retires, stop new accepts; existing owner work remains separately governed and cannot be classified by socket closure. A restart requires fresh generation/current grants and no automatic plaintext or alternate bind fallback. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: **Hosted listener worksheet.** In a separately qualified W1 hosting fixture, exact permitted endpoint and current startup generation publish one listener set after independently observed recovery/readiness proof. Fail the second private bind or present stale generation in separate run: zero publicly observed accepts, prior partial sockets disposed, and no altered transport mode. Retain endpoint class and teardown/admission counters, not unrelated deployment identity.; existing IDs TEST-38D86233404F7F2ABEBB-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-38D86233404F7F2ABEBB-813FFB0E44, REQ-38D86233404F7F2ABEBB-6D2BA34116 and existing verification identifiers TEST-38D86233404F7F2ABEBB-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified transport listener admits connections and passes lifecycle to scoped server connection/session.

Controlling and related design paths: [server.md](../../../docs/implementation/crates/server.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

### Normative behaviour and paired acceptance

**REQ-38D86233404F7F2ABEBB-R154-01.** MUST admit connections only under configured selected profile and bounded pre-auth framing, refusing unsupported transport instead of switching listeners

**TEST-38D86233404F7F2ABEBB-R154-01 (NotRun; verifies REQ-38D86233404F7F2ABEBB-R154-01).** NotRun: submit a connection requiring unqualified transport profile to listener and assert no fallback listener/session admission

**REQ-38D86233404F7F2ABEBB-R154-02.** MUST ensure listener closure stops new connections and does not revoke known durable result because of transport teardown

**TEST-38D86233404F7F2ABEBB-R154-02 (NotRun; verifies REQ-38D86233404F7F2ABEBB-R154-02).** NotRun: close listener with one accepted connection holding verified committed receipt; assert new connection refused and original result resolvable

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Listener owns unpublished/bound/published/draining transport endpoints for current startup generation; bound socket success is not admission readiness. Closing an unpublished endpoint disposes only that transport resource. New accepts require published generation and independent authenticated session handshake.

Readiness: targeted design refinement only. Actual safe transport and endpoint publication/withdrawal lease interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-38D86233404F7F2ABEBB-R193-01.** Listener MUST refuse new admission when readiness generation withdraws even if old socket still accepts connections.

**TEST-38D86233404F7F2ABEBB-R193-01 (NotRun; verifies REQ-38D86233404F7F2ABEBB-R193-01).** Publish E under gen 7, begin draining gen 7, inject accepted connection from buffered callback. No session, no owner dispatch; transfer or close transport custody once.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Actual safe transport and endpoint publication/withdrawal lease interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Track two required endpoint staging outcomes for selected fixture generation; failure prevents Ready and cleanup tracked independently.

Scoped only to SERVER-LIFE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [363-r054-connection-lifecycle-contract.md](../../../docs/implementation/363-r054-connection-lifecycle-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

**REQ-38D86233404F7F2ABEBB-R195-01.** Listener fixture MUST not turn one successful bind into ready after another required bind fails.

**TEST-38D86233404F7F2ABEBB-R195-01 (NotRun; verifies REQ-38D86233404F7F2ABEBB-R195-01).** SL0-01 bind A succeeds, B fails, no Ready and A cleanup retained.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-server/src/listener.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SERVER-LIFE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-38D86233404F7F2ABEBB-R196-01.** Preserve exact approved role crates/samueldb-server/src/listener.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-38D86233404F7F2ABEBB-R196-01 (NotRun; verifies REQ-38D86233404F7F2ABEBB-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-server/src/listener.contract.md membership and scope SERVER-LIFE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-38D86233404F7F2ABEBB-R235-01: A/B required static endpoint mask, no live listener; exact generation and two binds.

TEST-38D86233404F7F2ABEBB-R235-01: SL0-01 failure A staged B failed, actual synthetic cleanup and fresh generation. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
