---
document_id: "SDB-DOC-85C46520E9173A988D9F"
title: "Contract: crates/languages/samueldb-language-api/src/surface/spatial.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/spatial.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/spatial.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/spatial.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-85C46520E9173A988D9F-R153-01","REQ-85C46520E9173A988D9F-R153-02","REQ-85C46520E9173A988D9F-R193-01","REQ-85C46520E9173A988D9F-R195-01","REQ-85C46520E9173A988D9F-R196-01","REQ-85C46520E9173A988D9F-R236-01"]
test_ids: ["TEST-85C46520E9173A988D9F-6FF1BE9AF5","TEST-85C46520E9173A988D9F-108F977BCC","TEST-85C46520E9173A988D9F-R153-01","TEST-85C46520E9173A988D9F-R153-02","TEST-85C46520E9173A988D9F-R193-01","TEST-85C46520E9173A988D9F-R195-01","TEST-85C46520E9173A988D9F-R196-01","TEST-85C46520E9173A988D9F-R236-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "45d5a291516021a982c3edc810bcf270ed8ba23a5a694f2df3cd998c03c228ad"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8d8c5f38d76bbc1f9701764b10a2c3d2ca1659c77789904e2d5a1e14f2f7c15f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-85C46520E9173A988D9F-108F977BCC"],"verification":["TEST-85C46520E9173A988D9F-108F977BCC"]}}
paired_requirement_tests: [{"requirement":"REQ-85C46520E9173A988D9F-R153-01","test":"TEST-85C46520E9173A988D9F-R153-01","status":"NotRun"},{"requirement":"REQ-85C46520E9173A988D9F-R153-02","test":"TEST-85C46520E9173A988D9F-R153-02","status":"NotRun"},{"requirement":"REQ-85C46520E9173A988D9F-R193-01","test":"TEST-85C46520E9173A988D9F-R193-01","status":"NotRun"},{"requirement":"REQ-85C46520E9173A988D9F-R195-01","test":"TEST-85C46520E9173A988D9F-R195-01","status":"NotRun"},{"requirement":"REQ-85C46520E9173A988D9F-R196-01","test":"TEST-85C46520E9173A988D9F-R196-01","status":"NotRun"},{"requirement":"REQ-85C46520E9173A988D9F-R236-01","test":"TEST-85C46520E9173A988D9F-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"SP1 descriptor-space and scope admission"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-SP1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-language-api/src/surface/spatial.rs

**Proposed Safe Rust source; not implemented.** Owner: language-api. [SDL-SP1](../../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry unbound geometry field, typed box parameter reference, admitted spatial operation tag, residual and projection. No CRS authority or coordinate conversion here.

## Required acceptance
Unknown operation or implicit transform cannot enter the bounded frontend scope.

## Typed frontend request boundaries (R081)

Preserve the typed box slot independently of its display alias and retain coordinate order in the request. A swapped axis or mismatched versioned unit is not a syntactic normalization; pass the explicit descriptor need to semantic binding and refuse mismatch before provider dispatch. Rectangles touching at a closed edge must reach the exact predicate, not be ruled out by an assumed open comparator.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-132](../../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-132).

Carry geometry kind, exact space, axis role, version and predicate closure into a qualified spatial lowering. Same printable CRS with swapped axis roles refuses, even with geometry unprojected. SDL-SP1 adapter does not imply a geographic transform or geodesic operation.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RegisteredSpatialSyntax, exact predicate token and typed parameter reference; output inert field/geometry/output roles with explicit planar profile tag. Validate role count and reject extra transform clauses rather than stripping them. Fixture: INTERSECTS retains closed predicate identity for later binding; a same-named operator in a different unadmitted namespace refuses.

## Paired interface R092 · Q05

[Integration rule Q05](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q05) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md).

Q05 consumer of SDL parser/spatial. Confirm inert predicate/parameter/field role and matching edition, then pass exact references for binder to qualify CRS, axis version and field-use authority. Fixture: well-formed rectangle slot remains unbound; unsupported transform or unadmitted shape never becomes approximate box-only evaluation.

## Implementation acceptance R095-QUERY-22

[Evidence protocol and card register](../../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B22 inert role ordering. Accept registered SDL-SP1 field/rectangle reference and closed INTERSECTS token into unbound spatial union; leave space compatibility to binder. Supply extra transform token as control, reject instead of rewriting request or guessing CRS. Zero provider calls and no invented coordinates; retain only edition-scoped syntax witness.

## End-to-end schedule R102-L02-2

[Implementation schedule L02](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l02) · [Step 1](../../../../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#end-to-end-schedule-r102-l02-1) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#end-to-end-schedule-r102-l02-3). Documentary acceptance only; not executed.

L02 · Step 2 of 3. In the same harness stage the distinct SDL-SP1 source FROM SPATIAL parcels WHERE footprint INTERSECTS $box SELECT id. Record closed INTERSECTS and one typed rectangle-operand role, not realized coordinates or a transform. Inject an unsupported transform request into the staged variant; require refusal rather than approximation and zero geometry or CRS provider access.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use an expected SDL-SP1 role record containing footprint, closed INTERSECTS and typed Rectangle slot box, with neither coordinates nor a CRS transformation. The spatial-surface owner must capture the inert handoff and zero geometry/CRS calls for the injected transform variant. Approving an approximate predicate or producing a bindable replacement upon refusal blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require the SDL-SP1 parser's complete edition-scoped shape with exact predicate, field and typed Rectangle parameter. Forward those roles unchanged to the shared binder, which checks CRS/axis descriptor and rights before query dispatch. A transform or unregistered shape stops at the surface; mismatched coordinate proof remains a binder refusal, not permission to approximate.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A registered closed INTERSECTS role and typed Rectangle slot can enter binding; unlike an authorized empty result, an unsupported transform or incompatible axis/CRS proof refuses without sampling geometry or leaking descriptor facts. Release candidate binding scratch on refusal; repeat with a qualified exact descriptor/operand and independent current rights, never by swapping axes or running approximate bounds.

## Master clause reconciliation R117 M15-024

[Pinned master clause M15-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L849-L849) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-024). Reviewed-partial; design only, runtime NotRun.

For SDL-SP1 retain exact INTERSECTS versus CONTAINED_CLOSED, field role and typed Rectangle slot. Bind exact planar reference, axis order, units and domain through the shared semantic owner before candidate access. Do not reinterpret mismatch as an approximate rectangle or implicitly transform coordinates.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-SP1 requires a qualified exact planar provider and binder proofs of shape, CRS/axis, units and rights. Embedded G1-V's typed execution does not imply spatial coordinates or geometry semantics. Missing coordinate proof or an implicit transform blocks release; leave SDL-SP1 disabled rather than using approximate bounds or allowing generic numeric fields to stand for a rectangle.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Send the exact neutral geometry field, predicate and Rectangle parameter role to the external binder, not coordinates or resolved CRS. Do not depend on geometry/index providers or ambient timezone/location services. Spatial binding owns descriptor, units, axis and policy evidence; an unsupported transform or missing qualification stops the route before geometric data is inspected.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Submit FROM SPATIAL parcels WHERE footprint INTERSECTS $box SELECT id with a qualified exact [0,2] by [0,2] Rectangle against points (2,2) and (3,2). The closed predicate admits only the boundary point. Swap the input axis descriptor without changing coordinates and require refusal before candidate reading. Retain predicate/axis bind evidence plus exact returned IDs and control counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R127 | Review section |
| Requirements | L15: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L31: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/spatial.rs | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L21: Implementation handoff R088 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L37: literal candidate | Review context |
| Resource safety | L59: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L57: Failure decisions R113 | Review section |
| Recovery | L57: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L69: Release qualification relevance R122 | Review section |
| Observability | L45: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L15: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-85C46520E9173A988D9F-6FF1BE9AF5 | 45 | evidence_group |
| TEST-85C46520E9173A988D9F-108F977BCC | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R088; L26: Input RegisteredSpatialSyntax, exact predicate token and typed parameter reference; output inert field/geometry/output roles with explicit planar profile tag. Validate role count and reject extra transform clauses rather than stripping them. Fixture: INTERSECTS retains closed predicate identity for later binding; a same-named operator in a different unadmitted namespace refuses. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R127; L80: Send the exact neutral geometry field, predicate and Rectangle parameter role to the external binder, not coordinates or resolved CRS. Do not depend on geometry/index providers or ambient timezone/location services. Spatial binding owns descriptor, units, axis and policy evidence; an unsupported transform or missing qualification stops the route before geometric data is inspected.; existing IDs TEST-85C46520E9173A988D9F-108F977BCC | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R113; L62: A registered closed INTERSECTS role and typed Rectangle slot can enter binding; unlike an authorized empty result, an unsupported transform or incompatible axis/CRS proof refuses without sampling geometry or leaking descriptor facts. Release candidate binding scratch on refusal; repeat with a qualified exact descriptor/operand and independent current rights, never by swapping axes or running approximate bounds. | Review applicability and completeness |
| Acceptance evidence | L82–88, Implementation evidence packet R131; L86: Submit FROM SPATIAL parcels WHERE footprint INTERSECTS $box SELECT id with a qualified exact [0,2] by [0,2] Rectangle against points (2,2) and (3,2). The closed predicate admits only the boundary point. Swap the input axis descriptor without changing coordinates and require refusal before candidate reading. Retain predicate/axis bind evidence plus exact returned IDs and control counters.; existing IDs TEST-85C46520E9173A988D9F-108F977BCC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Inert predicate geometry role, typed box and explicit coordinate descriptor intent.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [spatial.contract.md](../../../samueldb-sdl/src/parser/spatial.contract.md).

### Normative behaviour and paired acceptance

**REQ-85C46520E9173A988D9F-R153-01.** MUST retain axis order and descriptor version without coordinate conversion based on printed CRS similarity

**TEST-85C46520E9173A988D9F-R153-01 (NotRun; verifies REQ-85C46520E9173A988D9F-R153-01).** NotRun: construct two boxes using same printable CRS but swapped axis roles and assert distinct bind inputs

**REQ-85C46520E9173A988D9F-R153-02.** MUST retain the declared closed-edge predicate rather than substituting open overlap during shape normalization

**TEST-85C46520E9173A988D9F-R153-02 (NotRun; verifies REQ-85C46520E9173A988D9F-R153-02).** NotRun: pass touching rectangle pair as a closed predicate request and verify comparator survives unchanged

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Represent operation tag, geometry operand and box parameter by separate fields; preserve explicit cap presence including zero; no default CRS or hidden transform in a bound request. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [419-r088-complete-file-implementation-handoff.md](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md).

**REQ-85C46520E9173A988D9F-R193-01.** Represent operation tag, geometry operand and box parameter by separate fields; preserve explicit cap presence including zero; no default CRS or hidden transform in a bound request; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-85C46520E9173A988D9F-R193-01 (NotRun; verifies REQ-85C46520E9173A988D9F-R193-01).** Two requests differing only by absent versus explicit zero cap remain distinct before policy binding.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** SP1 descriptor-space and scope admission.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-SP1-syntax: Own only the positively constructible selected inert neutral variant. Retain explicit INTERSECTS/CONTAINED_CLOSED tag, geometry field, typed rectangle reference, optional parenthesized scalar residual, ordered projection and cap. No second spatial clause, transform, implicit CRS, wildcard, join or geometry computation. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral spatial variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [spatial.contract.md](../../../samueldb-sdl/src/parser/spatial.contract.md).

**REQ-85C46520E9173A988D9F-R195-01.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-85C46520E9173A988D9F-R195-01 (NotRun; verifies REQ-85C46520E9173A988D9F-R195-01).** Neutral spatial carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse FROM SPATIAL parcels WHERE footprint CONTAINED_CLOSED $box SELECT id LIMIT 0; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM SPATIAL parcels WHERE footprint INTERSECTS $box SELECT id,label LIMIT 20; negative FROM SPATIAL parcels WHERE footprint INTERSECTS $box AND footprint INTERSECTS $other SELECT id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-language-api/src/surface/spatial.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-SP1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-85C46520E9173A988D9F-R196-01.** Preserve exact approved role crates/languages/samueldb-language-api/src/surface/spatial.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-85C46520E9173A988D9F-R196-01 (NotRun; verifies REQ-85C46520E9173A988D9F-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-language-api/src/surface/spatial.contract.md membership and scope SDL-SP1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-85C46520E9173A988D9F-R236-01: This role MUST preserve one explicit spatial clause and separately parenthesized residual predicate; no CRS conversion or geometry evaluation. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-85C46520E9173A988D9F-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
