---
document_id: "SDB-DOC-2389C216480E0A8328B8"
title: "Rust contract: crates/samueldb-model/src/tensor/dimension.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/tensor/dimension.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/tensor/dimension.contract.md"
implementation_path: "crates/samueldb-model/src/tensor/dimension.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2389C216480E0A8328B8-813FFB0E44","REQ-2389C216480E0A8328B8-6D2BA34116","REQ-2389C216480E0A8328B8-R153-01","REQ-2389C216480E0A8328B8-R153-02","REQ-2389C216480E0A8328B8-R165-01","REQ-2389C216480E0A8328B8-R193-01","REQ-2389C216480E0A8328B8-R195-01","REQ-2389C216480E0A8328B8-R196-01","REQ-2389C216480E0A8328B8-R234-01"]
test_ids: ["TEST-2389C216480E0A8328B8-A2E94225D0","TEST-2389C216480E0A8328B8-25FC8B2EAD","TEST-2389C216480E0A8328B8-26A923AB66","TEST-2389C216480E0A8328B8-R153-01","TEST-2389C216480E0A8328B8-R153-02","TEST-2389C216480E0A8328B8-R165-01","TEST-2389C216480E0A8328B8-R193-01","TEST-2389C216480E0A8328B8-R195-01","TEST-2389C216480E0A8328B8-R196-01","TEST-2389C216480E0A8328B8-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "b69b623187310f28af497256e7870e8b075e06f26d2c4ed2abd2f8f4a62760ae"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "223612ebaff556c52c40301d3f645f4776c0ba28bd20c19a9d5285b26c473852"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2389C216480E0A8328B8-813FFB0E44","REQ-2389C216480E0A8328B8-6D2BA34116"],"dependency":["TEST-2389C216480E0A8328B8-26A923AB66"],"verification":["TEST-2389C216480E0A8328B8-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-2389C216480E0A8328B8-R153-01","test":"TEST-2389C216480E0A8328B8-R153-01","status":"NotRun"},{"requirement":"REQ-2389C216480E0A8328B8-R153-02","test":"TEST-2389C216480E0A8328B8-R153-02","status":"NotRun"},{"requirement":"REQ-2389C216480E0A8328B8-R165-01","test":"TEST-2389C216480E0A8328B8-R165-01","status":"NotRun"},{"requirement":"REQ-2389C216480E0A8328B8-R193-01","test":"TEST-2389C216480E0A8328B8-R193-01","status":"NotRun"},{"requirement":"REQ-2389C216480E0A8328B8-R195-01","test":"TEST-2389C216480E0A8328B8-R195-01","status":"NotRun"},{"requirement":"REQ-2389C216480E0A8328B8-R196-01","test":"TEST-2389C216480E0A8328B8-R196-01","status":"NotRun"},{"requirement":"REQ-2389C216480E0A8328B8-R234-01","test":"TEST-2389C216480E0A8328B8-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Tensor dimension layout/host admission profile"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-COO1-lookup-pure: D4 scoped; runtime NotRun","MODEL-TENSOR1-shape-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/tensor/dimension.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/tensor/dimension.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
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

## Sparse reshape by exact ordinal (R077)

Require fully specified ordered target axes and exact extents. Target coordinate interpretation follows these axes only; no name-based inference, implicit transpose, broadcast or deriving unknown dimensions from product. Apply existing axis-name uniqueness where the target descriptor requires it.

## Scientific axis alignment and lineage (R078)

SCI-AXIS1 binds stable AxisID/role/coordinate kind; alignment requires explicit unique axis-ID bijection. Equal lengths or labels cannot align latitude and longitude or time and frequency.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-029](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-029), [M08-030](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-030), [M31-008](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-008).

Give each ordered axis stable identity, typed coordinate context and admitted extent before any stride/offset work. Joining/alignment requires explicit compatible axis mapping; equal extents do not imply matching axis meaning. Fixture rank-two [x,y] and [y,x] extents may match while axes are reversed; a consumer must not treat canonical bytes as a hidden orientation change.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindSliceAxis takes one declared axis ID/edition and exact [start,stop,step]; check 0≤start≤stop≤length with positive step before count or physical-offset calculation. A zero-count axis never skips validation of following axes. Fixture [1,7,2] selects indices 1,3,5; [2,2,0] refuses even though it would select no elements.

## Paired interface R090 · A07

[Integration rule A07](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a07) · [Counterpart](../../../../crates/samueldb-model/src/tensor/sparsity.contract.md).

A07 → crates/samueldb-model/src/tensor/sparsity.contract.md. CheckLogicalAxisIndex takes ordered axis descriptor, exact coordinate and work context, validates each axis's lower/upper bound and preserves stable order; output is a checked coordinate, not proof of coverage or fill. Fixture coordinate (1,2) in shape (2,3) validates and (2,1) refuses before querying a sparse backing page.

## Implementation acceptance R095-MODEL-21

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified dense positive-rank slicing, extent 8 with selector [2,8) step 3 yields axis positions 2 and 5, exact selected count 2. [8,8) step 1 yields a legitimate empty axis, while [8,8) step 0 still refuses; budget and validation cannot short circuit invalid later axes. Retain only valid pinned axis selection evidence, not any physical buffer on refusal.

