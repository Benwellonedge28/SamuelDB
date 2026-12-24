---
document_id: "SDB-DOC-D015C2839249A9909A55"
title: "Rust contract: crates/samueldb-protocol/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-protocol/src/lib.contract.md"
implementation_path: "crates/samueldb-protocol/src/lib.rs"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D015C2839249A9909A55-813FFB0E44","REQ-D015C2839249A9909A55-6D2BA34116","REQ-D015C2839249A9909A55-R154-01","REQ-D015C2839249A9909A55-R154-02","REQ-D015C2839249A9909A55-R193-01","REQ-D015C2839249A9909A55-R194-01","REQ-D015C2839249A9909A55-R195-01","REQ-D015C2839249A9909A55-R195-02","REQ-D015C2839249A9909A55-R196-01","REQ-D015C2839249A9909A55-R233-01","REQ-D015C2839249A9909A55-R235-01"]
test_ids: ["TEST-D015C2839249A9909A55-A2E94225D0","TEST-D015C2839249A9909A55-E3641F06A0","TEST-D015C2839249A9909A55-3C46EDE415","TEST-D015C2839249A9909A55-R154-01","TEST-D015C2839249A9909A55-R154-02","TEST-D015C2839249A9909A55-R193-01","TEST-D015C2839249A9909A55-R194-01","TEST-D015C2839249A9909A55-R195-01","TEST-D015C2839249A9909A55-R195-02","TEST-D015C2839249A9909A55-R196-01","TEST-D015C2839249A9909A55-R233-01","TEST-D015C2839249A9909A55-R235-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "13aafa4a5119f173be3612492004669a3ece56208fa0950d3db4eb3d26d45cda"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b0b0057d7f93692d8adbdac88ba8439fc9de9696b5190f41d0fdcf1107cedd47"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D015C2839249A9909A55-813FFB0E44","REQ-D015C2839249A9909A55-6D2BA34116"],"dependency":["TEST-D015C2839249A9909A55-3C46EDE415"],"verification":["TEST-D015C2839249A9909A55-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-D015C2839249A9909A55-R154-01","test":"TEST-D015C2839249A9909A55-R154-01","status":"NotRun"},{"requirement":"REQ-D015C2839249A9909A55-R154-02","test":"TEST-D015C2839249A9909A55-R154-02","status":"NotRun"},{"requirement":"REQ-D015C2839249A9909A55-R193-01","test":"TEST-D015C2839249A9909A55-R193-01","status":"NotRun"},{"requirement":"REQ-D015C2839249A9909A55-R194-01","test":"TEST-D015C2839249A9909A55-R194-01","status":"NotRun"},{"requirement":"REQ-D015C2839249A9909A55-R195-01","test":"TEST-D015C2839249A9909A55-R195-01","status":"NotRun"},{"requirement":"REQ-D015C2839249A9909A55-R195-02","test":"TEST-D015C2839249A9909A55-R195-02","status":"NotRun"},{"requirement":"REQ-D015C2839249A9909A55-R196-01","test":"TEST-D015C2839249A9909A55-R196-01","status":"NotRun"},{"requirement":"REQ-D015C2839249A9909A55-R233-01","test":"TEST-D015C2839249A9909A55-R233-01","status":"NotRun"},{"requirement":"REQ-D015C2839249A9909A55-R235-01","test":"TEST-D015C2839249A9909A55-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact public visibility, approved W1 module selection and protected adapter qualification remain open."}
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["W1-INERT0: D4 scoped; runtime NotRun"]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Rust contract: crates/samueldb-protocol/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-protocol/src/lib.rs` · **Owner:** [protocol authority](../../../docs/implementation/crates/protocol.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the protocol boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for protocol; bind declared sibling modules (codec, error, framing, handshake, message, negotiation, version), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Client and server authority handoff (R081)

Separate inert parsed envelopes from admitted messages whose checked state is owned by a live negotiated session. Exports must not allow callers to reconstruct admitted state from public decoded data. Test a frame decoded successfully in isolation and reject dispatch without its session negotiation evidence.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**InspectEnvelope(decoded typed bytes, explicitly selected wire profile, work ceiling) → inert envelope description or refusal.** Bound decode first; unknown critical semantics fail closed before any routing. Valid decoded W1 metadata supplies no authenticated session and is unusable for dispatch without independent binding; release temporary decoder storage when caller discards the view.

## Paired interface R092 · U05

[Integration rule U05](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u05) · [Counterpart](../../../crates/samueldb-server/src/session_manager.contract.md).

**U05 producer → Server Session Manager (crates/samueldb-server/src/session_manager.rs).** Parse a bounded representational envelope and supply inert negotiated-shape facts, not an authenticated session context. A perfectly decoded message from an ended transport does not keep connection generation alive; free byte-parser scratch after handoff.

## Implementation acceptance R097-OPS-18

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D18.** An isolated parser can decode a supported versioned envelope exactly; verify it exports only inert data and no ready-session token. Unsupported critical form refuses with zero application route acquisitions. Releasing parsing results disposes buffers without closing unrelated sessions.

## End-to-end schedule R101-O07-1

[Implementation schedule O07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o07) · [Step 2](../../../crates/samueldb-server/src/connection.contract.md#end-to-end-schedule-r101-o07-2) · [Step 3](../../../crates/samueldb-server/src/shutdown.contract.md#end-to-end-schedule-r101-o07-3). Documentary acceptance only; not executed.

**O07 · Parse inert exchange.** Decode supported envelope for live generation G within bounded resources, but produce only representational shape. A successful decode does not grant connection or admission authority; unsupported critical metadata fails before any route registration and frees scratch.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Protocol façade sign-off.** Record actual qualified codec selection, parser states and server admission counters separately. A supported inert envelope has exact typed values but no authority; unsupported mandatory metadata or handing a correctly decoded envelope to dispatch without live binding must yield zero owner execution. Release parser staging without minting session evidence.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Expose WireHeader, Handshake, Request, ServerFrame and EncodedStatus representations without server or security internals dependency. Build decode, negotiation and external session admission as distinct slices; a parsed output goes to session/router for proof, not to owner execution directly. Unknown profile or mandatory semantics remains unsupported without cleartext/anonymous fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Valid decode without qualified negotiation/session is inert and fails application routing, while incomplete/unknown mandatory shape cannot produce even admitted envelope. Release parser state and preserve existing sessions independently. Retry through exact supported qualified handshake/admission, not by sending already decoded bytes directly to the owner or downgrading to anonymous mode.

## Master clause reconciliation R119 M51-006

[Pinned master clause M51-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3010-L3010) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m51-006). Reviewed-partial; design only, runtime NotRun.

Protocol compatibility binds independently admitted version+codec+mandatory feature semantics and exact security/credit lifecycle behavior, not just parser compatibility. A future reader may decode bytes while lacking exact scoped receipt projection or stream behavior; refuse the incompatible required route before dispatch. Keep optional unknown inert where specifically allowed and never downgrade numeric/scope semantics.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** W1 representational surface may build without qualification for authenticated routing; first G1-V direct does not depend on it. Need approved exact codec/framing, Safe Rust transport, scope, receipt and denied-send controls for each claimed route. Otherwise keep W1 unadvertised and all parsed states inert; requalify whole tuple rather than assuming compile success activates it.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Keep WireHeader, Handshake, Request and ServerFrame representational over qualified encoding/core/types/resource/error only. Protocol importing server, key custody or CLI to execute operations/authenticate would invert owner boundaries. No qualified owner binding means inert parse or unsupported route, never anonymous dispatch or early readiness.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Build closure report identifies whether inert protocol representation compiles as dependency without enabling any W1 profile; trace native G1-V commands and assert no handshake/listener/socket APIs entered. Passing this absence control qualifies no wire behavior. For optional W1 later require independent framing/codec goldens, verified binding, supported tuple and negative dispatch controls.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Client and server authority handoff (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Client and server authority handoff (R081) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D015C2839249A9909A55-813FFB0E44 | 12 | requirement_group |
| REQ-D015C2839249A9909A55-6D2BA34116 | 17 | requirement_group |
| TEST-D015C2839249A9909A55-A2E94225D0 | 22 | evidence_group |
| TEST-D015C2839249A9909A55-E3641F06A0 | 55 | evidence_group |
| TEST-D015C2839249A9909A55-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: **InspectEnvelope(decoded typed bytes, explicitly selected wire profile, work ceiling) → inert envelope description or refusal.** Bound decode first; unknown critical semantics fail closed before any routing. Valid decoded W1 metadata supplies no authenticated session and is unusable for dispatch without independent binding; release temporary decoder storage when caller discards the view. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for protocol; bind declared sibling modules (codec, error, framing, handshake, message, negotiation, version), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-D015C2839249A9909A55-813FFB0E44, REQ-D015C2839249A9909A55-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: **Dependency/authority guard:** Keep WireHeader, Handshake, Request and ServerFrame representational over qualified encoding/core/types/resource/error only. Protocol importing server, key custody or CLI to execute operations/authenticate would invert owner boundaries. No qualified owner binding means inert parse or unsupported route, never anonymous dispatch or early readiness.; existing IDs TEST-D015C2839249A9909A55-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: **Failure decisions:** Valid decode without qualified negotiation/session is inert and fails application routing, while incomplete/unknown mandatory shape cannot produce even admitted envelope. Release parser state and preserve existing sessions independently. Retry through exact supported qualified handshake/admission, not by sending already decoded bytes directly to the owner or downgrading to anonymous mode. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R131; L96: **First-build evidence:** Build closure report identifies whether inert protocol representation compiles as dependency without enabling any W1 profile; trace native G1-V commands and assert no handshake/listener/socket APIs entered. Passing this absence control qualifies no wire behavior. For optional W1 later require independent framing/codec goldens, verified binding, supported tuple and negative dispatch controls.; existing IDs TEST-D015C2839249A9909A55-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D015C2839249A9909A55-813FFB0E44, REQ-D015C2839249A9909A55-6D2BA34116 and existing verification identifiers TEST-D015C2839249A9909A55-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Protocol façade of owned codec/framing/handshake/version/message and error interfaces.

Controlling and related design paths: [protocol.md](../../../docs/implementation/crates/protocol.md).

### Normative behaviour and paired acceptance

**REQ-D015C2839249A9909A55-R154-01.** MUST expose only validated protocol data and negotiation roles, never export executable transaction or authentication authority

**TEST-D015C2839249A9909A55-R154-01 (NotRun; verifies REQ-D015C2839249A9909A55-R154-01).** NotRun: attempt importing server session grant constructor via protocol public façade; assert unavailable

**REQ-D015C2839249A9909A55-R154-02.** MUST ensure importing the namespace does not open listeners or implicitly activate unqualified wire profile

**TEST-D015C2839249A9909A55-R154-02 (NotRun; verifies REQ-D015C2839249A9909A55-R154-02).** NotRun: load minimal protocol library with unsupported W1 option selected and assert no sockets or provider I/O

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose inert frame/envelope validation separately from live session-bound message admission; private parser state never represents authorization. Qualified profile supplied explicitly; no hidden TLS downgrade or cross-version fallback if adapter unavailable.

Readiness: targeted design refinement only. Exact public visibility, approved W1 module selection and protected adapter qualification remain open. No activation or implementation conformance is claimed.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

**REQ-D015C2839249A9909A55-R193-01.** Protocol façade MUST make successful codec/frame inspection insufficient to create an authenticated dispatch token.

**TEST-D015C2839249A9909A55-R193-01 (NotRun; verifies REQ-D015C2839249A9909A55-R193-01).** Decode complete valid W1 Hello/Request fixtures outside session; inspection returns only inert representation, dispatch inaccessible or refuses absent current session.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact public visibility, approved W1 module selection and protected adapter qualification remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

W1-INERT0 facet exposes only InspectExactFrame and ChooseFixtureBundle (abstract Rust-only signature labels) with borrowed original input, explicit synthetic context, live exclusive Resource RequestGrant and native inert typed outcome. The raw frame view lifetime cannot outlive the original immutable slice; selected bundle view cannot outlive frozen registry. No authority-bearing result constructor, no typed Hello/Chosen conversion, no session/admission/codec/handshake entry, no data-provider callback or implicit second phase. Inputs are already admitted synthetic fixture memory; this façade creates no grant or backing, and respects Resource-owned checked work consumption. Feature off keeps these entry points absent; selected default-off cell has no broad-service exports or stubs.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [framing.contract.md](framing.contract.md) · [message.contract.md](message.contract.md) · [negotiation.contract.md](negotiation.contract.md) · [version.contract.md](version.contract.md) · [error.contract.md](error.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-D015C2839249A9909A55-R194-01.** The fixture façade MUST expose borrowed structural values and inert selection only, preserving original backing lifetime and excluding authority-bearing or dispatch methods.

**TEST-D015C2839249A9909A55-R194-01 (NotRun; verifies REQ-D015C2839249A9909A55-R194-01).** WI-07: inspect attempted calls to authentication/Request routing and direct W1 codec under selected cell: unavailable; returned FrameView cannot outlive immutable original bytes. Actual Rust visibility/lifetime checks NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-protocol/src/lib.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): W1-INERT0. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-D015C2839249A9909A55-R195-01.** Preserve the approved role boundary for W1-INERT0; do not use its documented handoff to widen the component or assert execution.

**TEST-D015C2839249A9909A55-R195-01 (NotRun; verifies REQ-D015C2839249A9909A55-R195-01).** RV195-APPROVAL-lib.contract.md: verify this exact role against Rev194 scope membership W1-INERT0; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 195 — Candidate design closure

Expose only fixture handshake transition on this separate selector; no W1-INERT0 automatic feature union or live credentials/authorization.

Scoped only to W1-HSSTEP0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-D015C2839249A9909A55-R195-02.** Handshake fixture facade MUST not yield actual session or grant.

**TEST-D015C2839249A9909A55-R195-02 (NotRun; verifies REQ-D015C2839249A9909A55-R195-02).** HS0-01 valid fixture auth yields SessionBoundCandidate only.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Expose InspectTypedHello and EncodeTypedHello only under separate w1-hello-codec0-reference; original borrowed frame view and exact owner typed metadata, no live negotiation or session/token, no W1-INERT0/handshake union.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [codec.contract.md](codec.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-D015C2839249A9909A55-R196-01.** Typed Hello facade MUST not expose generic W1 decode/session authority.

**TEST-D015C2839249A9909A55-R196-01 (NotRun; verifies REQ-D015C2839249A9909A55-R196-01).** HC0-05 successful typed Hello cannot issue Chosen or open connection.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 233 selected local implementation candidate

REQ-D015C2839249A9909A55-R233-01: Narrow façade exposes only local shape/offer fixtures for W1-INERT0 or separate fixed handshake reducer for W1-HSSTEP0; no implicit union or actual handshake/network authority.

TEST-D015C2839249A9909A55-R233-01: Compile both separately and selector-off; reject both selected together; compile-negative direct state or frame fabrication. Exact local native test and graph outputs are recorded separately; no hosted, real network or broader protocol capability claimed. W1-HELLO-CODEC0 remains held pending its own exact Encoding helper graph.


## Revision 235 local fixture source and selected workspace candidate

REQ-D015C2839249A9909A55-R235-01: Add only separately selected exact Hello codec with its Encoding helper; all three Protocol selectors independently default-off; mixed rejected.

TEST-D015C2839249A9909A55-R235-01: All three selected source graphs and native tests, no wider W1/transport. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
