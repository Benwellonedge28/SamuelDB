---
document_id: "SDB-DOC-941E20C557ED0111EE36"
title: "Rust contract: crates/samueldb-model/src/tensor/tensor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/tensor/tensor.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/tensor/tensor.contract.md"
implementation_path: "crates/samueldb-model/src/tensor/tensor.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-941E20C557ED0111EE36-813FFB0E44","REQ-941E20C557ED0111EE36-6D2BA34116","REQ-941E20C557ED0111EE36-R153-01","REQ-941E20C557ED0111EE36-R153-02","REQ-941E20C557ED0111EE36-R165-01","REQ-941E20C557ED0111EE36-R193-01","REQ-941E20C557ED0111EE36-R195-01","REQ-941E20C557ED0111EE36-R196-01","REQ-941E20C557ED0111EE36-R234-01"]
test_ids: ["TEST-941E20C557ED0111EE36-A2E94225D0","TEST-941E20C557ED0111EE36-E3C1872F0A","TEST-941E20C557ED0111EE36-26A923AB66","TEST-941E20C557ED0111EE36-R153-01","TEST-941E20C557ED0111EE36-R153-02","TEST-941E20C557ED0111EE36-R165-01","TEST-941E20C557ED0111EE36-R193-01","TEST-941E20C557ED0111EE36-R195-01","TEST-941E20C557ED0111EE36-R196-01","TEST-941E20C557ED0111EE36-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "efbd2b4a45d157d8b4e601d52cc8b6d90541a9dc5a6dbc836317ffde36c03a49"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5f6a5e600856654f4b6c52e48fc12a103457d7e6eb280ec6e5ffaa46f4947cdc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-941E20C557ED0111EE36-813FFB0E44","REQ-941E20C557ED0111EE36-6D2BA34116"],"dependency":["TEST-941E20C557ED0111EE36-26A923AB66"],"verification":["TEST-941E20C557ED0111EE36-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-941E20C557ED0111EE36-R153-01","test":"TEST-941E20C557ED0111EE36-R153-01","status":"NotRun"},{"requirement":"REQ-941E20C557ED0111EE36-R153-02","test":"TEST-941E20C557ED0111EE36-R153-02","status":"NotRun"},{"requirement":"REQ-941E20C557ED0111EE36-R165-01","test":"TEST-941E20C557ED0111EE36-R165-01","status":"NotRun"},{"requirement":"REQ-941E20C557ED0111EE36-R193-01","test":"TEST-941E20C557ED0111EE36-R193-01","status":"NotRun"},{"requirement":"REQ-941E20C557ED0111EE36-R195-01","test":"TEST-941E20C557ED0111EE36-R195-01","status":"NotRun"},{"requirement":"REQ-941E20C557ED0111EE36-R196-01","test":"TEST-941E20C557ED0111EE36-R196-01","status":"NotRun"},{"requirement":"REQ-941E20C557ED0111EE36-R234-01","test":"TEST-941E20C557ED0111EE36-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified dense layout/source evidence and reducer semantics"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-COO1-lookup-pure: D4 scoped; runtime NotRun","MODEL-TENSOR1-shape-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/tensor/tensor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/tensor/tensor.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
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

Pin exact immutable source manifest and verify complete authorized chunk coverage. A proven unlisted coordinate means fill; unavailable chunk is integrity or history failure. Publish staged coordinate map and target descriptor atomically as a separate revision with source provenance.

## Scientific axis alignment and lineage (R078)

Bind input revision, source/target axis descriptor generations, explicit permutation and exact conversion version. Axis alignment can reorder coordinate interpretation, not implicitly relabel or convert measurement values.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-029](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-029), [M08-030](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-030), [M31-008](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-008).

Bind immutable scientific tensor value to ordered typed axes, layout, logical shape, representation policy and source revision. Rank-two matrix remains rank two when an extent is zero; scalar never aliases it. Fixture shape [0,2] cannot be silently stored as scalar or reshaped to [0,3] by preserving element count alone; any transpose or reshaping needs its named exact profile and lineage.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

