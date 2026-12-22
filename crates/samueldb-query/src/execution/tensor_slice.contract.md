---
document_id: "SDB-DOC-B3E3BC267C74348191C9"
title: "Contract: crates/samueldb-query/src/execution/tensor_slice.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/tensor_slice.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/tensor_slice.contract.md"
implementation_path: "crates/samueldb-query/src/execution/tensor_slice.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B3E3BC267C74348191C9-R153-01","REQ-B3E3BC267C74348191C9-R153-02"]
test_ids: ["TEST-B3E3BC267C74348191C9-BE183EDA05","TEST-B3E3BC267C74348191C9-BE83E8BDF5","TEST-B3E3BC267C74348191C9-R153-01","TEST-B3E3BC267C74348191C9-R153-02"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "4fc19e0bda5de52a9aaba314d309f0b1d9d6cd77799098627f68e9d665c686c0"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "72594f3c2f3d18a514b580eb12309eec1df439b9e23d1c70571f9c93532db00f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-B3E3BC267C74348191C9-BE83E8BDF5"],"verification":["TEST-B3E3BC267C74348191C9-BE83E8BDF5"]}}
paired_requirement_tests: [{"requirement":"REQ-B3E3BC267C74348191C9-R153-01","test":"TEST-B3E3BC267C74348191C9-R153-01","status":"NotRun"},{"requirement":"REQ-B3E3BC267C74348191C9-R153-02","test":"TEST-B3E3BC267C74348191C9-R153-02","status":"NotRun"}]
---

# Contract: crates/samueldb-query/src/execution/tensor_slice.rs

**Proposed Safe Rust source; not implemented.** Owner: query. [SDL-TENSOR1](../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Bind checked scoped shape, enumerate canonical typed coverage and fold exact reductions or buffer a bounded complete selection.

## Required acceptance
Retain rank on empty axis, reject malformed or duplicate coordinate and preserve numeric/measurement semantics.

## Sparse reshape by exact ordinal (R077)

A slice of a reshaped tensor binds the authorized target descriptor, exact cut and target coverage. Pushing a slice before reshape requires proven ordinal-equivalent selected cells and coverage; otherwise keep target read semantics. Never recover a missing target chunk as fill.

## Query semantics and completion (R080)

Carry exact rank and ordered axes for empty slices. A [2,3] tensor sliced on first axis [1,1) with full second axis yields [0,3], not scalar. Missing coverage is never implicit sparse fill.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-054](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-054), [M09-055](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-055), [M15-009](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-009).

For bounded local SDL-TENSOR1, pin the selected axes, effective shape and expected cell coverage before reserving traversal. Verify output retains zero extent and rank for an empty slice; a new tensor arithmetic operator is refused unless declared by the profile. Source allocation, requested selected coverage and result buffering charge separately.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input BoundSlice, exact target descriptor and checked coverage; output retained rank/axes and exact ordered selected values or qualified reducer result. Check extents and role order before reservation, charge visited cells, reject duplicate or unproved coordinate omission, then seal. Fixture: [0,0) on one axis outputs zero extent without dropping rank; sparse fill needs complete omission evidence.

## Paired interface R093 · Q23

[Integration rule Q23](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q23) · [Counterpart](../../../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md).

Q23 consumer of bound target descriptor and complete slice coverage. Validate explicit rank/axes and semantic fill rights before result enumeration; checked zero selection retains expected axis extent and rank. Fixture: [0,3] retains two dimensions; missing sparse chunk witness cannot be turned into implicit fill just to complete.

## Implementation acceptance R096-QUERY-14

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C14 empty axis, lost chunk. Under qualified SDL-TENSOR1 shape [2,3], first-axis [1,1) yields rank 2 shape [0,3] and complete empty result after authorized bind. Control select a nonempty coordinate in an unverified required sparse chunk; unknown cover cannot be filled. Record bound descriptor, exact selected extent and completion class; close reader and scratch without normal prefix.

## End-to-end schedule R101-Q05-3

[Implementation schedule Q05](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q05) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#end-to-end-schedule-r101-q05-1) · [Step 2](../../../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#end-to-end-schedule-r101-q05-2). Documentary acceptance only; not executed.

Q05 role 3. Qualify bound axes/shape and proof, return exact [0,3] retained rank at live gate. Negative interrupted nonempty alternative whose required coverage witness is missing refuses completed selection, not implicit fill. Release scan/cell scratch and preserve definition/cut/coverage evidence; no fresh snapshot retry to fill missing coordinates.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Collect actual immutable shape/axis roles, selected coverage and complete/canceled release for [0,3] and its admitted nonempty control. An independent ordered coordinate oracle enumerates zero cells while retaining two axes for [0,3], and requires a coverage witness for every selected sparse region in the other path. Treat implicit fill sourced from a missing required chunk or dropped rank as a release blocker.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume model's bound tensor descriptor, exact axis roles and same-cut authorized coverage under query's resource/snapshot contracts. Reserve shape/iteration safely, validate coordinates/known fill semantics and pass complete private selected output to executor. Unsupported layout, missing required chunks or unchecked extent product stops selection, never default fill, dropping rank on empty axis or linking an accelerator to rescue unavailable exact reference.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Verified zero-width selection under approved shape [2,3] yields requested shape [0,3] without cells after bind and gate. Nonempty selection with unproved required sparse chunk returns refusal, not implicit fill or a reduced rank. Drop private cell scratch and owned coverage leases. Retry only after newly verifying exact original-cut descriptor/coverage or explicitly requesting a different cut; no overlay of current chunks.

