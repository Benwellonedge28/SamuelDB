---
document_id: "SDB-DOC-D49E386905BE4B5497CD"
title: "Rust contract: crates/samueldb-adaptive/src/prediction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/prediction.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/prediction.contract.md"
implementation_path: "crates/samueldb-adaptive/src/prediction.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D49E386905BE4B5497CD-9E73E878F3","REQ-D49E386905BE4B5497CD-53D0C7ED15","REQ-D49E386905BE4B5497CD-R154-01","REQ-D49E386905BE4B5497CD-R154-02","REQ-D49E386905BE4B5497CD-R193-01","REQ-D49E386905BE4B5497CD-R195-01","REQ-D49E386905BE4B5497CD-R196-01","REQ-D49E386905BE4B5497CD-R196-02","REQ-D49E386905BE4B5497CD-R233-01"]
test_ids: ["TEST-D49E386905BE4B5497CD-2B1D6194EB","TEST-D49E386905BE4B5497CD-722E1AEF94","TEST-D49E386905BE4B5497CD-EB5F2AB0C0","TEST-D49E386905BE4B5497CD-R154-01","TEST-D49E386905BE4B5497CD-R154-02","TEST-D49E386905BE4B5497CD-R193-01","TEST-D49E386905BE4B5497CD-R195-01","TEST-D49E386905BE4B5497CD-R196-01","TEST-D49E386905BE4B5497CD-R196-02","TEST-D49E386905BE4B5497CD-R233-01"]
referenced_requirement_ids: ["F52","F74","P078"]
prior_document_sha256: "6455d7bf8a8983f50f221fc508d03a394e28f06695815d450183c93f8d8c3dae"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7654412abf3de266428950995f514e061d8c9a3ec2f4588d58ac4120cdb409f1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D49E386905BE4B5497CD-9E73E878F3","REQ-D49E386905BE4B5497CD-53D0C7ED15"],"dependency":["TEST-D49E386905BE4B5497CD-EB5F2AB0C0"],"verification":["TEST-D49E386905BE4B5497CD-EB5F2AB0C0"]}}
paired_requirement_tests: [{"requirement":"REQ-D49E386905BE4B5497CD-R154-01","test":"TEST-D49E386905BE4B5497CD-R154-01","status":"NotRun"},{"requirement":"REQ-D49E386905BE4B5497CD-R154-02","test":"TEST-D49E386905BE4B5497CD-R154-02","status":"NotRun"},{"requirement":"REQ-D49E386905BE4B5497CD-R193-01","test":"TEST-D49E386905BE4B5497CD-R193-01","status":"NotRun"},{"requirement":"REQ-D49E386905BE4B5497CD-R195-01","test":"TEST-D49E386905BE4B5497CD-R195-01","status":"NotRun"},{"requirement":"REQ-D49E386905BE4B5497CD-R196-01","test":"TEST-D49E386905BE4B5497CD-R196-01","status":"NotRun"},{"requirement":"REQ-D49E386905BE4B5497CD-R196-02","test":"TEST-D49E386905BE4B5497CD-R196-02","status":"NotRun"},{"requirement":"REQ-D49E386905BE4B5497CD-R233-01","test":"TEST-D49E386905BE4B5497CD-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Need selected forecast method, uncertainty definition, coverage and admitted horizon domain."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/prediction.rs

**Revision 044 P078:** [Candidate refinement](../../../docs/implementation/261-p078-workload-forecasting.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/prediction.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped workload history and qualified forecast context → non-authorizing prediction with horizon and uncertainty, or Unknown.

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate estimates/actuals, maintain exact context, mask confidential labels and invalidate stale observations

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientEvidence on scope, missing or drift

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A stale histogram cannot by itself authorize plan mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Forecasts attach horizon, units, coverage and explicit uncertainty from one approved workload cohort. A predicted storage exhaustion does not resize grants. Compare measurements only over compatible retained windows; unobserved variants remain Unknown, not zero demand.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedWorkloadHistory and QualifiedForecastContext; output versioned forecast with uncertainty/coverage, never admission authority. Check temporal basis and represent explicit gap or Unknown, separate historical from projected counts, and release sample budget on refusal. Fixture: known empty observation is usable evidence; an unavailable future estimate cannot default to zero or preallocate unlimited capacity.

## Paired interface R091 · J12

[Integration rule J12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j12) · [Counterpart](../../../crates/samueldb-adaptive/src/cache_advisor.contract.md).

J12 producer for cache_advisor. Export only scoped non-authorizing forecast with complete evidence basis, horizon/uncertainty and Unknown when unavailable; observed pressure and estimated trend are distinct. Fixture: projected high use can supplement matched telemetry; absent horizon cannot be interpreted as known zero waiter demand.

## Implementation acceptance R095-QUERY-26

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B26 requested horizon cannot be inferred. With tenant-local approved complete matching history and declared horizon H, return a forecast with uncertainty and basis. Control same data but stale horizon/measure source generation; result Unknown or refused, never default zero future load, permission or capacity reservation. Distinguish observed and forecast evidence and release private cohort memory after publication/failure.

## End-to-end schedule R102-Q01-1

[Implementation schedule Q01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q01) · [Step 2](../../../crates/samueldb-adaptive/src/index_advisor.contract.md#end-to-end-schedule-r102-q01-2) · [Step 3](../../../crates/samueldb-adaptive/src/lib.contract.md#end-to-end-schedule-r102-q01-3). Documentary acceptance only; not executed.

Q01 role 1. For an approved tenant-local advisory run, freeze workload history, horizon H and source generation g. Produce scoped forecast with qualified observation cover and bounded uncertainty, not a placement or index grant. Control omit required sampling interval or change g between frozen evidence and forecast input: report Unknown, dispose private leased samples, and do not substitute zero load.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Measure horizon, source window generation, coverage and uncertainty status in scoped optional forecast. Independent fixture validator assigns Unknown when required interval loses cover; compare two otherwise equal histories, one fully observed and one missing. Any conversion of missing interval to known zero load, authority to resize resources, or action granted from forecast blocks signoff; release sample leases.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build forecast over approved scoped observation windows through allowed observability/resource interfaces, binding generation, horizon and uncertainty before advisory handoff. Evidence is prediction, not data action; only admitted owner can consider it alongside actual counters. Unknown required sample or stale scope yields Unknown/refusal, never zero forecast, guaranteed resource availability or new capacity authority.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Qualified comparable scope, history and horizon can produce bounded forecast with uncertainty to adviser. Missing mandatory measurement or stale generation is Unknown, not future zero or grant to allocate capacity. Release private sampled inputs through actual ownership, retain accurate historical basis where authorized. Retry after refreshed scoped complete observation, not blending another tenant or retrospectively omitting failures to improve degree of certainty.

## Master clause reconciliation R117 M17-020

[Pinned master clause M17-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L930-L930) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m17-020). Reviewed-partial; design only, runtime NotRun.

A capacity estimate may refer only to its declared time horizon, scope/generation, input coverage and included resource classes. Keep estimated demand separate from actual granted capacity and existing retained bytes/pins. An estimate over completed reads with unknown queued writes cannot safely act as total capacity demand or justify admission changes until independently qualified evidence joins those categories.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later explicitly scoped observation-only capacity projection, not G1-V release blocker. Need approved complete comparable cohort and measured unknown/missing observation distinction, exact units/horizon and privacy-safe output. Until qualified no forecast-driven reservation, scheduling or cache/index change, and missing telemetry never defaults to zero or manufactured observed values.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use approved scoped observation cohorts and resource/governance context; prediction must not depend on concrete workload sources or activate cache/placement through advisory output. Keep forecast distinct from actual sampled counters and independent stage grants. Missing horizon, observation cover or authorization yields Unknown/refusal and never implicit reservation, remote telemetry or projection to a hidden tenant.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Use bounded approved complete windows at telemetry generation g to request horizon H. Independent fixture classifies result as projected demand with declared uncertainty/evidence basis only. Remove mandatory interval or reapply basis after source generation change: expected Unknown, not forecast of zero or reliable capacity claim. Retain approved scope, horizon, observed-vs-forecast labels and no actual admission/reservation changes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L37: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R124 | Review section |
| Observability | L57: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D49E386905BE4B5497CD-9E73E878F3 | 14 | requirement_group |
| REQ-D49E386905BE4B5497CD-53D0C7ED15 | 19 | requirement_group |
| TEST-D49E386905BE4B5497CD-2B1D6194EB | 24 | evidence_group |
| TEST-D49E386905BE4B5497CD-722E1AEF94 | 57 | evidence_group |
| TEST-D49E386905BE4B5497CD-EB5F2AB0C0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: Input ScopedWorkloadHistory and QualifiedForecastContext; output versioned forecast with uncertainty/coverage, never admission authority. Check temporal basis and represent explicit gap or Unknown, separate historical from projected counts, and release sample budget on refusal. Fixture: known empty observation is usable evidence; an unavailable future estimate cannot default to zero or preallocate unlimited capacity. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Separate estimates/actuals, maintain exact context, mask confidential labels and invalidate stale observations; existing IDs REQ-D49E386905BE4B5497CD-9E73E878F3, REQ-D49E386905BE4B5497CD-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R128; L92: Use approved scoped observation cohorts and resource/governance context; prediction must not depend on concrete workload sources or activate cache/placement through advisory output. Keep forecast distinct from actual sampled counters and independent stage grants. Missing horizon, observation cover or authorization yields Unknown/refusal and never implicit reservation, remote telemetry or projection to a hidden tenant.; existing IDs TEST-D49E386905BE4B5497CD-EB5F2AB0C0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R114; L74: Qualified comparable scope, history and horizon can produce bounded forecast with uncertainty to adviser. Missing mandatory measurement or stale generation is Unknown, not future zero or grant to allocate capacity. Release private sampled inputs through actual ownership, retain accurate historical basis where authorized. Retry after refreshed scoped complete observation, not blending another tenant or retrospectively omitting failures to improve degree of certainty. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R135; L98: Use bounded approved complete windows at telemetry generation g to request horizon H. Independent fixture classifies result as projected demand with declared uncertainty/evidence basis only. Remove mandatory interval or reapply basis after source generation change: expected Unknown, not forecast of zero or reliable capacity claim. Retain approved scope, horizon, observed-vs-forecast labels and no actual admission/reservation changes.; existing IDs TEST-D49E386905BE4B5497CD-EB5F2AB0C0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D49E386905BE4B5497CD-9E73E878F3, REQ-D49E386905BE4B5497CD-53D0C7ED15 and existing verification identifiers TEST-D49E386905BE4B5497CD-EB5F2AB0C0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped measured history, estimator generation/units/horizon → labeled forecast or Unknown. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [261-p078-workload-forecasting.md](../../../docs/implementation/261-p078-workload-forecasting.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-D49E386905BE4B5497CD-R154-01.** MUST keep forecasts distinct from measured counters with pinned units/horizon

**TEST-D49E386905BE4B5497CD-R154-01 (NotRun; verifies REQ-D49E386905BE4B5497CD-R154-01).** Forecast 100MB next hour from observed 80MB; result labeled estimate, actual remains 80MB, not 100MB. (NotRun).

**REQ-D49E386905BE4B5497CD-R154-02.** MUST refuse confidence from incomparable or missing sample window

**TEST-D49E386905BE4B5497CD-R154-02 (NotRun; verifies REQ-D49E386905BE4B5497CD-R154-02).** Provider swaps MB to entries or changes generation midseries; no trusted forecast without qualified mapping/window. (NotRun).

### Applicability and remaining decisions

Later observation-only forecast. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

The forecast producer receives a sealed comparable history, explicit target metric, method/version, horizon and uncertainty contract. Require the method to use only data at or before the declared cut and emit forecast provenance. Distinguish a qualified estimate from observation; unsupported horizons or incomplete comparable basis yield Unknown. Predictions cannot change actual counters, resource quota, or plan eligibility.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [398-r059-forecast-and-anomaly-contract.md](../../../docs/implementation/398-r059-forecast-and-anomaly-contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-D49E386905BE4B5497CD-R193-01.** Prediction MUST reject evidence after the declared training cut and never relabel observed incomplete history as a complete training window.

**TEST-D49E386905BE4B5497CD-R193-01 (NotRun; verifies REQ-D49E386905BE4B5497CD-R193-01).** At cut 5 the sealed observations are [10,20] and a third sample scheduled missing. A value 30 observed at cut 6 is not a replacement; if the declared required coverage is complete, no estimate. A forecast at cut 6 with complete separately sealed history is a new result.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Need selected forecast method, uncertainty definition, coverage and admitted horizon domain..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Forecast(history,cut,step,horizon,minResiduals,qL,qU,grant)→EstimateOrUnknown. Select explicit local last-observed-value method only (horizon one qualified positive step; unsupported larger horizon until separate profile). Require at least one contiguous fully observed comparable closed bucket through cut in same scope/meter/version. Point = final metric (u64 labelled estimate). For each independently completed walk-forward residual of this method on preceding adjacent buckets only, residual actual-current minus prior bucket point as signed i128; do not include later cut. Each origin learned exclusively from previous sample. Require minResiduals≥1 and residual count≥minResiduals and positive percentile numerators≤denominator, qL≤qU. Sort signed exact residuals via budgeted deterministic insertion; nearest rank ceil(q*n) using checked exact product and division (rank in 1..n, checked native). Interval endpoints point + chosen residuals checked i128, no clamp to zero inventing certainty (forecast interval is uncertainty not physical allocation). Sparse or incomplete history gives Unknown; qualified point may lack interval and explicitly report unavailable.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [398-r059-forecast-and-anomaly-contract.md](../../../docs/implementation/398-r059-forecast-and-anomaly-contract.md) · [workload.contract.md](workload.contract.md).

**REQ-D49E386905BE4B5497CD-R195-01.** Forecast MUST use only complete comparable preceding buckets and exact nearest-rank residuals, never label estimate as an actual observation.

**TEST-D49E386905BE4B5497CD-R195-01 (NotRun; verifies REQ-D49E386905BE4B5497CD-R195-01).** AL03: observed buckets [10,8,7,11,20] through cut, residuals [−2,−1,4,9], one-step point20, qL=1/4,qU=3/4 => interval [18,24]; after-cut bucket30 ignored. Missing bucket inside declared contiguous history returns Unknown. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/prediction.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D49E386905BE4B5497CD-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/prediction.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D49E386905BE4B5497CD-R196-01 (NotRun; verifies REQ-D49E386905BE4B5497CD-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/prediction.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. adaptive-local1 -> tests/integration/forecast_explain_rebuild.rs (relative ../../../tests/integration/forecast_explain_rebuild.rs).

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [forecast_explain_rebuild.contract.md](../../../tests/integration/forecast_explain_rebuild.contract.md).

**REQ-D49E386905BE4B5497CD-R196-02.** crates/samueldb-adaptive/src/prediction.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-D49E386905BE4B5497CD-R196-02 (NotRun; verifies REQ-D49E386905BE4B5497CD-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/forecast_explain_rebuild.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-D49E386905BE4B5497CD-R233-01.** Exact contiguous admitted closed-bucket history through selected cut, last value estimate, checked signed preceding residuals sorted under charge, positive exact nearest-rank interval, post-cut metric ignored and insufficient residual count produces unavailable interval. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-D49E386905BE4B5497CD-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL03 [10,8,7,11,20] intervals [18,24], future 30 ignored, missing unknown, larger horizon unsupported. Verify selected actual source and default-off graph separately, no production qualification.
