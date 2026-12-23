---
document_id: "SDB-DOC-B5FFFE3890593E3653DD"
title: "Rust contract: crates/samueldb-model/src/event/event_metadata.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/event/event_metadata.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/event/event_metadata.contract.md"
implementation_path: "crates/samueldb-model/src/event/event_metadata.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B5FFFE3890593E3653DD-813FFB0E44","REQ-B5FFFE3890593E3653DD-6D2BA34116","REQ-B5FFFE3890593E3653DD-R153-01","REQ-B5FFFE3890593E3653DD-R153-02","REQ-B5FFFE3890593E3653DD-R193-01","REQ-B5FFFE3890593E3653DD-R195-01","REQ-B5FFFE3890593E3653DD-R196-01","REQ-B5FFFE3890593E3653DD-R235-01"]
test_ids: ["TEST-B5FFFE3890593E3653DD-A2E94225D0","TEST-B5FFFE3890593E3653DD-E3641F06A0","TEST-B5FFFE3890593E3653DD-765BC025D7","TEST-B5FFFE3890593E3653DD-R153-01","TEST-B5FFFE3890593E3653DD-R153-02","TEST-B5FFFE3890593E3653DD-R193-01","TEST-B5FFFE3890593E3653DD-R195-01","TEST-B5FFFE3890593E3653DD-R196-01","TEST-B5FFFE3890593E3653DD-R235-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","F80"]
prior_document_sha256: "fae4281aac72b9bc4a0f099ff6651af061df758403e138e0bd8265b4320323fd"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cb62e1c0d65d19d886961639a218ce62e40e1bad399edaf318ea452922f99f4c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-B5FFFE3890593E3653DD-813FFB0E44","REQ-B5FFFE3890593E3653DD-6D2BA34116"],"dependency":["TEST-B5FFFE3890593E3653DD-765BC025D7"],"verification":["TEST-B5FFFE3890593E3653DD-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-B5FFFE3890593E3653DD-R153-01","test":"TEST-B5FFFE3890593E3653DD-R153-01","status":"NotRun"},{"requirement":"REQ-B5FFFE3890593E3653DD-R153-02","test":"TEST-B5FFFE3890593E3653DD-R153-02","status":"NotRun"},{"requirement":"REQ-B5FFFE3890593E3653DD-R193-01","test":"TEST-B5FFFE3890593E3653DD-R193-01","status":"NotRun"},{"requirement":"REQ-B5FFFE3890593E3653DD-R195-01","test":"TEST-B5FFFE3890593E3653DD-R195-01","status":"NotRun"},{"requirement":"REQ-B5FFFE3890593E3653DD-R196-01","test":"TEST-B5FFFE3890593E3653DD-R196-01","status":"NotRun"},{"requirement":"REQ-B5FFFE3890593E3653DD-R235-01","test":"TEST-B5FFFE3890593E3653DD-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Declared clock domains and authoritative transaction receipt mapping"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-EVENT1-candidate-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/event/event_metadata.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/event/event_metadata.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized source identity and declared event/effective and observed clock contexts with optional recorded evidence → immutable scoped metadata or refusal.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate source scope and clock/provenance domains; only transaction authority supplies recorded positions and terminal append outcomes. Metadata does not decide dedupe or delivery.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse invalid clock/provenance or denied scope; metadata supplies no append outcome.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Replay same operation after lost reply returns original decision; different digest conflicts
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed document and event API boundaries (R082)

Keep stable event identity, expected stream version, effective time and recorded authoritative position distinct. A late event with effective time 1 received after an event effective at 10 has a later recorded position; no dedupe, time reordering, or synthetic receipt may replace this coordinate. Provider arrival timestamp is metadata, never a commit proof.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindEventClocks takes scoped source proof, named observed/effective axes and optional transaction owner evidence. Validate declared clock contexts independently, preserve origin and classify recorded coordinate only when the owner supplies it. Fixture two records with equal effective dates and distinct commit positions have distinct recorded order, and an uncommitted source timestamp cannot be exported as a commit receipt.

## Paired interface R090 · A12

[Integration rule A12](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a12) · [Counterpart](../../../../crates/samueldb-model/src/event/event.contract.md).

A12 → crates/samueldb-model/src/event/event.contract.md. BindEventSourceMetadata freezes authorized source ID, declared event/effective axes, observed clock semantics and provenance kind; a recorded coordinate requires separately provided authority evidence and is not source input authority. Fixture equal effective date across events is legal; a caller-provided recorded position cannot serve as proof of either append.

