---
document_id: "SDB-DOC-124B099F7A4F6C13225A"
title: "Rust contract: crates/samueldb-protocol/src/codec.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/src/codec.rs"
contract_level: 4
design_path: "crates/samueldb-protocol/src/codec.contract.md"
implementation_path: "crates/samueldb-protocol/src/codec.rs"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-124B099F7A4F6C13225A-813FFB0E44","REQ-124B099F7A4F6C13225A-6D2BA34116","REQ-124B099F7A4F6C13225A-R154-01","REQ-124B099F7A4F6C13225A-R154-02","REQ-124B099F7A4F6C13225A-R193-01","REQ-124B099F7A4F6C13225A-R196-01","REQ-124B099F7A4F6C13225A-R197-01","REQ-124B099F7A4F6C13225A-R235-01"]
test_ids: ["TEST-124B099F7A4F6C13225A-A2E94225D0","TEST-124B099F7A4F6C13225A-4F0E64211D","TEST-124B099F7A4F6C13225A-8FD252933C","TEST-124B099F7A4F6C13225A-R154-01","TEST-124B099F7A4F6C13225A-R154-02","TEST-124B099F7A4F6C13225A-R193-01","TEST-124B099F7A4F6C13225A-R196-01","TEST-124B099F7A4F6C13225A-R197-01","TEST-124B099F7A4F6C13225A-R235-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "d1c62d75ea2b5653959e2a3b9807974ef3e01fa7c062c39709daf60002263200"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a55d342e9b9530f962033453dff88e3932554e15efd98a1a34c3ae819b09d903"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-124B099F7A4F6C13225A-813FFB0E44","REQ-124B099F7A4F6C13225A-6D2BA34116"],"dependency":["TEST-124B099F7A4F6C13225A-8FD252933C"],"verification":["TEST-124B099F7A4F6C13225A-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-124B099F7A4F6C13225A-R154-01","test":"TEST-124B099F7A4F6C13225A-R154-01","status":"NotRun"},{"requirement":"REQ-124B099F7A4F6C13225A-R154-02","test":"TEST-124B099F7A4F6C13225A-R154-02","status":"NotRun"},{"requirement":"REQ-124B099F7A4F6C13225A-R193-01","test":"TEST-124B099F7A4F6C13225A-R193-01","status":"NotRun"},{"requirement":"REQ-124B099F7A4F6C13225A-R196-01","test":"TEST-124B099F7A4F6C13225A-R196-01","status":"NotRun"},{"requirement":"REQ-124B099F7A4F6C13225A-R197-01","test":"TEST-124B099F7A4F6C13225A-R197-01","status":"NotRun"},{"requirement":"REQ-124B099F7A4F6C13225A-R235-01","test":"TEST-124B099F7A4F6C13225A-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact W1 per-kind field registry and qualified encoder/decoder closure remain open."}
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
approved_design_scopes: ["W1-HELLO-CODEC0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-protocol/src/codec.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-protocol/src/codec.rs` · **Owner:** [protocol authority](../../../docs/implementation/crates/protocol.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated frame kind/schema version and typed CV1 values → lossless wire envelope or typed decode failure

This file operates inside the protocol boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use declared canonical types and bounded decoder, keep unknown required semantics unsupported, encode tagged exact large values and structured terminal/error states; no host float round-trip for exact fields.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
MalformedValue; TypeMismatch; UnsupportedVersion; EncodingBudgetExpired.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** 9007199254740993 and 12.30 retain value and scale; unsupported required tag cannot be silently dropped.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Bounded frames and exact transport grants (R079)

Charge encoded bytes independently from logical decoded items, depth and aggregate work. Budget before materializing each nested value; no partially authenticated decode output on resource refusal.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**DecodeEnvelope(validated kind/version, bounded immutable payload) → typed inert envelope or codec failure.** Admit size/work, decode exactly once using declared schema, require end-of-payload, then return. A tagged exact integer 9007199254740993 round-trips; append one extra payload octet and get malformed input before dispatch, not a valid prefix.

## Paired interface R090 · D06

[Integration rule D06](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d06) · [Counterpart](../../../crates/samueldb-protocol/src/message.contract.md).

**D06 producer → Protocol Message (crates/samueldb-protocol/src/message.rs).** Produce inert exact typed envelope after bounded decode of the negotiated schema and verified payload end; invalid trailing bytes release decoder scratch before any route. Preservation of integer 9007199254740993 proves representation only, not permission.

## Implementation acceptance R094-OPS-13

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**WIRE-A01.** Decode a single canonical typed exact integer 9007199254740993; reencode identical authorized payload under same qualified codec. Append one unconsumed byte: decoder yields no accepted envelope. Check bounded scratch returns to baseline on both and no dispatch occurs during codec stage.

## End-to-end schedule R100-O03-1

[Implementation schedule O03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o03) · [Step 2](../../../crates/samueldb-protocol/src/error.contract.md#end-to-end-schedule-r100-o03-2) · [Step 3](../../../crates/samueldb-error/src/result.contract.md#end-to-end-schedule-r100-o03-3). Documentary acceptance only; not executed.

**O03 · Decode.** For an optional qualified W1 fixture a bounded exact payload yields one inert typed envelope; inject a trailing octet and require codec refusal before dispatch. Close local parsing state without treating malformed application bytes as a transaction outcome.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Codec signoff.** Bind fixture codec identity and byte ceiling; compare actual decoder result against independent canonical literal expectation (integer 9007199254740993). Run a valid-prefix-plus-one-extra-byte control and require refusal before message dispatch with accounting reset. Parser round-trip using the same implementation is not sole correctness evidence.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Take bounded representation and supported schema/kind from the selected framing/negotiation boundary, use encoding's canonical decoder to produce inert typed Request data, and hand it only to the protocol/session path for scope checks. Missing required semantic representation or incomplete decode blocks dispatch; the codec neither constructs an authenticated session nor falls back to approximate values.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Noncanonical/unsupported required payload or trailing octet refuses before admitted dispatch; tear down partial decode without treating a valid prefix as whole frame. Correct decoded envelope with no current session remains inert, not ready. Retry only using explicitly qualified encoding and distinct authenticated envelope path; never round/coerce exact numeric values.

## Master clause reconciliation R119 M20-017

[Pinned master clause M20-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1071-L1071) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m20-017). Reviewed-partial; design only, runtime NotRun.

Canonical decoding verifies bounded representational integrity only: require version-compatible fields, exact typed forms and complete payload before handing inert data to semantic/authority checks. A canonical value from wrong session or wrong custody context remains inadmissible. Do not treat canonical-byte equality as authentication or proof of durable record commit.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** W1 typed envelope projection needs separate exact wire values and protocol-stage admission evidence; first G1-V canonical/local value semantics do not attest wire interoperability. Test split handling via framing and qualified codec canonical values, plus extra/malformed bytes as no-dispatch controls. Otherwise disable W1 adapter and never coerce exact numbers or issue provisional wire success.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Protocol can consume encoding/types/resource for canonical parsing, not server, security or transaction internals to authenticate input or decide effects. Return inert bounded typed evidence only to owner admission. Missing required representation or canonicality refuses decoding and cannot be repaired via scope bypass or host numeric coercion.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**W1 exact envelope worksheet.** Round-trip independently specified supported encoded value with exact wide integer 9007199254740993 and compare canonical payload, identity and approved result shape. Append invalid trailing byte or use unsupported required kind/version; decode refuses before owner dispatch and no partial scope is inferred. Record qualified schema/codec version and separate dispatcher counters, avoiding a self-round-trip as sole oracle.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-004

**W1 int exact.**

- **Input and exact expected result:** Separately qualified W1 codec carries Integer 9007199254740993 exactly; compare independently against original typed decimal digits, not binary64 9007199254740992. Decimal/rational inputs retain distinct tags.
- **Scope, failure and reviewer evidence:** Complete canonical decode and bounded depth/length checks precede use. Unknown required schema or trailing byte means inert frame refusal and no dispatch; record offered codec, exact-value comparison and reader buffer retirement.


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
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-protocol/src/codec.rs | Review section |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-124B099F7A4F6C13225A-813FFB0E44 | 12 | requirement_group |
| REQ-124B099F7A4F6C13225A-6D2BA34116 | 17 | requirement_group |
| TEST-124B099F7A4F6C13225A-A2E94225D0 | 22 | evidence_group |
| TEST-124B099F7A4F6C13225A-4F0E64211D | 55 | evidence_group |
| TEST-124B099F7A4F6C13225A-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: **DecodeEnvelope(validated kind/version, bounded immutable payload) → typed inert envelope or codec failure.** Admit size/work, decode exactly once using declared schema, require end-of-payload, then return. A tagged exact integer 9007199254740993 round-trips; append one extra payload octet and get malformed input before dispatch, not a valid prefix. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use declared canonical types and bounded decoder, keep unknown required semantics unsupported, encode tagged exact large values and structured terminal/error states; no host float round-trip for exact fields.; existing IDs REQ-124B099F7A4F6C13225A-813FFB0E44, REQ-124B099F7A4F6C13225A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: **Dependency guard:** Protocol can consume encoding/types/resource for canonical parsing, not server, security or transaction internals to authenticate input or decide effects. Return inert bounded typed evidence only to owner admission. Missing required representation or canonicality refuses decoding and cannot be repaired via scope bypass or host numeric coercion.; existing IDs TEST-124B099F7A4F6C13225A-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: **Failure decisions:** Noncanonical/unsupported required payload or trailing octet refuses before admitted dispatch; tear down partial decode without treating a valid prefix as whole frame. Correct decoded envelope with no current session remains inert, not ready. Retry only using explicitly qualified encoding and distinct authenticated envelope path; never round/coerce exact numeric values. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R132; L96: **W1 exact envelope worksheet.** Round-trip independently specified supported encoded value with exact wide integer 9007199254740993 and compare canonical payload, identity and approved result shape. Append invalid trailing byte or use unsupported required kind/version; decode refuses before owner dispatch and no partial scope is inferred. Record qualified schema/codec version and separate dispatcher counters, avoiding a self-round-trip as sole oracle.; existing IDs TEST-124B099F7A4F6C13225A-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-124B099F7A4F6C13225A-813FFB0E44, REQ-124B099F7A4F6C13225A-6D2BA34116 and existing verification identifiers TEST-124B099F7A4F6C13225A-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Validated frame kind and agreed version carry canonical typed values and structured status.

Controlling and related design paths: [protocol.md](../../../docs/implementation/crates/protocol.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

### Normative behaviour and paired acceptance

**REQ-124B099F7A4F6C13225A-R154-01.** MUST decode exact numeric values without host floating point conversion and preserve required decimal scale

**TEST-124B099F7A4F6C13225A-R154-01 (NotRun; verifies REQ-124B099F7A4F6C13225A-R154-01).** NotRun: round trip integer 9007199254740995 and decimal coefficient 12300 scale 3; compare exact canonical values

**REQ-124B099F7A4F6C13225A-R154-02.** MUST refuse required unknown value tag or malformed nested payload rather than skip bytes and return partial ordinary result

**TEST-124B099F7A4F6C13225A-R154-02 (NotRun; verifies REQ-124B099F7A4F6C13225A-R154-02).** NotRun: inject unknown required tag into nested value alongside valid sibling; assert typed decode failure and no complete payload emitted

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Consume bounded exact frame payload under selected edition and message schema; decoder must reject trailing bytes, duplicated map keys and unsupported required fields before returning inert envelope. CV1 numeric exactness belongs to encoding owner; no fallback double or parser reparse. Decoder owns temporary arena and releases on any rejection.

Readiness: targeted design refinement only. Exact W1 per-kind field registry and qualified encoder/decoder closure remain open. No activation or implementation conformance is claimed.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

**REQ-124B099F7A4F6C13225A-R193-01.** Wire codec MUST not dispatch successfully decoded prefix when exact envelope has remaining bytes or invalid field representation.

**TEST-124B099F7A4F6C13225A-R193-01 (NotRun; verifies REQ-124B099F7A4F6C13225A-R193-01).** Use exact CV1 integer 9007199254740993 in registered request shape then append one trailing octet and separately duplicate a required map key; both refuse without route selection, valid original retains exact integer.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact W1 per-kind field registry and qualified encoder/decoder closure remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

W1-HELLO-CODEC0 consumes complete structural Hello frame admitted by protocol framing and passes exact CV1 body to Encoding cv1-hello-map0-reference helper. Consume immutable checked MapView only, map exact literal key set to fixed 6-entry private slot set, track required-mask, interpret version sequence pair via owner metadata Integer reader and checked schema widths, max_frame u32, feature list Text sequence views and optional name. Validate typed schema and required/disjoint ordered features after full structural verification; no partial offer returned; no raw CV1 parser in this module. Read/inspect work and second passes use shared Resource grant. Encoder marshals already valid typed inert offer to ordered literal key/value descriptors, exact sizing and complete grant, private caller buffer only; reuse Encoding map/primitive/sequence writer, header through framing. Return exact complete header+payload extent after fill. No variable-length allocation or protocol authentication/negotiation, no response generation. Output original borrowed values and typed metadata but no capability token. Exact candidate field schema, stage precedence and HC0 vectors in independent qualification anchor.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [composite_encoding.contract.md](../../samueldb-encoding/src/composite_encoding.contract.md) · [decoder.contract.md](../../samueldb-encoding/src/decoder.contract.md) · [encoder.contract.md](../../samueldb-encoding/src/encoder.contract.md) · [lib.contract.md](lib.contract.md) · [codec.contract.md](codec.contract.md) · [framing.contract.md](framing.contract.md) · [message.contract.md](message.contract.md) · [error.contract.md](error.contract.md).

**REQ-124B099F7A4F6C13225A-R196-01.** Codec MUST preserve exact inert typed Hello and canonical bytes without reimplementing CV1 primitive parsing, accepting unknown fields, or returning partial payload.

**TEST-124B099F7A4F6C13225A-R196-01 (NotRun; verifies REQ-124B099F7A4F6C13225A-R196-01).** HC0-01/03/04: roundtrip exact fixture including required/optional list and range; missing/duplicate/out-of-range and work exhaustion refused, invalid encode leaves caller canary unchanged.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-protocol/src/codec.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): W1-HELLO-CODEC0. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-124B099F7A4F6C13225A-R197-01.** Preserve exact approved role crates/samueldb-protocol/src/codec.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-124B099F7A4F6C13225A-R197-01 (NotRun; verifies REQ-124B099F7A4F6C13225A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-protocol/src/codec.contract.md membership and scope W1-HELLO-CODEC0 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-124B099F7A4F6C13225A-R235-01: Exact W1 typed Hello frame with borrowed values validated by selected Encoding structural owner; Protocol owns literal fields, required mask, version intervals, sorted unique disjoint feature strings and name cap. Preflight complete destination and work before Encoding payload fill and fixed header copy. No actual session/negotiation.

TEST-124B099F7A4F6C13225A-R235-01: HC0 positive independent 162-byte literal golden and reencoding, empty/absent name, semantic malformed map, undergrant and output canary. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
