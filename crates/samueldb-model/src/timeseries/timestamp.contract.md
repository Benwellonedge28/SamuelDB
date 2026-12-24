---
document_id: "SDB-DOC-997E1D9FBDDED5E53F8A"
title: "Rust contract: crates/samueldb-model/src/timeseries/timestamp.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/timeseries/timestamp.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/timeseries/timestamp.contract.md"
implementation_path: "crates/samueldb-model/src/timeseries/timestamp.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-997E1D9FBDDED5E53F8A-813FFB0E44","REQ-997E1D9FBDDED5E53F8A-6D2BA34116","REQ-997E1D9FBDDED5E53F8A-R153-01","REQ-997E1D9FBDDED5E53F8A-R153-02","REQ-997E1D9FBDDED5E53F8A-R165-01","REQ-997E1D9FBDDED5E53F8A-R193-01","REQ-997E1D9FBDDED5E53F8A-R195-01","REQ-997E1D9FBDDED5E53F8A-R196-01"]
test_ids: ["TEST-997E1D9FBDDED5E53F8A-A2E94225D0","TEST-997E1D9FBDDED5E53F8A-E3C1872F0A","TEST-997E1D9FBDDED5E53F8A-26A923AB66","TEST-997E1D9FBDDED5E53F8A-R153-01","TEST-997E1D9FBDDED5E53F8A-R153-02","TEST-997E1D9FBDDED5E53F8A-R165-01","TEST-997E1D9FBDDED5E53F8A-R193-01","TEST-997E1D9FBDDED5E53F8A-R195-01","TEST-997E1D9FBDDED5E53F8A-R196-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "d657e28060604d09e0c38b9a99b05ff8236167a0a58aa862a3d7a1f9d2f27a33"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9e1c8c48901665af0bdc406948996fc22813cb5b5e05b273296bff41583805ce"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-997E1D9FBDDED5E53F8A-813FFB0E44","REQ-997E1D9FBDDED5E53F8A-6D2BA34116"],"dependency":["TEST-997E1D9FBDDED5E53F8A-26A923AB66"],"verification":["TEST-997E1D9FBDDED5E53F8A-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-997E1D9FBDDED5E53F8A-R153-01","test":"TEST-997E1D9FBDDED5E53F8A-R153-01","status":"NotRun"},{"requirement":"REQ-997E1D9FBDDED5E53F8A-R153-02","test":"TEST-997E1D9FBDDED5E53F8A-R153-02","status":"NotRun"},{"requirement":"REQ-997E1D9FBDDED5E53F8A-R165-01","test":"TEST-997E1D9FBDDED5E53F8A-R165-01","status":"NotRun"},{"requirement":"REQ-997E1D9FBDDED5E53F8A-R193-01","test":"TEST-997E1D9FBDDED5E53F8A-R193-01","status":"NotRun"},{"requirement":"REQ-997E1D9FBDDED5E53F8A-R195-01","test":"TEST-997E1D9FBDDED5E53F8A-R195-01","status":"NotRun"},{"requirement":"REQ-997E1D9FBDDED5E53F8A-R196-01","test":"TEST-997E1D9FBDDED5E53F8A-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Time context/precision conversion registry"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-TS1-window-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/timeseries/timestamp.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/timeseries/timestamp.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Versioned typed scalar/context → checked normalized semantic metadata

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep metadata separate from ambient workstation configuration; bound conversion and overflow

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue or IncompatibleContext on unknowable source type

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Old version stays comparable only through declared conversion
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Atomic time-series correction across buckets (R075)

Rebind replacement tick using the same qualified event-time context and mathematical floor bucket rule, including negative ticks. Do not rewrite original ingestion or recorded time. Correction acquires its own recorded coordinate; later truth cannot overwrite older snapshot values.

## Scoped graph, spatial incidence and temporal identity (R081)

Compare exact ticks only after qualifying clock, epoch, resolution and required descriptor revisions. A presentation zone does not change the admitted instant; offset-free ambiguous local text cannot be interpreted through workstation defaults. Use separate typed positions for timeseries observation and recorded cut; numerical equality between the two never authorizes substitution.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-013](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-013), [M08-034](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-034).

