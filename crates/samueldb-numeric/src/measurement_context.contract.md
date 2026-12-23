---
document_id: "SDB-DOC-BC72E1A596B05EA7A7F2"
title: "Rust contract: crates/samueldb-numeric/src/measurement_context.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/measurement_context.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/measurement_context.contract.md"
implementation_path: "crates/samueldb-numeric/src/measurement_context.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BC72E1A596B05EA7A7F2-9E73E878F3","REQ-BC72E1A596B05EA7A7F2-53D0C7ED15","REQ-BC72E1A596B05EA7A7F2-R148-01","REQ-BC72E1A596B05EA7A7F2-R148-02","REQ-BC72E1A596B05EA7A7F2-R193-01","REQ-BC72E1A596B05EA7A7F2-R195-01","REQ-BC72E1A596B05EA7A7F2-R196-01","REQ-BC72E1A596B05EA7A7F2-R196-02","REQ-BC72E1A596B05EA7A7F2-R234-01"]
test_ids: ["TEST-BC72E1A596B05EA7A7F2-2B1D6194EB","TEST-BC72E1A596B05EA7A7F2-74354F9D29","TEST-BC72E1A596B05EA7A7F2-C887F60636","TEST-BC72E1A596B05EA7A7F2-R148-01","TEST-BC72E1A596B05EA7A7F2-R148-02","TEST-BC72E1A596B05EA7A7F2-R193-01","TEST-BC72E1A596B05EA7A7F2-R195-01","TEST-BC72E1A596B05EA7A7F2-R196-01","TEST-BC72E1A596B05EA7A7F2-R196-02","TEST-BC72E1A596B05EA7A7F2-R234-01"]
referenced_requirement_ids: ["F68","P008","P099"]
prior_document_sha256: "37e169df591bfbb42511d085f65364919776c2b04d4f9b256adf377994b27685"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5b1a5aad32f86bff3752d7a6c9b6f92cb3eb1dc38db327c25d8792a44ec89723"
paired_requirement_tests: [{"requirement":"REQ-BC72E1A596B05EA7A7F2-R148-01","test":"TEST-BC72E1A596B05EA7A7F2-R148-01","status":"NotRun"},{"requirement":"REQ-BC72E1A596B05EA7A7F2-R148-02","test":"TEST-BC72E1A596B05EA7A7F2-R148-02","status":"NotRun"},{"requirement":"REQ-BC72E1A596B05EA7A7F2-R193-01","test":"TEST-BC72E1A596B05EA7A7F2-R193-01","status":"NotRun"},{"requirement":"REQ-BC72E1A596B05EA7A7F2-R195-01","test":"TEST-BC72E1A596B05EA7A7F2-R195-01","status":"NotRun"},{"requirement":"REQ-BC72E1A596B05EA7A7F2-R196-01","test":"TEST-BC72E1A596B05EA7A7F2-R196-01","status":"NotRun"},{"requirement":"REQ-BC72E1A596B05EA7A7F2-R196-02","test":"TEST-BC72E1A596B05EA7A7F2-R196-02","status":"NotRun"},{"requirement":"REQ-BC72E1A596B05EA7A7F2-R234-01","test":"TEST-BC72E1A596B05EA7A7F2-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve admitted chain/uncertainty descriptor registry and exact provenance interface; wider calibration remains separate."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["UNIT-MEAS-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-numeric/src/measurement_context.rs

**Revision 044 P008:** [Candidate refinement](../../../docs/implementation/250-p008-dimension-vector-bytes.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/measurement_context.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Numeric value, source/target context and declared resources → checked exact/rounded result

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use typed unit/precision/representation, checked finite computations and explicit rounding/flags

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue/Inexact/OutOfBudget; no ambient float or unlimited expansion

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject unsupported precision and preserve exact synthetic expected value
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact affine uncertainty envelopes (R072)

Admit AbsoluteClosed(lo,hi), RelativeClosed(minus,plus), or Unknown using exact typed descriptors. Relative radii are compatible nonnegative displacements, not points; normalize to x−minus through x+plus. Convert all required values under one grant and publish complete target point and absolute support or no result. Explicitly convert mismatched radii units first.

## Scientific axis alignment and lineage (R078)

Axis alignment requires positive exact rational scaling and matching role, dimensions and reference. [0,50,100] cm aligns with [0,1/2,1] m, not [0,1/2,1001/1000] m. No tolerances or loss of original descriptor provenance in this candidate.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-035](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-035), [M10-059](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-059), [M10-060](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-060), [M10-062](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-062).

Keep source/context version, unit, operation and exactness/uncertainty provenance next to measured results; propagate the declared uncertainty model rather than reclassifying uncertain input as exact when its carrier is Rational. A conversion that lacks certified source precision/exact transform cannot invent a deterministic error bound. Fixture equal stored magnitudes from distinct uncertainty profiles do not imply equivalent measured values.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

TransformAffineEnvelope takes measured point, exact uncertainty state and versioned transform role. For qualified positive affine transform and interval [lo,hi], apply the same exact point transform to each endpoint and verify containment; retain uncertainty Unknown as Unknown. Fixture x↦2x+3 maps point 2 and [1,3] to point 7 and [5,9]; unsupported nonlinear or negative-slope route cannot inherit the monotone-positive proof.

## Paired interface R092 · N08

[Integration rule N08](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n08) · [Counterpart](../../../crates/samueldb-numeric/src/interval.contract.md).

N08 ← crates/samueldb-numeric/src/interval.contract.md. TransformQualifiedUncertainty consumes the bounded exact interval evidence or explicit Unknown plus versioned positive affine transform, then transforms the measured point and both interval bounds coherently. Fixture x↦2x+3 gives 7 in [5,9] for point 2 in [1,3]; Unknown stays Unknown and a changed calibration edition cannot reuse stale interval evidence.

## Implementation acceptance R095-MODEL-02

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under the qualified positive exact affine envelope and point fixture mapping y=(3x+12)/2, source center 2 in [1,4] maps to 9 in [15/2,12]; explicit Unknown uncertainty stays Unknown. Conflicting calibration edition or bounds excluding center cannot create a result with narrowed or rewritten uncertainty. Retain only complete context-bound envelope, release temporary endpoint calculation reservations.

## End-to-end schedule R100-N06-2

[Implementation schedule N06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n06) · [Step 1](../../../crates/samueldb-numeric/src/units.contract.md#end-to-end-schedule-r100-n06-1) · [Step 3](../../../crates/samueldb-model/src/scientific/measurement.contract.md#end-to-end-schedule-r100-n06-3). Documentary acceptance only; not executed.

N06 role 2/3 · For admitted finite closed uncertainty with N06 source point 3 in [2,5], map bounds to [6,12] under the same qualified transform and retain resulting point 8. Unknown remains Unknown rather than inferring a singleton. Cancel between bound calculations: keep both prior uncertainty/source values unchanged and return no one-sided partial evidence.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R100-N06 log exact source point and declared closed interval (3,[2,5]), qualified affine witness and observed result (8,[6,12]). Compare each bound independently via y=2x+2 and verify measured point containment; explicit Unknown remains Unknown under this profile. Cancel between endpoint computations and require no one-sided interval or fabricated singleton, retaining original provenance and releasing private calculations before qualification.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require immutable measurement quantity role, scoped source/target unit and calibration identities, declared uncertainty state and admitted versioned transform evidence. Validate center/endpoint context before mapping exact bound evidence with qualified unit semantics; hand result to model with provenance intact. Missing calibration/transform or unknown uncertainty cannot become invented bounds; no source rewrite, generic approximation or unqualified nonlinear propagation.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A verified singleton uncertainty interval is [x,x] under explicit finite exact context; Unknown uncertainty is separate and does not certify such bounds. Incompatible unit/reference roles or interrupted affine endpoint transformation withholds the entire derived envelope and leaves original measurement/lineage unchanged. Retry needs the same qualified source context and complete transform work, not guessed endpoint, assumed precision or recalibration without approval.

## Master clause reconciliation R120 M10-060

[Pinned master clause M10-060](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L553-L553) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m10-060). Reviewed-partial; design only, runtime NotRun.

Numerical provenance records transformation edition, source/reference descriptors and the explicitly admitted status of uncertainty; it does not declare the measurement physically correct. A positive exact affine conversion can preserve proved closed interval and source role, while Unknown remains Unknown. If a downstream caller cannot retain transform or precision basis, it cannot claim same measured fact merely from equal canonical magnitude.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified temporal/measurement context and exact affine uncertainty: absolute-point and displacement roles, calibration, common reference and explicit uncertainty must be proved before claiming transformed observation. Missing context leaves only separately allowed raw evidence; no inferred interval or assumed precision. Exit with exact role and calibration/uncertainty negative controls grounded in [31 temporal and measurement contexts](../../../docs/implementation/31-temporal-and-measurement-contexts.md) and [394 r058 ingestion time contract](../../../docs/implementation/394-r058-ingestion-time-contract.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive authorized immutable unit/calibration/role context as caller-supplied data, while numeric uses only resource/error and its exact arithmetic facilities. Source provenance and scientific adoption remain with model/owners; do not add model/registry/catalog dependency for mutable calibration lookups. Missing exact transform or uncertainty context blocks qualified envelope rather than silently setting a singleton or assuming reference equivalence.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-UNCERTAINTY-MAP: with separately qualified positive affine y=(5x+4)/2, source point 2 and finite closed [1,3] map to point 7 and [9/2,19/2]; independent endpoint calculations prove containment. Interrupt after lower bound and require complete derived envelope withheld. Explicit Unknown uncertainty remains Unknown, not a singleton, and observed proof preserves transform/calibration lineage separately.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-022 · MeasuredQuantityWithContext](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-022)
- [TYPE-SCI-011 · MeasurementContextReference](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-011)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L111: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BC72E1A596B05EA7A7F2-9E73E878F3 | 14 | requirement_group |
| REQ-BC72E1A596B05EA7A7F2-53D0C7ED15 | 19 | requirement_group |
| TEST-BC72E1A596B05EA7A7F2-2B1D6194EB | 24 | evidence_group |
| TEST-BC72E1A596B05EA7A7F2-74354F9D29 | 67 | evidence_group |
| TEST-BC72E1A596B05EA7A7F2-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional qualified N-UNIT1 measurement value with explicit uncertainty state (Unknown, absolute interval, displacement/radius as admitted) and versioned authorized positive affine transform → whole exact transformed envelope.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [191-exact-measurement-unit-profiles.md](../../../docs/implementation/191-exact-measurement-unit-profiles.md) · [190-exact-rational-intervals.md](../../../docs/implementation/190-exact-rational-intervals.md) · [units.contract.md](units.contract.md) · [interval.contract.md](interval.contract.md).

### Normative behaviour and paired verification

**REQ-BC72E1A596B05EA7A7F2-R148-01.** MUST preserve Unknown separate from exact singleton and apply same exact positive affine point transform to absolute endpoints and point; displacement radii use scale only. Reject missing role, unsupported nonlinear/negative transform or foreign reference before output.

**TEST-BC72E1A596B05EA7A7F2-R148-01 (NotRun; verifies REQ-BC72E1A596B05EA7A7F2-R148-01).** NotRun: x↦3x+2, point 4 and [3,5) -> point14 and [11,17); radius 1 -> radius3 without offset. Unknown remains Unknown; negative slope request refuses this profile.

**REQ-BC72E1A596B05EA7A7F2-R148-02.** MUST stage point and all uncertainty fields together, exact endpoint inclusion and original lineage preserved. Interrupted endpoint calculation cannot publish partial envelope, guessed bound or recalibrated measurement.

**TEST-BC72E1A596B05EA7A7F2-R148-02 (NotRun; verifies REQ-BC72E1A596B05EA7A7F2-R148-02).** NotRun: cancel after transformed point but before high bound, assert no derived envelope and unchanged source. A qualified exact singleton [4,4] maps to [14,14], which must not be conflated with Unknown.

### Applicability and open decisions

Not G1-V. No calibration registry, policy or persistent observation owner; numeric receives verified immutable caller descriptors and returns arithmetic result.

**Open before D4:** Qualified uncertainty kinds, descriptor revision proof and endpoint/containment acceptance must be reviewed before profile certification.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

For a qualified positive affine calibration chain, bind each source/reference identity and edition; convert using exact rational coefficients in the declared order. Apply the composed point rule to absolute interval endpoints and point; apply only composed multiplicative factor to displacement uncertainty, retaining inclusion. Unknown remains unknown. The staged derived envelope preserves source lineage and cannot replace original measurement on failure.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [191-exact-measurement-unit-profiles.md](../../../docs/implementation/191-exact-measurement-unit-profiles.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-BC72E1A596B05EA7A7F2-R193-01.** Measurement conversion MUST preserve role-specific uncertainty semantics through every qualified descriptor in a chain.

**TEST-BC72E1A596B05EA7A7F2-R193-01 (NotRun; verifies REQ-BC72E1A596B05EA7A7F2-R193-01).** With two approved maps y=2x+1, z=3y−4, point x=2→11, absolute [1,3)→[5,17), radius 1→6. Unknown uncertainty stays Unknown. Omitted second descriptor edition refuses whole result.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve admitted chain/uncertainty descriptor registry and exact provenance interface; wider calibration remains separate..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

UNIT-MEAS-LOCAL1 measurement leaf consumes the admitted descriptor conversion and point/displacement role defined in units.contract.md. Measurement input = original exact point or displacement, uncertainty enum Unknown | Absolute(FiniteInterval) for point/displacement coordinates | Radius(nonnegative exact Rational). Validate Empty absolute interval unsupported for this local measurement envelope; require exact inclusion of input value in its absolute interval before conversion (otherwise InvalidValue); radius nonnegative; Unknown preserved. Transform point and both absolute endpoints by identical admitted affine role map; since scale ratio positive, retain endpoint order and inclusion flags. Transform radius by positive scale ratio only, offsets cancel; no probabilistic estimates, no assumed uncertainty if absent. Stage point + entire uncertainty + descriptor evidence under same checked operation custody. Preserve symbolic Unknown unequal to singleton. No rebinding old lineage or writing measurement records.

Measure the peak of retained transformed point, lower, upper and uncertainty metadata; apply one captured exact source/target descriptor to every conversion, then prove final stable topology using interval leaf. No descriptor relookup between endpoint work.

Use existing x86_64-unknown-linux-gnu, edition2021, default-off g1-v Numeric baseline 13 source roles (arithmetic, bigdecimal, bigint, bigrational, comparison, conversion, digit_count, formatting, lib, limb, parsing, precision, sign) plus only listed existing optional leaves for this candidate, all other optional siblings cfg-excluded. Numeric→Resource, Numeric→Error; Resource→Error; Error→none, all existing g1-v dependency profiles defaults disabled; no build/dev/proc-macro/external edges or new targets. Resource 8 roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error 7 diagnostic, error, error_category, error_code, error_context, lib, result. Actual graph and runtime NotRun. Candidate selector defaults off and is mutually exclusive with other optional Numeric cells; selecting a shared leaf privately inside this candidate does not enable a prior approved selector or broaden another cell.

The local typed operation uses the currently admitted RequestGrant and existing G1vError/resource owners. Validate controlling scope/profile and current clock/stop/grant in the documented native priority before inspecting admitted payload; return only the disposition reached on charged observations. Proved malformed domain uses InvalidValue; unsupported selected operation/profile Unsupported; exact scalar nontermination/inexact as existing; a missed inspection or allocation/work hold is ResourceExhausted, never a guessed semantic result. Native checked counters and fallible Vec/limb backing use exact measured capacity with original RetainedTicket and ChargedBuffer; every independently retained copy has its own held charge. Keep all intermediates and outputs private; peak accounting includes simultaneous live backing, checked before each acquisition. Dispose scratch before refund and retain unresolved custody if disposal unconfirmed. Hold no effectful locks across compute or cleanup; final local transfer rechecks admission and stop, transfers one complete owned result, with no partial publication or inference of database commit. Do not use native float, hidden allocation, infallible allocating Clone, unchecked code, fixed mathematical limits, or provider callbacks. No persistent/external format selected.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [191-exact-measurement-unit-profiles.md](../../../docs/implementation/191-exact-measurement-unit-profiles.md) · [units.contract.md](units.contract.md) · [interval.contract.md](interval.contract.md).

**REQ-BC72E1A596B05EA7A7F2-R195-01.** Measurement conversion MUST transfer the point, exact uncertainty and provenance together, preserving positive-affine topology and distinction among Unknown/singleton/radius.

**TEST-BC72E1A596B05EA7A7F2-R195-01 (NotRun; verifies REQ-BC72E1A596B05EA7A7F2-R195-01).** U02: x=4, [3,5), x↦3x+2→14,[11,17), radius1→3, Unknown unchanged; x=4 with absolute (4,6] invalid because point excluded. Cancel after point before upper endpoint transfer; no derived envelope. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-numeric/src/measurement_context.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): UNIT-MEAS-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-BC72E1A596B05EA7A7F2-R196-01.** Preserve exact approved role crates/samueldb-numeric/src/measurement_context.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-BC72E1A596B05EA7A7F2-R196-01 (NotRun; verifies REQ-BC72E1A596B05EA7A7F2-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-numeric/src/measurement_context.contract.md membership and scope UNIT-MEAS-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. numeric-unit-meas-local1 -> tests/integration/exact_intervals_and_units.rs (relative ../../../tests/integration/exact_intervals_and_units.rs).

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [exact_intervals_and_units.contract.md](../../../tests/integration/exact_intervals_and_units.contract.md).

**REQ-BC72E1A596B05EA7A7F2-R196-02.** crates/samueldb-numeric/src/measurement_context.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-BC72E1A596B05EA7A7F2-R196-02 (NotRun; verifies REQ-BC72E1A596B05EA7A7F2-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/exact_intervals_and_units.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R234 actual private selected candidate boundary

Implemented UNIT-MEAS-LOCAL1 whole measurement conversion. Bind descriptor compatibility/role before uncertainty inspection; reject empty or non-containing absolute interval and negative radius; preserve Unknown distinct from singleton. Transform point and full interval by same positive map, preserve inclusions and use existing interval owner to prove topology; radius only displacement map. Return original borrowed descriptor witness and whole retained uncertainty/point, with cancellation boundaries before further endpoint and final transfer. U02 checks 14,[11,17), radius3, Unknown, excluded point and late cancellation. Selected scratch graph requires existing interval sibling's private Bounds access and make/contains/release methods visible only pub(super), no new public ABI or root activation.

REQ-BC72E1A596B05EA7A7F2-R234-01 / TEST-BC72E1A596B05EA7A7F2-R234-01 — runtime observation remains separate from this contract.