## End-to-end schedule R098-N08-1

[Implementation schedule N08](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n08) · [Step 2](../../../../crates/samueldb-model/src/tensor/tensor.contract.md#end-to-end-schedule-r098-n08-2) · [Step 3](../../../../crates/samueldb-types/src/array.contract.md#end-to-end-schedule-r098-n08-3). Documentary acceptance only; not executed.

N08 role 1/3 · Bind ordered axis IDs x,y and dense shape [2,3] to one descriptor/cut. Qualified selectors x[0,2) step 1, y[1,3) step 1 yield logical coordinates (0,1),(0,2),(1,1),(1,2); invalid y stop 4 refuses even if x is a legal empty slice. Return immutable selection witness, not proof of provider cells.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-N08 record scoped x,y axes and exact per-axis selector arithmetic under [2,3]; expected ordered indexes x:[0,1], y:[1,2] and separately enumerated coordinate count 4. Invalid y stop 4 must refuse even with zero x extent; a zero actual provider call on that failure is required. Shape-only completion represented as actual coverage blocks this boundary's signoff.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Take immutable ordered axis descriptor with stable identity, exact extent/context and admitted selector profile from the qualified model caller. Compare coordinates and validate each axis before deriving counts/index witness; transfer logical selection evidence to shape/reading owner only. Missing axis edition, unresolved extent or incompatible numeric mapping prevents operation even if another axis would make the slice empty.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A zero-length legal selector yields zero on that axis while other selectors still must validate. Reversed, out-of-bounds or zero-step selection refuses rather than producing an empty tensor or clamped coordinate; no selection evidence or physical-provider request is transferred. Release private axis checks and retry with explicitly corrected bounds in the same authorized axis version or a newly bound qualified descriptor.

## Master clause reconciliation R117 M09-052

[Pinned master clause M09-052](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L428-L428) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-052). Reviewed-partial; design only, runtime NotRun.

A symbolic extent is an immutable dimension identity plus constraint edition until an authorized concrete assignment is bound for one operation. It may appear in metadata but cannot participate in physical offset/cardinality arithmetic unresolved. Two symbols with same display name introduced in different descriptors are not equal; compute extents/zero cases after exact assignment proof and pin assignment through output, rather than independently solving during each tile read.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-TENSOR1 exact slice: authorized pinned axis edition, concrete bounded extents and valid half-open selectors are prerequisites before obtaining cells. Unresolved/invalid later axis cannot be masked by an earlier empty one; refuse rather than clamp or narrow. Exit with ordered axis fixtures, symbolic/unknown binding refusal and zero-extent bounds checks under [150 sdl tensor1 coordinate coverage and reduction](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Bind ordered dimension/axis descriptor, authorized extent and exact selector semantics using shared types/schema/catalog/core/error evidence. Model hands shape logic a scoped ordinal witness, not chunks or physical layout and not a direct storage/provider dependency. Unresolved symbolic extent or wrong axis edition blocks addressing; budget/size issues must not transform unresolved logical shape into narrower indices or inferred coverage.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-TENSOR-EMPTY: qualified dense SDL-TENSOR1 descriptor [4,5], selectors x[2,2) step 1, y[1,5) step 2, yields logical selected counts [0,2], rank two. Independently evaluate y positions 1 and 3 even though x is empty. Change y end to 6 and require InvalidShape/declared bounds refusal before provider reads; no manufactured zero shape on invalid second axis.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-002 · TensorAxisDescriptor](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-002)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L39: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R116 | Review section |
| Serialization | L39: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2389C216480E0A8328B8-813FFB0E44 | 12 | requirement_group |
| REQ-2389C216480E0A8328B8-6D2BA34116 | 17 | requirement_group |
| TEST-2389C216480E0A8328B8-A2E94225D0 | 22 | evidence_group |
| TEST-2389C216480E0A8328B8-25FC8B2EAD | 65 | evidence_group |
| TEST-2389C216480E0A8328B8-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: BindSliceAxis takes one declared axis ID/edition and exact [start,stop,step]; check 0≤start≤stop≤length with positive step before count or physical-offset calculation. A zero-count axis never skips validation of following axes. Fixture [1,7,2] selects indices 1,3,5; [2,2,0] refuses even though it would select no elements. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check sizes with bounded arithmetic and exact type/CRS; candidate index needs authoritative refine; existing IDs REQ-2389C216480E0A8328B8-813FFB0E44, REQ-2389C216480E0A8328B8-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R128; L100: Bind ordered dimension/axis descriptor, authorized extent and exact selector semantics using shared types/schema/catalog/core/error evidence. Model hands shape logic a scoped ordinal witness, not chunks or physical layout and not a direct storage/provider dependency. Unresolved symbolic extent or wrong axis edition blocks addressing; budget/size issues must not transform unresolved logical shape into narrower indices or inferred coverage.; existing IDs TEST-2389C216480E0A8328B8-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R116; L82: A zero-length legal selector yields zero on that axis while other selectors still must validate. Reversed, out-of-bounds or zero-step selection refuses rather than producing an empty tensor or clamped coordinate; no selection evidence or physical-provider request is transferred. Release private axis checks and retry with explicitly corrected bounds in the same authorized axis version or a newly bound qualified descriptor. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R132; L106: V132-TENSOR-EMPTY: qualified dense SDL-TENSOR1 descriptor [4,5], selectors x[2,2) step 1, y[1,5) step 2, yields logical selected counts [0,2], rank two. Independently evaluate y positions 1 and 3 even though x is empty. Change y end to 6 and require InvalidShape/declared bounds refusal before provider reads; no manufactured zero shape on invalid second axis.; existing IDs TEST-2389C216480E0A8328B8-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2389C216480E0A8328B8-813FFB0E44, REQ-2389C216480E0A8328B8-6D2BA34116 and existing verification identifiers TEST-2389C216480E0A8328B8-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Ordered axis descriptor, bound extent and typed selectors → logical ordinal witness. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [sparsity.contract.md](sparsity.contract.md).