Keep exact signed event tick and named axis edition in sample ordering; processing/ingestion and commit coordinates are separate stamps. Reject a cross-axis sample until explicit mapping qualifies without implicit precision loss. Fixture event tick -1 received later than event tick 0 still sorts first on the declared axis, irrespective of receipt or log order.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

MapExactTicks takes signed integral source tick, pinned exact source and target axis/epoch and approved rational scale/offset mapping. Check context identity first, then compute signed exact rational target in bounded arithmetic; require integral output for fixed-tick profile. Fixture tick −3 at 3 ticks/sec maps to −2 at 2 ticks/sec with common origin; tick −1 in the same mapping yields −2/3 target ticks and refuses rather than truncating toward zero.

## Paired interface R089 · N08

[Integration rule N08](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n08) · [Counterpart](../../../../crates/samueldb-types/src/temporal_context.contract.md).

N08 ← crates/samueldb-types/src/temporal_context.contract.md. BindEventTick(value,axisEvidence,seriesDescriptor) requires matching axis/edition or exact qualified mapping and integral target tick; retain event tick separate from ingest and recorded coordinates. Fixture −1 under 3-ticks/sec→2-ticks/sec at common origin refuses −2/3 instead of truncating, and a freshly installed rule edition cannot convert an already pinned civil evidence token.

## Implementation acceptance R095-MODEL-24

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Exact mapping uses authorized same-origin axes: signed source tick −9 at 6 ticks/sec maps to −3 at 2 ticks/sec, while tick −8 would give −8/3 and refuses. Keep observed and recorded clocks separate; no host timezone or default precision fallback. Failed conversion retains no modifiable sample or ordering proof.

## End-to-end schedule R099-N05-1

[Implementation schedule N05](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n05) · [Step 2](../../../../crates/samueldb-model/src/timeseries/sample.contract.md#end-to-end-schedule-r099-n05-2) · [Step 3](../../../../crates/samueldb-model/src/timeseries/window.contract.md#end-to-end-schedule-r099-n05-3). Documentary acceptance only; not executed.

N05 role 1/3 · Convert signed source tick −18 at 6 ticks/sec to common-origin target −6 at 2 ticks/sec under named exact mapping. Attempt replacement source −17: nonintegral −17/3 target ticks refuses before ordered sample admission. Keep event time separate from ingest/commit and transfer no rejected sample clock evidence.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R099-N05 solve the independently declared common-origin mapping rationally: −18×2/6=−6, while −17×2/6=−17/3 has no exact integral tick. Capture observed event/ingest/recorded contexts separately. Rounded negative tick, default timezone/epoch, or handing a rejected time value to the sample bind path blocks signoff even if public ordering fixtures appear sorted.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take source event coordinate, immutable target axis edition and exact qualified mapping from temporal/context authorities through caller. Confirm exact integral target tick under bound semantics before ordering sample or passing event evidence to window; keep observed and recorded clocks independent. Missing rules/axis mapping or nonintegral precision conversion prevents sample admission, not rounded time or ambient epoch fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An exact qualified source-to-target tick mapping requires integral converted tick; nonintegral result or clock-axis/rule mismatch refuses rather than rounding or treating observed/recorded position as event time. Drop provisional mapped coordinate before ordered sample admission. Retry with qualified exact compatible mapping/precision or explicit separately supported import, not ambient timestamp conversion.

## Master clause reconciliation R118 M09-038

[Pinned master clause M09-038](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L408-L408) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-038). Reviewed-partial; design only, runtime NotRun.

