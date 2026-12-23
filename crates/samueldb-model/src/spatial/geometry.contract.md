---
document_id: "SDB-DOC-419659C2EB885D4FF830"
title: "Rust contract: crates/samueldb-model/src/spatial/geometry.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/spatial/geometry.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/spatial/geometry.contract.md"
implementation_path: "crates/samueldb-model/src/spatial/geometry.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-419659C2EB885D4FF830-9E73E878F3","REQ-419659C2EB885D4FF830-53D0C7ED15","REQ-419659C2EB885D4FF830-R153-01","REQ-419659C2EB885D4FF830-R153-02","REQ-419659C2EB885D4FF830-R165-01","REQ-419659C2EB885D4FF830-R193-01","REQ-419659C2EB885D4FF830-R195-01","REQ-419659C2EB885D4FF830-R196-01","REQ-419659C2EB885D4FF830-R196-02","REQ-419659C2EB885D4FF830-R234-01"]
test_ids: ["TEST-419659C2EB885D4FF830-2B1D6194EB","TEST-419659C2EB885D4FF830-722E1AEF94","TEST-419659C2EB885D4FF830-616AA0FBA3","TEST-419659C2EB885D4FF830-R153-01","TEST-419659C2EB885D4FF830-R153-02","TEST-419659C2EB885D4FF830-R165-01","TEST-419659C2EB885D4FF830-R193-01","TEST-419659C2EB885D4FF830-R195-01","TEST-419659C2EB885D4FF830-R196-01","TEST-419659C2EB885D4FF830-R196-02","TEST-419659C2EB885D4FF830-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "2e8faafba5eeb7f2cabb1aae3e953aa7d196d459d09b69c2f5a4147cf1efac3d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ebf5a125ebcbe886a6cf1808df07fd422d6fdd67a30daebb9bdc45e80017d5ba"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-419659C2EB885D4FF830-9E73E878F3","REQ-419659C2EB885D4FF830-53D0C7ED15"],"dependency":["TEST-419659C2EB885D4FF830-616AA0FBA3"],"verification":["TEST-419659C2EB885D4FF830-616AA0FBA3"]}}
paired_requirement_tests: [{"requirement":"REQ-419659C2EB885D4FF830-R153-01","test":"TEST-419659C2EB885D4FF830-R153-01","status":"NotRun"},{"requirement":"REQ-419659C2EB885D4FF830-R153-02","test":"TEST-419659C2EB885D4FF830-R153-02","status":"NotRun"},{"requirement":"REQ-419659C2EB885D4FF830-R165-01","test":"TEST-419659C2EB885D4FF830-R165-01","status":"NotRun"},{"requirement":"REQ-419659C2EB885D4FF830-R193-01","test":"TEST-419659C2EB885D4FF830-R193-01","status":"NotRun"},{"requirement":"REQ-419659C2EB885D4FF830-R195-01","test":"TEST-419659C2EB885D4FF830-R195-01","status":"NotRun"},{"requirement":"REQ-419659C2EB885D4FF830-R196-01","test":"TEST-419659C2EB885D4FF830-R196-01","status":"NotRun"},{"requirement":"REQ-419659C2EB885D4FF830-R196-02","test":"TEST-419659C2EB885D4FF830-R196-02","status":"NotRun"},{"requirement":"REQ-419659C2EB885D4FF830-R234-01","test":"TEST-419659C2EB885D4FF830-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"SP1 descriptor and exact planar geometry profile"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["MODEL-SP1-box-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/spatial/geometry.rs

**SDL-SP1 seam:** SDL-SP1 requires exact matching reference spaces and positive-sided closed rectangles; a point is its own shape, and boundary intersection is explicit. [Qualification](../../../../docs/implementation/148-sdl-sp1-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/spatial/geometry.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed shape/geometry/dtype/CRS and scoped budget → qualified value or candidate

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check sizes with bounded arithmetic and exact type/CRS; candidate index needs authoritative refine

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidShape, IncompatibleCRS or Unsupported rather than reinterpretation

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Invalid extent, shape product overflow or wrong space refuses allocation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact planar predicates and noding (R078)

Admit finite closed segments with distinct endpoints and classify Disjoint, PointIntersection or PositiveLengthOverlap by exact orientations and inclusive bounds. Canonically order collinear overlap endpoints by the registered numeric lex ordering. On y=0 [0,3] meets [3,5] at a point and overlaps [2,5] over [2,3].

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BuildSP1Rectangle takes four qualified non-null endpoints and immutable spatial domain; verify strict lower<upper independently on both axes, then store original ordered corners. For closed intersection compare intervals on both axes without area calculation. Fixture [0,1]×[0,1] and [1,2]×[1,2] intersect at one corner, but [1,1]×[0,1] is not a valid rectangle or an automatic Point.

## Paired interface R091 · G08

[Integration rule G08](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g08) · [Counterpart](../../../../crates/samueldb-model/src/spatial/coordinate.contract.md).

G08 ← crates/samueldb-model/src/spatial/coordinate.contract.md. FormSP1Rectangle(orderedCorners,callerGeometryContext) requires both coordinate witness contexts match, then tests exact strict min<max separately on x/y; typed representation uses closed boundaries. Fixture [0,1]×[0,1] shares corner with [1,2]×[1,2] but a zero-width input is invalid Rectangle; CRS mismatch never triggers implicit conversion.

## Implementation acceptance R095-MODEL-18

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under SP1 exact closed rectangles [−3,−1]×[1,3] and [−1,2]×[2,4], intersects is true on shared boundary but outside containment is false. Prove same registered planar context and valid positive extents before testing. Reversed x bounds or unsupported CRS yields no ordinary boolean/no-match result and releases private predicate scratch.

## End-to-end schedule R099-N07-2

[Implementation schedule N07](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n07) · [Step 1](../../../../crates/samueldb-model/src/spatial/coordinate.contract.md#end-to-end-schedule-r099-n07-1) · [Step 3](../../../../crates/samueldb-model/src/spatial_topology.contract.md#end-to-end-schedule-r099-n07-3). Documentary acceptance only; not executed.

N07 role 2/3 · In separately qualified exact planar segment profile, compute interior crossing at P=(2,1), with AB parameter 1/3 and CD parameter 1/2. If allowed to use only SP1 points/rectangles, refuse segment noding; it is not SP1. Cancel during exact predicate and no approximate or partial crossing evidence is returned.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R099-N07 exact planar segment option, independently derive intersection A+t(B−A)=(2,1) with t=1/3 and second segment parameter 1/2. Record actual CRS/axis descriptor and exact rational witness, and rerun with SP1-only binding to require unsupported without noding. Imprecise coordinate, attempted implicit CRS conversion or lingering candidate from canceled verification blocks acceptance.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Obtain authorized exact coordinate descriptor with pinned CRS axes and qualified predicate/shape domain. Validate position, extent and compatible contexts before computing exact geometric evidence, then return only typed predicate/geometry result to caller; index candidates and topology changes have separate authorization. No ambient projection or geodesic fallback. Missing CRS, unqualified shape/predicate or hidden required source blocks exact geometry rather than producing false/no match.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Within admitted same-CRS exact closed-shape profile, an actual boundary touch is valid intersection; reversed/degenerate rectangle or context mismatch refuses instead of pretending disjoint, swapping axes or synthesizing a Point. No ordinary boolean/refinement evidence on refusal, and private checks release. Retry with corrected authorized geometry or separately qualified explicit transform, never implicit rounding/tolerance.

## Master clause reconciliation R120 M08-032

[Pinned master clause M08-032](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L325-L325) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m08-032). Reviewed-partial; design only, runtime NotRun.

Separate typed geometric shape from bounding evidence: a point encoded as exact singleton coordinates may intersect a closed rectangle at its corner, but a degenerate rectangle is not admitted as an alternate Point. Validate same registered planar domain, exact role and proper rectangle extents before intersection; unsupported polygons/geodesic operations cannot be made eligible by projecting a bounding box and reporting it as the original exact shape.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-SP1 exact same-CRS planar point/rectangle candidate: valid coordinate/axis context, shape constraints and closed-boundary exact predicates are prerequisites. Refuse invalid geometry and incompatible CRS, not a guessed false/disjoint result or implicit transform. Exit with admitted exact corner/border and containment controls plus authorized candidate refinement under [ sdl sp1 predicates order and absence](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md); topology remains separate.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use qualified spatial context/dtype from types/schema/catalog and scoped core/error evidence already allowed; exact predicate elementary arithmetic arrives through admitted typed semantics/caller. Model must not add direct numeric, storage, geometry-native or query fallback authority. Missing compatible CRS or eligible exact shape proof refuses geometry predicate, rather than using native projection or extent-only approximations.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-SP1-TOUCH: for qualified same-CRS closed rectangles [−4,−2]×[0,2] and [−2,1]×[1,3], exact INTERSECTS is true via x=−2,y∈[1,2] while containment in either direction is false. Independent interval intersection supplies oracle; record typed descriptor/context and actual Booleans. Reverse a bound or change axis edition and require no ordinary false/no-match result or implicit rescale.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-019 · PlanarPoint](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-019)
- [TYPE-TIM-020 · ClosedPlanarRectangle](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-020)
- [TYPE-TIM-021 · PlanarPolygon](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-021)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R114 | Review section |
| Serialization | L101: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R123 | Review section |
| Observability | L57: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-419659C2EB885D4FF830-9E73E878F3 | 14 | requirement_group |
| REQ-419659C2EB885D4FF830-53D0C7ED15 | 19 | requirement_group |
| TEST-419659C2EB885D4FF830-2B1D6194EB | 24 | evidence_group |
| TEST-419659C2EB885D4FF830-722E1AEF94 | 57 | evidence_group |
| TEST-419659C2EB885D4FF830-616AA0FBA3 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R086; L38: BuildSP1Rectangle takes four qualified non-null endpoints and immutable spatial domain; verify strict lower<upper independently on both axes, then store original ordered corners. For closed intersection compare intervals on both axes without area calculation. Fixture [0,1]×[0,1] and [1,2]×[1,2] intersect at one corner, but [1,1]×[0,1] is not a valid rectangle or an automatic Point. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Check sizes with bounded arithmetic and exact type/CRS; candidate index needs authoritative refine; existing IDs REQ-419659C2EB885D4FF830-9E73E878F3, REQ-419659C2EB885D4FF830-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R128; L92: Use qualified spatial context/dtype from types/schema/catalog and scoped core/error evidence already allowed; exact predicate elementary arithmetic arrives through admitted typed semantics/caller. Model must not add direct numeric, storage, geometry-native or query fallback authority. Missing compatible CRS or eligible exact shape proof refuses geometry predicate, rather than using native projection or extent-only approximations.; existing IDs TEST-419659C2EB885D4FF830-616AA0FBA3 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R114; L74: Within admitted same-CRS exact closed-shape profile, an actual boundary touch is valid intersection; reversed/degenerate rectangle or context mismatch refuses instead of pretending disjoint, swapping axes or synthesizing a Point. No ordinary boolean/refinement evidence on refusal, and private checks release. Retry with corrected authorized geometry or separately qualified explicit transform, never implicit rounding/tolerance. | Review applicability and completeness |
| Acceptance evidence | L94–99, Implementation evidence packet R132; L98: V132-SP1-TOUCH: for qualified same-CRS closed rectangles [−4,−2]×[0,2] and [−2,1]×[1,3], exact INTERSECTS is true via x=−2,y∈[1,2] while containment in either direction is false. Independent interval intersection supplies oracle; record typed descriptor/context and actual Booleans. Reverse a bound or change axis edition and require no ordinary false/no-match result or implicit rescale.; existing IDs TEST-419659C2EB885D4FF830-616AA0FBA3 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-419659C2EB885D4FF830-9E73E878F3, REQ-419659C2EB885D4FF830-53D0C7ED15 and existing verification identifiers TEST-419659C2EB885D4FF830-616AA0FBA3 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Exact point/rectangle under same admitted CRS → validated geometry. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [146-sdl-sp1-predicates-order-and-absence.md](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [148-sdl-sp1-fixtures-and-paths.md](../../../../docs/implementation/148-sdl-sp1-fixtures-and-paths.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [coordinate.contract.md](coordinate.contract.md).

### Normative behaviour and paired acceptance

**REQ-419659C2EB885D4FF830-R153-01.** MUST preserve closed-boundary semantics for admitted planar rectangles

**TEST-419659C2EB885D4FF830-R153-01 (NotRun; verifies REQ-419659C2EB885D4FF830-R153-01).** Rectangle [0,10]×[0,4], point(10,4) satisfies closed containment; point(11,4) does not. (NotRun).

**REQ-419659C2EB885D4FF830-R153-02.** MUST refuse reversed invalid bounds or incompatible CRS rather than normalize

**TEST-419659C2EB885D4FF830-R153-02 (NotRun; verifies REQ-419659C2EB885D4FF830-R153-02).** Rectangle lowX=10, highX=0 fails; valid C1 rectangle and C2 point cannot compare via assumed projection. (NotRun).

### Applicability and remaining decisions

Later SDL-SP1 point/rectangle. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish exact point/rectangle under same admitted crs under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [145-sdl-sp1-spatial-query-profile.md](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [43-geospatial-topology-and-spatial-joins.md](../../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md).

**REQ-419659C2EB885D4FF830-R165-01.** Geometry MUST validate admitted typed geometry family, CRS and dimension consistency and applicable structural/boundary rules before producing a value; bounding summary is a candidate filter only and not a validity/incidence witness.

**TEST-419659C2EB885D4FF830-R165-01 (NotRun; verifies REQ-419659C2EB885D4FF830-R165-01).** NotRun: A synthetic polygon with closing endpoint missing has same bounding extent as a valid polygon; only valid geometry may pass, neither extent alone supplies topology.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Validate point and rectangle shape against exact same-space coordinate descriptors; distinguish boundary contact from invalid degenerate rectangle. Never choose a CRS from host locale. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [148-sdl-sp1-fixtures-and-paths.md](../../../../docs/implementation/148-sdl-sp1-fixtures-and-paths.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md).

**REQ-419659C2EB885D4FF830-R193-01.** Validate point and rectangle shape against exact same-space coordinate descriptors; distinguish boundary contact from invalid degenerate rectangle; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-419659C2EB885D4FF830-R193-01 (NotRun; verifies REQ-419659C2EB885D4FF830-R193-01).** Point exactly on closed rectangle corner is admissible under SP1, while a rectangle with equal lower/upper axis bounds is invalid.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** SP1 descriptor and exact planar geometry profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate strict min<max rectangle per axis. Point intersects iff both coordinates within closed bounds; rectangle intersects iff inclusive overlap on both axes, contained iff both stored bounds enclosed. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [146-sdl-sp1-predicates-order-and-absence.md](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [coordinate.contract.md](coordinate.contract.md) · [mod.contract.md](mod.contract.md).

**REQ-419659C2EB885D4FF830-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-419659C2EB885D4FF830-R195-01 (NotRun; verifies REQ-419659C2EB885D4FF830-R195-01).** Point (2,2) on [0,0,2,2] intersects; touching rect [2,2,3,3] true intersects false contained; degenerate rectangle refuses. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/spatial/geometry.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-SP1-box-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-419659C2EB885D4FF830-R196-01.** Preserve exact approved role crates/samueldb-model/src/spatial/geometry.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-419659C2EB885D4FF830-R196-01 (NotRun; verifies REQ-419659C2EB885D4FF830-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/spatial/geometry.contract.md membership and scope MODEL-SP1-box-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. model-sp1-box-pure -> tests/integration/temporal_and_spatial_profiles.rs (relative ../../../../tests/integration/temporal_and_spatial_profiles.rs).

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [temporal_and_spatial_profiles.contract.md](../../../../tests/integration/temporal_and_spatial_profiles.contract.md).

**REQ-419659C2EB885D4FF830-R196-02.** crates/samueldb-model/src/spatial/geometry.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-419659C2EB885D4FF830-R196-02 (NotRun; verifies REQ-419659C2EB885D4FF830-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/temporal_and_spatial_profiles.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-419659C2EB885D4FF830-R234-01.** Strict valid lower<upper on both rectangle axes; exact Types comparator, inclusive intersection and containment with independent cancellation and no inferred false from invalid input. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-419659C2EB885D4FF830-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual tangent rectangles intersect, not contained; point boundary contained; outside false; degenerate rectangle invalid. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.


## Revision 237 — exact selected native implementation handoff

Validate exact complete supplied shapes before matching; owner closed pair intersection for point-point, point-rectangle in either orientation, and rectangle-rectangle. No direct Query arithmetic duplication or provider.

**REQ-R237-CRATES-SAMUELDB-MODEL-SRC-SPATIAL-GEOMETRY-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-CRATES-SAMUELDB-MODEL-SRC-SPATIAL-GEOMETRY-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.


## Revision 237 — approved fixture-only graph correction

Attach exactly existing tests/integration/temporal_and_spatial_profiles.rs only as private cfg(test) child under model-sp1-box-pure + explicit model-fixture-verification; ordinary graph and public exports unchanged.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