VerifyTensorSelection takes ordered logical coordinates, scoped typed provider reads and pinned lineage; enumerate last axis fastest, checking exact equality to expected coordinates and explicit EOF before returning owned cells or a reducer input. A tiled provider may reorder under qualification only, and duplicates cannot fill missing coordinates. Fixture intended (0,0),(0,1),(1,0),(1,1) rejects a repeated (0,1) replacing (1,0) despite equal count.

## Paired interface R089 · N10

[Integration rule N10](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n10) · [Counterpart](../../../../crates/samueldb-model/src/tensor/shape.contract.md).

N10 ← crates/samueldb-model/src/tensor/shape.contract.md. VerifySelectionRead(orderedShapeWitness,scopedProviderProof,coordinateRecords) checks coverage at pinned cut, exactly one valid typed value for each requested coordinate in the admitted order, and required completion before release. Fixture four records containing repeated (0,1) instead of (1,0) fail despite shape cardinality four; no coordinate is invented from the plan.

## Implementation acceptance R096-MODEL-19

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

For qualified dense slice shape [2,2] and logical values [10,11,20,21], tile delivery [20,21] then [10,11] is acceptable only with independently qualified bounded reorder restoring logical row-major coordinate/value pairing. A duplicate coordinate substituted with same total count cannot yield successful result on any path. Release reordered scratch/leases on failure, and record no order-based aggregate authority before complete verification.

## End-to-end schedule R098-N08-2

[Implementation schedule N08](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n08) · [Step 1](../../../../crates/samueldb-model/src/tensor/dimension.contract.md#end-to-end-schedule-r098-n08-1) · [Step 3](../../../../crates/samueldb-types/src/array.contract.md#end-to-end-schedule-r098-n08-3). Documentary acceptance only; not executed.

N08 role 2/3 · Consume N08 coordinate witness and checked immutable provider cells [11,12,21,22] corresponding to expected order. Alternate arrival [21,22,11,12] must pass a separately qualified bounded reorder or fail; duplicate coordinate with same count refuses. Inject cancellation after third checked coordinate: no successful reduction/array and physical worker/lease cleanup before releasing grant.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-N08 prove expected coordinates [(0,1),(0,2),(1,1),(1,2)] and values [11,12,21,22] using an independent row-major tuple oracle. Record observed coverage and admitted reorder under exact descriptor, then substitute a duplicate record for a missing coordinate despite equal count. Successful array/reduction, default synthesized cell or pin refund before worker drain blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Qualified tensor operation consumes explicit type descriptor and shape/axis evidence plus scoped provider coverage through owning caller. Verify every selected logical coordinate and compatible typed cell before producing verified tensor values or reducer input. Keep physical tile layout, codec and storage admission outside model; missing coverage, authorized reorder budget or compatible axis mapping blocks exact output, and dense cannot inherit sparse fill.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A qualified complete zero-cell slice preserves rank/shape and may return its exact empty result; nonempty slice with missing or duplicate required coordinates is integrity/incomplete evidence, not an empty or zero-filled result. Refuse before owned materialization, release private buffers after worker/lease cleanup, and retry only with authoritative same-scope cut coverage or newly authorized selection instead of reusing stale proof.

## Master clause reconciliation R118 M09-056

[Pinned master clause M09-056](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L432-L432) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-056). Reviewed-partial; design only, runtime NotRun.

