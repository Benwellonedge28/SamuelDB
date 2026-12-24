---
document_id: "SDB-DOC-6B57D0B778CEEC7FC677"
title: "Rust contract: crates/samueldb-model/src/spatial/coordinate.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/spatial/coordinate.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/spatial/coordinate.contract.md"
implementation_path: "crates/samueldb-model/src/spatial/coordinate.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6B57D0B778CEEC7FC677-813FFB0E44","REQ-6B57D0B778CEEC7FC677-6D2BA34116","REQ-6B57D0B778CEEC7FC677-R153-01","REQ-6B57D0B778CEEC7FC677-R153-02","REQ-6B57D0B778CEEC7FC677-R165-01","REQ-6B57D0B778CEEC7FC677-R193-01","REQ-6B57D0B778CEEC7FC677-R195-01","REQ-6B57D0B778CEEC7FC677-R196-01","REQ-6B57D0B778CEEC7FC677-R234-01"]
test_ids: ["TEST-6B57D0B778CEEC7FC677-A2E94225D0","TEST-6B57D0B778CEEC7FC677-E3641F06A0","TEST-6B57D0B778CEEC7FC677-83E15902D6","TEST-6B57D0B778CEEC7FC677-R153-01","TEST-6B57D0B778CEEC7FC677-R153-02","TEST-6B57D0B778CEEC7FC677-R165-01","TEST-6B57D0B778CEEC7FC677-R193-01","TEST-6B57D0B778CEEC7FC677-R195-01","TEST-6B57D0B778CEEC7FC677-R196-01","TEST-6B57D0B778CEEC7FC677-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "18fa5f383e67edac43087b65f0fbc141bed807af73cd38d400a09a24be14ee24"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e27efbd3cb9f8acbcf00ee4d60caacf91bd6c9111cf23e1411fc93af2d370c17"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6B57D0B778CEEC7FC677-813FFB0E44","REQ-6B57D0B778CEEC7FC677-6D2BA34116"],"dependency":["TEST-6B57D0B778CEEC7FC677-83E15902D6"],"verification":["TEST-6B57D0B778CEEC7FC677-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-6B57D0B778CEEC7FC677-R153-01","test":"TEST-6B57D0B778CEEC7FC677-R153-01","status":"NotRun"},{"requirement":"REQ-6B57D0B778CEEC7FC677-R153-02","test":"TEST-6B57D0B778CEEC7FC677-R153-02","status":"NotRun"},{"requirement":"REQ-6B57D0B778CEEC7FC677-R165-01","test":"TEST-6B57D0B778CEEC7FC677-R165-01","status":"NotRun"},{"requirement":"REQ-6B57D0B778CEEC7FC677-R193-01","test":"TEST-6B57D0B778CEEC7FC677-R193-01","status":"NotRun"},{"requirement":"REQ-6B57D0B778CEEC7FC677-R195-01","test":"TEST-6B57D0B778CEEC7FC677-R195-01","status":"NotRun"},{"requirement":"REQ-6B57D0B778CEEC7FC677-R196-01","test":"TEST-6B57D0B778CEEC7FC677-R196-01","status":"NotRun"},{"requirement":"REQ-6B57D0B778CEEC7FC677-R234-01","test":"TEST-6B57D0B778CEEC7FC677-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Exact coordinate/CRS context and conversion qualification"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-SP1-box-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/spatial/coordinate.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/spatial/coordinate.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Versioned typed scalar/context → checked normalized semantic metadata

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep metadata separate from ambient workstation configuration; bound conversion and overflow

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue or IncompatibleContext on unknowable source type

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Old version stays comparable only through declared conversion
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact planar predicates and noding (R078)

SP-SEG1 binds one exact planar CRS generation, ordered axis identities and rational coordinates. Compute orientation sign of (bx−ax)(cy−ay)−(by−ay)(cx−ax) under checked work. With A=(0,0), B=(3,3), C=(2,2+10⁻³⁰) the sign is positive; do not use a floating epsilon or display-label CRS inference.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindPlanarPoint takes authorized exact typed x/y and a named axis/unit descriptor; evaluate axis/edition identity before numeric ordering, with no ambient CRS or unit inference. Fixture two integer points with identical values but incompatible axis version are not admissible to one SP1 predicate; approved [5,5] in the bound context remains on the boundary of [0,5]×[0,5].

## Paired interface R091 · G08

[Integration rule G08](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g08) · [Counterpart](../../../../crates/samueldb-model/src/spatial/geometry.contract.md).

G08 → crates/samueldb-model/src/spatial/geometry.contract.md. BindPlanarCoordinatePair(x,y,spatialDescriptor,scope) checks declared CRS/order/unit/context and exact component type first, then returns scoped coordinate pair without asserting any geometry topology. Fixture equal numeric coordinates from axis-swapped incompatible profiles do not enter the same exact predicate.

## Implementation acceptance R096-MODEL-22

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Admit an exact point (3/2,−2) with canonical Rational axis domain and qualified oriented planar context; equality against same coordinates in same context succeeds. Axis-swapped or unit-revision-mismatched context using identical payload refuses semantic comparison without an expressly admitted transform. No hidden representation was inspected or retained from denied inputs, and no default rounding on accepted point.

## End-to-end schedule R099-N07-1

[Implementation schedule N07](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n07) · [Step 2](../../../../crates/samueldb-model/src/spatial/geometry.contract.md#end-to-end-schedule-r099-n07-2) · [Step 3](../../../../crates/samueldb-model/src/spatial_topology.contract.md#end-to-end-schedule-r099-n07-3). Documentary acceptance only; not executed.

N07 role 1/3 · Freeze exact rational planar points A=(0,0), B=(6,3), C=(2,−1), D=(2,3) under same explicitly qualified CRS/axis context. Context-incompatible D′ with same carrier bytes fails before computing predicate or geometry; discard staged coordinate tuple and no approved noding claim.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-N07 capture exact admitted rational points (0,0),(6,3),(2,−1),(2,3) and the one pinned planar axis/CRS edition. Independent fixture tags distinguish same numeric coordinates under incompatible D′ axes. Instrument zero downstream geometry decisions on mismatched context; treating numerically identical carrier as approved reprojection or leaking protected coordinate values on refusal blocks signoff.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Consume authorized pinned axis order, CRS edition, units and eligible exact coordinate domain from the registered context owner before validating positions. Return typed coordinate witness with source context to the geometry/topology caller, not a general spatial predicate or permission. Unavailable exact comparator/CRS mapping or out-of-domain coordinate stops use without choosing locale, projection or floating fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Exact points with the same registered CRS, axes and unit context may compare; equal numeric components under different axis order/coordinate edition do not establish matching positions. Refuse before predicate dispatch and return no typed geometry claim; release candidate scratch. Retry with explicitly qualified transform preserving requested exact semantics, not default CRS, axis swap or floating approximation.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind typed exact coordinates to named planar domain/axis order/units and pinned CRS edition before any geometry evaluation. Same numeric x,y in swapped or version-incompatible axes is not the same point for exact SP1; no implicit reprojection or angle/raster interpretation. A value may be individually admitted under its own domain yet paired predicate must refuse unless one qualified shared exact context is proven.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later SDL-SP1 exact planar coordinate scope: admitted axis order, CRS edition and exact type/domain are prerequisites to spatial evaluation. Mismatch or out-of-domain input denies predicate rather than guessing reprojection or reading same-shaped bytes positionally. Exit with independent verified same-context coordinates, mismatch and exact comparison controls under [145 sdl sp1 spatial query profile](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Model type/context evidence supplies exact coordinate domain, axis order and scope through its existing interfaces; conversion and numerical qualification arrive through admitted owners rather than direct model→numeric/host CRS lookup. Return scoped coordinate evidence only. Foreign axis/CRS edition or unavailable qualified transform denies comparison/predicate instead of projecting by convention.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-AXIS-CONTEXT: under qualified exact planar SP1 context ordered (x,y), a point (−1,3/2) uses matching rational axes and fixed CRS edition. Same payload under incompatible swapped axis/context refuses before predicate, rather than silently reading (3/2,−1). Independently enumerate coordinate basis; retain exact rational values, admitted profile, and negative no-geometry-callback trace.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-018 · PlanarCoordinate](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-018)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L99: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6B57D0B778CEEC7FC677-813FFB0E44 | 12 | requirement_group |
| REQ-6B57D0B778CEEC7FC677-6D2BA34116 | 17 | requirement_group |
| TEST-6B57D0B778CEEC7FC677-A2E94225D0 | 22 | evidence_group |
| TEST-6B57D0B778CEEC7FC677-E3641F06A0 | 55 | evidence_group |
| TEST-6B57D0B778CEEC7FC677-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: BindPlanarPoint takes authorized exact typed x/y and a named axis/unit descriptor; evaluate axis/edition identity before numeric ordering, with no ambient CRS or unit inference. Fixture two integer points with identical values but incompatible axis version are not admissible to one SP1 predicate; approved [5,5] in the bound context remains on the boundary of [0,5]×[0,5]. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Keep metadata separate from ambient workstation configuration; bound conversion and overflow; existing IDs REQ-6B57D0B778CEEC7FC677-813FFB0E44, REQ-6B57D0B778CEEC7FC677-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Model type/context evidence supplies exact coordinate domain, axis order and scope through its existing interfaces; conversion and numerical qualification arrive through admitted owners rather than direct model→numeric/host CRS lookup. Return scoped coordinate evidence only. Foreign axis/CRS edition or unavailable qualified transform denies comparison/predicate instead of projecting by convention.; existing IDs TEST-6B57D0B778CEEC7FC677-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Exact points with the same registered CRS, axes and unit context may compare; equal numeric components under different axis order/coordinate edition do not establish matching positions. Refuse before predicate dispatch and return no typed geometry claim; release candidate scratch. Retry with explicitly qualified transform preserving requested exact semantics, not default CRS, axis swap or floating approximation. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R134; L96: V134-AXIS-CONTEXT: under qualified exact planar SP1 context ordered (x,y), a point (−1,3/2) uses matching rational axes and fixed CRS edition. Same payload under incompatible swapped axis/context refuses before predicate, rather than silently reading (3/2,−1). Independently enumerate coordinate basis; retain exact rational values, admitted profile, and negative no-geometry-callback trace.; existing IDs TEST-6B57D0B778CEEC7FC677-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6B57D0B778CEEC7FC677-813FFB0E44, REQ-6B57D0B778CEEC7FC677-6D2BA34116 and existing verification identifiers TEST-6B57D0B778CEEC7FC677-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed ordered axis values and pinned CRS edition → checked coordinate. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [geometry.contract.md](geometry.contract.md).

### Normative behaviour and paired acceptance

**REQ-6B57D0B778CEEC7FC677-R153-01.** MUST preserve axis order and exact domain without ambient reprojection

**TEST-6B57D0B778CEEC7FC677-R153-01 (NotRun; verifies REQ-6B57D0B778CEEC7FC677-R153-01).** CRS C orders X,Y; input interpreted under Y,X profile cannot silently bind [2,9] as C. (NotRun).

**REQ-6B57D0B778CEEC7FC677-R153-02.** MUST reject unsupported numeric/axis context prior to geometric predicate

**TEST-6B57D0B778CEEC7FC677-R153-02 (NotRun; verifies REQ-6B57D0B778CEEC7FC677-R153-02).** Coordinate [2,9] under C and [2,9] under different C2; no exact equality without separately qualified transformation. (NotRun).

### Applicability and remaining decisions

Later SDL-SP1 exact planar. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed ordered axis values and pinned crs edition under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [145-sdl-sp1-spatial-query-profile.md](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [43-geospatial-topology-and-spatial-joins.md](../../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md).

**REQ-6B57D0B778CEEC7FC677-R165-01.** Coordinate normalization MUST require exact registered coordinate profile, axis roles/order, units and precision before comparing coordinates; unknown or mixed profiles cannot be silently reordered or interpreted by workstation settings.

**TEST-6B57D0B778CEEC7FC677-R165-01 (NotRun; verifies REQ-6B57D0B778CEEC7FC677-R165-01).** NotRun: Equal numeric pair under longitude-first and latitude-first profiles refuses implicit equivalence; original typed axes preserved.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Keep axis identity, numeric domain, unit/context and descriptor version with every normalized coordinate. Swapping axis names is not a valid conversion without an authority-defined mapping. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-6B57D0B778CEEC7FC677-R193-01.** Keep axis identity, numeric domain, unit/context and descriptor version with every normalized coordinate; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-6B57D0B778CEEC7FC677-R193-01 (NotRun; verifies REQ-6B57D0B778CEEC7FC677-R193-01).** (1,2) in XY versus YX descriptors is incompatible absent declared conversion even though the pair has equal bytes.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Exact coordinate/CRS context and conversion qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Check exact synthetic Integer domain, axis order/version, declared unit and planar space before comparator; no conversion or default CRS. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [146-sdl-sp1-predicates-order-and-absence.md](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [geometry.contract.md](geometry.contract.md) · [mod.contract.md](mod.contract.md).

**REQ-6B57D0B778CEEC7FC677-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-6B57D0B778CEEC7FC677-R195-01 (NotRun; verifies REQ-6B57D0B778CEEC7FC677-R195-01).** Same numeric pair under XY vs YX descriptor refuses comparison; exact matching coordinate context passes. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/spatial/coordinate.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-SP1-box-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6B57D0B778CEEC7FC677-R196-01.** Preserve exact approved role crates/samueldb-model/src/spatial/coordinate.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6B57D0B778CEEC7FC677-R196-01 (NotRun; verifies REQ-6B57D0B778CEEC7FC677-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/spatial/coordinate.contract.md membership and scope MODEL-SP1-box-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-6B57D0B778CEEC7FC677-R234-01.** Exact same scope/version/provenance/axis order/unit and declared homogeneous Integer key descriptor; borrowed values same ledger, no coercion. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-6B57D0B778CEEC7FC677-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual typed coordinates with affine rectangle boundaries; exact descriptor and wrong-domain controls remain declared. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.


## Revision 237 — exact selected native implementation handoff

Reconcile shared explicit Space descriptor validation with original Point validation; caller may validate empty-input space with unchanged exact Integer/axis/unit identity rules.

**REQ-R237-CRATES-SAMUELDB-MODEL-SRC-SPATIAL-COORDINATE-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-CRATES-SAMUELDB-MODEL-SRC-SPATIAL-COORDINATE-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
