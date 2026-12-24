---
document_id: "SDB-DOC-84AF427281567FD14409"
title: "Rust contract: crates/samueldb-client/src/connection.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-client/src/connection.rs"
contract_level: 4
design_path: "crates/samueldb-client/src/connection.contract.md"
implementation_path: "crates/samueldb-client/src/connection.rs"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-84AF427281567FD14409-8BCC922F12","REQ-84AF427281567FD14409-666DC17444","REQ-84AF427281567FD14409-R154-01","REQ-84AF427281567FD14409-R154-02","REQ-84AF427281567FD14409-R193-01","REQ-84AF427281567FD14409-R195-01","REQ-84AF427281567FD14409-R196-01","REQ-84AF427281567FD14409-R235-01"]
test_ids: ["TEST-84AF427281567FD14409-80F3EC842C","TEST-84AF427281567FD14409-F1B43DFE62","TEST-84AF427281567FD14409-BBE9BE9E04","TEST-84AF427281567FD14409-R154-01","TEST-84AF427281567FD14409-R154-02","TEST-84AF427281567FD14409-R193-01","TEST-84AF427281567FD14409-R195-01","TEST-84AF427281567FD14409-R196-01","TEST-84AF427281567FD14409-R235-01"]
referenced_requirement_ids: ["F24","F25","F54","P062","P063","P064","P065","P099"]
prior_document_sha256: "45c60a090cac542b3b72d5bf0eb51cbc2d8502bc450187c2202eee3bd4c5c3dc"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "be2b7027347d40629d38eb4225b27d6430b2b22428af64b0ce782378c209db2e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-84AF427281567FD14409-8BCC922F12","REQ-84AF427281567FD14409-666DC17444"],"dependency":["TEST-84AF427281567FD14409-BBE9BE9E04"],"verification":["TEST-84AF427281567FD14409-BBE9BE9E04"]}}
paired_requirement_tests: [{"requirement":"REQ-84AF427281567FD14409-R154-01","test":"TEST-84AF427281567FD14409-R154-01","status":"NotRun"},{"requirement":"REQ-84AF427281567FD14409-R154-02","test":"TEST-84AF427281567FD14409-R154-02","status":"NotRun"},{"requirement":"REQ-84AF427281567FD14409-R193-01","test":"TEST-84AF427281567FD14409-R193-01","status":"NotRun"},{"requirement":"REQ-84AF427281567FD14409-R195-01","test":"TEST-84AF427281567FD14409-R195-01","status":"NotRun"},{"requirement":"REQ-84AF427281567FD14409-R196-01","test":"TEST-84AF427281567FD14409-R196-01","status":"NotRun"},{"requirement":"REQ-84AF427281567FD14409-R235-01","test":"TEST-84AF427281567FD14409-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact connection correlation lifetime/exhaustion, transport and receipt validation profile remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CLIENT-EXCHANGE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-client/src/connection.rs

**Revision 045 P065:** [Candidate refinement](../../../docs/implementation/293-p065-go-exact-api.md). Existing authority remains controlling.

**Revision 045 P064:** [Candidate refinement](../../../docs/implementation/292-p064-java-exact-api.md). Existing authority remains controlling.

**Revision 045 P063:** [Candidate refinement](../../../docs/implementation/291-p063-js-typescript-exact-api.md). Existing authority remains controlling.

**Revision 045 P062:** [Candidate refinement](../../../docs/implementation/290-p062-python-exact-api.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-client/src/connection.rs` · **Owner:** [client authority](../../../docs/implementation/crates/client.md) · **Origin:** Pinned blueprint.  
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

## Restart receipt evidence (R069)

Before enqueue require exact live owner fence and verified MayDispatch transition; uncertain barrier does not hand off. After restart MayDispatch is Resolve-only pending original retry qualification. Reauthenticate to qualified original authority; no raw request replay on reconnect or address equality.

## Exact carrier projection and advisory metadata (R077)

Validate projection layout by stable ordered position/field IDs, required type and qualifier set, and exact carrier version. Reject required incompatibility without silent coercion, even after reconnect. An older qualified client may skip only budgeted unknown advisory keys, not required components.

## Service drain and separate restart readiness (R078)

Graceful close refuses new acquisitions; original terminal reads may finish until deadline, writes remain resolvable by their exact original identity. Reconnect authenticates independently and does not treat local ID as equivalent to server generation.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M27-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m27-001).

Expose endpoint capabilities as observed negotiation evidence scoped to that connection generation; rebuild evidence after reconnect, even when endpoint address is unchanged. Loss of a required exact output profile must not cause fallback to another language or result encoding.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**Exchange(connection lease, inert typed request, request identity) → checked terminal response or transport disposition.** Register per-generation correlation before sending and reject unmatched or late terminal responses without updating another exchange. A matching response resolves the exchange; closing before its receipt keeps already dispatched operations unresolved. G1-V direct must not open this path.

## Paired interface R090 · D05

[Integration rule D05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d05) · [Counterpart](../../../crates/samueldb-client/src/pool.contract.md).

**D05 producer → Client Pool (crates/samueldb-client/src/pool.rs).** Before returning a connection, report live generation, bound scope and provably idle stream state after clearing exchange ownership. A late terminal frame pending or uncertain drain prevents clean reuse; discard socket without rewriting accepted owner dispositions.

## Implementation acceptance R095-OPS-07

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B07.** Two connections each contain visible exchange correlation 1, but only A owns the first operation. Deliver a reply for A through B's local processing queue: generation+binding mismatch yields zero updates to B's operation. Real A reply resolves once. Discard unmatched response and retire each reservation once without writing new receipt state.

## End-to-end schedule R099-O08-1

[Implementation schedule O08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o08) · [Step 2](../../../crates/samueldb-client/src/pool.contract.md#end-to-end-schedule-r099-o08-2) · [Step 3](../../../crates/samueldb-client/src/error.contract.md#end-to-end-schedule-r099-o08-3). Documentary acceptance only; not executed.

**O08 · Close a prior exchange.** Finish one scoped exchange on leased connection generation 3 and establish clean idle evidence only after bounded retirement of buffers. Leave one delayed response queued in refusal variant: return non-clean state to pool or discard. Do not change owner disposition by closing the socket wait.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Connection signoff.** Correlate transport owner connection generation, correlation and allocator before/after each exchange, plus separately collected transaction-owner disposition. In delayed-frame control route old-generation frame to a current connection and require zero completion under the new exchange. Assert no pooled clean-return evidence until all old receive reservations are retired; inspecting queue length alone is not proof.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Obtain qualified protocol limits and scoped live transport generation before registering correlation on a client-owned ClientSession. Validate exact generation before accepting terminal frames; return checked scoped outcome or transport failure to client operation owner, then retire exchange resources. Incomplete negotiation or stale binding blocks dispatch and cannot fall back to ambient socket or embedded execution.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Late frame or wrong generation cannot resolve a current exchange even with identical displayed correlation; discard and release frame staging. Connection loss after real dispatch closes transport accounting without proving owner abort. Any later attempt must use newly qualified session and scoped original resolution identity where supported, not reuse dead correlation or another tenant's reply.

## Master clause reconciliation R120 M27-004

[Pinned master clause M27-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1205-L1205) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m27-004). Reviewed-partial; design only, runtime NotRun.

A future Python driver must interoperate through explicitly qualified supported endpoint/profile with lossless typed results and checked terminal outcomes, not via in-process native FFI. Connection establishment and successful byte exchange do not qualify Decimal/Rational semantics or receipt mapping. Unsupported mandatory conversion or scoped restart-resolution feature refuses rather than coercing to host numbers or replaying.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Remote exchange management only under qualified optional W1; local G1-V does not open sockets. Need same negotiated generation, scoped correlation and clean retirement evidence plus stale-frame control. Without proof keep remote route unavailable, no cross-session result reuse or weaker transport, and preserve owner disposition independent of connection failure.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Client can use protocol/core/types/resource/error; do not add server or security internals as shortcuts for constructing counterpart session, principal or terminal status. Current scoped transport evidence arrives through admitted adapters. Missing usable evidence refuses connection use or leaves effect unresolved, not filled by constructing remote ownership locally.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**SDK-REC1 recovery worksheet.** Optional qualified protected journal fixture reaches MayDispatch before enqueue in one attempt, then interrupts; restart may resolve original identity but not auto-Apply. Positive branch journal and transport owner show one exact dispatch and matching original receipt. Lost pretransfer barrier or torn latest slot control gives no new mutation and never certifies NotSent without exact complete/fenced evidence. Record only permitted journal coordinates and independent send/commit counts.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-010

**Sdk w1 result link.**

- **Input and exact expected result:** Exact Rational 1/3 terminal value in negotiated profile remains linked to originating exchange generation and scoped correlation. Reply for closed predecessor G must not resolve a current G+1 exchange reusing display correlation, even when payload bytes match.
- **Scope, failure and reviewer evidence:** Check current scope, frame bound and generation before exposing result; reject oversize or stale reply with reservation cleanup. Record independently expected (1,3) and only correct active exchange resolution, no invented abort on failed projection.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: Inputs, outputs and ownership | Review section |
| Ownership | L15: Inputs, outputs and ownership | Review section |
| Does not own | L107: Dependency and authority boundary R126 | Review section |
| Requirements | L20: Behavior and invariants | Review section |
| Invariants | L20: Behavior and invariants | Review section |
| Dependencies | L83: Build prerequisites and handoff R109 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L15: Inputs, outputs and ownership | Review section |
| Behaviour | L20: Behavior and invariants | Review section |
| Integration | L53: Implementation handoff R085 | Review section |
| Concurrency | L18: literal candidate | Review context |
| Scalability | L75: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L25: Failure and safety | Review section |
| Security | L25: Failure and safety | Review section |
| Errors | L25: Failure and safety | Review section |
| Recovery | L89: Failure decisions R114 | Review section |
| Serialization | L16: literal candidate | Review context |
| Compatibility | L101: Release qualification relevance R123 | Review section |
| Observability | L35: Restart receipt evidence (R069) | Review section |
| Testing | L30: Observable acceptance | Review section |
| Acceptance criteria | L30: Observable acceptance | Review section |
| Traceability | L47: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-84AF427281567FD14409-8BCC922F12 | 20 | requirement_group |
| REQ-84AF427281567FD14409-666DC17444 | 25 | requirement_group |
| TEST-84AF427281567FD14409-80F3EC842C | 30 | evidence_group |
| TEST-84AF427281567FD14409-F1B43DFE62 | 77 | evidence_group |
| TEST-84AF427281567FD14409-BBE9BE9E04 | 113 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L54–59, Implementation handoff R085; L58: **Exchange(connection lease, inert typed request, request identity) → checked terminal response or transport disposition.** Register per-generation correlation before sending and reject unmatched or late terminal responses without updating another exchange. A matching response resolves the exchange; closing before its receipt keeps already dispatched operations unresolved. G1-V direct must not open this path. | Review applicability and completeness |
| Required behaviour | L21–25, Behavior and invariants; L22: Check lengths/versions then authenticate/bind, consume credits, close lifecycle and preserve retry semantics; existing IDs REQ-84AF427281567FD14409-8BCC922F12, REQ-84AF427281567FD14409-666DC17444 | Review applicability and completeness |
| Ownership/dependency | L108–113, Dependency and authority boundary R126; L112: **Dependency guard:** Client can use protocol/core/types/resource/error; do not add server or security internals as shortcuts for constructing counterpart session, principal or terminal status. Current scoped transport evidence arrives through admitted adapters. Missing usable evidence refuses connection use or leaves effect unresolved, not filled by constructing remote ownership locally.; existing IDs TEST-84AF427281567FD14409-BBE9BE9E04 | Review applicability and completeness |
| Failure/recovery | L90–95, Failure decisions R114; L94: **Failure decisions:** Late frame or wrong generation cannot resolve a current exchange even with identical displayed correlation; discard and release frame staging. Connection loss after real dispatch closes transport accounting without proving owner abort. Any later attempt must use newly qualified session and scoped original resolution identity where supported, not reuse dead correlation or another tenant's reply. | Review applicability and completeness |
| Acceptance evidence | L114–119, Implementation evidence packet R132; L118: **SDK-REC1 recovery worksheet.** Optional qualified protected journal fixture reaches MayDispatch before enqueue in one attempt, then interrupts; restart may resolve original identity but not auto-Apply. Positive branch journal and transport owner show one exact dispatch and matching original receipt. Lost pretransfer barrier or torn latest slot control gives no new mutation and never certifies NotSent without exact complete/fenced evidence. Record only permitted journal coordinates and independ […]; existing IDs TEST-84AF427281567FD14409-BBE9BE9E04 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-84AF427281567FD14409-8BCC922F12, REQ-84AF427281567FD14409-666DC17444 and existing verification identifiers TEST-84AF427281567FD14409-BBE9BE9E04 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Connection-level negotiation, authentication and correlated messages under selected SDK profile.

Controlling and related design paths: [client.md](../../../docs/implementation/crates/client.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

### Normative behaviour and paired acceptance

**REQ-84AF427281567FD14409-R154-01.** MUST validate supported version and bound session before sending an admitted operation, not by guessing compatibility from transport success

**TEST-84AF427281567FD14409-R154-01 (NotRun; verifies REQ-84AF427281567FD14409-R154-01).** NotRun: establish socket with incompatible required encoding and assert no mutation frame sent

**REQ-84AF427281567FD14409-R154-02.** MUST allocate fresh correlation on reconnect while retaining original scoped operation digest and without minting new operation identity

**TEST-84AF427281567FD14409-R154-02 (NotRun; verifies REQ-84AF427281567FD14409-R154-02).** NotRun: force reconnect following submitted request and verify new connection correlation but equal stable operation digest and key

### Applicability and remaining decisions

Only the existing client owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Register correlation by live connection generation and request ID before send; when framed receive returns terminal evidence, consume exactly the corresponding pending entry. A completed correlation tombstone or nonreused generation-scoped counter prevents a delayed duplicate from reaching a later request; never wrap/reuse silently.

Readiness: targeted design refinement only. Exact connection correlation lifetime/exhaustion, transport and receipt validation profile remain open. No activation or implementation conformance is claimed.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-84AF427281567FD14409-R193-01.** A terminal frame MUST match one outstanding generation-bound correlation, and no later request may inherit settled correlation state.

**TEST-84AF427281567FD14409-R193-01 (NotRun; verifies REQ-84AF427281567FD14409-R193-01).** Send IDs 7 and 8; complete 8, then close/reopen and inject previous terminal 7 followed by valid terminal 7 in new generation. Old frame resolves neither new request nor previously unresolved owner operation.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact connection correlation lifetime/exhaustion, transport and receipt validation profile remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Register one live correlation in current generation with checked nonreuse/exhaustion; matching response only, transport phase retained for disconnect classification.

Scoped only to CLIENT-EXCHANGE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [353-r052-durable-client-compatibility.md](../../../docs/implementation/353-r052-durable-client-compatibility.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](../../../docs/implementation/378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-84AF427281567FD14409-R195-01.** Connection reference MUST not let old generation terminal event settle new exchange.

**TEST-84AF427281567FD14409-R195-01 (NotRun; verifies REQ-84AF427281567FD14409-R195-01).** CE0-02 G7/7 late response cannot settle G8/7.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-client/src/connection.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLIENT-EXCHANGE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-84AF427281567FD14409-R196-01.** Preserve exact approved role crates/samueldb-client/src/connection.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-84AF427281567FD14409-R196-01 (NotRun; verifies REQ-84AF427281567FD14409-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-client/src/connection.contract.md membership and scope CLIENT-EXCHANGE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-84AF427281567FD14409-R235-01: Fixed immutable one exchange; exact original transport generation, correlation, nonreused checkout lease; max ID once, Prepared cancellation no dispatch, handed-off disconnect unknown retained with original identity, fresh checked successor preserves detached original uncertainty.

TEST-84AF427281567FD14409-R235-01: CE0-02 max counter, before/after handoff, old generation response, exact resource settlement; private construction compile-negative. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