Bind dtype/version and measurement/precision context with the ordered tensor descriptor, and carry that context into an exact selected slice or derived reducer. An adapter that can reproduce shape and carrier magnitudes but loses declared precision/context cannot claim exact scientific preservation. For dense SDL-TENSOR1 use the admitted exact domain with no automatic Float promotion; introducing sparse fill or rounded reducer requires a separately qualified operation.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-TENSOR1 dense slice candidate: positive-rank pinned descriptor and same-cut logical coordinate coverage must qualify before exact typed results; physical count alone does not suffice. Missing/duplicate cell or unqualified order refuses without implicit sparse fill or partial result. Exit needs exact selected shape/row-major oracle and full provider coverage/cancel evidence under [ sdl tensor1 coordinate coverage and reduction](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md); no general tensor execution readiness.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Share logical type/context via types/schema and scoped descriptor/cut via catalog/core, then consume scoped coverage/cell evidence delivered by the qualified caller. Do not import physical tensor provider, encoding or resource runtime directly from model; their qualification remains in owner. Wrong dtype, incomplete coverage or unverified reorder denies exact slice rather than injecting cell or opening another provider itself.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-TENSOR-ORDER: read shape [3,4] at x[0,3) step 2, y[1,4) step 1. Independent row-major oracle is (0,1),(0,2),(0,3),(2,1),(2,2),(2,3); observed provider values must attach to those exact coordinates. Replacing last coordinate with duplicate (2,2) cannot satisfy same-count completeness; no reweighted reducer/array release, and private leases refund only after owner work drains.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-001 · ExactDenseTensor](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-001)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | L75: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-941E20C557ED0111EE36-813FFB0E44 | 12 | requirement_group |
| REQ-941E20C557ED0111EE36-6D2BA34116 | 17 | requirement_group |
| TEST-941E20C557ED0111EE36-A2E94225D0 | 22 | evidence_group |
| TEST-941E20C557ED0111EE36-E3C1872F0A | 65 | evidence_group |
| TEST-941E20C557ED0111EE36-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: VerifyTensorSelection takes ordered logical coordinates, scoped typed provider reads and pinned lineage; enumerate last axis fastest, checking exact equality to expected coordinates and explicit EOF before returning owned cells or a reducer input. A tiled provider may reorder under qualification only, and duplicates cannot fill missing coordinates. Fixture intended (0,0),(0,1),(1,0),(1,1) rejects a repeated (0,1) replacing (1,0) despite equal count. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check sizes with bounded arithmetic and exact type/CRS; candidate index needs authoritative refine; existing IDs REQ-941E20C557ED0111EE36-813FFB0E44, REQ-941E20C557ED0111EE36-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R127; L100: Share logical type/context via types/schema and scoped descriptor/cut via catalog/core, then consume scoped coverage/cell evidence delivered by the qualified caller. Do not import physical tensor provider, encoding or resource runtime directly from model; their qualification remains in owner. Wrong dtype, incomplete coverage or unverified reorder denies exact slice rather than injecting cell or opening another provider itself.; existing IDs TEST-941E20C557ED0111EE36-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R113; L82: A qualified complete zero-cell slice preserves rank/shape and may return its exact empty result; nonempty slice with missing or duplicate required coordinates is integrity/incomplete evidence, not an empty or zero-filled result. Refuse before owned materialization, release private buffers after worker/lease cleanup, and retry only with authoritative same-scope cut coverage or newly authorized selection instead of reusing stale proof. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R132; L106: V132-TENSOR-ORDER: read shape [3,4] at x[0,3) step 2, y[1,4) step 1. Independent row-major oracle is (0,1),(0,2),(0,3),(2,1),(2,2),(2,3); observed provider values must attach to those exact coordinates. Replacing last coordinate with duplicate (2,2) cannot satisfy same-count completeness; no reweighted reducer/array release, and private leases refund only after owner work drains.; existing IDs TEST-941E20C557ED0111EE36-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-941E20C557ED0111EE36-813FFB0E44, REQ-941E20C557ED0111EE36-6D2BA34116 and existing verification identifiers TEST-941E20C557ED0111EE36-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed dense shape and exact coordinate coverage → ordered logical tensor result. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [shape.contract.md](shape.contract.md).

### Normative behaviour and paired acceptance

**REQ-941E20C557ED0111EE36-R153-01.** MUST validate coordinate identity, not only cell count

