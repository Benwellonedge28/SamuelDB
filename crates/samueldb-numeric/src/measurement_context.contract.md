---
document_id: "SDB-DOC-BC72E1A596B05EA7A7F2"
title: "Rust contract: crates/samueldb-numeric/src/measurement_context.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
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
requirement_ids: ["REQ-BC72E1A596B05EA7A7F2-9E73E878F3","REQ-BC72E1A596B05EA7A7F2-53D0C7ED15","REQ-BC72E1A596B05EA7A7F2-R148-01","REQ-BC72E1A596B05EA7A7F2-R148-02"]
test_ids: ["TEST-BC72E1A596B05EA7A7F2-2B1D6194EB","TEST-BC72E1A596B05EA7A7F2-74354F9D29","TEST-BC72E1A596B05EA7A7F2-C887F60636","TEST-BC72E1A596B05EA7A7F2-R148-01","TEST-BC72E1A596B05EA7A7F2-R148-02"]
referenced_requirement_ids: ["F68","P008","P099"]
prior_document_sha256: "37e169df591bfbb42511d085f65364919776c2b04d4f9b256adf377994b27685"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2201095f749abefe8b00ae0f123e758d66aa9a525d73f4829d58b633ba9947af"
paired_requirement_tests: [{"requirement":"REQ-BC72E1A596B05EA7A7F2-R148-01","test":"TEST-BC72E1A596B05EA7A7F2-R148-01","status":"NotRun"},{"requirement":"REQ-BC72E1A596B05EA7A7F2-R148-02","test":"TEST-BC72E1A596B05EA7A7F2-R148-02","status":"NotRun"}]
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
