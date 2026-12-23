---
document_id: "SDB-DOC-684A803E67304653FAEE"
title: "Contract: tests/integration/forecast_explain_rebuild.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "tests/integration/forecast_explain_rebuild.rs"
contract_level: 5
design_path: "tests/integration/forecast_explain_rebuild.contract.md"
implementation_path: "tests/integration/forecast_explain_rebuild.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-684A803E67304653FAEE-R154-01","REQ-684A803E67304653FAEE-R154-02","REQ-684A803E67304653FAEE-R193-01","REQ-684A803E67304653FAEE-R196-01","REQ-684A803E67304653FAEE-R197-01","REQ-684A803E67304653FAEE-R233-01"]
test_ids: ["TEST-684A803E67304653FAEE-440AC05233","TEST-684A803E67304653FAEE-C0A1699B44","TEST-684A803E67304653FAEE-E92D4DB7BD","TEST-684A803E67304653FAEE-R154-01","TEST-684A803E67304653FAEE-R154-02","TEST-684A803E67304653FAEE-R193-01","TEST-684A803E67304653FAEE-R196-01","TEST-684A803E67304653FAEE-R197-01","TEST-684A803E67304653FAEE-R233-01"]
referenced_requirement_ids: ["P078","P079","P080"]
prior_document_sha256: "4d19fde6981595ffa7f6141bc8edf4d921de46fe9ea1aa4494006d4a101b2adc"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d7868dbc8e987999c0400ec445d97937b5618001ec816071ad310dfd8b576f88"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-684A803E67304653FAEE-E92D4DB7BD"],"verification":["TEST-684A803E67304653FAEE-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-684A803E67304653FAEE-R154-01","test":"TEST-684A803E67304653FAEE-R154-01","status":"NotRun"},{"requirement":"REQ-684A803E67304653FAEE-R154-02","test":"TEST-684A803E67304653FAEE-R154-02","status":"NotRun"},{"requirement":"REQ-684A803E67304653FAEE-R193-01","test":"TEST-684A803E67304653FAEE-R193-01","status":"NotRun"},{"requirement":"REQ-684A803E67304653FAEE-R196-01","test":"TEST-684A803E67304653FAEE-R196-01","status":"NotRun"},{"requirement":"REQ-684A803E67304653FAEE-R197-01","test":"TEST-684A803E67304653FAEE-R197-01","status":"NotRun"},{"requirement":"REQ-684A803E67304653FAEE-R233-01","test":"TEST-684A803E67304653FAEE-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified P078–P080 forecast, optimizer explanation, rebuild/activation scopes."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual optimizer/rebuild activation held."}
approved_design_scopes: ["VERIFY-FORECAST_EXPLAIN_REBUILD: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/forecast_explain_rebuild.rs

**Proposed test source, design only.** Owner: testkit. [P078](../../docs/implementation/261-p078-workload-forecasting.md) · [P079](../../docs/implementation/262-p079-explainable-optimizer.md) · [P080](../../docs/implementation/263-p080-index-rebuild-and-recovery.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Supply deterministic synthetic observations 2,4,8, then replace observation 8 at a newer cut. Track observation identity/version in forecast and explanation evidence; an old valid explanation cannot justify new-cut output. A rebuild must select its exact declared input cut or refuse, not fill from latest.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Train deterministic candidate only on declared cut W where ordinal series is [2,4,8], rebuild twice with identical admitted estimators, assuming same immutable forecast artifact inputs; compare exact result and explanation evidence identity where declared reproducible. Remove the middle observation proof, require no completed bound forecast even if numeric outputs happen to coincide.

## Paired interface R091 · L10

[Integration rule L10](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l10) · [Counterpart](../../tests/integration/sparse_views_and_ocr_exports.contract.md).

L10 analytical half paired with sparse_views_and_ocr_exports: use explicitly admitted exact mean workload on W=[1,3,5] and W+1=[1,3,8], expecting 3 and 4. A missing W input proof with retained output 3 cannot qualify explanation completeness. Emit estimator, input cut and result/provenance classes separately.

## Implementation acceptance R095-TESTS-21

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B21 setup: admitted exact mean estimator, cut W observations [3,6,9] independently imply 6. Interrupt promotion of explanation by invalidating W's exact third observation witness; precomputed 6 cannot make complete provenance. Refuse released forecast/explanation under this candidate, discard stale attempt and record named cut and witness completeness. Positive all three witnesses preserve 6; later observations are not substitutes.

## End-to-end schedule R100-V06-1

[Implementation schedule V06](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v06) · [Step 2](../../tests/integration/adaptive_shadow_and_rollback.contract.md#end-to-end-schedule-r100-v06-2) · [Step 3](../../tests/integration/sparse_views_and_ocr_exports.contract.md#end-to-end-schedule-r100-v06-3). Documentary acceptance only; not executed.

V06 setup: specifically admitted exact mean profile over source W=[2,4,9], W+1=[2,4,12]. Independent sum/count W=(15,3) and W+1=(18,3), exact expected means 5,6 only on respective cuts. Pin two descriptor versions and expected lineage so equal-looking plan names do not grant substitute data. Scenario NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-V06-1 lock exact qualified estimator, input-descriptor versions and declared W/W+1 source lineage against an independent (15,3)/(18,3) sum-count table. Numerically plausible output cannot substitute newer scope or incomplete provenance; means 5 and 6 are cut-specific. Missing input-membership or explanation-basis observer makes Incomplete, not passed on matching arithmetic alone.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require qualified forecast model from samueldb-adaptive/src/prediction.rs and versioned scoped observations via samueldb-adaptive/src/observation.rs. Pin cut, estimator identity and independent expected arithmetic before staged rebuild, then prove actual lineage before emitting any forecast/explanation. Adaptive review consumes signed/provenanced observation digest independently of numeric equality; missing exact-cut or estimator lineage witness blocks publication claims.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R100-V06-1: exact mean 5 belongs to W and 6 to W+1; absent lineage may refuse, never use W+1 to justify W. Reached wrong-cut output or complete explanation without requisite input witnesses is Fail. Missing evaluation-cut or published explanation observer is Incomplete. Preserve observation IDs, independent sum/count and configured estimator, discard private stale rebuild and rerun same cut under qualified profile.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/398-r059-forecast-and-anomaly-contract.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Freeze reference observations, selected approved forecast estimator and explanation lineage at exact W. Favorable parity of predicted output after a changed middle observation at W+1 does not prove reproducibility of W; retain each version identifier and separately prove eligible input cut/current permission. Rebuild can recommend or refuse, never mutate observed source truth or collapse withheld-data differences into same decision evidence.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later P078 forecast, P079 explain and P080 rebuild, each separately qualified, not implicit optimization. Adaptive evidence owner needs estimator/version and exact admitted observations for explanation/rebuild. With missing lineage or drift, keep recommendation unqualified and do not mutate workload or mark output current. Requalify input cut, estimator, explanation authority and rebuild provenance independently; passing one mean fixture is not a general forecasting or anomaly guarantee.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Observe registered input/estimator lineage via samueldb-adaptive/src/observation.rs and samueldb-adaptive/src/prediction.rs. Independent fixture arithmetic can check returned values but cannot install forecast as authoritative, use newest trace to fill committed older window, or write operational control from explanation. Missing input observation basis or expressed proof remains unavailable/Incomplete; don't substitute matching forecast values.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR07 fixture: P078 approved exact mean over immutable W [2,4,9] gives 5, later W+1 [2,4,12] gives 6. Rebuild explanation after W evidence incomplete must not substitute W+1 or claim complete lineage. Reviewer retains independent sums/counts, estimator/context identity, declared OBS source cut and private/public results; numeric correctness alone does not authorize operational recommendation. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-020

**Large sum advisory.**

- **Input and exact expected result:** Later P078 separately admitted exact mean testcase at fixed cut W with [2^128,2^128+2,2^128+4]; independent sum 3·2^128+6 and mean 2^128+2. Preserve exact estimator/context, observation lineage and scope, no adaptive policy or forecasting guarantee inferred.
- **Scope, failure and reviewer evidence:** Missing one required observation witness or grant cannot yield authorized same-cut estimate via floating approximation or latest cut replacement. Retain independent exact estimator result and trace; no runtime performance, prediction accuracy or rollout qualification claimed. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R129 | Review section |
| Does not own | L66: Dependency and authority boundary R129 | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L52: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R111 | Review section |
| Data model | L28: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R087 | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/forecast_explain_rebuild.rs | Review section |
| Concurrency | L40: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L34: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R115 | Review section |
| Recovery | L48: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L60: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/forecast_explain_rebuild.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-684A803E67304653FAEE-440AC05233 | 5 | evidence_group |
| TEST-684A803E67304653FAEE-C0A1699B44 | 36 | evidence_group |
| TEST-684A803E67304653FAEE-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R087; L17: Train deterministic candidate only on declared cut W where ordinal series is [2,4,8], rebuild twice with identical admitted estimators, assuming same immutable forecast artifact inputs; compare exact result and explanation evidence identity where declared reproducible. Remove the middle observation proof, require no completed bound forecast even if numeric outputs happen to coincide. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R129; L71: Observe registered input/estimator lineage via samueldb-adaptive/src/observation.rs and samueldb-adaptive/src/prediction.rs. Independent fixture arithmetic can check returned values but cannot install forecast as authoritative, use newest trace to fill committed older window, or write operational control from explanation. Missing input observation basis or expressed proof remains unavailable/Incomplete; don't substitute matching forecast values.; existing IDs TEST-684A803E67304653FAEE-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R115; L53: R100-V06-1: exact mean 5 belongs to W and 6 to W+1; absent lineage may refuse, never use W+1 to justify W. Reached wrong-cut output or complete explanation without requisite input witnesses is Fail. Missing evaluation-cut or published explanation observer is Incomplete. Preserve observation IDs, independent sum/count and configured estimator, discard private stale rebuild and rerun same cut under qualified profile. | Review applicability and completeness |
| Acceptance evidence | L73–78, Implementation evidence packet R134; L77: WR07 fixture: P078 approved exact mean over immutable W [2,4,9] gives 5, later W+1 [2,4,12] gives 6. Rebuild explanation after W evidence incomplete must not substitute W+1 or claim complete lineage. Reviewer retains independent sums/counts, estimator/context identity, declared OBS source cut and private/public results; numeric correctness alone does not authorize operational recommendation. NotRun.; existing IDs TEST-684A803E67304653FAEE-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned estimator/observation lineage and three separately admitted operations → test observations. Design boundary, not a verified Rust API.

Controlling and related design paths: [261-p078-workload-forecasting.md](../../docs/implementation/261-p078-workload-forecasting.md) · [262-p079-explainable-optimizer.md](../../docs/implementation/262-p079-explainable-optimizer.md) · [263-p080-index-rebuild-and-recovery.md](../../docs/implementation/263-p080-index-rebuild-and-recovery.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../docs/implementation/422-r091-paired-failure-and-release-review.md).

### Normative behaviour and paired acceptance

**REQ-684A803E67304653FAEE-R154-01.** MUST verify forecast horizon, units, confidence and source lineage against independent fixture oracle

**TEST-684A803E67304653FAEE-R154-01 (NotRun; verifies REQ-684A803E67304653FAEE-R154-01).** Input 10,20,30 in declared unit, candidate cites estimator E2 but approval E1; test fails lineage even if numeric forecast plausible. (NotRun).

**REQ-684A803E67304653FAEE-R154-02.** MUST keep explain/rebuild independent from prediction approval and reject actual-result laundering

**TEST-684A803E67304653FAEE-R154-02 (NotRun; verifies REQ-684A803E67304653FAEE-R154-02).** Prediction route available, rebuild lacks complete source lineage; no model replacement or new actual metric; explanation records uncertainty, owner route stays inactive. (NotRun).

### Applicability and remaining decisions

Later P078/P079/P080. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use sealed workload observations, plan-generation captures and independent rebuild image expectations; advice does not authorize activation. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [261-p078-workload-forecasting.md](../../docs/implementation/261-p078-workload-forecasting.md) · [262-p079-explainable-optimizer.md](../../docs/implementation/262-p079-explainable-optimizer.md) · [263-p080-index-rebuild-and-recovery.md](../../docs/implementation/263-p080-index-rebuild-and-recovery.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [sparse_views_and_ocr_exports.contract.md](sparse_views_and_ocr_exports.contract.md) · [426-r095-implementation-acceptance-evidence-round-two.md](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md) · [431-r100-end-to-end-schedules-round-three.md](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md).

**REQ-684A803E67304653FAEE-R193-01.** Forecast or explain assertion MUST NOT become index-promotion evidence.

**TEST-684A803E67304653FAEE-R193-01 (NotRun; verifies REQ-684A803E67304653FAEE-R193-01).** Train synthetic advisory on workload counts [1,1,10], then change observed generation before applying proposal. Forecast may remain labeled old-generation, never activates index. Candidate missing one required committed row fails rebuild coverage despite faster explanation. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified P078–P080 forecast, optimizer explanation, rebuild/activation scopes..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

ADVISORY-LOCAL1 synthetic prediction only, no rebuild or optimizer action. New independently proposed verification-only attachment: existing source tests/integration/forecast_explain_rebuild.rs as one private child module of crates/samueldb-adaptive/src/prediction.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector adaptive-local1 (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/forecast_explain_rebuild.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-adaptive/Cargo.toml.contract.md) · [prediction.contract.md](../../crates/samueldb-adaptive/src/prediction.contract.md).

**REQ-684A803E67304653FAEE-R196-01.** A complete contiguous admitted history MUST produce exact forecast intervals under selected quantile rule; post-cut or missing facts not silently borrowed.

**TEST-684A803E67304653FAEE-R196-01 (NotRun; verifies REQ-684A803E67304653FAEE-R196-01).** NotRun: AL03 observed [10,8,7,11,20] through cut, residuals[-2,-1,4,9], point20, qL1/4 qU3/4 gives [18,24]; after-cut30 ignored. Missing required bucket Unknown. Independently sort residuals and calculate rank; zero rebuild/optimizer calls. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual optimizer/rebuild activation held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/forecast_explain_rebuild.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-FORECAST_EXPLAIN_REBUILD. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-684A803E67304653FAEE-R197-01.** Preserve exact approved role tests/integration/forecast_explain_rebuild.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-684A803E67304653FAEE-R197-01 (NotRun; verifies REQ-684A803E67304653FAEE-R197-01).** RV197-APPROVAL: compare exact tests/integration/forecast_explain_rebuild.contract.md membership and scope VERIFY-FORECAST_EXPLAIN_REBUILD with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-684A803E67304653FAEE-R233-01.** Private prediction child invokes actual synthetic forecast; independent sorted signed residual oracle. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-684A803E67304653FAEE-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL03 exact interval, missing bucket Unknown, future ignored, insufficient residuals and unsupported horizon. Verify selected actual source and default-off graph separately, no production qualification.
