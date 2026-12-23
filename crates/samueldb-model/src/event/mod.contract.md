---
document_id: "SDB-DOC-74F6C01AAF73D2B3BCFC"
title: "Rust contract: crates/samueldb-model/src/event/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/event/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/event/mod.contract.md"
implementation_path: "crates/samueldb-model/src/event/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-74F6C01AAF73D2B3BCFC-813FFB0E44","REQ-74F6C01AAF73D2B3BCFC-6D2BA34116","REQ-74F6C01AAF73D2B3BCFC-R153-01","REQ-74F6C01AAF73D2B3BCFC-R153-02","REQ-74F6C01AAF73D2B3BCFC-R193-01","REQ-74F6C01AAF73D2B3BCFC-R195-01","REQ-74F6C01AAF73D2B3BCFC-R196-01","REQ-74F6C01AAF73D2B3BCFC-R235-01"]
test_ids: ["TEST-74F6C01AAF73D2B3BCFC-A2E94225D0","TEST-74F6C01AAF73D2B3BCFC-55116AEEF9","TEST-74F6C01AAF73D2B3BCFC-83E15902D6","TEST-74F6C01AAF73D2B3BCFC-R153-01","TEST-74F6C01AAF73D2B3BCFC-R153-02","TEST-74F6C01AAF73D2B3BCFC-R193-01","TEST-74F6C01AAF73D2B3BCFC-R195-01","TEST-74F6C01AAF73D2B3BCFC-R196-01","TEST-74F6C01AAF73D2B3BCFC-R235-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","F80"]
prior_document_sha256: "ceab4c46e74eb79f9783ad2c7e9dd8c9c1b6e4b533f2afe3fc728b14e1c9fffd"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6a986b69cf6a80864344e507044ea5afe56a1a5e44d9428bc2514f2790facf07"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-74F6C01AAF73D2B3BCFC-813FFB0E44","REQ-74F6C01AAF73D2B3BCFC-6D2BA34116"],"dependency":["TEST-74F6C01AAF73D2B3BCFC-83E15902D6"],"verification":["TEST-74F6C01AAF73D2B3BCFC-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-74F6C01AAF73D2B3BCFC-R153-01","test":"TEST-74F6C01AAF73D2B3BCFC-R153-01","status":"NotRun"},{"requirement":"REQ-74F6C01AAF73D2B3BCFC-R153-02","test":"TEST-74F6C01AAF73D2B3BCFC-R153-02","status":"NotRun"},{"requirement":"REQ-74F6C01AAF73D2B3BCFC-R193-01","test":"TEST-74F6C01AAF73D2B3BCFC-R193-01","status":"NotRun"},{"requirement":"REQ-74F6C01AAF73D2B3BCFC-R195-01","test":"TEST-74F6C01AAF73D2B3BCFC-R195-01","status":"NotRun"},{"requirement":"REQ-74F6C01AAF73D2B3BCFC-R196-01","test":"TEST-74F6C01AAF73D2B3BCFC-R196-01","status":"NotRun"},{"requirement":"REQ-74F6C01AAF73D2B3BCFC-R235-01","test":"TEST-74F6C01AAF73D2B3BCFC-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Selected event module graph and owner transaction composition"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-EVENT1-candidate-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/event/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/event/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (event, event_metadata), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed document and event API boundaries (R082)

Expose data append and read-only projection replay as different qualified entry points. Replay imports typed immutable events and must refuse unsupported required event types rather than substitute an empty/default observation; it never sends notifications or repeats the historical external action merely because an event says it occurred.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenEventModel takes admitted event profile and explicit action class (read, propose append or qualified replay), then checks appropriate owner evidence before exposing the scoped façade. No external delivery acknowledgement or CDC cursor can authorize append. Fixture after a dropped delivery reply the original committed event can be resolved by original scope, but a projected record ID is not a new mutation key.

## Paired interface R093 · N02

[Integration rule N02](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n02) · [Counterpart](../../../../crates/samueldb-model/src/event/event.contract.md).

N02 → crates/samueldb-model/src/event/event.contract.md. AdmitEventOperation separates explicit authorized append intent with exact stream/profile identity and revision expectation from read and replay intents. An inert staged event type or a read-only cursor does not grant append. Fixture same event ID sent through a read/replay route does not become a new scoped mutation even if caller already knows or has decoded payload.

## Implementation acceptance R097-MODEL-05

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Through the distinct admitted event-read port a caller can read authorized occurrence X from a pinned cut. Present X's read handle as an append token: refuse before touching the stream writer, even though its payload and scope would otherwise validate. A read-only replay of X also has zero publish or external effect and discard any denied action's private buffer.

## End-to-end schedule R101-N07-1

[Implementation schedule N07](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n07) · [Step 2](../../../../crates/samueldb-model/src/domain_event.contract.md#end-to-end-schedule-r101-n07-2) · [Step 3](../../../../crates/samueldb-model/src/scientific/mod.contract.md#end-to-end-schedule-r101-n07-3). Documentary acceptance only; not executed.

N07 role 1/3 · Admit authorized replay (not append) of one committed event E at named pinned frontier, with exact source schema and simulated provenance role. Captured history access does not provide external delivery/control authority. If original replay context becomes stale or revoked before read completion, discard pending event replay buffer rather than obtain a newer cut.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N07 capture admitted replay role, immutable pinned E identity, exact source schema/cut and simulated origin. Independently count one inert replay observation and zero append/delivery/control calls. Revoke access before replay release: pending buffer must be discarded and no newer cut substituted. Even successful read parity cannot qualify write admission or delivery effects.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Separate qualified event read/replay from append admission using exact scoped stream identity, requested action and legitimate owner context. Open only eligible logical route and leave immutable records, terminal append evidence and delivery to their owning modules/caller. Replay capability cannot grant append, and a delivered observation cannot confer control authority; missing explicit route qualification stops before effects.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Qualified replay of committed authorized events is read-only; an append requires admitted write scope and exact stream identity/version. Deny append using a replay or delivery token before staging, and do not move replay to a newer frontier if its pin expires. Drop pending delivery buffers when owned work drains; retry replay only from a supported scoped resume or explicit fresh replay, with original-identity resolution reserved for uncertain append.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

For qualified replay, bind one event frontier, projection/consumer role and authorization before opening a read port. An older checkpoint may seed replay only if its frontier and definition match the proved history suffix; immutable commit count is not CDC delivery completion or stream writer permission. Missing required event/projection or expired source coverage refuses the replay as complete, without appending a placeholder or reissuing any external effects.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later F80 append/replay dispatch: only a pinned authorized history/replay role or explicitly qualified append owner qualifies; proof of read completeness does not mint writer or delivery authority. Leave replay/append separately gated where role or history is unavailable. Exit with original-identity append outcomes and zero side-effect scoped replay evidence from [45 event sourcing and digital twins](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model routes already admitted logical event read, replay or append intents using types/schema/catalog/core/error boundaries. Writer effects, CDC delivery and terminal resolution belong to owner ports through caller, never direct model→storage/CDC/transaction control. Unknown event schema, unavailable projection or wrong operation role refuses without opening writer or treating replay as append.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-EVENT-ROUTE: qualified F80 replay of committed e3 under pinned stream cut returns one inert event with source role intact; using that read token to request append must refuse before writer acquisition. Independent operation-class matrix and event count are the oracle. Retain route trace and no external dispatcher invocation on either path.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-74F6C01AAF73D2B3BCFC-813FFB0E44 | 12 | requirement_group |
| REQ-74F6C01AAF73D2B3BCFC-6D2BA34116 | 17 | requirement_group |
| TEST-74F6C01AAF73D2B3BCFC-A2E94225D0 | 22 | evidence_group |
| TEST-74F6C01AAF73D2B3BCFC-55116AEEF9 | 55 | evidence_group |
| TEST-74F6C01AAF73D2B3BCFC-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: OpenEventModel takes admitted event profile and explicit action class (read, propose append or qualified replay), then checks appropriate owner evidence before exposing the scoped façade. No external delivery acknowledgement or CDC cursor can authorize append. Fixture after a dropped delivery reply the original committed event can be resolved by original scope, but a projected record ID is not a new mutation key. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (event, event_metadata), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-74F6C01AAF73D2B3BCFC-813FFB0E44, REQ-74F6C01AAF73D2B3BCFC-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Model routes already admitted logical event read, replay or append intents using types/schema/catalog/core/error boundaries. Writer effects, CDC delivery and terminal resolution belong to owner ports through caller, never direct model→storage/CDC/transaction control. Unknown event schema, unavailable projection or wrong operation role refuses without opening writer or treating replay as append.; existing IDs TEST-74F6C01AAF73D2B3BCFC-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Qualified replay of committed authorized events is read-only; an append requires admitted write scope and exact stream identity/version. Deny append using a replay or delivery token before staging, and do not move replay to a newer frontier if its pin expires. Drop pending delivery buffers when owned work drains; retry replay only from a supported scoped resume or explicit fresh replay, with original-identity resolution reserved for uncertain append. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: V134-EVENT-ROUTE: qualified F80 replay of committed e3 under pinned stream cut returns one inert event with source role intact; using that read token to request append must refuse before writer acquisition. Independent operation-class matrix and event count are the oracle. Retain route trace and no external dispatcher invocation on either path.; existing IDs TEST-74F6C01AAF73D2B3BCFC-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-74F6C01AAF73D2B3BCFC-813FFB0E44, REQ-74F6C01AAF73D2B3BCFC-6D2BA34116 and existing verification identifiers TEST-74F6C01AAF73D2B3BCFC-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Façade dispatch of logical append/replay with separate owner roles. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [45-event-sourcing-and-digital-twins.md](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [460-r129-module-dependency-and-authority-round-four.md](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md) · [event.contract.md](event.contract.md) · [domain_event.contract.md](../domain_event.contract.md).

### Normative behaviour and paired acceptance

**REQ-74F6C01AAF73D2B3BCFC-R153-01.** MUST not derive append authority from replay permission

**TEST-74F6C01AAF73D2B3BCFC-R153-01 (NotRun; verifies REQ-74F6C01AAF73D2B3BCFC-R153-01).** Read/replay stream S with valid snapshot; append to S without writer authority must refuse before any effect. (NotRun).

**REQ-74F6C01AAF73D2B3BCFC-R153-02.** MUST route replay as inert operation and not activate delivery

**TEST-74F6C01AAF73D2B3BCFC-R153-02 (NotRun; verifies REQ-74F6C01AAF73D2B3BCFC-R153-02).** Import façade with inactive CDC and qualified replay; replay e1,e2 gives same logical facts, no sink/provider calls. (NotRun).

### Applicability and remaining decisions

Later F80. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish façade dispatch of logical append/replay with separate owner roles under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep event record staging and event metadata validation separate; expose neither as a direct append or dispatch authority. Import does not replay stream history. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-74F6C01AAF73D2B3BCFC-R193-01.** Keep event record staging and event metadata validation separate; expose neither as a direct append or dispatch authority; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-74F6C01AAF73D2B3BCFC-R193-01 (NotRun; verifies REQ-74F6C01AAF73D2B3BCFC-R193-01).** Importing the event namespace with a replay fixture causes zero append or external dispatch calls.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Selected event module graph and owner transaction composition.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose inert candidate and metadata construction only; no stream append, replay checkpoint or durable selection through namespace. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [45-event-sourcing-and-digital-twins.md](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [domain_event.contract.md](../domain_event.contract.md) · [event.contract.md](event.contract.md) · [event_metadata.contract.md](event_metadata.contract.md) · [digital_twin.contract.md](../digital_twin.contract.md).

**REQ-74F6C01AAF73D2B3BCFC-R195-01.** This event/mod role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-74F6C01AAF73D2B3BCFC-R195-01 (NotRun; verifies REQ-74F6C01AAF73D2B3BCFC-R195-01).** Construct positive inert E with absent recorded position via facade; invoke event append while profile unselected and observe no owner call. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/event/mod.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-EVENT1-candidate-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-74F6C01AAF73D2B3BCFC-R196-01.** Preserve exact approved role crates/samueldb-model/src/event/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-74F6C01AAF73D2B3BCFC-R196-01 (NotRun; verifies REQ-74F6C01AAF73D2B3BCFC-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/event/mod.contract.md membership and scope MODEL-EVENT1-candidate-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-74F6C01AAF73D2B3BCFC-R235-01.** Default-off fixture facade, no append/replay/provider. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-74F6C01AAF73D2B3BCFC-R235-01 (NotRun in documentary register; separate local evidence).** Actual event candidate via metadata. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
