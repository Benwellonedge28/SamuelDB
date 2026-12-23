---
document_id: "SDB-DOC-6F824860B1E6CA78A539"
title: "Contract: tests/integration/exact_intervals_and_units.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "tests/integration/exact_intervals_and_units.rs"
contract_level: 5
design_path: "tests/integration/exact_intervals_and_units.contract.md"
implementation_path: "tests/integration/exact_intervals_and_units.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6F824860B1E6CA78A539-R154-01","REQ-6F824860B1E6CA78A539-R154-02","REQ-6F824860B1E6CA78A539-R193-01","REQ-6F824860B1E6CA78A539-R196-01","REQ-6F824860B1E6CA78A539-R197-01","REQ-6F824860B1E6CA78A539-R234-01"]
test_ids: ["TEST-6F824860B1E6CA78A539-C0E03918EF","TEST-6F824860B1E6CA78A539-F00A41343C","TEST-6F824860B1E6CA78A539-F80537C58C","TEST-6F824860B1E6CA78A539-R154-01","TEST-6F824860B1E6CA78A539-R154-02","TEST-6F824860B1E6CA78A539-R193-01","TEST-6F824860B1E6CA78A539-R196-01","TEST-6F824860B1E6CA78A539-R197-01","TEST-6F824860B1E6CA78A539-R234-01"]
referenced_requirement_ids: []
prior_document_sha256: "db39bfa629b8d944b174e9d7cbca8e8da4a04aa2c6be0049f5d64d60296cf284"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6bb863e112aad6a061f5c4d71e2fe2fc5354eb77e3fa17bef24ad8bff2439c98"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-6F824860B1E6CA78A539-F80537C58C"],"verification":["TEST-6F824860B1E6CA78A539-F80537C58C"]}}
paired_requirement_tests: [{"requirement":"REQ-6F824860B1E6CA78A539-R154-01","test":"TEST-6F824860B1E6CA78A539-R154-01","status":"NotRun"},{"requirement":"REQ-6F824860B1E6CA78A539-R154-02","test":"TEST-6F824860B1E6CA78A539-R154-02","status":"NotRun"},{"requirement":"REQ-6F824860B1E6CA78A539-R193-01","test":"TEST-6F824860B1E6CA78A539-R193-01","status":"NotRun"},{"requirement":"REQ-6F824860B1E6CA78A539-R196-01","test":"TEST-6F824860B1E6CA78A539-R196-01","status":"NotRun"},{"requirement":"REQ-6F824860B1E6CA78A539-R197-01","test":"TEST-6F824860B1E6CA78A539-R197-01","status":"NotRun"},{"requirement":"REQ-6F824860B1E6CA78A539-R234-01","test":"TEST-6F824860B1E6CA78A539-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Exact interval and approved affine unit profile; unit registry and conversion semantics separate."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"external public unit/interval codecs held."}
approved_design_scopes: ["VERIFY-EXACT_INTERVALS_AND_UNITS: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/exact_intervals_and_units.rs

**Proposed Safe Rust test source; not implemented.** Owner: testkit. [Design one](../../docs/implementation/190-exact-rational-intervals.md) · [Design two](../../docs/implementation/191-exact-measurement-unit-profiles.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required independent fixtures
Verify exact finite interval membership and affine point/displacement semantics, including type/version and bounded arithmetic refusal. Preserve explicit differences between modeled golden outcomes, fault evidence and provider qualification. No production traffic, credentials or implementation assumed.

## Exact affine uncertainty envelopes (R072)

Exact oracle: 20 °C point with 1 °C lower and 2 °C upper displacement radii becomes 293.15 K with closed interval [292.15,295.15] K. Unknown remains Unknown; explicit zero radii produce singleton. Negative radius, changed reference basis, or unavailable required descriptor refuses. Revocation or budget failure at upper bound returns no partial result.

## Independent boundary fixtures (R080)

Assert [0,1)∩[1,2] is empty, (0,1)×[0,0] is the singleton [0,0], and union of (0,1) with (1,2) refuses as disconnected rather than filling the missing point. Divisor [−1,1] refuses under the exact interval profile.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

For point 0°C and signed displacement +10°C, compare exact base reference results 5463/20 K point and 10 K displacement, then add under admitted point-plus-displacement binding to produce 5663/20 K. Point plus point must refuse, despite same dimension. Emit descriptor revision/class, rational oracle pairs and whether a result was released.

## Paired interface R090 · E11

[Integration rule E11](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e11) · [Counterpart](../../tests/integration/numeric_extended_profiles.contract.md).

E11 value half paired with tests/integration/numeric_extended_profiles: approved affine context 20°C + displacement 1°C maps to 294.15 K absolute (5883/20), with displacement alone 1 K. Incompatible affine point plus point refuses. Emit exact physical dimension and role along with numeric rational value; normalized quantity is not every carrier's bare semantic number.

## Implementation acceptance R095-TESTS-19

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B19 setup: exact interval [1,2] multiplied by (−1,0) yields (−2,0), independently verify neither extreme attained. Interrupt arithmetic after lower bound computation and exhaust remaining work; no partial interval value, release private exact intermediates. Positive complete calculation returns both open bounds. Report exact child grant and endpoint-closedness separately from representation.

## End-to-end schedule R101-V01-2

[Implementation schedule V01](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v01) · [Step 1](../../fuzz/fuzz_targets/encoding_decode.contract.md#end-to-end-schedule-r101-v01-1) · [Step 3](../../tests/integration/exact_units_and_comparison.contract.md#end-to-end-schedule-r101-v01-3). Documentary acceptance only; not executed.

V01 controlled fault: separately bind two exact compatible displacements in common registered unit, d=1/3 and interval [1/3,2/3], with positive sum [2/3,1]. Pause after lower endpoint evaluation and exhaust bounded limb grant before upper endpoint; no partial interval result. Release private limbs and exact scope charge, avoid any rounded fallback. The codec seed alone grants no operator admission; typed refusal differs from structural parse error. NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R101-V01-2 sign-off uses exact admitted unit descriptor and limb grant versus matched normal grant under same arithmetic target/context. Independent endpoints 2/3 and 1 both closed only for complete addition; interruption after lower computation yields typed work refusal and no preliminary value. Missing work-stop/output or grant-release observation is Incomplete rather than tested cleanup.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Compile after samueldb-numeric/src/interval.rs and samueldb-numeric/src/measurement_context.rs declare compatible exact operand descriptors and checked limb grants. Freeze independent rational endpoint, inclusion and unit-role fixture before execution; emit typed value and work/refusal records to exact numeric conformance separately. Missing unit basis or pre-release observation blocks combined claim rather than falling back to host floating point.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R101-V01-2: reached grant shortage after lower-endpoint work must yield no partial value; output of only one bound or a rounded interval is Fail. Missing interruption/grant witness is Incomplete and unqualified unit/time descriptor is Unsupported before dispatch. Keep independent exact expected [2/3,1] fixture and annotated budget events; close owned limb storage and rerun with unchanged context across separate full and one-under grants.

## Master clause reconciliation R119 M40-005

[Pinned master clause M40-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2806-L2806) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m40-005). Reviewed-partial; design only, runtime NotRun.

The numerical fixture owner independently derives exact positive Rational x=1/2^128 and y=1/2^129 and checks 0<y<x while both remain nonzero under an explicitly admitted exact interval mode. Record exact rational endpoints and open/closed flags instead of formatting tiny magnitudes; under insufficient limb or serialization grant return typed refusal, not zero or a collapsed interval.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later explicitly admitted interval/affine-unit operator profiles, not implied by G1-V exact scalars. Numeric owner requires exact descriptor basis, endpoint closure and independent arithmetic/work evidence before release; absence returns Unsupported or Incomplete evidence without partial/rounded interval. Requalify canonical normalization, operand profile, unit version or limb budget changes under new context witness, separately from scalar tests.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Bind exact unit and interval authority through samueldb-numeric/src/units.rs and samueldb-numeric/src/interval.rs, using synthetic operands and independent rational proof only. Fixture constructor cannot change registered reference meaning, mint context grant or emit computed endpoint as actual partial result. Missing compatible basis or work budget refuses entirely, and absent observed grant boundary keeps test Incomplete instead of defaulting to floating output.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP19 arithmetic/control worksheet: with exact intervals [-1,2] and [0,0], independent products are all zero and zero is attained, hence [0,0] (not Empty) under admitted profile. Under point/displacement binding separately test 0°C plus 10°C displacement =283.15 K and point+point refusal. Record exact reduced results, role/descriptor and grant conditions; equal display labels cannot justify basis. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-017

**Interval tiny endpoints.**

- **Input and exact expected result:** Later qualified N-INTERVAL1: set x=2^−128 and y=2^−129 as exact rationals. Independent endpoint inclusion [y,x)∩[x,2x]=Empty because x excluded by first, whereas closed [y,x]∩[x,2x]=[x,x]. Check exact equal boundary without host floating tolerance.
- **Scope, failure and reviewer evidence:** Missing typed interval descriptor or limb grant returns no asserted set relation; record exact canonical rational endpoints, attainment flags, grant and operator rather than rounded magnitude. No implicit unbounded-interval/approximate mode. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L38: literal candidate | Review context |
| Ownership | L70: Dependency and authority boundary R128 | Review section |
| Does not own | L12: Independent boundary fixtures (R080) | Review section |
| Requirements | L10: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L46: Build prerequisites and handoff R110 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L16: Implementation handoff R086 | Review section |
| Behaviour | L20: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/exact_intervals_and_units.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | L68: literal candidate | Review context |
| Resource safety | L10: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L52: Failure decisions R115 | Review section |
| Recovery | L52: Failure decisions R115 | Review section |
| Serialization | L38: literal candidate | Review context |
| Compatibility | L64: Release qualification relevance R125 | Review section |
| Observability | L40: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Contract: tests/integration/exact_intervals_and_units.rs | Review section |
| Acceptance criteria | L28: Implementation acceptance R095-TESTS-19 | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6F824860B1E6CA78A539-C0E03918EF | 5 | evidence_group |
| TEST-6F824860B1E6CA78A539-F00A41343C | 40 | evidence_group |
| TEST-6F824860B1E6CA78A539-F80537C58C | 76 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L17–22, Implementation handoff R086; L21: For point 0°C and signed displacement +10°C, compare exact base reference results 5463/20 K point and 10 K displacement, then add under admitted point-plus-displacement binding to produce 5663/20 K. Point plus point must refuse, despite same dimension. Emit descriptor revision/class, rational oracle pairs and whether a result was released. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L71–76, Dependency and authority boundary R128; L75: Bind exact unit and interval authority through samueldb-numeric/src/units.rs and samueldb-numeric/src/interval.rs, using synthetic operands and independent rational proof only. Fixture constructor cannot change registered reference meaning, mint context grant or emit computed endpoint as actual partial result. Missing compatible basis or work budget refuses entirely, and absent observed grant boundary keeps test Incomplete instead of defaulting to floating output.; existing IDs TEST-6F824860B1E6CA78A539-F80537C58C | Review applicability and completeness |
| Failure/recovery | L53–58, Failure decisions R115; L57: R101-V01-2: reached grant shortage after lower-endpoint work must yield no partial value; output of only one bound or a rounded interval is Fail. Missing interruption/grant witness is Incomplete and unqualified unit/time descriptor is Unsupported before dispatch. Keep independent exact expected [2/3,1] fixture and annotated budget events; close owned limb storage and rerun with unchanged context across separate full and one-under grants. | Review applicability and completeness |
| Acceptance evidence | L77–82, Implementation evidence packet R133; L81: VP19 arithmetic/control worksheet: with exact intervals [-1,2] and [0,0], independent products are all zero and zero is attained, hence [0,0] (not Empty) under admitted profile. Under point/displacement binding separately test 0°C plus 10°C displacement =283.15 K and point+point refusal. Record exact reduced results, role/descriptor and grant conditions; equal display labels cannot justify basis. NotRun.; existing IDs TEST-6F824860B1E6CA78A539-F80537C58C | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Exact interval and measurement fixture compares independent rational oracles, checked arithmetic and referenced affine unit descriptors.

Controlling and related design paths: [190-exact-rational-intervals.md](../../docs/implementation/190-exact-rational-intervals.md) · [191-exact-measurement-unit-profiles.md](../../docs/implementation/191-exact-measurement-unit-profiles.md).

### Normative behaviour and paired acceptance

**REQ-6F824860B1E6CA78A539-R154-01.** Exact interval harness MUST detect endpoint openness and disconnected unions without inventing membership.

**TEST-6F824860B1E6CA78A539-R154-01 (NotRun; verifies REQ-6F824860B1E6CA78A539-R154-01).** NotRun: Compute intersection [0,1) with [1,2] and union (0,1) with (1,2); assert empty intersection and disconnected refusal rather than [0,2].

**REQ-6F824860B1E6CA78A539-R154-02.** Affine uncertainty MUST apply displacement scales without applying affine offset twice.

**TEST-6F824860B1E6CA78A539-R154-02 (NotRun; verifies REQ-6F824860B1E6CA78A539-R154-02).** NotRun: Use 20 °C point with lower radius 1 and upper radius 2 °C displacement; expect [292.15,295.15] K about 293.15 K; negative radius input refuses no partial bounds.

### Applicability and remaining decisions

Proposed arithmetic golden cases do not prove runtime qualification.

**Open before D4:** Actual exact descriptors, limb budget and oracle independent execution remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use rational endpoint comparisons and affine conversions from independent ratio arithmetic, never binary approximation as oracle. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [190-exact-rational-intervals.md](../../docs/implementation/190-exact-rational-intervals.md) · [191-exact-measurement-unit-profiles.md](../../docs/implementation/191-exact-measurement-unit-profiles.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [numeric_extended_profiles.contract.md](numeric_extended_profiles.contract.md) · [426-r095-implementation-acceptance-evidence-round-two.md](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md) · [432-r101-end-to-end-schedules-round-four.md](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md) · [encoding_decode.contract.md](../../fuzz/fuzz_targets/encoding_decode.contract.md).

**REQ-6F824860B1E6CA78A539-R193-01.** Point conversion MUST NOT be reused for displacement, and open endpoint exclusion MUST remain exact.

**TEST-6F824860B1E6CA78A539-R193-01 (NotRun; verifies REQ-6F824860B1E6CA78A539-R193-01).** For finite interval (1/3,2/3], membership at 1/3 false, 1/2 true, 2/3 true. In qualified affine temperature units conversion point 0 Celsius→273.15 K, displacement 1 Celsius degree→1 K degree; compare exact fractions, dimensions and descriptor revision. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Exact interval and approved affine unit profile; unit registry and conversion semantics separate..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

UNIT-MEAS-LOCAL1 exact positive affine measurement and interval envelope private test. New independently proposed verification-only attachment: existing source tests/integration/exact_intervals_and_units.rs as one private child module of crates/samueldb-numeric/src/measurement_context.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector numeric-unit-meas-local1 (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/exact_intervals_and_units.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-numeric/Cargo.toml.contract.md) · [measurement_context.contract.md](../../crates/samueldb-numeric/src/measurement_context.contract.md).

**REQ-6F824860B1E6CA78A539-R196-01.** Exact point conversion MUST preserve affine role and complete uncertainty envelope; no rounded substitute or partial pair.

**TEST-6F824860B1E6CA78A539-R196-01 (NotRun; verifies REQ-6F824860B1E6CA78A539-R196-01).** NotRun: U02 x=4,[3,5), conversion x→3x+2 yields point14 and interval[11,17), radius1→3. Point x=4 outside absolute (4,6] invalid. Cancel before upper-endpoint transfer => no envelope. Independent exact endpoint arithmetic. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** external public unit/interval codecs held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/exact_intervals_and_units.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-EXACT_INTERVALS_AND_UNITS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6F824860B1E6CA78A539-R197-01.** Preserve exact approved role tests/integration/exact_intervals_and_units.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6F824860B1E6CA78A539-R197-01 (NotRun; verifies REQ-6F824860B1E6CA78A539-R197-01).** RV197-APPROVAL: compare exact tests/integration/exact_intervals_and_units.contract.md membership and scope VERIFY-EXACT_INTERVALS_AND_UNITS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R234 actual private selected candidate boundary

Implemented approved private U02 fixture at exact registered path. Selected only measurement_context.rs cfg(test) child under UNIT-MEAS-LOCAL1 scratch graph; checks complete positive affine point and absolute endpoints, radius, Unknown, exclusion and late cancellation. No independent integration target or runtime dispatch.

REQ-6F824860B1E6CA78A539-R234-01 / TEST-6F824860B1E6CA78A539-R234-01 — runtime observation remains separate from this contract.