Retain ingestion observation clock as distinct source-qualified metadata even when it numerically equals event time or recorded order. It may explain arrival or provenance but cannot select event-time bucket, applicable calibration or ordering cut. A sample observed arriving at 20 with event tick 8 still uses tick 8 in a qualified [0,10) event-time window, and missing exact event-time mapping refuses rather than substituting observed timestamp.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later qualified event-time normalization for SDL-TS1 and specifically admitted observations: exact integral tick under pinned time-axis/rules is required, distinct from recorded and ingest positions. Unknown context or nonintegral conversion refuses before bucket order, not rounded scheduling. Exit with negative ticks, rule/precision mismatches and preserved provenance under [394 r058 ingestion time contract](../../../../docs/implementation/394-r058-ingestion-time-contract.md) and [141 sdl ts1 time series profile](../../../../docs/implementation/141-sdl-ts1-time-series-profile.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Take event/observed/recorded axis identity and exact conversion evidence from shared types and authorized context owner. Preserve separate logical coordinates in model, never import platform clock or numeric as new direct edges to infer missing mapping. Nonintegral or incompatible contexts block event ordering/bucket use instead of rounding, substituting ingestion time or consulting local timezone.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-EXACT-TICKS: admitted common-origin mapping 6 ticks/sec→4 ticks/sec sends source 15 to integral 10, while source −5 maps to −10/3 and refuses integral output. Independently compute exact rational conversion and record original/target axis editions, event versus ingestion coordinates and zero staged sample on negative case. No rounded tick, host-clock default or recorded coordinate used as event time.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-010 · EventAxisTick](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-010)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L45: literal candidate | Review context |
| Determinism | L39: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R116 | Review section |
| Serialization | L109: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R126 | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-997E1D9FBDDED5E53F8A-813FFB0E44 | 12 | requirement_group |
| REQ-997E1D9FBDDED5E53F8A-6D2BA34116 | 17 | requirement_group |
| TEST-997E1D9FBDDED5E53F8A-A2E94225D0 | 22 | evidence_group |
| TEST-997E1D9FBDDED5E53F8A-E3C1872F0A | 65 | evidence_group |
| TEST-997E1D9FBDDED5E53F8A-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R088; L46: MapExactTicks takes signed integral source tick, pinned exact source and target axis/epoch and approved rational scale/offset mapping. Check context identity first, then compute signed exact rational target in bounded arithmetic; require integral output for fixed-tick profile. Fixture tick −3 at 3 ticks/sec maps to −2 at 2 ticks/sec with common origin; tick −1 in the same mapping yields −2/3 target ticks and refuses rather than truncating toward zero. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Keep metadata separate from ambient workstation configuration; bound conversion and overflow; existing IDs REQ-997E1D9FBDDED5E53F8A-813FFB0E44, REQ-997E1D9FBDDED5E53F8A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: Take event/observed/recorded axis identity and exact conversion evidence from shared types and authorized context owner. Preserve separate logical coordinates in model, never import platform clock or numeric as new direct edges to infer missing mapping. Nonintegral or incompatible contexts block event ordering/bucket use instead of rounding, substituting ingestion time or consulting local timezone.; existing IDs TEST-997E1D9FBDDED5E53F8A-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R116; L82: An exact qualified source-to-target tick mapping requires integral converted tick; nonintegral result or clock-axis/rule mismatch refuses rather than rounding or treating observed/recorded position as event time. Drop provisional mapped coordinate before ordered sample admission. Retry with qualified exact compatible mapping/precision or explicit separately supported import, not ambient timestamp conversion. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R132; L106: V132-EXACT-TICKS: admitted common-origin mapping 6 ticks/sec→4 ticks/sec sends source 15 to integral 10, while source −5 maps to −10/3 and refuses integral output. Independently compute exact rational conversion and record original/target axis editions, event versus ingestion coordinates and zero staged sample on negative case. No rounded tick, host-clock default or recorded coordinate used as event time.; existing IDs TEST-997E1D9FBDDED5E53F8A-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-997E1D9FBDDED5E53F8A-813FFB0E44, REQ-997E1D9FBDDED5E53F8A-6D2BA34116 and existing verification identifiers TEST-997E1D9FBDDED5E53F8A-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned axis/rule and typed coordinate → exact normalized tick. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [394-r058-ingestion-time-contract.md](../../../../docs/implementation/394-r058-ingestion-time-contract.md) · [141-sdl-ts1-time-series-profile.md](../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md).

