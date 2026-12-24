---
document_id: "SDB-DOC-23D434B2D17094D1F0AC"
title: "Rust contract: crates/samueldb-adaptive/src/workload.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/workload.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/workload.contract.md"
implementation_path: "crates/samueldb-adaptive/src/workload.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-23D434B2D17094D1F0AC-813FFB0E44","REQ-23D434B2D17094D1F0AC-6D2BA34116","REQ-23D434B2D17094D1F0AC-R154-01","REQ-23D434B2D17094D1F0AC-R154-02","REQ-23D434B2D17094D1F0AC-R193-01","REQ-23D434B2D17094D1F0AC-R195-01","REQ-23D434B2D17094D1F0AC-R196-01","REQ-23D434B2D17094D1F0AC-R233-01"]
test_ids: ["TEST-23D434B2D17094D1F0AC-A2E94225D0","TEST-23D434B2D17094D1F0AC-1559B87472","TEST-23D434B2D17094D1F0AC-A565AFE1CA","TEST-23D434B2D17094D1F0AC-R154-01","TEST-23D434B2D17094D1F0AC-R154-02","TEST-23D434B2D17094D1F0AC-R193-01","TEST-23D434B2D17094D1F0AC-R195-01","TEST-23D434B2D17094D1F0AC-R196-01","TEST-23D434B2D17094D1F0AC-R233-01"]
referenced_requirement_ids: ["F52","F74","P099"]
prior_document_sha256: "f2ddc637258f3caeb602e4633ddba15449966433c727b646a4afba68eb8b28e0"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "59b53fe9f987cbc93fa9f52f14a4348217fe23fb705ad4f3701647cb9937c4f9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-23D434B2D17094D1F0AC-813FFB0E44","REQ-23D434B2D17094D1F0AC-6D2BA34116"],"dependency":["TEST-23D434B2D17094D1F0AC-A565AFE1CA"],"verification":["TEST-23D434B2D17094D1F0AC-A565AFE1CA"]}}
paired_requirement_tests: [{"requirement":"REQ-23D434B2D17094D1F0AC-R154-01","test":"TEST-23D434B2D17094D1F0AC-R154-01","status":"NotRun"},{"requirement":"REQ-23D434B2D17094D1F0AC-R154-02","test":"TEST-23D434B2D17094D1F0AC-R154-02","status":"NotRun"},{"requirement":"REQ-23D434B2D17094D1F0AC-R193-01","test":"TEST-23D434B2D17094D1F0AC-R193-01","status":"NotRun"},{"requirement":"REQ-23D434B2D17094D1F0AC-R195-01","test":"TEST-23D434B2D17094D1F0AC-R195-01","status":"NotRun"},{"requirement":"REQ-23D434B2D17094D1F0AC-R196-01","test":"TEST-23D434B2D17094D1F0AC-R196-01","status":"NotRun"},{"requirement":"REQ-23D434B2D17094D1F0AC-R233-01","test":"TEST-23D434B2D17094D1F0AC-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve typed cohort schema and aggregation policy, including allowed strata and minimum coverage."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/workload.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/workload.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded scoped samples with snapshot/control policies → measured or estimated typed summary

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

A cohort binds operator mix, arrival/concurrency envelope, artifact lineage and predeclared warm/cold status. Do not compare warmed treatment with cold baseline by averaging elapsed times. If a cohort has out-of-envelope input or incomplete recording, mark comparison unqualified rather than silently removing the inconvenient sample.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M17-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-012), [M17-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-015), [M17-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-018).

Scope cohorts by authority, workload kind and actual comparable resource/durability envelope. Two tenants with the same query shape cannot share protected object IDs or automatically inherit a recommendation. Latency distributions cannot establish retention eligibility or comparable authorized compaction measurements.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedSampleSeries and declared comparable cohort; output qualified workload summary including uncertainty and failure populations. Match source generation, sampling/measurement convention and admission semantics before aggregation. Missing samples leave bounded Unknown; never combine denied tenant rows. Fixture: same operation shape across separate tenants does not justify merging resource recommendations.

## Paired interface R089 · Q10

[Integration rule Q10](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q10) · [Counterpart](../../../crates/samueldb-adaptive/src/observation.contract.md).

Q10 · Consumer of observation. Group only matched authorized measurement classes at comparable cuts, retaining explicit failures/missingness and no cross-tenant ID linkage. If required evidence is incomplete return Unknown rather than compare means over silently successful samples. Fixture: missing canceled-treatment sample cannot prove favorable trial even when its remaining observed median is lower.

## Implementation acceptance R097-QUERY-04

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D04 sample population parity. Under admitted tenant-local telemetry compare cohorts with completed observations [20,30] and a separately labeled canceled attempt; preserve sample and outcome counts. Control mix same-shape samples from another tenant or discard required canceled evidence: result cannot qualify as equivalent matched cohort. Record permitted aggregate only, drop private rows and leave proposal state untouched.

## End-to-end schedule R099-Q08-2

[Implementation schedule Q08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q08) · [Step 1](../../../crates/samueldb-adaptive/src/observation.contract.md#end-to-end-schedule-r099-q08-1) · [Step 3](../../../crates/samueldb-adaptive/src/cache_advisor.contract.md#end-to-end-schedule-r099-q08-3). Documentary acceptance only; not executed.

Q08/2 matched cohort. Group matching scoped inputs of g with their coverage labels; don't combine tenant or generation groups by similar display shape, and preserve explicit absent measurement state. Qualified complete cohort can supply advisory comparison; control yields incomplete basis. Release aggregation scratch when cohort refuses, emit sanitized aggregate basis without live artifact lease.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Collect same-generation cohort scope and full population of observed successes, failures, bypass and unavailable states. Independent count across synthetic windows confirms missing bypass cannot reproduce previous complete comparison basis. Merging evidence across tenant/generation, dropping failed samples from cost comparison or treating Unknown as favorable efficiency blocks signoff; record scoped aggregation scratch release.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Accept authorized sanitized observations through approved sources, preserving operation outcome and measurement provenance. Freeze exact tenant/generation/cohort and comparable evidence shape before aggregation, then hand bounded modeled workload to advisor. Incomplete cover or incomparable resources preserves Unknown; no merging foreign scope, injecting zero for failed cohorts, or reaching into runtime providers to fill gaps covertly.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Complete matched cohort under same tenant/generation, including appropriately classified failures/bypass, may support advisory comparisons. Missing required events or mixed scopes yields Unknown/noncomparable instead of zero workload or inferred cheaper candidate. Release sample/aggregation scratch, retry through independently authorized measured cohort preserving outcomes, not cherry-picking successful observations or unverified cross-scope aggregates.

## Master clause reconciliation R117 M17-004

[Pinned master clause M17-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L911-L911) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m17-004). Reviewed-partial; design only, runtime NotRun.

Attribute reads, explicit bypass, failed reads and write attempts to qualified observed operation classes before advising; staged or canceled writes cannot be counted as committed data effects. Preserve admitted resource-basis and time-window identity when comparing paired workloads. Unknown event gaps stay explicit, and a matching raw read/write ratio across different retention or durability classes does not imply equivalent cost or recommendation safety.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional scoped workload model beyond G1-V checked resource accounting. Require verified complete role-labeled comparable cohorts including missing/failure/bypass statuses and current measurement units, with independent stale generation and cross-scope controls. Change in population basis requires qualification anew. Until then do not present missing cohorts as zero or export workload information across tenants.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build comparable cohort from authorized scoped observations through allowed observability/resource boundaries, not direct database scans or foreign tenant sampling. Workload owns measurement semantics only; it has no lease over active index/store or permission to change concurrency. Missing generation, kind or completeness remains Unknown, not zero, and cannot authorize enriched collection to improve apparent coverage.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Build synthetic cohort containing matched successes, failures, cancellation and bypass under one admitted tenant/generation, then independently count from original scoped observation ledger without success-only averaging. Control add equal-shaped event from another tenant or incomplete failure population; no comparable cohort/higher-confidence estimate from union or discarded cases. Retain outcome classes, role-scoped eligibility and sanitized aggregate, not raw private transcript.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-23D434B2D17094D1F0AC-813FFB0E44 | 12 | requirement_group |
| REQ-23D434B2D17094D1F0AC-6D2BA34116 | 17 | requirement_group |
| TEST-23D434B2D17094D1F0AC-A2E94225D0 | 22 | evidence_group |
| TEST-23D434B2D17094D1F0AC-1559B87472 | 61 | evidence_group |
| TEST-23D434B2D17094D1F0AC-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: Input ScopedSampleSeries and declared comparable cohort; output qualified workload summary including uncertainty and failure populations. Match source generation, sampling/measurement convention and admission semantics before aggregation. Missing samples leave bounded Unknown; never combine denied tenant rows. Fixture: same operation shape across separate tenants does not justify merging resource recommendations. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate estimates/actuals, maintain exact context, mask confidential labels and invalidate stale observations; existing IDs REQ-23D434B2D17094D1F0AC-813FFB0E44, REQ-23D434B2D17094D1F0AC-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Build comparable cohort from authorized scoped observations through allowed observability/resource boundaries, not direct database scans or foreign tenant sampling. Workload owns measurement semantics only; it has no lease over active index/store or permission to change concurrency. Missing generation, kind or completeness remains Unknown, not zero, and cannot authorize enriched collection to improve apparent coverage.; existing IDs TEST-23D434B2D17094D1F0AC-A565AFE1CA | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Complete matched cohort under same tenant/generation, including appropriately classified failures/bypass, may support advisory comparisons. Missing required events or mixed scopes yields Unknown/noncomparable instead of zero workload or inferred cheaper candidate. Release sample/aggregation scratch, retry through independently authorized measured cohort preserving outcomes, not cherry-picking successful observations or unverified cross-scope aggregates. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R135; L102: Build synthetic cohort containing matched successes, failures, cancellation and bypass under one admitted tenant/generation, then independently count from original scoped observation ledger without success-only averaging. Control add equal-shaped event from another tenant or incomplete failure population; no comparable cohort/higher-confidence estimate from union or discarded cases. Retain outcome classes, role-scoped eligibility and sanitized aggregate, not raw private transcript.; existing IDs TEST-23D434B2D17094D1F0AC-A565AFE1CA | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-23D434B2D17094D1F0AC-813FFB0E44, REQ-23D434B2D17094D1F0AC-6D2BA34116 and existing verification identifiers TEST-23D434B2D17094D1F0AC-A565AFE1CA are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Approved scope/window, typed telemetry roles and resource units → comparable workload summary. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [419-r088-complete-file-implementation-handoff.md](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-23D434B2D17094D1F0AC-R154-01.** MUST include measured failure, bypass and missing populations separately from success

**TEST-23D434B2D17094D1F0AC-R154-01 (NotRun; verifies REQ-23D434B2D17094D1F0AC-R154-01).** 10 successful queries, 3 failed, 2 canceled and 1 missing: success-only rate cannot represent full population. (NotRun).

**REQ-23D434B2D17094D1F0AC-R154-02.** MUST distinguish comparable cohort generations and observer scope

**TEST-23D434B2D17094D1F0AC-R154-02 (NotRun; verifies REQ-23D434B2D17094D1F0AC-R154-02).** Cohort A reads tenant A c9, cohort B tenant B or c10; no blended improvement rate from unauthorized mismatched populations. (NotRun).

### Applicability and remaining decisions

Later optional scoped workload model. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Build a cohort summary solely from the sealed expected attempt list. Record terminal classes separately (success, typed failure, other observed outcome, scheduled missing and skipped as appropriate to declared policy) and denominator once per attempt. Do not merge windows with incompatible units, generation or strata; keep actual counters distinct from latency estimates.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [398-r059-forecast-and-anomaly-contract.md](../../../docs/implementation/398-r059-forecast-and-anomaly-contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-23D434B2D17094D1F0AC-R193-01.** Workload aggregation MUST deduplicate exact retries and preserve negative outcome population when comparing cohorts.

**TEST-23D434B2D17094D1F0AC-R193-01 (NotRun; verifies REQ-23D434B2D17094D1F0AC-R193-01).** A has 5 scheduled attempts, 3 successful, 1 observed timeout, 1 missing. With replay of one success its success rate remains 3/5, not 4/5 or 3/3. Comparing B with 3 successful out of 3 requires declared comparability/coverage before ranking.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve typed cohort schema and aggregation policy, including allowed strata and minimum coverage..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Summarize(window:&OwnedWindow,grant)→OwnedSummary with exact expected, observed, success, observed-failure, skipped, missing counts and metric-present count. Iterate original ordinal; checked increment according to mutually exclusive statuses; assert expected=observed+skipped+missing and observed=success+observed-failure (other declared observed terminal class treated as failure for success rate). Metric presence separate from outcome; compute sum only of present metric with exact u128, never impute absent. Coverage=observed/expected; zero expected leaves ratio unavailable. Success per scheduled denominator expected, not surviving observed only. Summary includes seal identity and exact units/epochs; same ID replay never changes input.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [observation.contract.md](observation.contract.md).

**REQ-23D434B2D17094D1F0AC-R195-01.** Summary MUST close counted population and retain metric coverage independently of success or observation counts.

**TEST-23D434B2D17094D1F0AC-R195-01 (NotRun; verifies REQ-23D434B2D17094D1F0AC-R195-01).** AL02: 5 expected, 3 successes,1 timeout observed,1 missing => coverage 4/5, success3/5, not 3/3. If one success lacks metric, metric count remains separate. Empty window has unavailable ratio. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/workload.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-23D434B2D17094D1F0AC-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/workload.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-23D434B2D17094D1F0AC-R196-01 (NotRun; verifies REQ-23D434B2D17094D1F0AC-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/workload.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-23D434B2D17094D1F0AC-R233-01.** Immutable source-window and exact current grant binding; checked mutually exclusive population counts, independent metric count and u128 sum, ratios use full scheduled denominator and empty population unavailable. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-23D434B2D17094D1F0AC-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL02 5 expected 4 observed 3 success, coverage4/5, success3/5; metric coverage separate. Verify selected actual source and default-off graph separately, no production qualification.
