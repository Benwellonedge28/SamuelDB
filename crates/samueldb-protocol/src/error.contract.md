---
document_id: "SDB-DOC-561AE4F71A3BF644EC82"
title: "Rust contract: crates/samueldb-protocol/src/error.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/src/error.rs"
contract_level: 4
design_path: "crates/samueldb-protocol/src/error.contract.md"
implementation_path: "crates/samueldb-protocol/src/error.rs"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-561AE4F71A3BF644EC82-813FFB0E44","REQ-561AE4F71A3BF644EC82-6D2BA34116","REQ-561AE4F71A3BF644EC82-R154-01","REQ-561AE4F71A3BF644EC82-R154-02","REQ-561AE4F71A3BF644EC82-R193-01","REQ-561AE4F71A3BF644EC82-R194-01","REQ-561AE4F71A3BF644EC82-R195-01","REQ-561AE4F71A3BF644EC82-R196-01","REQ-561AE4F71A3BF644EC82-R233-01"]
test_ids: ["TEST-561AE4F71A3BF644EC82-A2E94225D0","TEST-561AE4F71A3BF644EC82-E56B962EE5","TEST-561AE4F71A3BF644EC82-D309996E76","TEST-561AE4F71A3BF644EC82-R154-01","TEST-561AE4F71A3BF644EC82-R154-02","TEST-561AE4F71A3BF644EC82-R193-01","TEST-561AE4F71A3BF644EC82-R194-01","TEST-561AE4F71A3BF644EC82-R195-01","TEST-561AE4F71A3BF644EC82-R196-01","TEST-561AE4F71A3BF644EC82-R233-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "b4229ad0185723c4648c33cd759ae094674052757cbed7977197d2d5456eb15e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "431499f2c438f252ebc5dfde6bf96e61a0eb83d941a7c2c17e6d29c72d079b37"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-561AE4F71A3BF644EC82-813FFB0E44","REQ-561AE4F71A3BF644EC82-6D2BA34116"],"dependency":["TEST-561AE4F71A3BF644EC82-D309996E76"],"verification":["TEST-561AE4F71A3BF644EC82-D309996E76"]}}
paired_requirement_tests: [{"requirement":"REQ-561AE4F71A3BF644EC82-R154-01","test":"TEST-561AE4F71A3BF644EC82-R154-01","status":"NotRun"},{"requirement":"REQ-561AE4F71A3BF644EC82-R154-02","test":"TEST-561AE4F71A3BF644EC82-R154-02","status":"NotRun"},{"requirement":"REQ-561AE4F71A3BF644EC82-R193-01","test":"TEST-561AE4F71A3BF644EC82-R193-01","status":"NotRun"},{"requirement":"REQ-561AE4F71A3BF644EC82-R194-01","test":"TEST-561AE4F71A3BF644EC82-R194-01","status":"NotRun"},{"requirement":"REQ-561AE4F71A3BF644EC82-R195-01","test":"TEST-561AE4F71A3BF644EC82-R195-01","status":"NotRun"},{"requirement":"REQ-561AE4F71A3BF644EC82-R196-01","test":"TEST-561AE4F71A3BF644EC82-R196-01","status":"NotRun"},{"requirement":"REQ-561AE4F71A3BF644EC82-R233-01","test":"TEST-561AE4F71A3BF644EC82-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact versioned error code/schema mapping and masking policy remain open."}
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
approved_design_scopes: ["W1-INERT0: D4 scoped; runtime NotRun"]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Rust contract: crates/samueldb-protocol/src/error.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-protocol/src/error.rs` · **Owner:** [protocol authority](../../../docs/implementation/crates/protocol.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Internal typed classification, context sensitivity and scoped receipt metadata → safe public error or terminal mapping

This file operates inside the protocol boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate definitely failed, denied, unsupported and unknown outcome; omit private identifiers and do not turn transport reset or cancellation into proof of abort. Preserve resolution token only when scope approved.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyMasked; UnknownOutcome; Unsupported; RetryAdviceUnavailable.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Map transport loss after commit to UnknownOutcome and authorized resolve token; unentitled caller gets masked response regardless of receipt existence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact carrier projection and advisory metadata (R077)

At the scoped exact carrier admission boundary distinguish incompatible required projection from runtime unrepresentable read output using registered error mapping. Neither case becomes NULL, omitted required metadata or partial ordinary success. Error envelopes do not carry raw protected values.

## Bounded frames and exact transport grants (R079)

Resource errors return qualified public class, not remaining quota or other tenant activity. If optional detail encoding fails, bounded minimal scoped terminal preserves the original category and does not upgrade retry advice.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ProjectProtocolError(known stage, existing owner evidence, exposure rules) → bounded typed response or silence.** Determine stage before choosing exposure; strip uncontrolled detail. A known malformed pre-admission shape can return its versioned category; a masked scoped refusal with a guessed identifier does not echo it or create a terminal decision.

## Paired interface R091 · K02

[Integration rule K02](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k02) · [Counterpart](../../../crates/samueldb-client/src/error.contract.md).

**K02 producer → Client Error (crates/samueldb-client/src/error.rs).** Project inert ScopedErrorEvidence from exact registered error class and observed execution phase, including resolution advice only where authorised. Do not copy uncontrolled details. Connection closure before terminal evidence produces no fabricated abort; release private exception buffers.

## Implementation acceptance R097-OPS-17

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D17.** Generate a bounded pre-admission malformed-category response under a negotiated supported error profile; no operation receipt appears. For scope-hidden identifiers, repeat with two distinct guessed strings and verify projected response does not echo or expose existence. Post-dispatch response loss does not become abort just because the same error class fits local transport.

## End-to-end schedule R100-O03-2

[Implementation schedule O03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o03) · [Step 1](../../../crates/samueldb-protocol/src/codec.contract.md#end-to-end-schedule-r100-o03-1) · [Step 3](../../../crates/samueldb-error/src/result.contract.md#end-to-end-schedule-r100-o03-3). Documentary acceptance only; not executed.

**O03 · Classify.** Project a supported bounded pre-admission malformed status, with nondisclosing scope category where needed. If identical connection-loss symptom follows earlier admitted execution, absence of a receipt is unresolved and cannot be represented as certified malformed/no effect. Drop raw bytes from diagnostic path.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Wire error sign-off.** Independently instrument scope-aware admission and capture raw authorized error bytes for a pre-admission malformed fixture and a closely matching post-dispatch transport symptom. Only first can attest noneffect; latter remains unresolved without owner evidence. Confirm no guessed target or credential echoes and no synthesized authoritative receipt.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Map bounded typed stage/status through existing registered EncodedStatus projection only after supplied owner evidence and audience restrictions. Codec/parser refusal can attest no dispatch only where actually known; a post-dispatch wire error is not canonical decision evidence. Unsupported projection, dark scope or untrusted text cannot create a receipt or permission to retry.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Bounded pre-dispatch malformed/refused status may attest no operation entered only where admission evidence establishes it. After dispatch, failed response delivery or unprojectable owner error may leave client unresolved; dispose frame resources and never send an invented definitive status. Retry supported scoped projection/lookup under original identity, not new effect because current error schema failed.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/197-scope-preserving-cli-rest.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Error projection may expose existing scoped category and allowed retry advice, never hidden source context or broader authorization. Fieldwise status mapping must distinguish exact authority disposition from output/delivery failure. If receiver cannot represent the result or verified resolution reference under the qualified tuple, refuse that projection rather than drop the distinction or suggest a fresh operation.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional W1 versioned error projection is separate from local G1-V categories. Prove wrong-scope nondisclosure and distinction of no-dispatch vs unresolved post-effect against admitted session/owner. Until verified disable incompatible route or preserve governed unresolved/error, never issue a false abort or fallback advice; repeat independent mapping tests on schema/version change.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Use permitted protocol encoding/type/core/resource/error seams to project inert EncodedStatus from checked externally supplied phase/disposition. Never add server, security or transaction dependency to adjudicate operation authority. Unknown exact outcome stays unresolved; unknown projection/refusal cannot produce false terminal code or automatically retry.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**W1 failure projection worksheet.** Use valid negotiated projection for bounded pre-admission malformed input and compare actual EncodedStatus against independent registered class oracle. For admitted operation with interrupted response, same transport failure cannot assert known abort; check governing owner status independently. Negative hidden-target fixture yields no existence details. Review retains stage and byte-shape evidence plus no-authority-rewrite count.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L33: literal candidate | Review context |
| Determinism | L69: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-protocol/src/error.rs | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | L33: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-561AE4F71A3BF644EC82-813FFB0E44 | 12 | requirement_group |
| REQ-561AE4F71A3BF644EC82-6D2BA34116 | 17 | requirement_group |
| TEST-561AE4F71A3BF644EC82-A2E94225D0 | 22 | evidence_group |
| TEST-561AE4F71A3BF644EC82-E56B962EE5 | 59 | evidence_group |
| TEST-561AE4F71A3BF644EC82-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: **ProjectProtocolError(known stage, existing owner evidence, exposure rules) → bounded typed response or silence.** Determine stage before choosing exposure; strip uncontrolled detail. A known malformed pre-admission shape can return its versioned category; a masked scoped refusal with a guessed identifier does not echo it or create a terminal decision. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate definitely failed, denied, unsupported and unknown outcome; omit private identifiers and do not turn transport reset or cancellation into proof of abort. Preserve resolution token only when scope approved.; existing IDs REQ-561AE4F71A3BF644EC82-813FFB0E44, REQ-561AE4F71A3BF644EC82-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R129; L94: **Dependency/authority guard:** Use permitted protocol encoding/type/core/resource/error seams to project inert EncodedStatus from checked externally supplied phase/disposition. Never add server, security or transaction dependency to adjudicate operation authority. Unknown exact outcome stays unresolved; unknown projection/refusal cannot produce false terminal code or automatically retry.; existing IDs TEST-561AE4F71A3BF644EC82-D309996E76 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: **Failure decisions:** Bounded pre-dispatch malformed/refused status may attest no operation entered only where admission evidence establishes it. After dispatch, failed response delivery or unprojectable owner error may leave client unresolved; dispose frame resources and never send an invented definitive status. Retry supported scoped projection/lookup under original identity, not new effect because current error schema failed. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R133; L100: **W1 failure projection worksheet.** Use valid negotiated projection for bounded pre-admission malformed input and compare actual EncodedStatus against independent registered class oracle. For admitted operation with interrupted response, same transport failure cannot assert known abort; check governing owner status independently. Negative hidden-target fixture yields no existence details. Review retains stage and byte-shape evidence plus no-authority-rewrite count.; existing IDs TEST-561AE4F71A3BF644EC82-D309996E76 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-561AE4F71A3BF644EC82-813FFB0E44, REQ-561AE4F71A3BF644EC82-6D2BA34116 and existing verification identifiers TEST-561AE4F71A3BF644EC82-D309996E76 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Protocol public safe status mapping from internal classification and authorized receipt metadata.

Controlling and related design paths: [protocol.md](../../../docs/implementation/crates/protocol.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-561AE4F71A3BF644EC82-R154-01.** MUST separate transport reset, definitive failure and durable receipt status without inferring rollback from closed socket

**TEST-561AE4F71A3BF644EC82-R154-01 (NotRun; verifies REQ-561AE4F71A3BF644EC82-R154-01).** NotRun: map reset after dispatch but before verified decision and compare with authoritative abort; assert distinct terminal codes

**REQ-561AE4F71A3BF644EC82-R154-02.** MUST include resolution reference only in approved matching scope and preserve nondisclosing response for foreign scope

**TEST-561AE4F71A3BF644EC82-R154-02 (NotRun; verifies REQ-561AE4F71A3BF644EC82-R154-02).** NotRun: encode same underlying receipt lookup for two unauthorized caller IDs and assert no material or existence disclosure

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Determine safe disposition from registered versioned owner error and known admission phase, not free-form remote text. Before authenticated session only pre-auth safe categories; after owner handoff preserve known or unknown outcome and independent disclosure. Unknown error code cannot authorize automatic retry.

Readiness: targeted design refinement only. Exact versioned error code/schema mapping and masking policy remain open. No activation or implementation conformance is claimed.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

**REQ-561AE4F71A3BF644EC82-R193-01.** Protocol projection MUST preserve indeterminate outcomes without inventing known-abort or leaking received untrusted payload.

**TEST-561AE4F71A3BF644EC82-R193-01 (NotRun; verifies REQ-561AE4F71A3BF644EC82-R193-01).** Inject unknown numeric error code containing confidential-looking detail after owner submitted request; peer receives only permitted refusal/unknown category, no raw detail or new retry key.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact versioned error code/schema mapping and masking policy remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

In the independent W1-INERT0 fixture cell only existing native Error owner categories are returned; no serialized W1 error registry, new numeric codes, authentication or commit advice. Structural deterministic stage order: resource grant and extent inspection step, short known extent refusal before any header hold/read, full header work charge for complete header, then magic, selected major, narrow kind, flags, exact extent, cap. InvalidValue for proved malformed magic, flags, nonexact extent or malformed fixture offer shape; Unsupported for foreign synthetic major/nonselected kind/no eligible complete typed bundle; ResourceExhausted for work or bounded payload cap after reached structural proof. No raw payload, feature tokens or caller-provided error text in diagnosis. Resource owner's preexisting admission/cancellation errors propagate with no frame-byte reads; no inferred validity or mutation outcome. No local fault overrides reached terminal owner facts elsewhere. All these outcomes belong to local in-process fixture operations only; never render an on-wire Error envelope or retry advice from this projection.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [framing.contract.md](framing.contract.md) · [negotiation.contract.md](negotiation.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md).

**REQ-561AE4F71A3BF644EC82-R194-01.** The local fixture error projection MUST preserve reached structural/selection disposition and never interpret failure as session, transaction or wire outcome.

**TEST-561AE4F71A3BF644EC82-R194-01 (NotRun; verifies REQ-561AE4F71A3BF644EC82-R194-01).** WI-03,05: wrong magic and major chooses InvalidValue, valid magic wrong major and nonzero flags chooses Unsupported, no charged header work chooses ResourceExhausted without inspecting header, and no eligible row chooses Unsupported only after complete valid scan.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-protocol/src/error.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): W1-INERT0. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-561AE4F71A3BF644EC82-R195-01.** Preserve the approved role boundary for W1-INERT0; do not use its documented handoff to widen the component or assert execution.

**TEST-561AE4F71A3BF644EC82-R195-01 (NotRun; verifies REQ-561AE4F71A3BF644EC82-R195-01).** RV195-APPROVAL-error.contract.md: verify this exact role against Rev194 scope membership W1-INERT0; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Map local checked structural/field failure to existing native Error categories, Unsupported at outer edition/kind, InvalidValue for proved malformed selected Hello, ResourceExhausted at uninspected/encode work or configured caps. No serialized W1 error or retry advice.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [codec.contract.md](codec.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-561AE4F71A3BF644EC82-R196-01.** Typed codec failures MUST preserve reached validation stage and never imply transaction or transport outcome.

**TEST-561AE4F71A3BF644EC82-R196-01 (NotRun; verifies REQ-561AE4F71A3BF644EC82-R196-01).** HC0-04 grant denial before invalid inner field produces ResourceExhausted, complete structural invalid field InvalidValue.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 233 selected local implementation candidate

REQ-561AE4F71A3BF644EC82-R233-01: Project proved malformed to InvalidValue, unsupported major/kind or no eligible row to Unsupported, actual refused budget/cap to ResourceExhausted. No serialized W1 error or business outcome.

TEST-561AE4F71A3BF644EC82-R233-01: WI-03 actual precedence and WI-05 no eligible fallback. Exact local native test and graph outputs are recorded separately; no hosted, real network or broader protocol capability claimed. W1-HELLO-CODEC0 remains held pending its own exact Encoding helper graph.
