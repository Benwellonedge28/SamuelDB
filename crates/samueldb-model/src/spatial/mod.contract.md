---
document_id: "SDB-DOC-9CBC0013500526BA9EDA"
title: "Rust contract: crates/samueldb-model/src/spatial/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/spatial/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/spatial/mod.contract.md"
implementation_path: "crates/samueldb-model/src/spatial/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9CBC0013500526BA9EDA-813FFB0E44","REQ-9CBC0013500526BA9EDA-6D2BA34116","REQ-9CBC0013500526BA9EDA-R153-01","REQ-9CBC0013500526BA9EDA-R153-02","REQ-9CBC0013500526BA9EDA-R193-01","REQ-9CBC0013500526BA9EDA-R195-01","REQ-9CBC0013500526BA9EDA-R196-01","REQ-9CBC0013500526BA9EDA-R234-01","REQ-9CBC0013500526BA9EDA-R235-01"]
test_ids: ["TEST-9CBC0013500526BA9EDA-A2E94225D0","TEST-9CBC0013500526BA9EDA-55116AEEF9","TEST-9CBC0013500526BA9EDA-83E15902D6","TEST-9CBC0013500526BA9EDA-R153-01","TEST-9CBC0013500526BA9EDA-R153-02","TEST-9CBC0013500526BA9EDA-R193-01","TEST-9CBC0013500526BA9EDA-R195-01","TEST-9CBC0013500526BA9EDA-R196-01","TEST-9CBC0013500526BA9EDA-R234-01","TEST-9CBC0013500526BA9EDA-R235-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "99debe073e42a90cc5f05bc825038780567be63622e83fbdc34a48fcfd664368"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "24876820b7dd2a7b1c0245248a7eb4f37411825d682f815a10b3848a4f64666d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9CBC0013500526BA9EDA-813FFB0E44","REQ-9CBC0013500526BA9EDA-6D2BA34116"],"dependency":["TEST-9CBC0013500526BA9EDA-83E15902D6"],"verification":["TEST-9CBC0013500526BA9EDA-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-9CBC0013500526BA9EDA-R153-01","test":"TEST-9CBC0013500526BA9EDA-R153-01","status":"NotRun"},{"requirement":"REQ-9CBC0013500526BA9EDA-R153-02","test":"TEST-9CBC0013500526BA9EDA-R153-02","status":"NotRun"},{"requirement":"REQ-9CBC0013500526BA9EDA-R193-01","test":"TEST-9CBC0013500526BA9EDA-R193-01","status":"NotRun"},{"requirement":"REQ-9CBC0013500526BA9EDA-R195-01","test":"TEST-9CBC0013500526BA9EDA-R195-01","status":"NotRun"},{"requirement":"REQ-9CBC0013500526BA9EDA-R196-01","test":"TEST-9CBC0013500526BA9EDA-R196-01","status":"NotRun"},{"requirement":"REQ-9CBC0013500526BA9EDA-R234-01","test":"TEST-9CBC0013500526BA9EDA-R234-01","status":"NotRun"},{"requirement":"REQ-9CBC0013500526BA9EDA-R235-01","test":"TEST-9CBC0013500526BA9EDA-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Selected spatial roles and descriptor/topology profile"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-SP1-box-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/spatial/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/spatial/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (coordinate, geometry, topology), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact planar predicates and noding (R078)

Qualify SP-SEG1 geometry separately from SP-NODE1 topology; SDL-SP1 rectangular predicates do not imply either. Cross-CRS, curved, empty or geodesic inputs are outside the first profile and cannot be silently tessellated or approximated.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitSpatialOperation takes an explicit spatial profile, requested predicate/refinement and authorized CRS/axis descriptor. Check positive extent and exact profile shape wherever required, then route to the appropriate owner (SP1 rectangle/point or separately qualified broader topology); no heuristic operator substitution. Fixture closed same-CRS interval recognition does not allow using a geodesic distance provider or opening a topology writer, even when all coordinate bytes are valid.

## Paired interface R093 · N05

[Integration rule N05](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n05) · [Counterpart](../../../../crates/samueldb-model/src/temporal_relationship.contract.md).

N05 → crates/samueldb-model/src/temporal_relationship.contract.md. SupplySpatialPredicateFootprint issues verified predicate decisions against authorized geometric identities and pinned coordinate context only after same-context exact refinement. If a separately qualified temporal/spatial composition requests it, pass exact matching identity/version and cut, not whole-history or temporal coverage proof. Fixture corner touch can be admitted by SP1 but does not establish a valid-time relationship or unlock a temporal join by itself.

## Implementation acceptance R097-MODEL-13

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

For SDL-SP1 exact same-CRS [0,3]×[0,4] and point (3,4), closed INTERSECTS and CONTAINED_CLOSED are true. Substitute same coordinate pair under differently ordered CRS axes or request geodesic distance: refuse rather than infer transform or use SP1 as proof. Compare exact positive predicates and assert rejected path has zero refinement/partial-result publication.

## End-to-end schedule R101-N08-2

[Implementation schedule N08](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n08) · [Step 1](../../../../crates/samueldb-types/src/reference.contract.md#end-to-end-schedule-r101-n08-1) · [Step 3](../../../../crates/samueldb-model/src/spatial/topology.contract.md#end-to-end-schedule-r101-n08-3). Documentary acceptance only; not executed.

N08 role 2/3 · Route split intent only to separately qualified planar topology path, not SDL-SP1. Check allowed identical coordinate context and authorizations before calculating; M=(2,1) is an exact midpoint but SP1-only entitlement cannot stage a topology edit. Missing axis/CRS evidence returns refusal without routing to approximate geometry.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N08 independently calculate midpoint M=(2,1) of A=(0,0) and C=(4,2). A valid same-CRS qualified topology role may stage the exact split; SDL-SP1-only entitlement must refuse before mutation authority or touching topology writer, despite correct coordinates. Implicit reprojection, approximate fallback, or publishing upon predicate match blocks this route.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Select explicit bounded spatial role only after scope, exact CRS/axes and profile evidence; pass verified point/rectangle predicates or separately qualified topology intents to their respective owners. SDL-SP1 does not qualify temporal joins, segment noding or geodesic execution by itself. Missing approved profile or incompatible shape must refuse before provider/opening rather than routing through a broader context.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An admitted SDL-SP1 shape/predicate can produce its closed-boundary result, while geodesic, segment noding and topology writes are distinct profiles. Unsupported request or denied bound scope stops before wider geometry/provider dispatch, with no fallback bounding-box answer as exact. Clear private dispatch/projection; retry through independently approved spatial profile or the narrower explicitly requested legal operation.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Under SP1 a positive-extent closed rectangle and a point on its boundary can match exact containment, but unsupported geodesic, noding or topology role does not enter the SP1 route. Reject mismatched profile or invalid shape before candidate scan rather than diagnosing an exact ordinary disjoint result. Optional wider geometry uses an independently authorized profile; qualified index candidates never replace exact stored refinement.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later SDL-SP1 point/rectangle facade independently of broader topology: choose eligible exact predicate/context before dispatch. Geodesic, topology or unsupported shape refuses without approximate/default fallback or stronger model authority. Exit with declared exact closed-boundary and wrong-domain/operation controls under [145 sdl sp1 spatial query profile](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) and [146 sdl sp1 predicates order and absence](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Build qualified spatial dispatch over admitted typed/bound scope and model dependencies, not geometry native runtime, storage index or query executor. Select exact predicate/profile before giving logical operation to its owner; structural shape check cannot grant spatial mutation or geodesic semantics. Missing shape/domain/profile evidence blocks dispatch without using bounding approximation as answer.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-SPATIAL-ROLE: closed SP1 rectangle [−2,2]×[0,4] contains point (−2,4) by independent inclusive-bound oracle. Same scope requesting polygon noding or geodesic distance cannot borrow this predicate capability. Retain authorized planar context, exact Boolean, unsupported-role refusal and absence of geometry mutation or approximate provider invocation.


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
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9CBC0013500526BA9EDA-813FFB0E44 | 12 | requirement_group |
| REQ-9CBC0013500526BA9EDA-6D2BA34116 | 17 | requirement_group |
| TEST-9CBC0013500526BA9EDA-A2E94225D0 | 22 | evidence_group |
| TEST-9CBC0013500526BA9EDA-55116AEEF9 | 55 | evidence_group |
| TEST-9CBC0013500526BA9EDA-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: AdmitSpatialOperation takes an explicit spatial profile, requested predicate/refinement and authorized CRS/axis descriptor. Check positive extent and exact profile shape wherever required, then route to the appropriate owner (SP1 rectangle/point or separately qualified broader topology); no heuristic operator substitution. Fixture closed same-CRS interval recognition does not allow using a geodesic distance provider or opening a topology writer, even when all coordinate bytes are valid. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (coordinate, geometry, topology), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-9CBC0013500526BA9EDA-813FFB0E44, REQ-9CBC0013500526BA9EDA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Build qualified spatial dispatch over admitted typed/bound scope and model dependencies, not geometry native runtime, storage index or query executor. Select exact predicate/profile before giving logical operation to its owner; structural shape check cannot grant spatial mutation or geodesic semantics. Missing shape/domain/profile evidence blocks dispatch without using bounding approximation as answer.; existing IDs TEST-9CBC0013500526BA9EDA-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: An admitted SDL-SP1 shape/predicate can produce its closed-boundary result, while geodesic, segment noding and topology writes are distinct profiles. Unsupported request or denied bound scope stops before wider geometry/provider dispatch, with no fallback bounding-box answer as exact. Clear private dispatch/projection; retry through independently approved spatial profile or the narrower explicitly requested legal operation. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: V134-SPATIAL-ROLE: closed SP1 rectangle [−2,2]×[0,4] contains point (−2,4) by independent inclusive-bound oracle. Same scope requesting polygon noding or geodesic distance cannot borrow this predicate capability. Retain authorized planar context, exact Boolean, unsupported-role refusal and absence of geometry mutation or approximate provider invocation.; existing IDs TEST-9CBC0013500526BA9EDA-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9CBC0013500526BA9EDA-813FFB0E44, REQ-9CBC0013500526BA9EDA-6D2BA34116 and existing verification identifiers TEST-9CBC0013500526BA9EDA-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Spatial facade for qualified planar and separately admitted topology routes. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [146-sdl-sp1-predicates-order-and-absence.md](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [temporal_relationship.contract.md](../temporal_relationship.contract.md).

### Normative behaviour and paired acceptance

**REQ-9CBC0013500526BA9EDA-R153-01.** MUST distinguish SDL-SP1 exact predicate from geodesic/topology request

**TEST-9CBC0013500526BA9EDA-R153-01 (NotRun; verifies REQ-9CBC0013500526BA9EDA-R153-01).** Qualified point-in-rectangle works; shortest geodesic distance with no corresponding profile refuses before provider use. (NotRun).

**REQ-9CBC0013500526BA9EDA-R153-02.** MUST retain declared CRS/geometry constraints across dispatch

**TEST-9CBC0013500526BA9EDA-R153-02 (NotRun; verifies REQ-9CBC0013500526BA9EDA-R153-02).** C1 point and C2 rectangle fail facade binding without reprojection or opportunistic index fallback. (NotRun).

### Applicability and remaining decisions

Later SDL-SP1, topology independent. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish spatial facade for qualified planar and separately admitted topology routes under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate coordinate descriptor, geometry validation and topology witnesses; facade does not export coordinate-transform or index authority. Geometry import cannot activate a provider. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-9CBC0013500526BA9EDA-R193-01.** Separate coordinate descriptor, geometry validation and topology witnesses; facade does not export coordinate-transform or index authority; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-9CBC0013500526BA9EDA-R193-01 (NotRun; verifies REQ-9CBC0013500526BA9EDA-R193-01).** Minimal descriptor profile rejects a topology operation needing missing qualification without opening storage/index.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Selected spatial roles and descriptor/topology profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose coordinate and exact closed box predicates only, omit generalized topology/joins/transform. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [146-sdl-sp1-predicates-order-and-absence.md](../../../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [coordinate.contract.md](coordinate.contract.md) · [geometry.contract.md](geometry.contract.md).

**REQ-9CBC0013500526BA9EDA-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-9CBC0013500526BA9EDA-R195-01 (NotRun; verifies REQ-9CBC0013500526BA9EDA-R195-01).** Same-context point predicate produces Bool true; import facade triggers no geography provider or topology mutation. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/spatial/mod.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-SP1-box-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-9CBC0013500526BA9EDA-R196-01.** Preserve exact approved role crates/samueldb-model/src/spatial/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-9CBC0013500526BA9EDA-R196-01 (NotRun; verifies REQ-9CBC0013500526BA9EDA-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/spatial/mod.contract.md membership and scope MODEL-SP1-box-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-9CBC0013500526BA9EDA-R234-01.** Only scoped exact planar point/rectangle fixture and inclusive predicates behind isolated selected profile; no provider, transforms or spatial joins. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-9CBC0013500526BA9EDA-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual closed-boundary point, touching rectangles, containment, outside and invalid geometry. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.

## R235 integrated isolated Model fixture candidate

**REQ-9CBC0013500526BA9EDA-R235-01.** Existing SP1 facade unchanged; separate SP-NODE1 adds topology module only. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-9CBC0013500526BA9EDA-R235-01 (NotRun in documentary register; separate local evidence).** Independent SP1/SP-NODE1 builds and mixed refusal. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.


## Revision 237 — exact selected native implementation handoff

Expose existing Model owner exact space/geometry validation and pair-intersection helpers to matching selected Query SP1 fixtures; no general spatial authority.

**REQ-R237-CRATES-SAMUELDB-MODEL-SRC-SPATIAL-MOD-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-CRATES-SAMUELDB-MODEL-SRC-SPATIAL-MOD-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
