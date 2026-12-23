---
document_id: "SDB-DOC-7ED55178AD1D55501476"
title: "Contract: tests/integration/repartitioning_maintenance_and_signals.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "tests/integration/repartitioning_maintenance_and_signals.rs"
contract_level: 5
design_path: "tests/integration/repartitioning_maintenance_and_signals.contract.md"
implementation_path: "tests/integration/repartitioning_maintenance_and_signals.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7ED55178AD1D55501476-R154-01","REQ-7ED55178AD1D55501476-R154-02","REQ-7ED55178AD1D55501476-R193-01","REQ-7ED55178AD1D55501476-R196-01","REQ-7ED55178AD1D55501476-R197-01","REQ-7ED55178AD1D55501476-R233-01"]
test_ids: ["TEST-7ED55178AD1D55501476-440AC05233","TEST-7ED55178AD1D55501476-C0A1699B44","TEST-7ED55178AD1D55501476-E92D4DB7BD","TEST-7ED55178AD1D55501476-R154-01","TEST-7ED55178AD1D55501476-R154-02","TEST-7ED55178AD1D55501476-R193-01","TEST-7ED55178AD1D55501476-R196-01","TEST-7ED55178AD1D55501476-R197-01","TEST-7ED55178AD1D55501476-R233-01"]
referenced_requirement_ids: ["P075","P076","P077"]
prior_document_sha256: "ed15febbc7b8d581e2577f67b13896fa5ce0263e234556243e47accdc7028133"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0f52f8645d4af7a6dae344d6e9812731c1eea3aebd625f83c07b997b6d792655"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-7ED55178AD1D55501476-E92D4DB7BD"],"verification":["TEST-7ED55178AD1D55501476-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-7ED55178AD1D55501476-R154-01","test":"TEST-7ED55178AD1D55501476-R154-01","status":"NotRun"},{"requirement":"REQ-7ED55178AD1D55501476-R154-02","test":"TEST-7ED55178AD1D55501476-R154-02","status":"NotRun"},{"requirement":"REQ-7ED55178AD1D55501476-R193-01","test":"TEST-7ED55178AD1D55501476-R193-01","status":"NotRun"},{"requirement":"REQ-7ED55178AD1D55501476-R196-01","test":"TEST-7ED55178AD1D55501476-R196-01","status":"NotRun"},{"requirement":"REQ-7ED55178AD1D55501476-R197-01","test":"TEST-7ED55178AD1D55501476-R197-01","status":"NotRun"},{"requirement":"REQ-7ED55178AD1D55501476-R233-01","test":"TEST-7ED55178AD1D55501476-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P075–P077 qualified placement/repartition, signals and maintenance controllers."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual repartitioning/placement/maintenance held."}
approved_design_scopes: ["VERIFY-REPARTITIONING_MAINTENANCE_AND_SIGNALS: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/repartitioning_maintenance_and_signals.rs

**Proposed test source, design only.** Owner: testkit. [P075](../../docs/implementation/242-p075-adaptive-repartitioning.md) · [P076](../../docs/implementation/243-p076-anomaly-classification.md) · [P077](../../docs/implementation/244-p077-maintenance-controller.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Stage partition map M2 from two source cuts and keep M1 reader pinned. Delay one source's verified applied closure; refuse route activation even if global CPU/lag signal looks healthy. When eligible cutover occurs, subsequent new acquisitions use M2 alone and old coverage remains pinned as qualified.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

For split boundary 50 stage [0,50) and [50,100). Move one record 49→50 in one proved mutation; compare independently expected tombstone at 49 and exact copied version at 50. If destination row is installed but source tombstone or its witness is missing, block route publication, not only declare lag. Positive control certifies both and grants one map cutover; emit source/copy/application coordinates per partition.

## Paired interface R092 · V03

[Integration rule V03](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v03) · [Counterpart](../../tests/fault/replica_failure.contract.md).

V03 route half: split [0,100) at 50 with M7 serving while candidate M8 stages key movement 49→50. Telemetry reports no apply lag, but replica has only M7 coverage; leak no new route. Matching authorized per-source M8 evidence plus complete tombstone coverage permits one cutover. Record ordered clock-independent barrier and prior-reader retention, treating telemetry as advisory.

## Implementation acceptance R097-TESTS-14

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D14 positive: merge verified disjoint [0,10) and [10,20) with named complete source cuts, corresponding expected terminal coordinates and fully verified empty partition witness for second range. Negative row count still equals first range count but no second witness; no map activation. Preserve previous route and all retained pins, cleanup only failed owned candidate after resolution. Emit coverage separately from counts/health.

## End-to-end schedule R101-V05-2

[Implementation schedule V05](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v05) · [Step 1](../../tests/integration/external_read_language_profiles.contract.md#end-to-end-schedule-r101-v05-1) · [Step 3](../../tests/integration/federation.contract.md#end-to-end-schedule-r101-v05-3). Documentary acceptance only; not executed.

V05 controlled fault: while Q is admitted, stage map successor and replace only one source's original certified cut with a newer route snapshot that has equal visible values. Without verified proof transferring pinned original cut, do not use successor as evidence. Preserve prior route dependency, discard proposed mixed-cut result after child drain. Health and equal values are not exact rebind proof. NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V05-2 retain exact source-cut vector, previous and proposed route generation and independently verified expected per-source completion. Equal newer rows do not qualify replacement of original pinned cut; final output and route transfer proof must be separately observable. Missing transition or source-cut witness is Incomplete, not successful convergence inferred from quiet telemetry.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wire samueldb-distributed/src/rebalance.rs and samueldb-distributed/src/routing.rs only after named map, source coverage and exact cut-transfer proof fixtures qualify. Stage copy/apply before candidate activation, while tracing independent work/health signals but not aliasing them to route proof. Distributed readiness consumes verified per-source closure and prior-reader retention; missing source position/apply or map-CAS witness blocks promotion despite favorable metrics.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R101-V05-2: newer map with equal rows but missing transfer of original pinned source cut must not release exact complete Q. Observed publication under mixed source cuts is Fail; unobserved route/CAS or verified applied coverage is Incomplete rather than presumed retry success. Preserve both maps and source cut identities, close only failed private candidate after child drain, and rerun fresh matched topology/constraint control.

## Master clause reconciliation R118 M43-007

[Pinned master clause M43-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2863-L2863) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m43-007). Reviewed-partial; design only, runtime NotRun.

At split boundary 50, verify copied key movement 49→50 under exact source fence, old-range tombstone and new-range live version. Omission of old tombstone or one source's authenticated no-effect coverage must prevent route activation even if live counts and lag metrics agree. Keep old readers pinned and record catalog CAS and per-source applied evidence. Healthy workload signal alone supplies no move authority.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified map/route and safe maintenance promotion. Distributed owner needs exact source/fence vector, applied closure and checked map CAS before new route owners can serve. Missing proof retains previous qualified routes/holds as allowed, otherwise fences affected scope; favorable telemetry cannot activate map. Requalify source/membership/fence after topology changes, not simply a repeated latency profile.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Rebalance/routing ownership stays in samueldb-distributed/src/rebalance.rs and samueldb-distributed/src/routing.rs. Test may calculate expected move and replay scoped cohort signals but cannot assign ownership or fast-forward old readers to candidate map. Missing certified transfer/durable activation leaves new map fenced, preserving prior proven route only under current eligibility; no cutover from equal row counts.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR19 fixture: split route [0,100) at 50 and observe exact moved record 49→50 with old tombstone. Positive independently complete applied witnesses per source allow one map publication; absent old tombstone witness refuses even if lag=0 and destination row reads correctly. Preserve old/new route, verified per-source cut and CAS lineage separately from performance telemetry. NotRun.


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
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R086 | Review section |
| Behaviour | L16: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/repartitioning_maintenance_and_signals.rs | Review section |
| Concurrency | L34: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L28: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R116 | Review section |
| Recovery | L48: Failure decisions R116 | Review section |
| Serialization | L46: literal candidate | Review context |
| Compatibility | L60: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/repartitioning_maintenance_and_signals.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-7ED55178AD1D55501476-440AC05233 | 5 | evidence_group |
| TEST-7ED55178AD1D55501476-C0A1699B44 | 36 | evidence_group |
| TEST-7ED55178AD1D55501476-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R086; L17: For split boundary 50 stage [0,50) and [50,100). Move one record 49→50 in one proved mutation; compare independently expected tombstone at 49 and exact copied version at 50. If destination row is installed but source tombstone or its witness is missing, block route publication, not only declare lag. Positive control certifies both and grants one map cutover; emit source/copy/application coordinates per partition. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R129; L71: Rebalance/routing ownership stays in samueldb-distributed/src/rebalance.rs and samueldb-distributed/src/routing.rs. Test may calculate expected move and replay scoped cohort signals but cannot assign ownership or fast-forward old readers to candidate map. Missing certified transfer/durable activation leaves new map fenced, preserving prior proven route only under current eligibility; no cutover from equal row counts.; existing IDs TEST-7ED55178AD1D55501476-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R116; L53: R101-V05-2: newer map with equal rows but missing transfer of original pinned source cut must not release exact complete Q. Observed publication under mixed source cuts is Fail; unobserved route/CAS or verified applied coverage is Incomplete rather than presumed retry success. Preserve both maps and source cut identities, close only failed private candidate after child drain, and rerun fresh matched topology/constraint control. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R134; L77: WR19 fixture: split route [0,100) at 50 and observe exact moved record 49→50 with old tombstone. Positive independently complete applied witnesses per source allow one map publication; absent old tombstone witness refuses even if lag=0 and destination row reads correctly. Preserve old/new route, verified per-source cut and CAS lineage separately from performance telemetry. NotRun.; existing IDs TEST-7ED55178AD1D55501476-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic map transition, scoped signal cohorts and source/fence closure evidence → observed route/maintenance verdict. Design boundary, not a verified Rust API.

Controlling and related design paths: [242-p075-adaptive-repartitioning.md](../../docs/implementation/242-p075-adaptive-repartitioning.md) · [243-p076-anomaly-classification.md](../../docs/implementation/243-p076-anomaly-classification.md) · [244-p077-maintenance-controller.md](../../docs/implementation/244-p077-maintenance-controller.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

### Normative behaviour and paired acceptance

**REQ-7ED55178AD1D55501476-R154-01.** MUST verify complete source/fence coverage and exact map CAS at routing owner

**TEST-7ED55178AD1D55501476-R154-01 (NotRun; verifies REQ-7ED55178AD1D55501476-R154-01).** Old [0,100) route owner A, candidate B lacks applied key 70 evidence; no new serving permission despite load forecast. (NotRun).

**REQ-7ED55178AD1D55501476-R154-02.** MUST prevent maintenance signal from advancing reader or granting rebalance authority

**TEST-7ED55178AD1D55501476-R154-02 (NotRun; verifies REQ-7ED55178AD1D55501476-R154-02).** Private signal suggests move while old reader pinned route generation 4; no route generation switch for that reader or owner change from test supervisor. (NotRun).

### Applicability and remaining decisions

Later distributed maintenance. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep advisory signal, approved plan and actual data-placement state independent. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [242-p075-adaptive-repartitioning.md](../../docs/implementation/242-p075-adaptive-repartitioning.md) · [243-p076-anomaly-classification.md](../../docs/implementation/243-p076-anomaly-classification.md) · [244-p077-maintenance-controller.md](../../docs/implementation/244-p077-maintenance-controller.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [replica_failure.contract.md](../fault/replica_failure.contract.md) · [428-r097-complete-acceptance-inventory.md](../../docs/implementation/428-r097-complete-acceptance-inventory.md) · [432-r101-end-to-end-schedules-round-four.md](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

**REQ-7ED55178AD1D55501476-R193-01.** An anomaly classification MUST NOT itself activate repartition, and maintenance must not cross generation fence.

**TEST-7ED55178AD1D55501476-R193-01 (NotRun; verifies REQ-7ED55178AD1D55501476-R193-01).** Synthetic shard S g=1, signal elevated load, compute proposed split. Change to g=2 before execution and compare zero cutover effects and unchanged g=2; classified signal retained as advisory old observation. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P075–P077 qualified placement/repartition, signals and maintenance controllers..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

ADVISORY-LOCAL1 synthetic complete split coverage and maintenance capacity proposals, no action. New independently proposed verification-only attachment: existing source tests/integration/repartitioning_maintenance_and_signals.rs as one private child module of crates/samueldb-adaptive/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector adaptive-local1 (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/repartitioning_maintenance_and_signals.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-adaptive/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-adaptive/src/lib.contract.md).

**REQ-7ED55178AD1D55501476-R196-01.** Complete nonoverlapping coverage and independent capacity MUST permit only candidate metadata, never route or maintenance effect.

**TEST-7ED55178AD1D55501476-R196-01 (NotRun; verifies REQ-7ED55178AD1D55501476-R196-01).** NotRun: AL11 old [0,10), new [0,4),[4,10) qualifies complete proof; [0,4),[5,10) gap or [0,5),[4,10) overlap refuses. AL14 requests7+6 available10 not jointly eligible; available13 only proposed set. Independent interval union and exact capacity sum. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual repartitioning/placement/maintenance held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/repartitioning_maintenance_and_signals.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-REPARTITIONING_MAINTENANCE_AND_SIGNALS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-7ED55178AD1D55501476-R197-01.** Preserve exact approved role tests/integration/repartitioning_maintenance_and_signals.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-7ED55178AD1D55501476-R197-01 (NotRun; verifies REQ-7ED55178AD1D55501476-R197-01).** RV197-APPROVAL: compare exact tests/integration/repartitioning_maintenance_and_signals.contract.md membership and scope VERIFY-REPARTITIONING_MAINTENANCE_AND_SIGNALS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-7ED55178AD1D55501476-R233-01.** Private lib child invokes actual partition and joint capacity owner transforms; no route/maintenance action. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-7ED55178AD1D55501476-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL11 gap/overlap/residency veto and AL14 private combined peak/duplicate controls. Verify selected actual source and default-off graph separately, no production qualification.
