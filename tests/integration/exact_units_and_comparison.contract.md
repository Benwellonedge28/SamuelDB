---
document_id: "SDB-DOC-7EE59D83022514DA56B6"
title: "Contract: tests/integration/exact_units_and_comparison.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "tests/integration/exact_units_and_comparison.rs"
contract_level: 5
design_path: "tests/integration/exact_units_and_comparison.contract.md"
implementation_path: "tests/integration/exact_units_and_comparison.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7EE59D83022514DA56B6-R154-01","REQ-7EE59D83022514DA56B6-R154-02","REQ-7EE59D83022514DA56B6-R193-01","REQ-7EE59D83022514DA56B6-R196-01","REQ-7EE59D83022514DA56B6-R197-01","REQ-7EE59D83022514DA56B6-R234-01"]
test_ids: ["TEST-7EE59D83022514DA56B6-440AC05233","TEST-7EE59D83022514DA56B6-C0A1699B44","TEST-7EE59D83022514DA56B6-E92D4DB7BD","TEST-7EE59D83022514DA56B6-R154-01","TEST-7EE59D83022514DA56B6-R154-02","TEST-7EE59D83022514DA56B6-R193-01","TEST-7EE59D83022514DA56B6-R196-01","TEST-7EE59D83022514DA56B6-R197-01","TEST-7EE59D83022514DA56B6-R234-01"]
referenced_requirement_ids: ["P007","P008","P009"]
prior_document_sha256: "d0359e3e709ed24281cc4330ade1641fce0c36b001def1a202533dd1c76b1580"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c9b652e5e6c60c6e5aad1f75cb6b58aad1540a2e97c6fbe17f376cf366679b06"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-7EE59D83022514DA56B6-E92D4DB7BD"],"verification":["TEST-7EE59D83022514DA56B6-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-7EE59D83022514DA56B6-R154-01","test":"TEST-7EE59D83022514DA56B6-R154-01","status":"NotRun"},{"requirement":"REQ-7EE59D83022514DA56B6-R154-02","test":"TEST-7EE59D83022514DA56B6-R154-02","status":"NotRun"},{"requirement":"REQ-7EE59D83022514DA56B6-R193-01","test":"TEST-7EE59D83022514DA56B6-R193-01","status":"NotRun"},{"requirement":"REQ-7EE59D83022514DA56B6-R196-01","test":"TEST-7EE59D83022514DA56B6-R196-01","status":"NotRun"},{"requirement":"REQ-7EE59D83022514DA56B6-R197-01","test":"TEST-7EE59D83022514DA56B6-R197-01","status":"NotRun"},{"requirement":"REQ-7EE59D83022514DA56B6-R234-01","test":"TEST-7EE59D83022514DA56B6-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P007–P009 exact calibration, dimension registry and comparison profile."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"P007 nonlinear, P008 public dimensions, P009 cross-type public comparison held."}
approved_design_scopes: ["VERIFY-EXACT_UNITS_AND_COMPARISON: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/exact_units_and_comparison.rs

**Proposed test source, design only.** Owner: testkit. [P007](../../docs/implementation/249-p007-nonlinear-calibration.md) · [P008](../../docs/implementation/250-p008-dimension-vector-bytes.md) · [P009](../../docs/implementation/251-p009-cross-type-numeric-comparison.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Use decreasing calibration knots (0,10),(2,6),(5,3): map 1→8 and inverse 8→1. x=2 yields exact knot 6. Reject x=−1 and a calibration with equal adjacent outputs; unit labels never supply descriptor equality.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

With explicit shared descriptor mapping exact 100 cm↔1 m, compare equality then change only registered quantity kind or reference basis and require refusal even though dimensions/labels look interchangeable. Check display formatting independently. Work-accounting refusal cannot masquerade as mathematical inequality.

## Paired interface R091 · L05

[Integration rule L05](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l05) · [Counterpart](../../fuzz/fuzz_targets/numeric_parse.contract.md).

L05 unit half: typed 100 cm and 1 m compare equal under exact compatible reference descriptors even though parser magnitudes differ. Replace reference with seconds or an unqualified descriptor revision and refuse, not false equality or lexical failure. Emit bound roles and exact reference values separate from display.

## Implementation acceptance R096-TESTS-10

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C10 fixture: approved linear descriptor compares 250 cm with 5/2 m, exact equality; intentionally change only required unit reference basis for centimetres. Cut before typed comparison after descriptor binding. Mismatched basis refuses without numeric false result; bindings never infer from display names. Emit named comparator context and exact rational control equality.

## End-to-end schedule R101-V01-3

[Implementation schedule V01](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v01) · [Step 1](../../fuzz/fuzz_targets/encoding_decode.contract.md#end-to-end-schedule-r101-v01-1) · [Step 2](../../tests/integration/exact_intervals_and_units.contract.md#end-to-end-schedule-r101-v01-2). Documentary acceptance only; not executed.

V01 independent observable: compare reduced endpoints 2/3 and 1 plus closed flags only in complete compatible-descriptor control, then record typed ResourceExhausted and zero output for arithmetic interruption. Independently change the reference revision (same label) and require incompatible-basis refusal rather than a numeric equality claim. Distinguish mathematical oracle from canonical bytes and descriptor/context evidence. NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V01-3 bind precise operator/descriptor/target and independently verify closed [2/3,1] only for compatible complete control. Unavailable shared basis with same display label must refuse separately from limb-work ResourceExhausted; neither branch releases a partial interval or comparison. Missing upper-bound evaluation or final publication observation makes Incomplete, not canonical equality evidence.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require exact descriptor and operator support from samueldb-numeric/src/units.rs and samueldb-numeric/src/comparison.rs, and bind independent reference quantities before executing comparison. Emit type/context, exact result and work-budget facts to numerical conformance; no UI string participates in the equality oracle. If descriptor registry or compatible reference basis evidence is missing, runner cannot claim conversion/comparison coverage or invoke approximate fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R101-V01-3: changed reference revision with equal label is expected incompatible-basis refusal, and reached equality or guessed conversion is Fail. Unobserved descriptor binding or final typed comparison result is Incomplete, not mathematical mismatch. Keep exact rational/closed endpoint witnesses separately from consumed bytes, release candidate owned buffer, and rerun explicit same-basis and incompatible-basis clones without broadening admitted carrier.

## Master clause reconciliation R120 M40-013

[Pinned master clause M40-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2814-L2814) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m40-013). Reviewed-partial; design only, runtime NotRun.

For qualified exact reference conversion use an approved linear cm/m pair and Rational 1/3 cm→1/300 m, then invert to exactly 1/3 cm. Compare independently derived reduced rational pairs along with descriptor identity and dimension; display unit names alone cannot supply reference basis. Unavailable basis or too-small grant refuses without silently rounding to a decimal or carrying converted units under wrong type.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later P007/P008/P009 and qualified exact-unit comparison. Numerical descriptor owner must bind dimension, quantity role and compatible reference revision before comparing exact values; same labels cannot authorize equivalence. Missing basis/negative-control evidence blocks that operator, never approximate equality. Requalify descriptor/transform/context/carrier revisions and retain exact scalar capability separately where admitted.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

A synthetic units oracle can independently compute canonical rational magnitudes, but compatible dimension/reference authority remains in samueldb-numeric/src/units.rs and typed ordering in samueldb-numeric/src/comparison.rs. Don't introduce a test-only display-name conversion into normal calls or reinterpret the comparator result after refusal. If authoritative reference revision or work admission is missing, assert no numeric value; missing observation is Incomplete rather than equality.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR05 fixture: authorized same-reference exact linear descriptors compare 250 cm and 5/2 m; independent rational conversion shows equality, while incompatible reference kind or revision refuses despite matching display unit. Include failed work grant yielding no mathematical verdict. Preserve descriptor identities, exact rational pairs and arithmetic versus resource verdict as separate evidence. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-009

**Exact finite convert.**

- **Input and exact expected result:** Optional admitted exact observation/unit carrier exercises rational 3/2^80→Decimal(3·5^80,−80) with same compatible unit descriptor. Independent denominator-factor proof has 80 twos and zero fives; coefficient ends in 5 and remains normalized. Compare with same-dimensional incompatible descriptor as separate failure.
- **Scope, failure and reviewer evidence:** A work cutoff before denominator factorization completes proves resource refusal, not NonTerminating; do not change referenced units to fit. Capture inferred-precision absence, exact pair and separate descriptor/charge proof. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R129 | Review section |
| Does not own | L66: Dependency and authority boundary R129 | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R109 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R087 | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/exact_units_and_comparison.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L46: literal candidate | Review context |
| Determinism | L34: literal candidate | Review context |
| Resource safety | L46: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R115 | Review section |
| Recovery | L48: Failure decisions R115 | Review section |
| Serialization | L34: literal candidate | Review context |
| Compatibility | L60: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/exact_units_and_comparison.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-7EE59D83022514DA56B6-440AC05233 | 5 | evidence_group |
| TEST-7EE59D83022514DA56B6-C0A1699B44 | 36 | evidence_group |
| TEST-7EE59D83022514DA56B6-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R087; L17: With explicit shared descriptor mapping exact 100 cm↔1 m, compare equality then change only registered quantity kind or reference basis and require refusal even though dimensions/labels look interchangeable. Check display formatting independently. Work-accounting refusal cannot masquerade as mathematical inequality. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R129; L71: A synthetic units oracle can independently compute canonical rational magnitudes, but compatible dimension/reference authority remains in samueldb-numeric/src/units.rs and typed ordering in samueldb-numeric/src/comparison.rs. Don't introduce a test-only display-name conversion into normal calls or reinterpret the comparator result after refusal. If authoritative reference revision or work admission is missing, assert no numeric value; missing observation is Incomplete rather than equality.; existing IDs TEST-7EE59D83022514DA56B6-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R115; L53: R101-V01-3: changed reference revision with equal label is expected incompatible-basis refusal, and reached equality or guessed conversion is Fail. Unobserved descriptor binding or final typed comparison result is Incomplete, not mathematical mismatch. Keep exact rational/closed endpoint witnesses separately from consumed bytes, release candidate owned buffer, and rerun explicit same-basis and incompatible-basis clones without broadening admitted carrier. | Review applicability and completeness |
| Acceptance evidence | L73–78, Implementation evidence packet R134; L77: WR05 fixture: authorized same-reference exact linear descriptors compare 250 cm and 5/2 m; independent rational conversion shows equality, while incompatible reference kind or revision refuses despite matching display unit. Include failed work grant yielding no mathematical verdict. Preserve descriptor identities, exact rational pairs and arithmetic versus resource verdict as separate evidence. NotRun.; existing IDs TEST-7EE59D83022514DA56B6-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Nonlinear calibration, dimension bytes and cross-type exact comparison fixtures drive the nominated owner profiles and compare independent exact outputs.

Controlling and related design paths: [249-p007-nonlinear-calibration.md](../../docs/implementation/249-p007-nonlinear-calibration.md) · [250-p008-dimension-vector-bytes.md](../../docs/implementation/250-p008-dimension-vector-bytes.md) · [251-p009-cross-type-numeric-comparison.md](../../docs/implementation/251-p009-cross-type-numeric-comparison.md).

### Normative behaviour and paired acceptance

**REQ-7EE59D83022514DA56B6-R154-01.** Calibration MUST preserve inverse exactness on monotonic qualified domain and refuse out-of-domain.

**TEST-7EE59D83022514DA56B6-R154-01 (NotRun; verifies REQ-7EE59D83022514DA56B6-R154-01).** NotRun: Use decreasing knots (0,10),(2,6),(5,3); assert x=1 gives 8, inverse y=8 gives 1, x=-1 refuses without extrapolation.

**REQ-7EE59D83022514DA56B6-R154-02.** Descriptor equality MUST NOT rely on unit labels or weaker numeric comparison.

**TEST-7EE59D83022514DA56B6-R154-02 (NotRun; verifies REQ-7EE59D83022514DA56B6-R154-02).** NotRun: Supply two same-labeled dimension descriptors with distinct approved dimension vectors; assert no compatibility by label and no value publication under wrong descriptor.

### Applicability and remaining decisions

Each P007/P008/P009 profile remains separately qualified.

**Open before D4:** Actual descriptor encoding and cross-type comparison oracle remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use exact specified calibration descriptor, dimension ID and numeric value witness. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [249-p007-nonlinear-calibration.md](../../docs/implementation/249-p007-nonlinear-calibration.md) · [250-p008-dimension-vector-bytes.md](../../docs/implementation/250-p008-dimension-vector-bytes.md) · [251-p009-cross-type-numeric-comparison.md](../../docs/implementation/251-p009-cross-type-numeric-comparison.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [numeric_parse.contract.md](../../fuzz/fuzz_targets/numeric_parse.contract.md) · [427-r096-negative-controls-and-acceptance.md](../../docs/implementation/427-r096-negative-controls-and-acceptance.md) · [432-r101-end-to-end-schedules-round-four.md](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

**REQ-7EE59D83022514DA56B6-R193-01.** A value of equal raw magnitude under different dimensions MUST not pass unit-equivalence comparison.

**TEST-7EE59D83022514DA56B6-R193-01 (NotRun; verifies REQ-7EE59D83022514DA56B6-R193-01).** Convert exact admitted linear identity fixture of 1 metre and 100 centimetres to same dimension; compare 1/2 against exact decimal 0.5 only in approved cross-type profile. Compare 1 second vs 1 metre and require inapplicable/refusal, not equality. Unqualified nonlinear calibration blocked. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P007–P009 exact calibration, dimension registry and comparison profile..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

UNIT-MEAS-LOCAL1 private same-reference positive affine point/displacement comparison. New independently proposed verification-only attachment: existing source tests/integration/exact_units_and_comparison.rs as one private child module of crates/samueldb-numeric/src/units.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector numeric-unit-meas-local1 (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/exact_units_and_comparison.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-numeric/Cargo.toml.contract.md) · [units.contract.md](../../crates/samueldb-numeric/src/units.contract.md).

**REQ-7EE59D83022514DA56B6-R196-01.** A point's offset and displacement's scale MUST remain distinct, with mismatched reference identities rejected.

**TEST-7EE59D83022514DA56B6-R196-01 (NotRun; verifies REQ-7EE59D83022514DA56B6-R196-01).** NotRun: U01 source s=3,o=2 point4→base14, target s=2,o=5 point9/2; displacement4→6 target, not 9/2. Two points7,2 yield base displacement15; Point+Point and mismatched reference refuse. Independent ratio oracle and exact role IDs. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** P007 nonlinear, P008 public dimensions, P009 cross-type public comparison held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/exact_units_and_comparison.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-EXACT_UNITS_AND_COMPARISON. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-7EE59D83022514DA56B6-R197-01.** Preserve exact approved role tests/integration/exact_units_and_comparison.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-7EE59D83022514DA56B6-R197-01 (NotRun; verifies REQ-7EE59D83022514DA56B6-R197-01).** RV197-APPROVAL: compare exact tests/integration/exact_units_and_comparison.contract.md membership and scope VERIFY-EXACT_UNITS_AND_COMPARISON with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R234 actual private selected candidate boundary

Implemented approved private U01 fixture at exact registered path. Selected only units.rs cfg(test) child under UNIT-MEAS-LOCAL1 scratch graph; checked exact positive affine point/displacement conversion, difference/addition and original witness IDs, incompatible reference/role refusal and whole resource disposal. No independent integration target or runtime dispatch.

REQ-7EE59D83022514DA56B6-R234-01 / TEST-7EE59D83022514DA56B6-R234-01 — runtime observation remains separate from this contract.
