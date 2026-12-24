---
document_id: "SDB-DOC-922A9D94719912BA9971"
title: "Rust contract: crates/samueldb-model/src/digital_twin.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/digital_twin.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/digital_twin.contract.md"
implementation_path: "crates/samueldb-model/src/digital_twin.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-922A9D94719912BA9971-9E73E878F3","REQ-922A9D94719912BA9971-53D0C7ED15","REQ-922A9D94719912BA9971-R153-01","REQ-922A9D94719912BA9971-R153-02","REQ-922A9D94719912BA9971-R193-01","REQ-922A9D94719912BA9971-R195-01","REQ-922A9D94719912BA9971-R196-01","REQ-922A9D94719912BA9971-R235-01"]
test_ids: ["TEST-922A9D94719912BA9971-2B1D6194EB","TEST-922A9D94719912BA9971-1D8A8BD5B9","TEST-922A9D94719912BA9971-97D40E00E0","TEST-922A9D94719912BA9971-R153-01","TEST-922A9D94719912BA9971-R153-02","TEST-922A9D94719912BA9971-R193-01","TEST-922A9D94719912BA9971-R195-01","TEST-922A9D94719912BA9971-R196-01","TEST-922A9D94719912BA9971-R235-01"]
referenced_requirement_ids: ["F80","P098"]
prior_document_sha256: "b70393f5d6f69d9b03a86a46e44a2750e3ca9a057938b202c97d1e1ae2d6b250"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7372121132a605dc83b75b136a66066612495a558fdc6bb3ed9a94f8ab35404d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-922A9D94719912BA9971-9E73E878F3","REQ-922A9D94719912BA9971-53D0C7ED15"],"dependency":["TEST-922A9D94719912BA9971-97D40E00E0"],"verification":["TEST-922A9D94719912BA9971-97D40E00E0"]}}
paired_requirement_tests: [{"requirement":"REQ-922A9D94719912BA9971-R153-01","test":"TEST-922A9D94719912BA9971-R153-01","status":"NotRun"},{"requirement":"REQ-922A9D94719912BA9971-R153-02","test":"TEST-922A9D94719912BA9971-R153-02","status":"NotRun"},{"requirement":"REQ-922A9D94719912BA9971-R193-01","test":"TEST-922A9D94719912BA9971-R193-01","status":"NotRun"},{"requirement":"REQ-922A9D94719912BA9971-R195-01","test":"TEST-922A9D94719912BA9971-R195-01","status":"NotRun"},{"requirement":"REQ-922A9D94719912BA9971-R196-01","test":"TEST-922A9D94719912BA9971-R196-01","status":"NotRun"},{"requirement":"REQ-922A9D94719912BA9971-R235-01","test":"TEST-922A9D94719912BA9971-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"P098 checkpoint scope, durable event linkage and live-observation policy"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-EVENT1-candidate-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/digital_twin.rs

**Revision 045 P098:** [Candidate refinement](../../../docs/implementation/305-p098-digital-twin-checkpoints.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/digital_twin.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F80](../../../docs/implementation/features/F80.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Synthetic entity/model/version and typed Observation/Event → append-only scoped data fact

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate observed, simulated, effective and recorded contexts; use durable transaction and stable dedupe

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject incompatible model/version or untrusted effect

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Replay event after crash, one receipt; simulated observation never becomes live control fact
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

A portable full-state checkpoint binds original run, tick, frame digest and state digest; its target-local ID is separate. Attach it as imported immutable lineage only after verification; do not rerun simulation or advance an existing live run.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindTwinRevision takes authoritative entity identity, exact model edition, record frontier and selected observation/simulation role. Validate all referenced facts against frozen typed descriptors, then prepare linked immutable facts/model result under the owning authority. Fixture equal values observed and simulated at one tick remain separately attributable; absent confirmed observation cannot be replaced by a forecast or cause a device operation.

## Paired interface R091 · G10

[Integration rule G10](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g10) · [Counterpart](../../../crates/samueldb-model/src/domain_event.contract.md).

G10 ← crates/samueldb-model/src/domain_event.contract.md. FoldTwinObservation(authorizedEvents,registeredModelEdition,scenarioCut) checks exact source kind/context then stages deterministic model-state candidate; refuses unknown required events and does not control equipment. Fixture simulator-only events cannot fill an observed-only result or become sensor evidence, even when payload values agree.

## Implementation acceptance R096-MODEL-16

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified inert twin graph, a recorded sensor observation 7 and simulated estimate 7 for same valid tick produce two typed provenance states; querying observed-only yields just observation. A simulated-only later tick cannot fill observed-required exact view as if measured. Assert tool/provider/actuator count zero, lineage identities preserved and denied role leaves no materialized projection.

## End-to-end schedule R099-N04-3

[Implementation schedule N04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n04) · [Step 1](../../../crates/samueldb-model/src/event/event_metadata.contract.md#end-to-end-schedule-r099-n04-1) · [Step 2](../../../crates/samueldb-model/src/event/event.contract.md#end-to-end-schedule-r099-n04-2). Documentary acceptance only; not executed.

N04 role 3/3 · At admitted stream cut 9 apply separately qualified deterministic inert projection to E1 under exact model v2; retain observed source role and original clocks. Unknown required event/projection edition refuses instead of skipping, and an equal simulated estimate cannot impersonate observed fact. Replay after lost reply yields one projected occurrence with zero device activity; abandon private rebuild without changing old view on failure.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R099-N04 preserve observed E1 identity at stream cut 9, model v2, original effective/observed clocks and inert deterministic projection edition. Independently replay the one accepted event to expect one projected occurrence after dropped reply. Same-valued simulation cannot supply observed fact; missing required projector must stop rather than skip. Duplicate occurrence, changed lineage or any external/device activity blocks qualification.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Optional twin state starts with scoped entity/model revision, approved deterministic projection edition and immutable observed/simulated source facts from the owning stream. Validate role, calibration/geometry context and full event coverage before producing inert proposed model state/provenance for the owner. Missing required input or unknown projector blocks result; no device actuation, replay-driven external delivery or rewrite of original observations from this crate.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Measured observation and simulated estimate with equal payload retain distinct provenance, and a required unsupported projection rule blocks typed state rather than skipping its event. Withheld rebuild leaves prior authorized twin state and source history unchanged; no controller/workload invoked by replay. Retry requires qualified projector and matching source cut or a separately approved simulation-only view, not role promotion.

## Master clause reconciliation R119 M09-059

[Pinned master clause M09-059](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L438-L438) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-059). Reviewed-partial; design only, runtime NotRun.

Bind each simulated state to scenario/branch identity, model edition, source frontier and provenance before exposing a derived observation. An identical numeric reading and identical effective tick from live sensor and scenario remain distinct facts; do not promote a receipt from simulated branch into production proof. Authorized merge/acceptance, if separately qualified, appends linked provenance and does not rewrite original simulation or automatically invoke equipment.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later F80 digital-twin projection: immutable observed and simulated roles, pinned model edition and eligible complete event cut must all qualify. Missing input/edition refuses resulting current state or observed fact; retain lawful prior view and do not execute equipment or simulation. Exit with replay-versus-checkpoint parity and simulated/observed role refusal controls under [45 event sourcing and digital twins](../../../docs/implementation/45-event-sourcing-and-digital-twins.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model may consume register-pinned typed lineage and schema/catalog/core scope plus an approved deterministic projection outcome through caller; no direct simulator/tool, external controller, CDC or transaction writer dependency. Produce inert logical state/provenance proposal for owner. Missing source cut/projector or simulation-versus-observation proof blocks qualified state rather than invoking external execution or silently replacing history.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-TWIN-FRONTIER: optional inert F80 projection receives committed simulated value 4 and observed value 4 at one valid tick, distinct source event IDs and origin roles. Independent observed-only filter returns one measured fact; attempting to use simulated duplicate as another observation or after unsupported projector edition refuses. Keep frontier/model/role evidence and zero actuator/runtime callback trace.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-015 · DigitalTwinObservation](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-015)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L43: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R115 | Review section |
| Serialization | L101: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R125 | Review section |
| Observability | L57: Implementation sign-off evidence R107 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-922A9D94719912BA9971-9E73E878F3 | 14 | requirement_group |
| REQ-922A9D94719912BA9971-53D0C7ED15 | 19 | requirement_group |
| TEST-922A9D94719912BA9971-2B1D6194EB | 24 | evidence_group |
| TEST-922A9D94719912BA9971-1D8A8BD5B9 | 57 | evidence_group |
| TEST-922A9D94719912BA9971-97D40E00E0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: BindTwinRevision takes authoritative entity identity, exact model edition, record frontier and selected observation/simulation role. Validate all referenced facts against frozen typed descriptors, then prepare linked immutable facts/model result under the owning authority. Fixture equal values observed and simulated at one tick remain separately attributable; absent confirmed observation cannot be replaced by a forecast or cause a device operation. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Separate observed, simulated, effective and recorded contexts; use durable transaction and stable dedupe; existing IDs REQ-922A9D94719912BA9971-9E73E878F3, REQ-922A9D94719912BA9971-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R129; L92: Model may consume register-pinned typed lineage and schema/catalog/core scope plus an approved deterministic projection outcome through caller; no direct simulator/tool, external controller, CDC or transaction writer dependency. Produce inert logical state/provenance proposal for owner. Missing source cut/projector or simulation-versus-observation proof blocks qualified state rather than invoking external execution or silently replacing history.; existing IDs TEST-922A9D94719912BA9971-97D40E00E0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R115; L74: Measured observation and simulated estimate with equal payload retain distinct provenance, and a required unsupported projection rule blocks typed state rather than skipping its event. Withheld rebuild leaves prior authorized twin state and source history unchanged; no controller/workload invoked by replay. Retry requires qualified projector and matching source cut or a separately approved simulation-only view, not role promotion. | Review applicability and completeness |
| Acceptance evidence | L94–99, Implementation evidence packet R134; L98: V134-TWIN-FRONTIER: optional inert F80 projection receives committed simulated value 4 and observed value 4 at one valid tick, distinct source event IDs and origin roles. Independent observed-only filter returns one measured fact; attempting to use simulated duplicate as another observation or after unsupported projector edition refuses. Keep frontier/model/role evidence and zero actuator/runtime callback trace.; existing IDs TEST-922A9D94719912BA9971-97D40E00E0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-922A9D94719912BA9971-9E73E878F3, REQ-922A9D94719912BA9971-53D0C7ED15 and existing verification identifiers TEST-922A9D94719912BA9971-97D40E00E0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Model edition, scoped entity and event cut → inert state/provenance proposal. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [45-event-sourcing-and-digital-twins.md](../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [422-r091-paired-failure-and-release-review.md](../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [460-r129-module-dependency-and-authority-round-four.md](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md) · [domain_event.contract.md](domain_event.contract.md).

### Normative behaviour and paired acceptance

**REQ-922A9D94719912BA9971-R153-01.** MUST preserve observed versus simulated roles

**TEST-922A9D94719912BA9971-R153-01 (NotRun; verifies REQ-922A9D94719912BA9971-R153-01).** Observed temperature 20, simulated 22: projection retains separate role facts, no live-control command. (NotRun).

**REQ-922A9D94719912BA9971-R153-02.** MUST require all eligible events and exact projector edition for reconstruction

**TEST-922A9D94719912BA9971-R153-02 (NotRun; verifies REQ-922A9D94719912BA9971-R153-02).** Checkpoint c5 plus c7 but missing required c6: withhold current state; replay complete c6,c7 matches independent full replay. (NotRun).

### Applicability and remaining decisions

Later F80 inert projection. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish model edition, scoped entity and event cut under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Treat replayed observation identity as belonging to the original observed/simulated context and model edition. Feed checkpoints only committed event references; simulation cannot change observed state without a separately authorized fact. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [305-p098-digital-twin-checkpoints.md](../../../docs/implementation/305-p098-digital-twin-checkpoints.md) · [49-audit-work-packages.md](../../../docs/implementation/49-audit-work-packages.md) · [F80.md](../../../docs/implementation/features/F80.md) · [RUST-CONTRACT-INDEX.md](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

**REQ-922A9D94719912BA9971-R193-01.** Treat replayed observation identity as belonging to the original observed/simulated context and model edition; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-922A9D94719912BA9971-R193-01 (NotRun; verifies REQ-922A9D94719912BA9971-R193-01).** Same model/entity with simulated and observed sample at equal ticks retains two distinct contexts; replay simulation cannot overwrite observation.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** P098 checkpoint scope, durable event linkage and live-observation policy.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate supplied model/version and synthetic observed vs simulated origin tags on candidate only, not a live sensor observation. Keep distinct branch/source descriptor and typed scalar value; no simulation or control action. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [45-event-sourcing-and-digital-twins.md](../../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [domain_event.contract.md](domain_event.contract.md) · [event.contract.md](event/event.contract.md) · [event_metadata.contract.md](event/event_metadata.contract.md) · [mod.contract.md](event/mod.contract.md).

**REQ-922A9D94719912BA9971-R195-01.** This digital_twin role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-922A9D94719912BA9971-R195-01 (NotRun; verifies REQ-922A9D94719912BA9971-R195-01).** Two candidates same ticks and value, branches Observed vs Simulated, remain different origins; model-version mismatch refuses before output; no actuator call. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/digital_twin.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-EVENT1-candidate-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-922A9D94719912BA9971-R196-01.** Preserve exact approved role crates/samueldb-model/src/digital_twin.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-922A9D94719912BA9971-R196-01 (NotRun; verifies REQ-922A9D94719912BA9971-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/digital_twin.contract.md membership and scope MODEL-EVENT1-candidate-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-922A9D94719912BA9971-R235-01.** Exact model/version/source/branch and declared typed value; no simulator. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-922A9D94719912BA9971-R235-01 (NotRun in documentary register; separate local evidence).** Actual wrong model version refused. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
