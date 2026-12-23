---
document_id: "SDB-DOC-73591FED2FF5960A2A97"
title: "Rust contract: crates/samueldb-model/src/event/event.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/event/event.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/event/event.contract.md"
implementation_path: "crates/samueldb-model/src/event/event.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-73591FED2FF5960A2A97-813FFB0E44","REQ-73591FED2FF5960A2A97-6D2BA34116","REQ-73591FED2FF5960A2A97-R153-01","REQ-73591FED2FF5960A2A97-R153-02","REQ-73591FED2FF5960A2A97-R165-01","REQ-73591FED2FF5960A2A97-R193-01","REQ-73591FED2FF5960A2A97-R195-01","REQ-73591FED2FF5960A2A97-R196-01","REQ-73591FED2FF5960A2A97-R235-01"]
test_ids: ["TEST-73591FED2FF5960A2A97-A2E94225D0","TEST-73591FED2FF5960A2A97-054E306228","TEST-73591FED2FF5960A2A97-988B5DEC8E","TEST-73591FED2FF5960A2A97-R153-01","TEST-73591FED2FF5960A2A97-R153-02","TEST-73591FED2FF5960A2A97-R165-01","TEST-73591FED2FF5960A2A97-R193-01","TEST-73591FED2FF5960A2A97-R195-01","TEST-73591FED2FF5960A2A97-R196-01","TEST-73591FED2FF5960A2A97-R235-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","F80"]
prior_document_sha256: "ed5ec819a17f79c97ee9a9816c52480cf578b026f06cd5ad7f787f88abd8b0f4"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d8ce5e610b57abb85cd01d1f4f5754076c79982f73dc26debe5f60181498b708"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-73591FED2FF5960A2A97-813FFB0E44","REQ-73591FED2FF5960A2A97-6D2BA34116"],"dependency":["TEST-73591FED2FF5960A2A97-988B5DEC8E"],"verification":["TEST-73591FED2FF5960A2A97-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-73591FED2FF5960A2A97-R153-01","test":"TEST-73591FED2FF5960A2A97-R153-01","status":"NotRun"},{"requirement":"REQ-73591FED2FF5960A2A97-R153-02","test":"TEST-73591FED2FF5960A2A97-R153-02","status":"NotRun"},{"requirement":"REQ-73591FED2FF5960A2A97-R165-01","test":"TEST-73591FED2FF5960A2A97-R165-01","status":"NotRun"},{"requirement":"REQ-73591FED2FF5960A2A97-R193-01","test":"TEST-73591FED2FF5960A2A97-R193-01","status":"NotRun"},{"requirement":"REQ-73591FED2FF5960A2A97-R195-01","test":"TEST-73591FED2FF5960A2A97-R195-01","status":"NotRun"},{"requirement":"REQ-73591FED2FF5960A2A97-R196-01","test":"TEST-73591FED2FF5960A2A97-R196-01","status":"NotRun"},{"requirement":"REQ-73591FED2FF5960A2A97-R235-01","test":"TEST-73591FED2FF5960A2A97-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Event transaction receipt and replay identity qualification"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-EVENT1-candidate-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/event/event.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/event/event.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped aggregate, event identity, expected stream version and typed payload → staged immutable append and durable outcome reference.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep effective and recorded coordinates distinct, dedupe exact retries and route all append effects through normal decision authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
A mismatched digest or stream epoch refuses and replay cannot redispatch external effects.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Retry a late-effective event after reply loss; one recorded position and unchanged effective time are returned with no second append.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed document and event API boundaries (R082)

Append compares observed stream version at the authoritative decision. Replayed scoped identity with the same immutable request digest resolves the original disposition after receipt authorization; reusing identity with a changed payload or moved effective time is conflict. Logical corrections append linked events, and neither WAL compaction nor CDC acknowledgement erases logical event identity.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

StageDomainEvent takes authorized event kind/schema, source event identity, typed payload and canonical digest. Validate payload and provenance before staging under the original scoped operation key; matching identity/digest resolves original occurrence only through authoritative outcome. Fixture ordered replay of same identity/digest cannot append twice; changed content for same identity rejects rather than rewriting recorded history.

## Paired interface R090 · A12

[Integration rule A12](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a12) · [Counterpart](../../../../crates/samueldb-model/src/event/event_metadata.contract.md).

A12 ← crates/samueldb-model/src/event/event_metadata.contract.md. ProposeDomainAppend takes typed payload, frozen source metadata, exact expected stream version and scoped append identity/digest; authorize/validate before staging and wait for authoritative terminal evidence to label recorded position. Fixture duplicate reply-lost append with original identity/digest resolves one occurrence, while claimed recorded position or changed payload does not authorize another append nor imply external delivery.

## Paired interface R093 · N02

[Integration rule N02](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n02) · [Counterpart](../../../../crates/samueldb-model/src/event/mod.contract.md).

N02 ← crates/samueldb-model/src/event/mod.contract.md. SubmitAppendCandidate consumes the exact qualified append intent, checks pinned schema, expected stream version and original request identity/digest before passing a provisional append to the existing authority. Fixture a read-route token refuses before staging; lost response under an admitted append must resolve through the original outcome path rather than issuing a fresh event.

## Implementation acceptance R096-MODEL-14

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under qualified F80, append one scoped event operation key K and exact digest d against stream revision 3, receive lost reply, resolve with same K/d under current authorization and verify one occurrence at revision 4. Retrying K with changed typed event body d2 conflicts and cannot rewrite revision 4; external delivery counter remains zero from event-log append alone.

## End-to-end schedule R099-N04-2

[Implementation schedule N04](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n04) · [Step 1](../../../../crates/samueldb-model/src/event/event_metadata.contract.md#end-to-end-schedule-r099-n04-1) · [Step 3](../../../../crates/samueldb-model/src/digital_twin.contract.md#end-to-end-schedule-r099-n04-3). Documentary acceptance only; not executed.

N04 role 2/3 · Stage E1 under expected stream revision 8 and original scoped key/digest d. After owner commits revision 9, drop reply; resolve original receipt from authority without appending again. Same key with a changed 17→18 observed tick alters typed digest/evidence and conflicts; no consumer or external side effect follows a rejected attempt.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R099-N04 log exact approved key/digest, stream version 8 and separately observed committed revision 9. Drop reply, resolve with original key once, then independently scan event occurrences; expected one exact event and original committed outcome. A changed observed tick 17→18 under same key must conflict, not add an event or reuse d. Duplicate append, borrowed receipt or external delivery side effect blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

For optional F80 require authorized stream identity, exact declared event/schema version, source projection and expected stream revision plus original scoped operation identity/digest. Validate typed content and expected basis before staging a logical append for transaction authority. No external delivery or recorded coordinate is emitted by model; changed identity/digest or missing authoritative receipt cannot be cured by inserting a replacement event.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A committed append with lost reply resolves under original scoped key/digest and preserves one event; same key with different canonical content conflicts without new append or rewrite. Before-decision refusal discards only private staged event and does not assert a recorded position. Retry uncertain completion through authoritative original outcome, not a fresh append or external delivery as evidence of commit.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Apply appends against the expected stream state without deriving original identity from current event count. Resolving an already decided scoped event/key with identical canonical digest consults the original outcome even when stream revision has advanced; a new append against that old revision is stale. On changed digest do not reassign identity or replace history, and successful log replay carries no external delivery or actuator effect.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later F80 event-sourced profile: typed event append needs exact stream schema and scoped expected revision plus original replay identity/terminal proof independently of recovery WAL or CDC delivery. Missing authority preserves original history and cannot report committed append or trigger external effects. Exit with exact duplicate/conflict/lost-reply and inert replay evidence under [45 event sourcing and digital twins](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md); not implied by first transaction success.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model uses allowed types/schema/catalog/core/error dependencies for typed event, scoped stream/version and logical append proposal; caller/transaction owner binds original idempotency and recorded decision. Event proof does not authorize network delivery, CDC production or any sink side effect, and no direct edge to those crates is needed. Missing stream/receipt proof calls for refusal/owner resolution rather than synthetic append success.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-F80-LOST: in admitted event-stream fixture append exact scoped K/d at expected revision 15, owner commits revision 16, then drop response. Authoritative same-key resolution returns original occurrence; independent scan counts one committed event, no second stream revision traced to retry. Changed typed payload with same K conflicts and cannot publish. Preserve original receipt/digest and event count; log replay triggers no external delivery.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-73591FED2FF5960A2A97-813FFB0E44 | 12 | requirement_group |
| REQ-73591FED2FF5960A2A97-6D2BA34116 | 17 | requirement_group |
| TEST-73591FED2FF5960A2A97-A2E94225D0 | 22 | evidence_group |
| TEST-73591FED2FF5960A2A97-054E306228 | 61 | evidence_group |
| TEST-73591FED2FF5960A2A97-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: StageDomainEvent takes authorized event kind/schema, source event identity, typed payload and canonical digest. Validate payload and provenance before staging under the original scoped operation key; matching identity/digest resolves original occurrence only through authoritative outcome. Fixture ordered replay of same identity/digest cannot append twice; changed content for same identity rejects rather than rewriting recorded history. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Keep effective and recorded coordinates distinct, dedupe exact retries and route all append effects through normal decision authority.; existing IDs REQ-73591FED2FF5960A2A97-813FFB0E44, REQ-73591FED2FF5960A2A97-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: Model uses allowed types/schema/catalog/core/error dependencies for typed event, scoped stream/version and logical append proposal; caller/transaction owner binds original idempotency and recorded decision. Event proof does not authorize network delivery, CDC production or any sink side effect, and no direct edge to those crates is needed. Missing stream/receipt proof calls for refusal/owner resolution rather than synthetic append success.; existing IDs TEST-73591FED2FF5960A2A97-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: A committed append with lost reply resolves under original scoped key/digest and preserves one event; same key with different canonical content conflicts without new append or rewrite. Before-decision refusal discards only private staged event and does not assert a recorded position. Retry uncertain completion through authoritative original outcome, not a fresh append or external delivery as evidence of commit. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: V133-F80-LOST: in admitted event-stream fixture append exact scoped K/d at expected revision 15, owner commits revision 16, then drop response. Authoritative same-key resolution returns original occurrence; independent scan counts one committed event, no second stream revision traced to retry. Changed typed payload with same K conflicts and cannot publish. Preserve original receipt/digest and event count; log replay triggers no external delivery.; existing IDs TEST-73591FED2FF5960A2A97-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-73591FED2FF5960A2A97-813FFB0E44, REQ-73591FED2FF5960A2A97-6D2BA34116 and existing verification identifiers TEST-73591FED2FF5960A2A97-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Expected stream revision and typed operation identity → staged append and owner receipt binding. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [45-event-sourcing-and-digital-twins.md](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [458-r127-module-dependency-and-authority-round-two.md](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md) · [event_metadata.contract.md](event_metadata.contract.md).

### Normative behaviour and paired acceptance

**REQ-73591FED2FF5960A2A97-R153-01.** MUST distinguish exact retry from divergent operation reuse

**TEST-73591FED2FF5960A2A97-R153-01 (NotRun; verifies REQ-73591FED2FF5960A2A97-R153-01).** Submit op9 payload P at v2, lose committed reply; retry P returns original receipt; P' conflicts without append. (NotRun).

**REQ-73591FED2FF5960A2A97-R153-02.** MUST preserve effective time separately from recorded version

**TEST-73591FED2FF5960A2A97-R153-02 (NotRun; verifies REQ-73591FED2FF5960A2A97-R153-02).** Append event effective tick 2 after event tick 9; recorded revision grows, effective tick stays 2 and replay emits no sink action. (NotRun).

### Applicability and remaining decisions

Later F80 append. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish expected stream revision and typed operation identity under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [118-sdl-bitemporal-and-clock-boundary.md](../../../../docs/implementation/118-sdl-bitemporal-and-clock-boundary.md) · [132-sdl-v1-exact-vector-profile.md](../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [45-event-sourcing-and-digital-twins.md](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md).

**REQ-73591FED2FF5960A2A97-R165-01.** Event MUST retain its immutable original durable event position and immutable append identity; correction is a separately admitted successor with an explicit reference and never rewrites previous effective/recorded coordinates or dispatches effects on replay.

**TEST-73591FED2FF5960A2A97-R165-01 (NotRun; verifies REQ-73591FED2FF5960A2A97-R165-01).** NotRun: E1 recorded at 10 and E2 corrects E1 effective time at recorded 12; as-of 10 still returns E1, and original-key replay cannot produce a second correction.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Stage event append with exact expected stream version and original event/operation identity; effective time is payload evidence not an ordering replacement for recorded position. Resolve reply loss through owner. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-73591FED2FF5960A2A97-R193-01.** Stage event append with exact expected stream version and original event/operation identity; effective time is payload evidence not an ordering replacement for recorded position; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-73591FED2FF5960A2A97-R193-01 (NotRun; verifies REQ-73591FED2FF5960A2A97-R193-01).** Two late-effective events recorded in inverse effective-time order retain recorded order; retry first against original receipt adds no event.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Event transaction receipt and replay identity qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Construct one inert candidate from exact supplied stream/aggregate/event IDs, event descriptor/type version, expected stream revision and typed scalar payload plus validated metadata. No compare-and-set, dedupe, append or recorded frontier. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [45-event-sourcing-and-digital-twins.md](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [domain_event.contract.md](../domain_event.contract.md) · [event_metadata.contract.md](event_metadata.contract.md) · [mod.contract.md](mod.contract.md) · [digital_twin.contract.md](../digital_twin.contract.md).

**REQ-73591FED2FF5960A2A97-R195-01.** This event/event role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-73591FED2FF5960A2A97-R195-01 (NotRun; verifies REQ-73591FED2FF5960A2A97-R195-01).** Event E expected version9 Integer23 and v2 yields candidate; mismatched schema v1 or wrong declared Text payload refuses; no version advance. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/event/event.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-EVENT1-candidate-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-73591FED2FF5960A2A97-R196-01.** Preserve exact approved role crates/samueldb-model/src/event/event.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-73591FED2FF5960A2A97-R196-01 (NotRun; verifies REQ-73591FED2FF5960A2A97-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/event/event.contract.md membership and scope MODEL-EVENT1-candidate-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-73591FED2FF5960A2A97-R235-01.** Immutable stream/aggregate/event identity, descriptor version and payload; expected revision unchanged. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-73591FED2FF5960A2A97-R235-01 (NotRun in documentary register; separate local evidence).** Actual revision9 Integer23 v2 qualifies, wrong version refuses. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