## Master clause reconciliation R118 M09-054

[Pinned master clause M09-054](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L430-L430) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-054). Reviewed-partial; design only, runtime NotRun.

Compile the ordered axis request against the authorized target descriptor and independently prove resulting extents using exact checked coordinate arithmetic. Empty axis selection retains axis order, rank and other extents; a consumer cannot reduce it to scalar Null or rebase selection onto a descriptor-compatible old chunk view. Preserve source/target coordinate role through slicing and refuse unknown sparse cover rather than filling to match expected shape.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-TENSOR1 exact shaped slice; G1-V arithmetic/typed keys do not activate tensors. Adoption requires pinned axis semantics, measured empty/rank-preserving output and known sparse-cover/invalid extent controls. Until qualified no tensor slice/reducer or auto-expansion to device; unproved coverage refuses instead of using implicit fill.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use scoped model descriptor/axis coverage and exact numeric bounds plus query's admitted read/resource ports. Do not link a tensor backend to infer representation or create host acceleration by default. Model owns descriptor meaning, query stages bounded exact selection and executor releases. Unknown sparse chunk cover or wrong shape context refuses; no implicit fill or arbitrary hardware/provider substitution.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Qualified SDL-TENSOR1 shape [2,3], first axis [1,1) and full second axis, yields no cells but exact output shape [0,3] and both axes by independent Cartesian enumerator. Control a nonempty sparse selection with missing necessary chunk cannot become fill. Reviewer retains descriptor/cut, ordered axes, exact selected count, covered omission evidence and drained read/cell buffers on refusal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L83: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L79: Dependency and authority boundary R127 | Review section |
| Requirements | L19: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L55: Build prerequisites and handoff R110 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L25: Implementation handoff R087 | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L25: Implementation handoff R087 | Review section |
| Concurrency | L47: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L23: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L61: Failure decisions R113 | Review section |
| Recovery | L61: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L73: Release qualification relevance R124 | Review section |
| Observability | L49: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L19: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-B3E3BC267C74348191C9-BE183EDA05 | 49 | evidence_group |
| TEST-B3E3BC267C74348191C9-BE83E8BDF5 | 85 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L26–31, Implementation handoff R087; L30: Input BoundSlice, exact target descriptor and checked coverage; output retained rank/axes and exact ordered selected values or qualified reducer result. Check extents and role order before reservation, charge visited cells, reject duplicate or unproved coordinate omission, then seal. Fixture: [0,0) on one axis outputs zero extent without dropping rank; sparse fill needs complete omission evidence. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L80–85, Dependency and authority boundary R127; L84: Use scoped model descriptor/axis coverage and exact numeric bounds plus query's admitted read/resource ports. Do not link a tensor backend to infer representation or create host acceleration by default. Model owns descriptor meaning, query stages bounded exact selection and executor releases. Unknown sparse chunk cover or wrong shape context refuses; no implicit fill or arbitrary hardware/provider substitution.; existing IDs TEST-B3E3BC267C74348191C9-BE83E8BDF5 | Review applicability and completeness |
| Failure/recovery | L62–67, Failure decisions R113; L66: Verified zero-width selection under approved shape [2,3] yields requested shape [0,3] without cells after bind and gate. Nonempty selection with unproved required sparse chunk returns refusal, not implicit fill or a reduced rank. Drop private cell scratch and owned coverage leases. Retry only after newly verifying exact original-cut descriptor/coverage or explicitly requesting a different cut; no overlay of current chunks. | Review applicability and completeness |
| Acceptance evidence | L86–92, Implementation evidence packet R132; L90: Qualified SDL-TENSOR1 shape [2,3], first axis [1,1) and full second axis, yields no cells but exact output shape [0,3] and both axes by independent Cartesian enumerator. Control a nonempty sparse selection with missing necessary chunk cannot become fill. Reviewer retains descriptor/cut, ordered axes, exact selected count, covered omission evidence and drained read/cell buffers on refusal.; existing IDs TEST-B3E3BC267C74348191C9-BE83E8BDF5 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bound checked shape and typed coordinate cover → complete slice or exact reduction.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [aggregation.contract.md](aggregation.contract.md) · [pipeline.contract.md](pipeline.contract.md).

### Normative behaviour and paired acceptance

**REQ-B3E3BC267C74348191C9-R153-01.** MUST preserve rank when a selected axis is empty

**TEST-B3E3BC267C74348191C9-R153-01 (NotRun; verifies REQ-B3E3BC267C74348191C9-R153-01).** NotRun: Select empty interval of one axis in shape [2,3]; verify compatible rank-two zero-length extent, not scalar or missing result.

**REQ-B3E3BC267C74348191C9-R153-02.** MUST reject duplicate/malformed coordinate evidence and avoid precision loss

**TEST-B3E3BC267C74348191C9-R153-02 (NotRun; verifies REQ-B3E3BC267C74348191C9-R153-02).** NotRun: Provider supplies coordinate (1,2) twice with exact rational values; assert integrity refusal, not double-counted reduction.

### Applicability and remaining decisions

Qualified exact tensor selection/reduction, not shape or numerical type authority.

**Open before D4:** Coordinate coverage and independent exact reduction tests remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