### Normative behaviour and paired acceptance

**REQ-997E1D9FBDDED5E53F8A-R153-01.** MUST reject nonintegral conversion rather than rounding

**TEST-997E1D9FBDDED5E53F8A-R153-01 (NotRun; verifies REQ-997E1D9FBDDED5E53F8A-R153-01).** Source 3 half-ticks target integral tick; 1.5 cannot qualify exact target tick by rounding to 2. (NotRun).

**REQ-997E1D9FBDDED5E53F8A-R153-02.** MUST preserve observed/effective/recorded coordinate distinctions

**TEST-997E1D9FBDDED5E53F8A-R153-02 (NotRun; verifies REQ-997E1D9FBDDED5E53F8A-R153-02).** Event clock -3, observed clock 10, recorded c8; normalize event -3 without replacing with 10 or c8. (NotRun).

### Applicability and remaining decisions

Later exact event-time qualification. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish pinned axis/rule and typed coordinate under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [141-sdl-ts1-time-series-profile.md](../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [237-p037-event-time-window-corrections.md](../../../../docs/implementation/237-p037-event-time-window-corrections.md) · [394-r058-ingestion-time-contract.md](../../../../docs/implementation/394-r058-ingestion-time-contract.md).

**REQ-997E1D9FBDDED5E53F8A-R165-01.** Timestamp normalization MUST require declared time scale, precision and any applicable timezone/rule version, rejecting ambiguous civil local time when selected profile cannot resolve it; no substituting recorded position for timestamp.

**TEST-997E1D9FBDDED5E53F8A-R165-01 (NotRun; verifies REQ-997E1D9FBDDED5E53F8A-R165-01).** NotRun: Clock repeats a local civil time and source supplied no disambiguation; reject ambiguous conversion, even when transaction recorded index is known.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Bind timestamp tick value to explicit context/version; do not infer wall clock or civil timezone from host. Checked exact conversion must preserve comparison meaning under declared mapping. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-997E1D9FBDDED5E53F8A-R193-01.** Bind timestamp tick value to explicit context/version; do not infer wall clock or civil timezone from host; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-997E1D9FBDDED5E53F8A-R193-01 (NotRun; verifies REQ-997E1D9FBDDED5E53F8A-R193-01).** Equal ticks of distinct time-context versions refuse comparison absent qualified mapping.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Time context/precision conversion registry.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate signed exact Integer tick and stated axis context/version; no host timezone, UTC or wall-clock inference. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](mod.contract.md) · [sample.contract.md](sample.contract.md) · [window.contract.md](window.contract.md).

**REQ-997E1D9FBDDED5E53F8A-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-997E1D9FBDDED5E53F8A-R195-01 (NotRun; verifies REQ-997E1D9FBDDED5E53F8A-R195-01).** Tick -1 retained as exact negative and incompatible clock descriptor refused; no auto mapping to zero. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/timeseries/timestamp.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-TS1-window-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-997E1D9FBDDED5E53F8A-R196-01.** Preserve exact approved role crates/samueldb-model/src/timeseries/timestamp.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-997E1D9FBDDED5E53F8A-R196-01 (NotRun; verifies REQ-997E1D9FBDDED5E53F8A-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/timeseries/timestamp.contract.md membership and scope MODEL-TS1-window-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Validate exact signed arbitrary Integer tick under supplied immutable axis scope/version.

**REQ-R236-SRC-TIMESERIES-TIMESTAMP-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-TIMESERIES-TIMESTAMP-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