## Implementation acceptance R096-MODEL-15

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

For qualified typed events, occurrence tick 12 from a declared source axis, observation tick 24 and authoritative recorded position 9 remain separate coordinates. A user-supplied recorded 10 cannot overwrite authority position or make append durable. Verify retained metadata publishes only with exact event authority and incompatible axis or denied scope retains no checked event clone.

## End-to-end schedule R099-N04-1

[Implementation schedule N04](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n04) · [Step 2](../../../../crates/samueldb-model/src/event/event.contract.md#end-to-end-schedule-r099-n04-2) · [Step 3](../../../../crates/samueldb-model/src/digital_twin.contract.md#end-to-end-schedule-r099-n04-3). Documentary acceptance only; not executed.

N04 role 1/3 · Freeze authorized inert event E1 for twin model M at schema v2 with effective tick 10 and observed tick 17, both contexts declared; recorded position is authority-owned and absent at proposal. Attempt client-supplied recorded 20: refuse that proof rather than expose forged ordering or effects.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-N04 record effective tick 10, observed tick 17 and absence of recorded position at E1 proposal, then observe authoritative stream revision 9 only after decision. Independently match clock domains and original event ID; caller presenting recorded position 20 cannot produce receipt-like metadata or reorder events. Authority mismatch, staging release of forged recorded coordinate or scope leakage blocks qualification.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume qualified source identity, event/effective/observed clock context and registered provenance role; recorded position is provided separately only by the authoritative terminal owner. Bind immutable metadata before handing logical event candidate to append/projection; metadata never decides dedupe, durability or delivery. Missing clock or origin evidence blocks typed claim without inferring source truth from caller timestamps.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Authoritatively supplied recorded position differs from source event/effective/observed coordinates; a valid caller timestamp cannot establish commit or append order. Invalid domain or forged recorded position blocks qualified metadata evidence, with no durable result or delivery. Release private metadata work and retry only with correct clock context or exact recognized terminal proof from owner, not requested position interpolation.

## Master clause reconciliation R121 M09-037

[Pinned master clause M09-037](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L407-L407) · [Reconciliation register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m09-037). Reviewed-partial; design only, runtime NotRun.

Record original event time and declared clock context separately from observation and committed position, allowing a late-arriving event to have older event time and newer recorded position. A model requesting event order must first obtain authorized exact conversion/ordering evidence; recorded queue order is not a substitute. Unknown or inexact event time denies that ordered role without contradicting valid recorded evidence in a separately qualified observation view.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later F80 event metadata: effective/source and observed times do not grant recorded position or append proof. Keep typed event/projection release blocked unless clock contexts, source identity and owner decision evidence qualify the claimed role; refuse forged recorded metadata. Exit with deterministic multi-clock ordering and original committed authority checks under [45 event sourcing and digital twins](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model consumes authenticated source identity and accepted clock/provenance descriptors through allowed seams; authoritative recorded coordinate or append evidence is supplied by its owning caller. Avoid model dependency on WAL, replication/time runtime or transaction to mint recorded positions. When trusted recorded proof is missing, candidate may preserve admitted source metadata only, not assert durable order or completion.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-CLOCKS: admitted event has original event tick −5 and observed tick 13 in declared contexts, with owner decision at recorded position 21. Independent expected triple keeps all three domains and refuses caller claim recorded 22 before authoritative decision. Reviewer retains exact schema/scope, observed metadata and forged-coordinate refusal; negative branch cannot invent a receipt, timed effect or authority based on wall clock.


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
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| REQ-B5FFFE3890593E3653DD-813FFB0E44 | 12 | requirement_group |
| REQ-B5FFFE3890593E3653DD-6D2BA34116 | 17 | requirement_group |
| TEST-B5FFFE3890593E3653DD-A2E94225D0 | 22 | evidence_group |
| TEST-B5FFFE3890593E3653DD-E3641F06A0 | 55 | evidence_group |
| TEST-B5FFFE3890593E3653DD-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: BindEventClocks takes scoped source proof, named observed/effective axes and optional transaction owner evidence. Validate declared clock contexts independently, preserve origin and classify recorded coordinate only when the owner supplies it. Fixture two records with equal effective dates and distinct commit positions have distinct recorded order, and an uncommitted source timestamp cannot be exported as a commit receipt. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate source scope and clock/provenance domains; only transaction authority supplies recorded positions and terminal append outcomes. Metadata does not decide dedupe or delivery.; existing IDs REQ-B5FFFE3890593E3653DD-813FFB0E44, REQ-B5FFFE3890593E3653DD-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Model consumes authenticated source identity and accepted clock/provenance descriptors through allowed seams; authoritative recorded coordinate or append evidence is supplied by its owning caller. Avoid model dependency on WAL, replication/time runtime or transaction to mint recorded positions. When trusted recorded proof is missing, candidate may preserve admitted source metadata only, not assert durable order or completion.; existing IDs TEST-B5FFFE3890593E3653DD-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Authoritatively supplied recorded position differs from source event/effective/observed coordinates; a valid caller timestamp cannot establish commit or append order. Invalid domain or forged recorded position blocks qualified metadata evidence, with no durable result or delivery. Release private metadata work and retry only with correct clock context or exact recognized terminal proof from owner, not requested position interpolation. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: V133-CLOCKS: admitted event has original event tick −5 and observed tick 13 in declared contexts, with owner decision at recorded position 21. Independent expected triple keeps all three domains and refuses caller claim recorded 22 before authoritative decision. Reviewer retains exact schema/scope, observed metadata and forged-coordinate refusal; negative branch cannot invent a receipt, timed effect or authority based on wall clock.; existing IDs TEST-B5FFFE3890593E3653DD-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B5FFFE3890593E3653DD-813FFB0E44, REQ-B5FFFE3890593E3653DD-6D2BA34116 and existing verification identifiers TEST-B5FFFE3890593E3653DD-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Source/event/observed clock context and optional owner proof → scoped metadata. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [45-event-sourcing-and-digital-twins.md](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [460-r129-module-dependency-and-authority-round-four.md](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md) · [event.contract.md](event.contract.md).

### Normative behaviour and paired acceptance

**REQ-B5FFFE3890593E3653DD-R153-01.** MUST not infer committed position from effective or observed clocks

**TEST-B5FFFE3890593E3653DD-R153-01 (NotRun; verifies REQ-B5FFFE3890593E3653DD-R153-01).** Event effective t3, observed t11 but no receipt: no committed ordinal asserted. (NotRun).

**REQ-B5FFFE3890593E3653DD-R153-02.** MUST preserve provenance and reject incompatible clock context

**TEST-B5FFFE3890593E3653DD-R153-02 (NotRun; verifies REQ-B5FFFE3890593E3653DD-R153-02).** Two values t5 under different clock axes supplied as comparable; refuse equivalence without qualified mapping, keep original evidence private. (NotRun).

### Applicability and remaining decisions

Later F80. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish source/event/observed clock context and optional owner proof under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Represent source/effective/observed clock contexts without fabricating transaction-assigned recorded coordinate. When no owner receipt exists, absence must be explicit and cannot be rendered as zero or current time. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-B5FFFE3890593E3653DD-R193-01.** Represent source/effective/observed clock contexts without fabricating transaction-assigned recorded coordinate; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-B5FFFE3890593E3653DD-R193-01 (NotRun; verifies REQ-B5FFFE3890593E3653DD-R193-01).** Validate metadata before and after matching receipt, then supply a different source receipt: only matching receipt establishes recorded position.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Declared clock domains and authoritative transaction receipt mapping.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Construct immutable supplied metadata capturing source identity, declared tick contexts, effective tick and observed tick independently; recorded coordinate absent in inert proposal. Do not accept client-asserted committed position. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [45-event-sourcing-and-digital-twins.md](../../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [domain_event.contract.md](../domain_event.contract.md) · [event.contract.md](event.contract.md) · [mod.contract.md](mod.contract.md) · [digital_twin.contract.md](../digital_twin.contract.md).

**REQ-B5FFFE3890593E3653DD-R195-01.** This event/event_metadata role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-B5FFFE3890593E3653DD-R195-01 (NotRun; verifies REQ-B5FFFE3890593E3653DD-R195-01).** Effective10 observed17 and recorded absent remain distinct; input asserted recorded20 refuses. Equal effective values do not derive recorded order. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/event/event_metadata.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-EVENT1-candidate-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B5FFFE3890593E3653DD-R196-01.** Preserve exact approved role crates/samueldb-model/src/event/event_metadata.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B5FFFE3890593E3653DD-R196-01 (NotRun; verifies REQ-B5FFFE3890593E3653DD-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/event/event_metadata.contract.md membership and scope MODEL-EVENT1-candidate-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-B5FFFE3890593E3653DD-R235-01.** Distinct effective/observed axes and typed Integer ticks; recorded input refused. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-B5FFFE3890593E3653DD-R235-01 (NotRun in documentary register; separate local evidence).** Actual effective10, observed17, recorded20 refused. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