### Normative behaviour and paired acceptance

**REQ-2389C216480E0A8328B8-R153-01.** MUST validate every axis even if earlier extent is zero

**TEST-2389C216480E0A8328B8-R153-01 (NotRun; verifies REQ-2389C216480E0A8328B8-R153-01).** Shape [0,?] with second extent unresolved: refuse despite first empty axis; no storage opened. (NotRun).

**REQ-2389C216480E0A8328B8-R153-02.** MUST distinguish axis identities and enforce half-open bounds

**TEST-2389C216480E0A8328B8-R153-02 (NotRun; verifies REQ-2389C216480E0A8328B8-R153-02).** Axes X=3,Y=4, selector X[0,4) invalid; cannot reinterpret X as Y though length matches. (NotRun).

### Applicability and remaining decisions

Later SDL-TENSOR1 logical dense slices. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish ordered axis descriptor, bound extent and typed selectors under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [149-sdl-tensor1-slice-profile.md](../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md).

**REQ-2389C216480E0A8328B8-R165-01.** Dimension MUST treat rank-axis index and coordinate-on-axis as distinct typed inputs, preserve descriptor's rank and extents, reject a supplied coordinate equal to its axis extent before computing any byte or linear offset.

**TEST-2389C216480E0A8328B8-R165-01 (NotRun; verifies REQ-2389C216480E0A8328B8-R165-01).** NotRun: Shape [2,3] coordinate [1,3] refuses before offset computation; [1,2] qualifies; absent axis is not zero-length.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Address axis slots by descriptor position, not label identity. Check nonnegative extent and exact type before host-size conversion; no allocation implied by successful single-axis check. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-2389C216480E0A8328B8-R193-01.** Address axis slots by descriptor position, not label identity; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-2389C216480E0A8328B8-R193-01 (NotRun; verifies REQ-2389C216480E0A8328B8-R193-01).** Duplicate labels on distinct axis slots do not collapse rank; nonrepresentable host extent refuses before allocation.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Tensor dimension layout/host admission profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate exact axis extents and preserve source descriptor index order, separate labels from slots, no host-size conversion until admitted. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

COO accepts exact axis extent and checked nonnegative tuple coordinate under same descriptor; no need for dense total product or allocation. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](mod.contract.md) · [shape.contract.md](shape.contract.md) · [tensor.contract.md](tensor.contract.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md) · [lib.contract.md](../lib.contract.md) · [sparsity.contract.md](sparsity.contract.md).

**REQ-2389C216480E0A8328B8-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim. This tensor/dimension role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-2389C216480E0A8328B8-R195-01 (NotRun; verifies REQ-2389C216480E0A8328B8-R195-01).** Axes with equal labels but positions 0,1 retain both slots; zero length on index one remains zero, no collapsed rank. Actual verification NotRun. For [2,3] coordinate [1,2] valid and [2,0] outside; zero axis any coordinate invalid even with huge other dimension. Actual acceptance NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/tensor/dimension.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-COO1-lookup-pure; MODEL-TENSOR1-shape-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-2389C216480E0A8328B8-R196-01.** Preserve exact approved role crates/samueldb-model/src/tensor/dimension.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-2389C216480E0A8328B8-R196-01 (NotRun; verifies REQ-2389C216480E0A8328B8-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/tensor/dimension.contract.md membership and scope MODEL-COO1-lookup-pure; MODEL-TENSOR1-shape-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-2389C216480E0A8328B8-R234-01.** Dense fixture uses explicit native u128 finite extent and slice coordinates; checked arithmetic, preserves labels and zero axes before host conversion. Sparse uses arbitrary exact owner Integer Value extents, comparison against supplied canonical zero, no dense host conversion. This does not establish arbitrary-size dense materialization or broader arithmetic seam. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-2389C216480E0A8328B8-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual dense equal labels remain distinct position slots, huge zero axes; sparse >128-bit exact extents. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.
