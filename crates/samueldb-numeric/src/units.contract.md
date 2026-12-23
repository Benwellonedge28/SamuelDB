---
document_id: "SDB-DOC-33A84ED21AEE3CAE62DC"
title: "Rust contract: crates/samueldb-numeric/src/units.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/units.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/units.contract.md"
implementation_path: "crates/samueldb-numeric/src/units.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-33A84ED21AEE3CAE62DC-C6867AC191","REQ-33A84ED21AEE3CAE62DC-7DB322AFFE","REQ-33A84ED21AEE3CAE62DC-R148-01","REQ-33A84ED21AEE3CAE62DC-R148-02","REQ-33A84ED21AEE3CAE62DC-R193-01","REQ-33A84ED21AEE3CAE62DC-R195-01","REQ-33A84ED21AEE3CAE62DC-R196-01","REQ-33A84ED21AEE3CAE62DC-R196-02","REQ-33A84ED21AEE3CAE62DC-R234-01"]
test_ids: ["TEST-33A84ED21AEE3CAE62DC-1190F25CA0","TEST-33A84ED21AEE3CAE62DC-9F652EF53E","TEST-33A84ED21AEE3CAE62DC-C62C5C0C20","TEST-33A84ED21AEE3CAE62DC-R148-01","TEST-33A84ED21AEE3CAE62DC-R148-02","TEST-33A84ED21AEE3CAE62DC-R193-01","TEST-33A84ED21AEE3CAE62DC-R195-01","TEST-33A84ED21AEE3CAE62DC-R196-01","TEST-33A84ED21AEE3CAE62DC-R196-02","TEST-33A84ED21AEE3CAE62DC-R234-01"]
referenced_requirement_ids: ["F45","F68","P007","P099"]
prior_document_sha256: "50d3523d24183e6b32bdea7343ffa834999be73320164e8c5798aa2ec9b9821d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "933f9a903ba95511bfd1984af8f875281dd145dfc7f2ae7ac57e33128c779590"
paired_requirement_tests: [{"requirement":"REQ-33A84ED21AEE3CAE62DC-R148-01","test":"TEST-33A84ED21AEE3CAE62DC-R148-01","status":"NotRun"},{"requirement":"REQ-33A84ED21AEE3CAE62DC-R148-02","test":"TEST-33A84ED21AEE3CAE62DC-R148-02","status":"NotRun"},{"requirement":"REQ-33A84ED21AEE3CAE62DC-R193-01","test":"TEST-33A84ED21AEE3CAE62DC-R193-01","status":"NotRun"},{"requirement":"REQ-33A84ED21AEE3CAE62DC-R195-01","test":"TEST-33A84ED21AEE3CAE62DC-R195-01","status":"NotRun"},{"requirement":"REQ-33A84ED21AEE3CAE62DC-R196-01","test":"TEST-33A84ED21AEE3CAE62DC-R196-01","status":"NotRun"},{"requirement":"REQ-33A84ED21AEE3CAE62DC-R196-02","test":"TEST-33A84ED21AEE3CAE62DC-R196-02","status":"NotRun"},{"requirement":"REQ-33A84ED21AEE3CAE62DC-R234-01","test":"TEST-33A84ED21AEE3CAE62DC-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select descriptor/operation matrix and exact role/edition registry, plus scope-specific representation."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["UNIT-MEAS-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-numeric/src/units.rs

**Revision 044 P007:** [Candidate refinement](../../../docs/implementation/249-p007-nonlinear-calibration.md). Existing authority remains controlling.

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/191-exact-measurement-unit-profiles.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/units.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F45](../../../docs/implementation/features/F45.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact quantities and qualified dimension/unit descriptors yield typed converted values with declared provenance.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Compare dimensions and version, then apply explicit rational factor and any qualified affine offset in the named context.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown unit version or unlike dimensions refuses before arithmetic rather than assuming a locale or unit convention.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** 100 cm converts to 1 m under a qualified factor, while 100 cm cannot convert to seconds.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact affine uncertainty envelopes (R072)

For the exact finite measurement-envelope profile, pin source/target descriptor versions and digests, common reference and positive rational scales at one catalog cut. Transform each absolute point bound by (sS*x+oS−oT)/sT, preserving closedness. Transform displacement radii independently by sS*r/sT without either offset. Reject incompatible class or reference, never reinterpret old observations after unit replacement.

## Exact arithmetic boundaries and executable counterexamples (R081)

Apply offsets to absolute point coordinates only; never apply them to displacement, radius or difference quantities. For distinct exact reference descriptors with mapping reference=2·x+10 and target=reference, point 3 maps to 16 while radius 3 maps to 6; the closed source envelope [0,6] maps to [10,22]. Same printable unit symbol with an incompatible revision/reference refuses.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-037](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-037), [M10-058](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-058).

Require dimension vector and versioned unit context; multiply/divide dimensions with checked exact exponent operations and convert scale only under the declared transform. Adding incompatible dimensions fails even when carriers are numerically equal. Test 100 cm→1 m in an exact linear context and adding a duration to length refuses without interpreting display suffix.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ConvertQualifiedMeasurement takes typed value, source/target dimension and edition, explicit point/difference role, and approved rational transform. Validate matching dimension and role before applying exact scale and role-eligible offset, and preserve transform lineage. Fixture under x↦2x+3, source point 4 maps to 11 while a difference of 4 maps to 8; requesting a different dimension or unknown transform version returns no converted candidate.

## Paired interface R089 · N07

[Integration rule N07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n07) · [Counterpart](../../../crates/samueldb-model/src/scientific/measurement.contract.md).

N07 → crates/samueldb-model/src/scientific/measurement.contract.md. ConvertMeasureExact(value,transform,role,grant) checks explicit dimension and registered transform edition, then applies offset only for a point. Return exact value and transform evidence, not a calibration or uncertainty judgment. Fixture role point 4 under 2x+3 yields 11; difference 4 yields 8; absent role refuses before arithmetic where offset is meaningful.

## Implementation acceptance R095-MODEL-01

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Before conversion, verify exact registered common reference, dimension and role at pinned editions. Fixture source-to-reference 3x+8, target-to-reference 2y−4: source point 2 maps to target 9, but displacement 2 maps to 3 with offsets excluded. A different dimension or incompatible reference refuses before arithmetic; no output/work buffer is retained on refusal and original typed value stays untouched.

## End-to-end schedule R100-N06-1

[Implementation schedule N06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n06) · [Step 2](../../../crates/samueldb-numeric/src/measurement_context.contract.md#end-to-end-schedule-r100-n06-2) · [Step 3](../../../crates/samueldb-model/src/scientific/measurement.contract.md#end-to-end-schedule-r100-n06-3). Documentary acceptance only; not executed.

N06 role 1/3 · Bind exact positive affine source-to-reference 4x+6 and target-to-reference 2y+2 in a common registered dimension; point x=3 maps to y=8, displacement 3 maps to 6 with offsets excluded. Refuse edition/dimension mismatch before arithmetic; no hidden context or converted buffer retained.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Record versions, common reference and observed point-vs-displacement output for R100-N06: source 4x+6, target 2y+2, at x=3 exact point y=8 and exact displacement y=6. Independent rational calculation is the oracle, not a second provider using the same helper. Missing role or incompatible unit/reference edition must refuse without entering arithmetic or transferring conversion scratch; silently applying either offset to a difference blocks acceptance.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Receive admitted exact magnitude, reference-compatible source/target dimensions and qualified transform at pinned unit editions. Check role (absolute point versus displacement) before applying rational scale and permitted point offset; return mathematical value and exact transform evidence to measurement/model owner. Missing edition/role or mismatched reference stops arithmetic, not a locale-symbol lookup or an assumed unit factor.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A qualified affine transform applies offsets to points, not differences/radii. Unknown role, incompatible reference dimensions, or unsupported edition refuses rather than guessing linear-only or default offset. Drop partial converted coordinates and preserve original typed observations. Retry requires authorized exact role/edition or separately qualified conversion; identical printable unit labels cannot repair mismatch.

## Master clause reconciliation R120 M10-058

[Pinned master clause M10-058](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L551-L551) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m10-058). Reviewed-partial; design only, runtime NotRun.

For qualified affine units, apply offsets to absolute points and never to displacements. Carry common reference and source/target edition as part of exact conversion evidence. For source reference 4x+6 and target reference 2y+2, source point 3 maps to target 8 but source difference 3 maps to target difference 6. Unknown role or mismatched reference prohibits conversion rather than inferring offset behavior from printable unit.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later exact measurement transform context: only registered compatible dimensions/references and explicit point/displacement role qualify affine conversion. Unknown edition or missing role must refuse rather than using a display symbol or default unit. Exit with exact rational scale/offset and no-role/wrong-context controls under [31 temporal and measurement contexts](../../../docs/implementation/31-temporal-and-measurement-contexts.md); unit conversion capability does not establish scientific truth or calibration eligibility.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Perform exact transformation against caller's verified unit/dimension/reference descriptors on existing numeric resource/error dependencies. Registry/calibration/model owners select eligible role and transform editions; numeric cannot import them for implicit symbol or reference lookup. If affine point-versus-difference role or authorized transform is missing, refuse conversion without choosing an ambient unit, zero offset or approximate fallback.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-AFFINE-PAIR: exact common-reference mappings source r=5x+3, target r=2y−1 give source point x=2→target 7 and displacement 2→5. Independent symbolic solve supplies both results; record role and exact unit editions with observed typed magnitudes. Mismatched common reference or unnamed role refuses before transfer, not a default offset or display-symbol mapping.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-018 · LinearQuantity](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-018)
- [TYPE-NUM-019 · AffinePoint](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-019)
- [TYPE-NUM-020 · LinearDisplacement](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-020)
- [TYPE-NUM-021 · DimensionVector](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-021)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R128 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R088 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L81: Failure decisions R114 | Review section |
| Serialization | L113: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R124 | Review section |
| Observability | L69: Implementation sign-off evidence R104 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-33A84ED21AEE3CAE62DC-C6867AC191 | 16 | requirement_group |
| REQ-33A84ED21AEE3CAE62DC-7DB322AFFE | 21 | requirement_group |
| TEST-33A84ED21AEE3CAE62DC-1190F25CA0 | 26 | evidence_group |
| TEST-33A84ED21AEE3CAE62DC-9F652EF53E | 69 | evidence_group |
| TEST-33A84ED21AEE3CAE62DC-C62C5C0C20 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional N-UNIT1: exact rational quantity and caller-verified dimension/reference/version descriptor with affine-point or displacement role → exact converted candidate and provenance.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [191-exact-measurement-unit-profiles.md](../../../docs/implementation/191-exact-measurement-unit-profiles.md) · [measurement_context.contract.md](measurement_context.contract.md) · [bigrational.contract.md](bigrational.contract.md).

### Normative behaviour and paired verification

**REQ-33A84ED21AEE3CAE62DC-R148-01.** MUST validate dimensions, references, edition and role before applying positive exact rational scale; offsets apply only to points, not differences/radii. Reject unknown transforms, no label-based matching or implicit approximate conversion.

**TEST-33A84ED21AEE3CAE62DC-R148-01 (NotRun; verifies REQ-33A84ED21AEE3CAE62DC-R148-01).** NotRun: source affine transform base=3x+2, point x=4 ->14 in base unit; displacement 4->12. Inverse point subtracts target offset before division. Same display string and mismatched reference identity refuses.

**REQ-33A84ED21AEE3CAE62DC-R148-02.** MUST preserve typed role constraints; no point+point or affine multiplication. Point minus compatible point yields displacement, point plus compatible displacement yields point, exact scale and descriptor lineage retained. No hidden reinterpretation across revisions.

**TEST-33A84ED21AEE3CAE62DC-R148-02 (NotRun; verifies REQ-33A84ED21AEE3CAE62DC-R148-02).** NotRun: point 7 minus point 2 with scale 3 yields base displacement 15 (offset cancels); two points cannot be added as points. Unknown edition or incompatible dimension refuses before output transfer.

### Applicability and open decisions

Not G1-V. Catalog/model own immutable descriptors/migrations; numeric consumes supplied verified context via resource/error, no registry lookup or persistent data.

**Open before D4:** Qualified descriptor version binding, reference-basis and affine operation matrix and exact transform oracle remain open; non-linear/market/calendar transforms excluded.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

For compatible source and target descriptors with positive scale factors and same base reference, point conversion is (s_source*x+offset_source−offset_target)/s_target; displacement is s_source*x/s_target. Perform exact rational operations with checked work, reject a zero/unknown or disallowed coefficient before division; no implicit dimension/reference match by display name. Original descriptor lineage remains part of returned evidence.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [191-exact-measurement-unit-profiles.md](../../../docs/implementation/191-exact-measurement-unit-profiles.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-33A84ED21AEE3CAE62DC-R193-01.** Unit conversion MUST use both descriptor versions and suppress offsets for differences/radii.

**TEST-33A84ED21AEE3CAE62DC-R193-01 (NotRun; verifies REQ-33A84ED21AEE3CAE62DC-R193-01).** Source s=3,o=2, target s=2,o=5; source point 4 maps to 9/2, displacement 4 maps to 6. Equal labels but distinct base reference refuse. A zero target scale refuses before computation.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select descriptor/operation matrix and exact role/edition registry, plus scope-specific representation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

**UNIT-MEAS-LOCAL1** selector numeric-unit-meas-local1 selects units.rs, measurement_context.rs and interval.rs privately. Caller provides a currently admitted immutable local synthetic rule/descriptor bundle, not a self-authorizing catalog lookup. Exact owned descriptor witness: scope/reference/dimension-basis identities as approved caller IDs + revision; ordered exponent vector matching fixed supplied basis, exact signed BigInt dimension exponents; unique UnitID+version and role Linear/Point; scale canonical Rational>0; offset canonical Rational (must be zero for Linear). Descriptor identity includes complete witness; same ID/different field or edition cannot alias. For matching reference/dimension/basis, Convert(value:&Rat,src:&Descriptor,dst:&Descriptor,role:Point|Displacement,grant)→owned Rational + original descriptor identities, explicit Point only if matching point class (base=sx+o), Displacement uses base=sx ignoring offset; Linear treated only as displacement/linear quantity. Point inverse=(s_src*x+o_src−o_dst)/s_dst; displacement inverse=s_src*x/s_dst. Convert first admits descriptors and roles, checks nonzero scale, exact dimensions/reference and basis; reject unsupported nonlinear/negative scale/unregistered witness. No assumed supplier lookup. Point−Point gives displacement in explicitly admitted linear result unit with same dimension/reference; transform both points to base then subtract and divide by target scale. Point+Displacement yields Point in explicitly selected compatible point descriptor: base point + exact displacement then inverse point conversion. Reject Point+Point and affine multiplication. Convert exact positive scales only. Local linear Mul/Div deliberately excluded pending result-unit registry; no automatic dimensional algebra or public unit equality. All arithmetic exact Rational, using charged sign-inverted copy for subtraction; no implicit unit strings or display normalization; preserve original lineage metadata and result descriptor identity. No public descriptor/codec registration.

No uncertainty envelope is constructed here; the measurement owner calls this exact conversion for each field and transfers only its complete envelope.

Use existing x86_64-unknown-linux-gnu, edition2021, default-off g1-v Numeric baseline 13 source roles (arithmetic, bigdecimal, bigint, bigrational, comparison, conversion, digit_count, formatting, lib, limb, parsing, precision, sign) plus only listed existing optional leaves for this candidate, all other optional siblings cfg-excluded. Numeric→Resource, Numeric→Error; Resource→Error; Error→none, all existing g1-v dependency profiles defaults disabled; no build/dev/proc-macro/external edges or new targets. Resource 8 roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error 7 diagnostic, error, error_category, error_code, error_context, lib, result. Actual graph and runtime NotRun. Candidate selector defaults off and is mutually exclusive with other optional Numeric cells; selecting a shared leaf privately inside this candidate does not enable a prior approved selector or broaden another cell.

The local typed operation uses the currently admitted RequestGrant and existing G1vError/resource owners. Validate controlling scope/profile and current clock/stop/grant in the documented native priority before inspecting admitted payload; return only the disposition reached on charged observations. Proved malformed domain uses InvalidValue; unsupported selected operation/profile Unsupported; exact scalar nontermination/inexact as existing; a missed inspection or allocation/work hold is ResourceExhausted, never a guessed semantic result. Native checked counters and fallible Vec/limb backing use exact measured capacity with original RetainedTicket and ChargedBuffer; every independently retained copy has its own held charge. Keep all intermediates and outputs private; peak accounting includes simultaneous live backing, checked before each acquisition. Dispose scratch before refund and retain unresolved custody if disposal unconfirmed. Hold no effectful locks across compute or cleanup; final local transfer rechecks admission and stop, transfers one complete owned result, with no partial publication or inference of database commit. Do not use native float, hidden allocation, infallible allocating Clone, unchecked code, fixed mathematical limits, or provider callbacks. No persistent/external format selected.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [191-exact-measurement-unit-profiles.md](../../../docs/implementation/191-exact-measurement-unit-profiles.md) · [measurement_context.contract.md](measurement_context.contract.md) · [interval.contract.md](interval.contract.md).

**REQ-33A84ED21AEE3CAE62DC-R195-01.** Local positive-affine unit operation MUST validate exact descriptor/reference/role and use exact Rational conversion; preserve source/result witness without implicit unit algebra.

**TEST-33A84ED21AEE3CAE62DC-R195-01 (NotRun; verifies REQ-33A84ED21AEE3CAE62DC-R195-01).** U01: source s=3,o=2 point4→base14, dst s=2,o=5 point9/2; displacement4→6 target. Two points 7 and2 with src scale3 give base displacement15; add displacement to point under selected output role. Mismatched reference and Point+Point refuse. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-numeric/src/units.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): UNIT-MEAS-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-33A84ED21AEE3CAE62DC-R196-01.** Preserve exact approved role crates/samueldb-numeric/src/units.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-33A84ED21AEE3CAE62DC-R196-01 (NotRun; verifies REQ-33A84ED21AEE3CAE62DC-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-numeric/src/units.contract.md membership and scope UNIT-MEAS-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. numeric-unit-meas-local1 -> tests/integration/exact_units_and_comparison.rs (relative ../../../tests/integration/exact_units_and_comparison.rs).

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [exact_units_and_comparison.contract.md](../../../tests/integration/exact_units_and_comparison.contract.md).

**REQ-33A84ED21AEE3CAE62DC-R196-02.** crates/samueldb-numeric/src/units.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-33A84ED21AEE3CAE62DC-R196-02 (NotRun; verifies REQ-33A84ED21AEE3CAE62DC-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/exact_units_and_comparison.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R234 actual private selected candidate boundary

Implemented UNIT-MEAS-LOCAL1 private positive affine unit kernel. The immutable caller-admitted descriptor bundle retains complete scope/reference/basis identity and revision, UnitID/version, ordered exact BigInt dimensions, positive rational scale and role-checked offset. Enforce complete inventory uniqueness and compatible exact basis/revision/dimensions; caller supplies original admitted basis extent and checkpoint, not a trusted external registry. Convert uses exact point or displacement formulas, with offsets only for Point; Point−Point uses explicitly selected Linear displacement target, Point+Displacement explicitly selected Point target, Point+Point refuses. Results preserve borrowed exact descriptor identities under original witness lifetime, not display or byte identity. No new public type, automatic unit algebra, format or repository selector. U01 checks 9/2 and 6, difference15 and addition11/2, mismatched reference/role refusal; private R197 fixture verified.

REQ-33A84ED21AEE3CAE62DC-R234-01 / TEST-33A84ED21AEE3CAE62DC-R234-01 — runtime observation remains separate from this contract.
