---
document_id: "SDB-DOC-B6E59FA40CDFC745E032"
title: "Contract: tests/integration/temporal_and_spatial_profiles.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/temporal_and_spatial_profiles.rs"
contract_level: 5
design_path: "tests/integration/temporal_and_spatial_profiles.contract.md"
implementation_path: "tests/integration/temporal_and_spatial_profiles.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B6E59FA40CDFC745E032-R154-01","REQ-B6E59FA40CDFC745E032-R154-02","REQ-B6E59FA40CDFC745E032-R193-01","REQ-B6E59FA40CDFC745E032-R196-01","REQ-B6E59FA40CDFC745E032-R197-01"]
test_ids: ["TEST-B6E59FA40CDFC745E032-440AC05233","TEST-B6E59FA40CDFC745E032-DE5F64D119","TEST-B6E59FA40CDFC745E032-EE18F1FF61","TEST-B6E59FA40CDFC745E032-R154-01","TEST-B6E59FA40CDFC745E032-R154-02","TEST-B6E59FA40CDFC745E032-R193-01","TEST-B6E59FA40CDFC745E032-R196-01","TEST-B6E59FA40CDFC745E032-R197-01"]
referenced_requirement_ids: ["P036","P037","P038","P099"]
prior_document_sha256: "922fda0d2bc0e6f4958cf30a820712df90c88323c0bb9f98df342a738efda095"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "655085ca86fb078bbff974d7277c7e51ec04cef920123f461bf3668b8663212e"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-B6E59FA40CDFC745E032-EE18F1FF61"],"verification":["TEST-B6E59FA40CDFC745E032-EE18F1FF61"]}}
paired_requirement_tests: [{"requirement":"REQ-B6E59FA40CDFC745E032-R154-01","test":"TEST-B6E59FA40CDFC745E032-R154-01","status":"NotRun"},{"requirement":"REQ-B6E59FA40CDFC745E032-R154-02","test":"TEST-B6E59FA40CDFC745E032-R154-02","status":"NotRun"},{"requirement":"REQ-B6E59FA40CDFC745E032-R193-01","test":"TEST-B6E59FA40CDFC745E032-R193-01","status":"NotRun"},{"requirement":"REQ-B6E59FA40CDFC745E032-R196-01","test":"TEST-B6E59FA40CDFC745E032-R196-01","status":"NotRun"},{"requirement":"REQ-B6E59FA40CDFC745E032-R197-01","test":"TEST-B6E59FA40CDFC745E032-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P036–P038 bitemporal writes, event-time correction and exact topology."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"bitemporal mutation, event-time correction and wider topology held."}
approved_design_scopes: ["VERIFY-TEMPORAL_AND_SPATIAL_PROFILES: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/temporal_and_spatial_profiles.rs

**Proposed test source, design only.** Owner: testkit. [P036](../../docs/implementation/236-p036-bitemporal-mutations.md) · [P037](../../docs/implementation/237-p037-event-time-window-corrections.md) · [P038](../../docs/implementation/238-p038-exact-planar-topology.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Correct [3,5) inside [1,7); instant 5 preserves original value, instant 4 changes only at newer recorded cut. In independent polygon fixture classify hole interior, hole boundary and strict interior exactly. Crash shared edge split; no authorized result shows mixed old/new faces.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-011](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-011), [M08-012](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-012), [M08-013](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-013), [M08-014](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-014), [M40-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m40-001).

Check a qualified timezone-rule transition fixture with repeated local civil time requiring explicit fold and gap refusing, while exact epoch and elapsed values remain unambiguous. Assert one calendar-day recurrence does not imply 24 elapsed hours across the transition and an incompatible rule edition requires explicit rebind rather than reuse of cached proof.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

With planar square corners (0,0),(4,0),(4,4),(0,4), compare point (2,0) boundary versus (2,2) interior, then use a point with same coordinates but incompatible CRS. Exact declared CRS yields deterministic boundary classification; incompatible CRS refuses before numerical evaluation; scope-hidden neighbor is not observable through diagnostics. Emit CRS revision, classifier mode and exact observed labels.

## Paired interface R091 · L06

[Integration rule L06](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l06) · [Counterpart](../../crates/samueldb-testkit/src/property.contract.md).

L06 spatial half: reproduce all 25 square classifications at fixed CRS and cut, including (0,0) boundary and (2,2) interior. Same coordinates in incompatible CRS refuse, not outside. Independent interval control [1,3),[3,5) has no overlap; geographic boundary closure cannot be reused as temporal endpoint convention.

## Implementation acceptance R097-TESTS-18

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D18 positive: current recorded cut C retains [1,8); correction [3,5) creates three valid-time slices only at newer cut. Query instant 3 sees corrected value at newer cut, instant 5 restores old slice value, old reader at 4 remains original. Negative requested historic cut missing retained authoritative coverage yields HistoryUnavailable, not proof of absence. Release exhausted temporal pins after children drain and emit exact recorded/valid coordinates.

## End-to-end schedule R100-V04-1

[Implementation schedule V04](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v04) · [Step 2](../../tests/integration/typed_document_patch.contract.md#end-to-end-schedule-r100-v04-2) · [Step 3](../../examples/document/src/main.contract.md#end-to-end-schedule-r100-v04-3). Documentary acceptance only; not executed.

V04 setup: qualified bitemporal fixture old recorded C1 with valid [1,8), later correction targets [3,5) with expected original slice revision and finite declared time domain. Independent oracle expects original value at valid instant 5, corrected at 4 only in C2, and old C1 unaffected. Hold version pin through test. Separately prepare an admitted exact document patch against its own expected document revision; the pairing tests analogous stale ownership gates, not an atomic composite profile. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-V04 record declared valid-time domain, exact requested instant and independent before/after recorded cut witnesses. Correction [3,5) changes instant 4 only at C2 and excludes instant 5; missing retained historic proof cannot be observed as authorized absence. If independent cut or boundary-instant sampling is uninstrumented, status Incomplete; no atomic patch/temporal composition may be inferred.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wire separate exact temporal and spatial profile owners using samueldb-query/src/execution/historical.rs and samueldb-model/src/spatial/topology.rs with independently enumerated valid/recorded cuts and geometry fixtures. Bind declared time domain or CRS before operator comparisons, then report each typed scope outcome separately. Missing historical-retention or qualified exact CRS proof blocks that lane rather than enabling cross-dimension equality or approximate fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R100-V04-1: exact bitemporal correction [3,5) applies at instant 4 under new recorded cut, not instant 5, and old cut remains original. Reached endpoint inclusion or history fallback is Fail; missing recorded/valid identity or retained-witness observer is Incomplete. Preserve old pins/descriptors until independent reads drain; rerun cloned exact temporal case separately from spatial/patch profiles.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/236-p036-bitemporal-mutations.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Correct [3,5) only within authorized recorded-cut coverage and retain original historical snapshot. Verify instant 4 changes only after published correction, instant 5 is excluded and stale expected slice refuses; a missing retained historic cut is HistoryUnavailable, not valid-time absence. Evidence for exact spatial closure remains an independent profile with no imported interval interpretation.

## Release qualification relevance R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later exact P036–038 evidence separately names bitemporal, event-time and planar topology profiles. Domain owners must attest exact recorded/valid cut or CRS, compatible representation and scoped topology proof before outputs. Missing ordinary input coverage is not absent history or outside geometry; refuse exact claim. Requalify changed time/CRS/descriptor and closure rules; no temporal proof activates spatial capability.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use separately qualified historical reads from samueldb-query/src/execution/historical.rs and topology classification from samueldb-model/src/spatial/topology.rs with independent exact bounds/domain fixtures. No test-only descriptor equivalence or cross-profile axis/projection fallback. Missing historic covered interval or authoritative CRS/topology prevents completed output; failure must not be rendered as absent history or outside geometry.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR26 fixture: correct [3,5) within old [1,7) at C2; independent checks C1 instant 4 original, C2 instant 4 revised, C2 instant 5 original. If retention evidence missing, HistoryUnavailable not absence. Separately scoped planar square (0,0)–(4,4) distinguishes (2,0) boundary from (2,2) interior. Preserve exact recorded/valid and CRS contexts; no cross-profile proof from equality alone. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R130 | Review section |
| Does not own | L72: Dependency and authority boundary R130 | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L76: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/temporal_and_spatial_profiles.rs | Review section |
| Concurrency | L40: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L22: literal candidate | Review context |
| Resource safety | L40: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R116 | Review section |
| Recovery | L54: Failure decisions R116 | Review section |
| Serialization | L52: literal candidate | Review context |
| Compatibility | L66: Release qualification relevance R126 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/temporal_and_spatial_profiles.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-B6E59FA40CDFC745E032-440AC05233 | 5 | evidence_group |
| TEST-B6E59FA40CDFC745E032-DE5F64D119 | 42 | evidence_group |
| TEST-B6E59FA40CDFC745E032-EE18F1FF61 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: With planar square corners (0,0),(4,0),(4,4),(0,4), compare point (2,0) boundary versus (2,2) interior, then use a point with same coordinates but incompatible CRS. Exact declared CRS yields deterministic boundary classification; incompatible CRS refuses before numerical evaluation; scope-hidden neighbor is not observable through diagnostics. Emit CRS revision, classifier mode and exact observed labels. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R130; L77: Use separately qualified historical reads from samueldb-query/src/execution/historical.rs and topology classification from samueldb-model/src/spatial/topology.rs with independent exact bounds/domain fixtures. No test-only descriptor equivalence or cross-profile axis/projection fallback. Missing historic covered interval or authoritative CRS/topology prevents completed output; failure must not be rendered as absent history or outside geometry.; existing IDs TEST-B6E59FA40CDFC745E032-EE18F1FF61 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R116; L59: R100-V04-1: exact bitemporal correction [3,5) applies at instant 4 under new recorded cut, not instant 5, and old cut remains original. Reached endpoint inclusion or history fallback is Fail; missing recorded/valid identity or retained-witness observer is Incomplete. Preserve old pins/descriptors until independent reads drain; rerun cloned exact temporal case separately from spatial/patch profiles. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R134; L83: WR26 fixture: correct [3,5) within old [1,7) at C2; independent checks C1 instant 4 original, C2 instant 4 revised, C2 instant 5 original. If retention evidence missing, HistoryUnavailable not absence. Separately scoped planar square (0,0)–(4,4) distinguishes (2,0) boundary from (2,2) interior. Preserve exact recorded/valid and CRS contexts; no cross-profile proof from equality alone. NotRun.; existing IDs TEST-B6E59FA40CDFC745E032-EE18F1FF61 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bitemporal/window/spatial harness independently compares exact valid/recorded time cuts and planar topology under split fault.

Controlling and related design paths: [236-p036-bitemporal-mutations.md](../../docs/implementation/236-p036-bitemporal-mutations.md) · [237-p037-event-time-window-corrections.md](../../docs/implementation/237-p037-event-time-window-corrections.md) · [238-p038-exact-planar-topology.md](../../docs/implementation/238-p038-exact-planar-topology.md).

### Normative behaviour and paired acceptance

**REQ-B6E59FA40CDFC745E032-R154-01.** Correction MUST apply only its valid-time interval and newer recorded cut; historical original cut MUST remain unchanged.

**TEST-B6E59FA40CDFC745E032-R154-01 (NotRun; verifies REQ-B6E59FA40CDFC745E032-R154-01).** NotRun: Original interval [1,7), correction [3,5) at newer recorded cut; assert instant 4 changed only at new cut and instant 5 still original.

**REQ-B6E59FA40CDFC745E032-R154-02.** Spatial mutation fault MUST NOT expose mixture of old/new faces.

**TEST-B6E59FA40CDFC745E032-R154-02 (NotRun; verifies REQ-B6E59FA40CDFC745E032-R154-02).** NotRun: Construct polygon with hole, classify interior/hole/boundary under exact oracle, interrupt shared edge split before authority publication; assert authorized query sees consistent old topology or refuses, never mixed faces.

### Applicability and remaining decisions

Separate P036–P038 profiles and independent oracle required.

**Open before D4:** Actual temporal correction, checked topology and interrupted publication remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use independent valid-time and transaction-time axes, exact window calculation and planar coordinates; do not collapse to wall clock. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [236-p036-bitemporal-mutations.md](../../docs/implementation/236-p036-bitemporal-mutations.md) · [237-p037-event-time-window-corrections.md](../../docs/implementation/237-p037-event-time-window-corrections.md) · [238-p038-exact-planar-topology.md](../../docs/implementation/238-p038-exact-planar-topology.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-B6E59FA40CDFC745E032-R193-01.** A late correction MUST preserve original historical observation and cannot be assigned to wrong window or geometry boundary.

**TEST-B6E59FA40CDFC745E032-R193-01 (NotRun; verifies REQ-B6E59FA40CDFC745E032-R193-01).** Window [10,20) includes event at 10, excludes 20; correction to event at 15 changes qualified window revision only. Separate planar point (0,0) on rectangle boundary, report exact declared boundary classification not rounded interior. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P036–P038 bitemporal writes, event-time correction and exact topology..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

MODEL-SP1-box-pure exact integer planar point/rectangle predicates only. New independently proposed verification-only attachment: existing source tests/integration/temporal_and_spatial_profiles.rs as one private child module of crates/samueldb-model/src/spatial/geometry.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector model-sp1-box-pure (default-off, no combined selectors). Path relative to declaring source directory ../../../../tests/integration/temporal_and_spatial_profiles.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [geometry.contract.md](../../crates/samueldb-model/src/spatial/geometry.contract.md).

**REQ-B6E59FA40CDFC745E032-R196-01.** Boundary-touch classification MUST distinguish intersection and containment, preserving source descriptor identity.

**TEST-B6E59FA40CDFC745E032-R196-01 (NotRun; verifies REQ-B6E59FA40CDFC745E032-R196-01).** NotRun: Point (2,2) on [0,0,2,2] intersects; touching rectangle [2,2,3,3] intersects true, contained false. Degenerate rectangle refuses, mismatching axis/version invalid. Independent inequalities, no temporal/geometry provider or live scope. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** bitemporal mutation, event-time correction and wider topology held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/temporal_and_spatial_profiles.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-TEMPORAL_AND_SPATIAL_PROFILES. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B6E59FA40CDFC745E032-R197-01.** Preserve exact approved role tests/integration/temporal_and_spatial_profiles.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B6E59FA40CDFC745E032-R197-01 (NotRun; verifies REQ-B6E59FA40CDFC745E032-R197-01).** RV197-APPROVAL: compare exact tests/integration/temporal_and_spatial_profiles.contract.md membership and scope VERIFY-TEMPORAL_AND_SPATIAL_PROFILES with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — approved fixture-only graph correction

Exercise actual selected Model owner fixture in model-sp1-box-pure + model-fixture-verification, through original Resource-funded host and Core/Registry reviewed context. Previous independent host vectors are retained as literal expectations; no new independent runtime qualification or duplicate evidence count.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