**TEST-941E20C557ED0111EE36-R153-01 (NotRun; verifies REQ-941E20C557ED0111EE36-R153-01).** 2×2 cells (0,0),(0,1),(1,0),(1,0) count4, missing (1,1); refuse incomplete dense result. (NotRun).

**REQ-941E20C557ED0111EE36-R153-02.** MUST preserve element type and declared logical ordering

**TEST-941E20C557ED0111EE36-R153-02 (NotRun; verifies REQ-941E20C557ED0111EE36-R153-02).** Integer 2×2 [[1,2],[3,4]] selected full range yields [1,2,3,4] row-major; wrong dtype or permutation without proof refuses. (NotRun).

### Applicability and remaining decisions

Later SDL-TENSOR1 dense slice. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed dense shape and exact coordinate coverage under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [149-sdl-tensor1-slice-profile.md](../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md).

**REQ-941E20C557ED0111EE36-R165-01.** Tensor MUST bind qualified element type, rank/extents and declared layout before privately checking payload cardinality; no implicit transpose, narrowing, densification or layout substitution when resources/compatibility do not fit.

**TEST-941E20C557ED0111EE36-R165-01 (NotRun; verifies REQ-941E20C557ED0111EE36-R165-01).** NotRun: 4 values for [2,2] become valid only under admitted matching layout; changing reserved layout flags or element type returns typed refusal despite equal count.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Bind shape/version, dtype and measurement context to immutable tensor identity. Validate selected values against shape before exposure; do not reinterpret missing dense input as fill. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-941E20C557ED0111EE36-R193-01.** Bind shape/version, dtype and measurement context to immutable tensor identity; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-941E20C557ED0111EE36-R193-01 (NotRun; verifies REQ-941E20C557ED0111EE36-R193-01).** A tensor of shape [2,2] with only three dense cells fails even if fourth is numerically expected zero.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified dense layout/source evidence and reducer semantics.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate exact dense supplied row-major Integer extent and count, enumerate selected original coordinates last-axis-fastest, checked ordinal multiply/add, stage immutable output ordered by coordinate. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Keep source sparse representation and explicit fill identity immutable; lookup returns scalar from qualified fixture without materializing dense tensor. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [dimension.contract.md](dimension.contract.md) · [mod.contract.md](mod.contract.md) · [shape.contract.md](shape.contract.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md) · [lib.contract.md](../lib.contract.md) · [sparsity.contract.md](sparsity.contract.md).

**REQ-941E20C557ED0111EE36-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim. This tensor/tensor role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-941E20C557ED0111EE36-R195-01 (NotRun; verifies REQ-941E20C557ED0111EE36-R195-01).** Dense [2,3] values 0..5 slice [0:2,0:3:2] yields [0,2,3,5] shape [2,2]. Missing fifth value returns no qualified output. Actual verification NotRun. Shape [1000000,1000000] with one explicit entry and sufficient small sparse grant can lookup fill without dense allocation; source completeness fixture explicit, not storage claim. Actual acceptance NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/tensor/tensor.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-COO1-lookup-pure; MODEL-TENSOR1-shape-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-941E20C557ED0111EE36-R196-01.** Preserve exact approved role crates/samueldb-model/src/tensor/tensor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-941E20C557ED0111EE36-R196-01 (NotRun; verifies REQ-941E20C557ED0111EE36-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/tensor/tensor.contract.md membership and scope MODEL-COO1-lookup-pure; MODEL-TENSOR1-shape-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-941E20C557ED0111EE36-R234-01.** Validate exact complete row-major dense typed value count and each owner Integer, last-axis-fastest checked odometer, charged immutable copied output and checked cleanup; separate borrowed sparse lookup delegates without dense materialization. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-941E20C557ED0111EE36-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual dense 0,2,3,5; missing value refuses; arbitrary exact sparse huge shape lookup returns declared fill. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.
