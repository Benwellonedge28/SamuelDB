---
document_id: "SDB-DOC-68336CB6957D9AB61E2E"
title: "Rust contract: crates/samueldb-protocol/src/framing.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/src/framing.rs"
contract_level: 4
design_path: "crates/samueldb-protocol/src/framing.contract.md"
implementation_path: "crates/samueldb-protocol/src/framing.rs"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-68336CB6957D9AB61E2E-9E73E878F3","REQ-68336CB6957D9AB61E2E-53D0C7ED15","REQ-68336CB6957D9AB61E2E-R152-01","REQ-68336CB6957D9AB61E2E-R152-02","REQ-68336CB6957D9AB61E2E-R193-01","REQ-68336CB6957D9AB61E2E-R194-01","REQ-68336CB6957D9AB61E2E-R195-01","REQ-68336CB6957D9AB61E2E-R196-01","REQ-68336CB6957D9AB61E2E-R233-01","REQ-68336CB6957D9AB61E2E-R235-01"]
test_ids: ["TEST-68336CB6957D9AB61E2E-2B1D6194EB","TEST-68336CB6957D9AB61E2E-6637840178","TEST-68336CB6957D9AB61E2E-616AA0FBA3","TEST-68336CB6957D9AB61E2E-R152-01","TEST-68336CB6957D9AB61E2E-R152-02","TEST-68336CB6957D9AB61E2E-R193-01","TEST-68336CB6957D9AB61E2E-R194-01","TEST-68336CB6957D9AB61E2E-R195-01","TEST-68336CB6957D9AB61E2E-R196-01","TEST-68336CB6957D9AB61E2E-R233-01","TEST-68336CB6957D9AB61E2E-R235-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "1de4c099138c54bb3b73c6b80ad05b5a1fd811a92f7ea0eafcb2addff6be4b39"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "84d63bf9b3eb773838a09b414706174a4faf84f675e625af64dcd421a9c376f9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-68336CB6957D9AB61E2E-9E73E878F3","REQ-68336CB6957D9AB61E2E-53D0C7ED15"],"dependency":["TEST-68336CB6957D9AB61E2E-616AA0FBA3"],"verification":["TEST-68336CB6957D9AB61E2E-616AA0FBA3"]}}
paired_requirement_tests: [{"requirement":"REQ-68336CB6957D9AB61E2E-R152-01","test":"TEST-68336CB6957D9AB61E2E-R152-01","status":"NotRun"},{"requirement":"REQ-68336CB6957D9AB61E2E-R152-02","test":"TEST-68336CB6957D9AB61E2E-R152-02","status":"NotRun"},{"requirement":"REQ-68336CB6957D9AB61E2E-R193-01","test":"TEST-68336CB6957D9AB61E2E-R193-01","status":"NotRun"},{"requirement":"REQ-68336CB6957D9AB61E2E-R194-01","test":"TEST-68336CB6957D9AB61E2E-R194-01","status":"NotRun"},{"requirement":"REQ-68336CB6957D9AB61E2E-R195-01","test":"TEST-68336CB6957D9AB61E2E-R195-01","status":"NotRun"},{"requirement":"REQ-68336CB6957D9AB61E2E-R196-01","test":"TEST-68336CB6957D9AB61E2E-R196-01","status":"NotRun"},{"requirement":"REQ-68336CB6957D9AB61E2E-R233-01","test":"TEST-68336CB6957D9AB61E2E-R233-01","status":"NotRun"},{"requirement":"REQ-68336CB6957D9AB61E2E-R235-01","test":"TEST-68336CB6957D9AB61E2E-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact selected wire codec/message registry, grant-accounting type and transport-fragment qualification remain open."}
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
approved_design_scopes: ["W1-INERT0: D4 scoped; runtime NotRun"]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Rust contract: crates/samueldb-protocol/src/framing.rs

**Revision 039 controlling candidate overlay:** [Profile decision](../../../docs/implementation/186-w1-bounded-typed-frames.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-protocol/src/framing.rs` · **Owner:** [protocol authority](../../../docs/implementation/crates/protocol.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded transport byte stream, negotiated frame limit and session state → validated W1 frame metadata and bounded payload

This file operates inside the protocol boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Parse prefix before allocation using checked lengths and negotiated credit; consume exactly frame boundary, reject unknown critical kind and preserve stream ID separation; codec invoked only on accepted payload.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
MalformedFrame; FrameTooLarge; UnsupportedCriticalKind; CreditExceeded.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Prefix advertising 16 MiB on 1 MiB limit stops before payload allocation; truncated prefix is malformed not a successful empty request.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Bounded frames and exact transport grants (R079)

Reserve accepted bounded length before body allocation. Oversize/incomplete prefix allocates no claimed body; EOF mid-body never dispatches. Release actual decoder-owned allocation on drop.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ConsumeFramePart(parser state, bounded input slice, session limits) → complete frame, need-more, or framing failure.** Validate checked advertised length before reserving the body; release staged bytes on rejection or EOF. Splitting one valid frame after the header yields the same frame as contiguous delivery; declared oversized payload refuses without proportional allocation or partial dispatch.

## Paired interface R089 · O01

[Integration rule O01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o01) · [Counterpart](../../../crates/samueldb-server/src/connection.contract.md).

**O01 producer → server Connection (crates/samueldb-server/src/connection.rs).** From admitted byte slice and bounded parser state, check header and framing limits, accumulate body within lease, and hand over one inert frame or failure; a complete frame means transport shape only. On reject/EOF dispose parser staging before exchange registration. Fixture: split legal frame at header produces one candidate, oversized prefix produces none.

## Implementation acceptance R094-OPS-15

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**WIRE-A03.** For configured maximum body m, header body length m receives exactly m bytes before completion. Header length m+1 fails before body reservation, even when input already contains its first chunk. Feed valid frame as both fragmented and whole input and compare same accepted frame with one handoff. Lease cleanup leaves no parser reservations.

## End-to-end schedule R098-O03-1

[Implementation schedule O03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o03) · [Step 2](../../../crates/samueldb-protocol/src/handshake.contract.md#end-to-end-schedule-r098-o03-2) · [Step 3](../../../crates/samueldb-server/src/admission.contract.md#end-to-end-schedule-r098-o03-3). Documentary acceptance only; not executed.

**O03 · Frame.** For one bounded pre-auth frame, validate header length before reservation, then supply exactly one inert frame after complete payload. Split it across two reads in positive case; in interruption variant send EOF after first slice and free parser staging without dispatch or a ready-session token.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Framing sign-off.** Compare identical admitted bytes under contiguous versus split input using actual parser/dispatcher boundary instrumentation. Inject EOF after header and independently observe no complete frame, no owner dispatch and all staged body reservations retired. Whole-frame successful parse does not certify authenticated session or supported operation.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Receive supported WireHeader/version and bounded resource allowance for staged reads. Validate length before body reservation, consume complete exact frame and hand inert bytes to codec/negotiation; framing never authorizes a Request. Incomplete data, incompatible limit or malformed header causes no route/owner dispatch and no reinterpretation as a weaker frame or transport mode.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** Oversized or malformed header before allocation rejects without owner work; close unqualified connection state through owner policy. EOF mid-payload discards bounded staging and yields no partial frame. Neither branch supplies certified abort for previously dispatched operations on that connection; a later attempt must requalify transport and use existing resolution rules when effect is unknown.

## Master clause reconciliation R120 M29-009

[Pinned master clause M29-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1247-L1247) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m29-009). Reviewed-partial; design only, runtime NotRun.

Future protocol providers may supply transport framing only under an independently qualified bounded profile. Frame completion must not imply authentication, route scope or owner decision, and unsupported mandatory profile behavior refuses before negotiating application work. A compatible framing surface can feed admitted codec selection without hardcoding transport assumptions into exact database values.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional W1 prerequisite; no framing requirement or network inference from direct G1-V. Require approved Safe Rust delivery path and actual split/header-length/truncated EOF negative cases, metered buffers and zero owner dispatch on invalid bytes. If missing, do not advertise W1 or allocate listener work; retain only separately qualified direct behavior.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Protocol may use encoding and resource/type abstractions for bounded headers/body reads, not server/platform/security internals to open listeners or authenticate claims. Give inert complete frames to higher owner. Unknown length/profile or incomplete frame refuses before routing without drawing a conclusion about operations already admitted elsewhere.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**W1 frame worksheet.** Use registered W1 golden fixture encoded independently and match contiguous versus fragmented body under same authorized transport descriptor and finite frame ceiling. EOF immediately before expected end and declared bound one byte too large both yield no complete frame; capture pre-auth reservation/watermark and actual application dispatch count from separate owners. Model stream evidence is not TLS qualification.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-005

**W1 frame bound.**

- **Input and exact expected result:** For an admitted W1 fixture whose numeric payload serializes to p octets (known independently), exact payload allowance p admits the same complete frame across contiguous and split read. Serialized frame charge later uses p+20 octets, not p.
- **Scope, failure and reviewer evidence:** At p-1 payload allowance refuse body before its declared reservation; truncation retains no incomplete owner request. Record actual allocation/dispatch counters and exact fixture serialized length separately from negotiated credit.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R112 | Review section |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R122 | Review section |
| Observability | L57: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-68336CB6957D9AB61E2E-9E73E878F3 | 14 | requirement_group |
| REQ-68336CB6957D9AB61E2E-53D0C7ED15 | 19 | requirement_group |
| TEST-68336CB6957D9AB61E2E-2B1D6194EB | 24 | evidence_group |
| TEST-68336CB6957D9AB61E2E-6637840178 | 57 | evidence_group |
| TEST-68336CB6957D9AB61E2E-616AA0FBA3 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: **ConsumeFramePart(parser state, bounded input slice, session limits) → complete frame, need-more, or framing failure.** Validate checked advertised length before reserving the body; release staged bytes on rejection or EOF. Splitting one valid frame after the header yields the same frame as contiguous delivery; declared oversized payload refuses without proportional allocation or partial dispatch. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Parse prefix before allocation using checked lengths and negotiated credit; consume exactly frame boundary, reject unknown critical kind and preserve stream ID separation; codec invoked only on accepted payload.; existing IDs REQ-68336CB6957D9AB61E2E-9E73E878F3, REQ-68336CB6957D9AB61E2E-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R127; L92: **Dependency/authority guard:** Protocol may use encoding and resource/type abstractions for bounded headers/body reads, not server/platform/security internals to open listeners or authenticate claims. Give inert complete frames to higher owner. Unknown length/profile or incomplete frame refuses before routing without drawing a conclusion about operations already admitted elsewhere.; existing IDs TEST-68336CB6957D9AB61E2E-616AA0FBA3 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R112; L74: **Failure decisions:** Oversized or malformed header before allocation rejects without owner work; close unqualified connection state through owner policy. EOF mid-payload discards bounded staging and yields no partial frame. Neither branch supplies certified abort for previously dispatched operations on that connection; a later attempt must requalify transport and use existing resolution rules when effect is unknown. | Review applicability and completeness |
| Acceptance evidence | L94–99, Implementation evidence packet R132; L98: **W1 frame worksheet.** Use registered W1 golden fixture encoded independently and match contiguous versus fragmented body under same authorized transport descriptor and finite frame ceiling. EOF immediately before expected end and declared bound one byte too large both yield no complete frame; capture pre-auth reservation/watermark and actual application dispatch count from separate owners. Model stream evidence is not TLS qualification.; existing IDs TEST-68336CB6957D9AB61E2E-616AA0FBA3 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-68336CB6957D9AB61E2E-9E73E878F3, REQ-68336CB6957D9AB61E2E-53D0C7ED15 and existing verification identifiers TEST-68336CB6957D9AB61E2E-616AA0FBA3 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Incremental W1 transport chunks plus an admitted negotiated limit enter prefix/payload state; only one complete validated frame and its charged bounded payload may enter the registered codec. Framing owns byte boundaries; transaction authority owns durable disposition.

Related controlling paths: [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [protocol.md](../../../docs/implementation/crates/protocol.md).


**REQ-68336CB6957D9AB61E2E-R152-01.** MUST retain an incomplete prefix or admitted payload across chunk boundaries without allocating from an unvalidated length or debiting the same declared payload twice.

**TEST-68336CB6957D9AB61E2E-R152-01 (NotRun; verifies REQ-68336CB6957D9AB61E2E-R152-01).** NotRun: split an otherwise valid W1 prefix at every byte boundary, then deliver the payload in two chunks; compare decoded frame and debit with unsplit delivery.

**REQ-68336CB6957D9AB61E2E-R152-02.** MUST refuse a truncated admitted frame as incomplete/malformed according to lifecycle and never interpret subsequent trailing bytes as a fresh accepted frame to salvage the stream.

**TEST-68336CB6957D9AB61E2E-R152-02 (NotRun; verifies REQ-68336CB6957D9AB61E2E-R152-02).** NotRun: deliver an admitted payload missing its last byte, close the stream, and assert zero complete-frame callbacks and no clean terminal marker.

**Applicability:** Applies to bounded W1 framing only; exact tags and encoding revisions are inherited, not introduced here.

**Open before D4:** A specific activated buffer implementation, configured budgets and measured cancellation/cleanup behavior require runtime qualification.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

For W1 prefix 20 bytes, accumulate incrementally, validate magic/version/kind/flags and u32 payload size before acquiring body entitlement. Checked total serialized charge uses 20+payload length and native conversions. EOF with retained prefix or payload bytes yields framing failure and releases staging; adjacent frame starts only after exact prior payload extent.

Readiness: targeted design refinement only. Exact selected wire codec/message registry, grant-accounting type and transport-fragment qualification remain open. No activation or implementation conformance is claimed.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

**REQ-68336CB6957D9AB61E2E-R193-01.** Framing MUST distinguish cap on advertised payload from full-frame credit and reject EOF truncation without partial dispatch.

**TEST-68336CB6957D9AB61E2E-R193-01 (NotRun; verifies REQ-68336CB6957D9AB61E2E-R193-01).** With payload cap 12, valid 12-byte payload frame costs 32 frame octets. Give 31 output credit or truncate input by one; no partial data send/dispatch; valid contiguous or split frame identical.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact selected wire codec/message registry, grant-accounting type and transport-fragment qualification remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

For W1-INERT0, InspectExactFrame examines only one immutable already-admitted outer extent and returns an exact borrowed payload plus structural WireHeader. No incremental parser, payload decode, external I/O, dynamic allocation or copy. Charge one extent-inspection work step before obtaining size; if <20 InvalidValue, otherwise charge all 20 header-byte steps before accessing header. Decode raw header once from exact indexes and big-endian integers: magic 0..4, major 4, kind 5, flags 6..8, payload length 8..12, correlation 12..20. Check magic, selected synthetic major, admitted narrow synthetic kind set (Hello 01 or Chosen 02), zero flags, checked u64 total 20+advertised u32 length, exact equality to actual outer extent, then payload cap. Fixed precedence from qualification contract; no body read, no leading/trailing salvage, no semantic CV1 claim. Return borrowed [20..actual_extent] only after all checks; checked native conversions. Cap 3 accepts exact 23-byte fixture despite full frame 23; same fixture cap 2 refuses ResourceExhausted; same declared length with extra byte refuses InvalidValue before cap. Short input and header-grant failure never inspect unavailable bytes. Work consumption never refunded as held capacity; no payload-sized reserve because caller retains backing.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [message.contract.md](message.contract.md) · [error.contract.md](error.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md).

**REQ-68336CB6957D9AB61E2E-R194-01.** Framing MUST inspect only the charged original header and exact outer extent, with checked arithmetic, fixed rejection precedence and unchanged borrowed payload.

**TEST-68336CB6957D9AB61E2E-R194-01 (NotRun; verifies REQ-68336CB6957D9AB61E2E-R194-01).** WI-01–03,06: independently read byte indexes and check expected raw correlation 0x0102030405060708, payload [61,62,63], work 21, short/extra/multifault/cap failures and u32 max total 4294967315 without allocating large payload.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-protocol/src/framing.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): W1-INERT0. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-68336CB6957D9AB61E2E-R195-01.** Preserve the approved role boundary for W1-INERT0; do not use its documented handoff to widen the component or assert execution.

**TEST-68336CB6957D9AB61E2E-R195-01 (NotRun; verifies REQ-68336CB6957D9AB61E2E-R195-01).** RV195-APPROVAL-framing.contract.md: verify this exact role against Rev194 scope membership W1-INERT0; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Reuse exact W1 structural header/length check for Hello 0x01 only; charged 20 bytes and exact extent, payload cap before Encoding helper. Encoder writes fixed BE prefix with computed u32 payload length after complete preflight and no write on failure.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [codec.contract.md](codec.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-68336CB6957D9AB61E2E-R196-01.** Hello framing MUST not accept Chosen/other kind or truncated/trailing frame and must retain unchanged existing W1 prefix format.

**TEST-68336CB6957D9AB61E2E-R196-01 (NotRun; verifies REQ-68336CB6957D9AB61E2E-R196-01).** HC0-01/03: exact 20-byte header + checked payload; changed kind/major unsupported and appended byte invalid.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 233 selected local implementation candidate

REQ-68336CB6957D9AB61E2E-R233-01: Check 1 extent unit then all 20 header bytes before reading; magic, major, kind, flags, checked exact total length then cap. No payload observation or allocation.

TEST-68336CB6957D9AB61E2E-R233-01: WI-01/02/03/06: golden 21-work borrowed input, malformed prefix precedence, truncation/trailing, cap/undergrant and maximum u32 length. Exact local native test and graph outputs are recorded separately; no hosted, real network or broader protocol capability claimed. W1-HELLO-CODEC0 remains held pending its own exact Encoding helper graph.


## Revision 235 local fixture source and selected workspace candidate

REQ-68336CB6957D9AB61E2E-R235-01: Shared outer extent checker with narrow Hello-only kind route preserving earliest magic/version/kind/flags/length/cap failure. Header fixed infallible fill after complete preflight under codec; original INERT two kinds unchanged.

TEST-68336CB6957D9AB61E2E-R235-01: HC0 unknown kind precedence and exact full golden; WI-01–06 prior profiles separately rerun. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
