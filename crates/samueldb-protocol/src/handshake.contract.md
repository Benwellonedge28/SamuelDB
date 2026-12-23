---
document_id: "SDB-DOC-A079F9DBB3DA57B99C28"
title: "Rust contract: crates/samueldb-protocol/src/handshake.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/src/handshake.rs"
contract_level: 4
design_path: "crates/samueldb-protocol/src/handshake.contract.md"
implementation_path: "crates/samueldb-protocol/src/handshake.rs"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A079F9DBB3DA57B99C28-813FFB0E44","REQ-A079F9DBB3DA57B99C28-6D2BA34116","REQ-A079F9DBB3DA57B99C28-R154-01","REQ-A079F9DBB3DA57B99C28-R154-02","REQ-A079F9DBB3DA57B99C28-R193-01","REQ-A079F9DBB3DA57B99C28-R195-01","REQ-A079F9DBB3DA57B99C28-R196-01","REQ-A079F9DBB3DA57B99C28-R233-01"]
test_ids: ["TEST-A079F9DBB3DA57B99C28-A2E94225D0","TEST-A079F9DBB3DA57B99C28-53324E2052","TEST-A079F9DBB3DA57B99C28-F6E841C861","TEST-A079F9DBB3DA57B99C28-R154-01","TEST-A079F9DBB3DA57B99C28-R154-02","TEST-A079F9DBB3DA57B99C28-R193-01","TEST-A079F9DBB3DA57B99C28-R195-01","TEST-A079F9DBB3DA57B99C28-R196-01","TEST-A079F9DBB3DA57B99C28-R233-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "2433c36f7c963e621a9841eb2e8a4aa6dc5b1c2c9615a4624512264e9e3bcc55"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4e2d69b2632cbd6ede56ac843a677f4bfface32a950b9e70a217cee035b9b49c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A079F9DBB3DA57B99C28-813FFB0E44","REQ-A079F9DBB3DA57B99C28-6D2BA34116"],"dependency":["TEST-A079F9DBB3DA57B99C28-F6E841C861"],"verification":["TEST-A079F9DBB3DA57B99C28-F6E841C861"]}}
paired_requirement_tests: [{"requirement":"REQ-A079F9DBB3DA57B99C28-R154-01","test":"TEST-A079F9DBB3DA57B99C28-R154-01","status":"NotRun"},{"requirement":"REQ-A079F9DBB3DA57B99C28-R154-02","test":"TEST-A079F9DBB3DA57B99C28-R154-02","status":"NotRun"},{"requirement":"REQ-A079F9DBB3DA57B99C28-R193-01","test":"TEST-A079F9DBB3DA57B99C28-R193-01","status":"NotRun"},{"requirement":"REQ-A079F9DBB3DA57B99C28-R195-01","test":"TEST-A079F9DBB3DA57B99C28-R195-01","status":"NotRun"},{"requirement":"REQ-A079F9DBB3DA57B99C28-R196-01","test":"TEST-A079F9DBB3DA57B99C28-R196-01","status":"NotRun"},{"requirement":"REQ-A079F9DBB3DA57B99C28-R233-01","test":"TEST-A079F9DBB3DA57B99C28-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact channel binding, identity result carrier and approved transport adapter remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["W1-HSSTEP0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-protocol/src/handshake.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-protocol/src/handshake.rs` · **Owner:** [protocol authority](../../../docs/implementation/crates/protocol.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Untrusted Hello, approved profile/TLS session binding and local limits → negotiated pre-auth state; verified authentication → authorized session

This file operates inside the protocol boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
State machine Hello/Chosen/Authenticate/AuthResult prevents operation before identity and scope; check required flags/current capabilities and exact transport; reject replayable mutation before verified readiness.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ProtocolViolation; RequiredCapabilityUnsupported; AuthenticationFailed.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Send write before AuthResult, after unsupported required option or before qualified resumption; no transaction invoked and no auth context leaked.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact carrier projection and advisory metadata (R077)

EXACT-PROJ1 pins carrier and required exact type/metadata support to an admitted connection profile. Make projection choices explicit before dispatch; authentication and capability compatibility are separate. Never infer acceptance of a required component from carrier name alone.

## Bounded frames and exact transport grants (R079)

Use connection-owned bounded pre-auth grant distinct from tenant grant. Verify identity and transfer accounting before first authorized handoff. Pre-auth errors cannot reveal hidden tenant rules.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AcceptAuth(pre-auth state token, transport binding, verified authentication evidence) → scoped authorization state or refusal.** Check same live transport binding and transcript state before consuming identity result; expose success only on authenticated scoped state. A second connection presenting otherwise valid evidence from the first refuses without inheriting its scope.

## Paired interface R089 · O02

[Integration rule O02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o02) · [Counterpart](../../../crates/samueldb-security/src/principal.contract.md).

**O02 consumer ← security Principal (crates/samueldb-security/src/principal.rs).** R085 shorthand “verified authentication → authorized session” describes the whole handshake, not a conversion of principal evidence into an entitlement. Check evidence against same live pre-auth transcript and obtain independent current operation/scope authorization before ready state. Valid identity with denied scope produces no ready session; replay from another transport cannot advance this state.

## Implementation acceptance R095-OPS-20

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B20.** Same verified subject assertion metadata and transcript from connection A are presented in live A and a separate B context. Only correctly bound context may progress through independent scoped policy admission. B yields zero ready sessions or application frames; release rejected pre-auth state on refusal.

## End-to-end schedule R098-O03-2

[Implementation schedule O03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o03) · [Step 1](../../../crates/samueldb-protocol/src/framing.contract.md#end-to-end-schedule-r098-o03-1) · [Step 3](../../../crates/samueldb-server/src/admission.contract.md#end-to-end-schedule-r098-o03-3). Documentary acceptance only; not executed.

**O03 · Bind.** Accept the one inert frame only within live chosen transcript and independently verified identity/scope; ready result remains tied to same connection. If token or transcript belongs to closed predecessor A while socket B is current, refuse and retire private pre-auth state with no ready binding.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Authentication signoff.** Observe actual session manager ready binding and independently retained issuer/audience/transport evidence from qualified safe fixture. Replay the same test assertion under new transport generation and verify no ready state or application grants. Trace outcome fields must preserve confidentiality and not redeem an old session.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Parse bounded Hello/Chosen/Authenticate evidence using the selected profile, then issue only protocol pre-auth state until the server provides independently verified identity/scope binding. The protocol contract must not depend on security internals; binding is supplied by composition at the server. Unknown mandatory feature or inconsistent transport identity refuses; no anonymous/cleartext fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Mandatory feature mismatch while negotiating creates no pre-auth success state for that offered bundle and no application admission. Correctly shaped assertion with stale connection/generation also cannot advance readiness; close staged belief/context without anonymous fallback. A new connection may retry only through its own full qualified binding, not replay old session state or transfer issued grants.

## Master clause reconciliation R119 M20-012

[Pinned master clause M20-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1066-L1066) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m20-012). Reviewed-partial; design only, runtime NotRun.

For separately qualified W1, transport protection and approved endpoint identity are mandatory before authenticating application scope, and are distinct from supported wire bytes. A negotiated manifest or otherwise valid Hello over unqualified transport cannot become an authenticated session or route a request. Do not permit opportunistic downgrade to plaintext when carrying an unsupported protected tuple.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional W1 negotiation/authentication gate, never required for the local G1-V embedded first slice. Need independently tested exact whole tuple, current transport binding, qualified endpoint custody and wrong-generation/issuer/audience controls with zero ready state. Unknown or mismatched proof leaves no session, no plaintext substitute, no anonymous mode.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Protocol records frozen transport/profile evidence over own core/protocol types, not a direct security or server import. Host server owner supplies independent authenticated scope at permitted boundary. Without verified subject/transport binding handshake cannot create active session even if frame and negotiated tuple decode.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** For direct G1-V report no applicable W1 handshake; the negative profile request must not reach handshake route or readiness. Where a separately qualified W1 fixture is eventually run, record live transport generation and fresh principal binding independently, and reject transcript reuse under another scope. Never use synthetic embedded fixture identity to certify a hosted auth path.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L33: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R113 | Review section |
| Serialization | L81: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R122 | Review section |
| Observability | L59: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A079F9DBB3DA57B99C28-813FFB0E44 | 12 | requirement_group |
| REQ-A079F9DBB3DA57B99C28-6D2BA34116 | 17 | requirement_group |
| TEST-A079F9DBB3DA57B99C28-A2E94225D0 | 22 | evidence_group |
| TEST-A079F9DBB3DA57B99C28-53324E2052 | 59 | evidence_group |
| TEST-A079F9DBB3DA57B99C28-F6E841C861 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R085; L40: **AcceptAuth(pre-auth state token, transport binding, verified authentication evidence) → scoped authorization state or refusal.** Check same live transport binding and transcript state before consuming identity result; expose success only on authenticated scoped state. A second connection presenting otherwise valid evidence from the first refuses without inheriting its scope. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: State machine Hello/Chosen/Authenticate/AuthResult prevents operation before identity and scope; check required flags/current capabilities and exact transport; reject replayable mutation before verified readiness.; existing IDs REQ-A079F9DBB3DA57B99C28-813FFB0E44, REQ-A079F9DBB3DA57B99C28-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R126; L94: **Dependency guard:** Protocol records frozen transport/profile evidence over own core/protocol types, not a direct security or server import. Host server owner supplies independent authenticated scope at permitted boundary. Without verified subject/transport binding handshake cannot create active session even if frame and negotiated tuple decode.; existing IDs TEST-A079F9DBB3DA57B99C28-F6E841C861 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R113; L76: **Failure decisions:** Mandatory feature mismatch while negotiating creates no pre-auth success state for that offered bundle and no application admission. Correctly shaped assertion with stale connection/generation also cannot advance readiness; close staged belief/context without anonymous fallback. A new connection may retry only through its own full qualified binding, not replay old session state or transfer issued grants. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R131; L100: **First-build evidence:** For direct G1-V report no applicable W1 handshake; the negative profile request must not reach handshake route or readiness. Where a separately qualified W1 fixture is eventually run, record live transport generation and fresh principal binding independently, and reject transcript reuse under another scope. Never use synthetic embedded fixture identity to certify a hosted auth path.; existing IDs TEST-A079F9DBB3DA57B99C28-F6E841C861 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A079F9DBB3DA57B99C28-813FFB0E44, REQ-A079F9DBB3DA57B99C28-6D2BA34116 and existing verification identifiers TEST-A079F9DBB3DA57B99C28-F6E841C861 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Untrusted Hello and version choice followed by verified authentication, not direct operation authority.

Controlling and related design paths: [protocol.md](../../../docs/implementation/crates/protocol.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md).

### Normative behaviour and paired acceptance

**REQ-A079F9DBB3DA57B99C28-R154-01.** MUST require ordered Hello, Chosen, Authenticate, AuthResult transitions and deny operation frames before authorized readiness

**TEST-A079F9DBB3DA57B99C28-R154-01 (NotRun; verifies REQ-A079F9DBB3DA57B99C28-R154-01).** NotRun: send mutation frame after Chosen but before Authenticate and assert no binder or executor invocation

**REQ-A079F9DBB3DA57B99C28-R154-02.** MUST bind negotiated transport and required flags to the session, refusing resumption with incompatible profile before exposing operation readiness

**TEST-A079F9DBB3DA57B99C28-R154-02 (NotRun; verifies REQ-A079F9DBB3DA57B99C28-R154-02).** NotRun: replay prior handshake offer on changed TLS/session binding and assert authentication or qualification refusal

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Enforce AwaitHello→NegotiatedUnauthenticated→SessionBound→Closing→Closed with one connection-local transcript. Authenticate result must bind exact live transport plus frozen negotiated tuple; repeated Hello, midstream renegotiation or Request before session bound produces refusal and no handoff.

Readiness: targeted design refinement only. Exact channel binding, identity result carrier and approved transport adapter remain open. No activation or implementation conformance is claimed.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

**REQ-A079F9DBB3DA57B99C28-R193-01.** Handshake MUST consume identity evidence only against its still-current frozen transcript and live connection generation.

**TEST-A079F9DBB3DA57B99C28-R193-01 (NotRun; verifies REQ-A079F9DBB3DA57B99C28-R193-01).** Transport A and B negotiate identical tuples; pass A's authenticated result to B's pending handshake. B refuses, no session or grant; A may finish once if evidence still current.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact channel binding, identity result carrier and approved transport adapter remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Implement fixed state transitions AwaitHello→NegotiatedUnauthenticated→SessionBoundCandidate/Closing→Closed under exact generation/binding/transcript/nonce/identity markers. No wire decode or live identity proof.

Scoped only to W1-HSSTEP0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-A079F9DBB3DA57B99C28-R195-01.** Handshake transition MUST reject replay/foreign result and never admit request before matching current fixture evidence.

**TEST-A079F9DBB3DA57B99C28-R195-01 (NotRun; verifies REQ-A079F9DBB3DA57B99C28-R195-01).** HS0-02/03 foreign transport, repeated Hello and retired nonce refuse; closed never reopened.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-protocol/src/handshake.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): W1-HSSTEP0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A079F9DBB3DA57B99C28-R196-01.** Preserve exact approved role crates/samueldb-protocol/src/handshake.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A079F9DBB3DA57B99C28-R196-01 (NotRun; verifies REQ-A079F9DBB3DA57B99C28-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-protocol/src/handshake.contract.md membership and scope W1-HSSTEP0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 233 selected local implementation candidate

REQ-A079F9DBB3DA57B99C28-R233-01: Separate pure immutable state machine, exact generation/binding/transcript/nonce/tenant/principal/policy and synthetic verifier marker; closing/closed cannot reopen. No credential/session/operation/transport authority, exact work before comparisons and before output.

TEST-A079F9DBB3DA57B99C28-R233-01: HS0-01–04 exact synthetic transition, duplicate/foreign/unknown/negative auth, late result/close completion/cancel and exhaustion; compile-negative direct phase mutation. Exact local native test and graph outputs are recorded separately; no hosted, real network or broader protocol capability claimed. W1-HELLO-CODEC0 remains held pending its own exact Encoding helper graph.
