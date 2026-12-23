---
document_id: "SDB-DOC-837E3DD1D4E21AC7669C"
title: "Rust contract: crates/samueldb-model/src/tensor/shape.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/tensor/shape.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/tensor/shape.contract.md"
implementation_path: "crates/samueldb-model/src/tensor/shape.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-837E3DD1D4E21AC7669C-9E73E878F3","REQ-837E3DD1D4E21AC7669C-53D0C7ED15","REQ-837E3DD1D4E21AC7669C-R153-01","REQ-837E3DD1D4E21AC7669C-R153-02","REQ-837E3DD1D4E21AC7669C-R193-01","REQ-837E3DD1D4E21AC7669C-R195-01","REQ-837E3DD1D4E21AC7669C-R196-01","REQ-837E3DD1D4E21AC7669C-R234-01"]
test_ids: ["TEST-837E3DD1D4E21AC7669C-2B1D6194EB","TEST-837E3DD1D4E21AC7669C-DCB9B47944","TEST-837E3DD1D4E21AC7669C-C887F60636","TEST-837E3DD1D4E21AC7669C-R153-01","TEST-837E3DD1D4E21AC7669C-R153-02","TEST-837E3DD1D4E21AC7669C-R193-01","TEST-837E3DD1D4E21AC7669C-R195-01","TEST-837E3DD1D4E21AC7669C-R196-01","TEST-837E3DD1D4E21AC7669C-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "99f0e5c40ac4bf2152bd7dae704bd5b14b2482f4a51dbdb206c33d37d1e0a084"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3c67fe892e5653dc48fb74fdbcb77a8ee2e6f8307e7bd493915b8ff634e22b02"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-837E3DD1D4E21AC7669C-9E73E878F3","REQ-837E3DD1D4E21AC7669C-53D0C7ED15"],"dependency":["TEST-837E3DD1D4E21AC7669C-C887F60636"],"verification":["TEST-837E3DD1D4E21AC7669C-C887F60636"]}}
paired_requirement_tests: [{"requirement":"REQ-837E3DD1D4E21AC7669C-R153-01","test":"TEST-837E3DD1D4E21AC7669C-R153-01","status":"NotRun"},{"requirement":"REQ-837E3DD1D4E21AC7669C-R153-02","test":"TEST-837E3DD1D4E21AC7669C-R153-02","status":"NotRun"},{"requirement":"REQ-837E3DD1D4E21AC7669C-R193-01","test":"TEST-837E3DD1D4E21AC7669C-R193-01","status":"NotRun"},{"requirement":"REQ-837E3DD1D4E21AC7669C-R195-01","test":"TEST-837E3DD1D4E21AC7669C-R195-01","status":"NotRun"},{"requirement":"REQ-837E3DD1D4E21AC7669C-R196-01","test":"TEST-837E3DD1D4E21AC7669C-R196-01","status":"NotRun"},{"requirement":"REQ-837E3DD1D4E21AC7669C-R234-01","test":"TEST-837E3DD1D4E21AC7669C-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Tensor shape layout, checked host backing and dense qualification"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-COO1-lookup-pure: D4 scoped; runtime NotRun","MODEL-TENSOR1-shape-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/tensor/shape.rs

**SDL-TENSOR1 seam:** SDL-TENSOR1 preserves axis order/rank after slicing. Validate every bound before detecting an empty dimension, and avoid unchecked cardinality products. [Qualification](../../../../docs/implementation/152-sdl-tensor1-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/tensor/shape.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Rank, axis extents, element descriptor and budget → checked element count and layout bounds.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check dimension multiplication before allocation and distinguish scalar rank zero from a zero-length tensor.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject overflow, unsupported layout or inconsistent payload without narrowing dimension or allocating a wrapped size.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rank-zero scalar requires one typed value, an extent-zero fixture permits empty payload, and overflowing extents allocate nothing.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Sparse reshape by exact ordinal (R077)

COO-RESHAPE1 requires equal exact element products with checked arithmetic; rank-zero product is one, any zero axis makes total zero. Require unchanged element/fill semantics. Compute shape proof before coordinate traversal; unequal products refuse, never truncate or pad.

## Scientific axis alignment and lineage (R078)

Require exact coordinate count equal declared extent, a pinned digest and strictly increasing rational coordinates in this first alignable profile. Verify count/order before calculating effects; a zero-length axis has the canonical empty coordinate stream.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-029](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-029), [M08-030](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-030), [M31-008](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-008).

Validate ordered rank and extents with checked cardinality calculation before constructing storage references. Validate every axis and detect a zero extent before multiplying otherwise-large extents. For an admitted empty shape, preserve axis metadata and avoid physical cell allocations; for required nonempty extent an overflow is refusal, not wrap to empty. Fixture dimensions [2,3] and [3,2] have six cells but differing typed shape and address interpretation.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

PlanSliceShape takes the descriptor and one bound slice per axis in exact order; validate every axis, compute exact selected counts, then detect any zero before multiplying other counts. Return rank-preserving shape or resource/shape refusal, not physical offsets. Fixture [0,huge] selected counts preserve both extents and cardinality zero without spuriously overflowing; an invalid second axis still fails.

## Paired interface R089 · N10

[Integration rule N10](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n10) · [Counterpart](../../../../crates/samueldb-model/src/tensor/tensor.contract.md).

N10 → crates/samueldb-model/src/tensor/tensor.contract.md. PlanLogicalSelection(pinnedAxisDescriptor,selectorTuples,grant) verifies all axes, binds ordered extents/axis plans and computes cardinality after detecting legitimate zero extents. Return shape/ordinal witness, not storage coverage. Fixture legal [0,2] stays rank two and has zero cells; absence of first-axis cells cannot mask an out-of-range second-axis selector.

## Implementation acceptance R094-MODEL-25

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

For qualified dense SDL-TENSOR1 shape [3,4] and slices (0,3,2),(1,4,2), verify output shape [2,2], cardinality four and exact coordinate order (0,1),(0,3),(2,1),(2,3), without credentialing physical tile coverage. Using second stop 5 is out of bounds and refuses instead of clamping; release private selection plan scratch and retain no ordered result.

## End-to-end schedule R100-N07-2

[Implementation schedule N07](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n07) · [Step 1](../../../../crates/samueldb-model/src/tensor/mod.contract.md#end-to-end-schedule-r100-n07-1) · [Step 3](../../../../crates/samueldb-model/src/tensor/sparsity.contract.md#end-to-end-schedule-r100-n07-3). Documentary acceptance only; not executed.

N07 role 2/3 · Check coordinate bounds against exact ordered axes: (1,2) is valid and maps to logical row-major ordinal 5 where admitted, not a physical offset. (2,1) is out of bounds, and swapping axis IDs without a qualified alignment refuses. Retain no provider proof from shape validation alone.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-N07 verify pinned [2,3] shape and (1,2) exact row-major ordinal 5 by independent index calculation, with separate acquired layout evidence only where required. (2,1) outside axis x must refuse before storage offset work; same shape with swapped axis identities cannot qualify. Shape count or ordinal being reported as cell availability, sparse fill or physical location without provider proof is a blocker.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Receive validated per-axis bounds, exact dimension order and qualified extent/budget context. Check every axis, detect valid zero extent before multiplying remaining counts, and hand rank-preserving logical shape/ordinal evidence to tensor consumer. This proves no chunk coverage or physical offset; missing context or overflow for a nonempty shape cannot be repaired by truncating, swapping axes or reporting empty.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A legally selected zero axis gives shape-preserving cardinality zero after all axes validate; an invalid selector on a following axis still refuses and nonempty checked product overflow is not empty. Return no logical plan on refusal and release temporary count/scratch. Retry with explicitly valid bounds or sufficient resource and the same authorized axis semantics, not clamped coordinates or hidden reshape.

## Master clause reconciliation R120 M09-051

[Pinned master clause M09-051](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L427-L427) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-051). Reviewed-partial; design only, runtime NotRun.

Represent rank and ordered extents independently of physical addresses and host word size; the admitted operation may impose bounded transport/work without making that a semantic rank ceiling. Compute zero-selected extent before a nonzero product, after validating every axis; an empty [0,3,2] selection preserves rank three whereas a scalar or invalid unknown dimension does not. Use checked host narrowing only for a qualified physical access path.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-TENSOR1 logical shape evidence: validate ordered rank and selectors, checked cardinality and zero-axis handling, distinct from tile proof. Empty valid shape doesn't authorize unknown dimensions, and count parity cannot establish contents; absent proof refuses without clamping. Exit after exact coordinate/capacity and negative-extent controls under [150 sdl tensor1 coordinate coverage and reduction](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Consume authorized typed dimension descriptor and exact selector inputs, using shared types/owner numeric semantics to produce bounded logical cardinality/ordinal evidence. Model must not add direct storage or numeric/runtime edge to turn logical ordinals into physical strides. Missing exact extent/axis proof or invalid selector stops handoff, and empty shape does not certify complete provider coverage.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-TENSOR-COUNT: on qualified [5,7] dense shape, x[1,5) step 2 and y[2,7) step 2 produce counts [2,3] and cardinality six; independent coordinate product is x={1,3}, y={2,4,6}. Record exact selected shape and explicit absence of any storage coverage claim. Under a lower cardinality grant refuse before allocation, not wrap or clamp selected count.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-003 · ExactTensorShape](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-003)
- [TYPE-SCI-005 · COOOrdinalReshapeWitness](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-005)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | L111: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R125 | Review section |
| Observability | L67: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-837E3DD1D4E21AC7669C-9E73E878F3 | 14 | requirement_group |
| REQ-837E3DD1D4E21AC7669C-53D0C7ED15 | 19 | requirement_group |
| TEST-837E3DD1D4E21AC7669C-2B1D6194EB | 24 | evidence_group |
| TEST-837E3DD1D4E21AC7669C-DCB9B47944 | 67 | evidence_group |
| TEST-837E3DD1D4E21AC7669C-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R086; L48: PlanSliceShape takes the descriptor and one bound slice per axis in exact order; validate every axis, compute exact selected counts, then detect any zero before multiplying other counts. Return rank-preserving shape or resource/shape refusal, not physical offsets. Fixture [0,huge] selected counts preserve both extents and cardinality zero without spuriously overflowing; an invalid second axis still fails. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Check dimension multiplication before allocation and distinguish scalar rank zero from a zero-length tensor.; existing IDs REQ-837E3DD1D4E21AC7669C-9E73E878F3, REQ-837E3DD1D4E21AC7669C-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R130; L102: Consume authorized typed dimension descriptor and exact selector inputs, using shared types/owner numeric semantics to produce bounded logical cardinality/ordinal evidence. Model must not add direct storage or numeric/runtime edge to turn logical ordinals into physical strides. Missing exact extent/axis proof or invalid selector stops handoff, and empty shape does not certify complete provider coverage.; existing IDs TEST-837E3DD1D4E21AC7669C-C887F60636 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R114; L84: A legally selected zero axis gives shape-preserving cardinality zero after all axes validate; an invalid selector on a following axis still refuses and nonempty checked product overflow is not empty. Return no logical plan on refusal and release temporary count/scratch. Retry with explicitly valid bounds or sufficient resource and the same authorized axis semantics, not clamped coordinates or hidden reshape. | Review applicability and completeness |
| Acceptance evidence | L104–109, Implementation evidence packet R132; L108: V132-TENSOR-COUNT: on qualified [5,7] dense shape, x[1,5) step 2 and y[2,7) step 2 produce counts [2,3] and cardinality six; independent coordinate product is x={1,3}, y={2,4,6}. Record exact selected shape and explicit absence of any storage coverage claim. Under a lower cardinality grant refuse before allocation, not wrap or clamp selected count.; existing IDs TEST-837E3DD1D4E21AC7669C-C887F60636 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-837E3DD1D4E21AC7669C-9E73E878F3, REQ-837E3DD1D4E21AC7669C-53D0C7ED15 and existing verification identifiers TEST-837E3DD1D4E21AC7669C-C887F60636 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Ordered extents and dtype under budget → exact cardinality and bounds. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [152-sdl-tensor1-fixtures-and-paths.md](../../../../docs/implementation/152-sdl-tensor1-fixtures-and-paths.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [tensor.contract.md](tensor.contract.md).

### Normative behaviour and paired acceptance

**REQ-837E3DD1D4E21AC7669C-R153-01.** MUST distinguish rank-zero scalar from zero-element positive rank

**TEST-837E3DD1D4E21AC7669C-R153-01 (NotRun; verifies REQ-837E3DD1D4E21AC7669C-R153-01).** [] rank0 yields one cell; [0] yields zero; reject two cells for rank0. (NotRun).

**REQ-837E3DD1D4E21AC7669C-R153-02.** MUST check cardinality and finite budget before allocation without narrowing

**TEST-837E3DD1D4E21AC7669C-R153-02 (NotRun; verifies REQ-837E3DD1D4E21AC7669C-R153-02).** Extents [2^80,2^80] under budget 1024 bytes: logical cardinality exact or resource refusal; never wrap to 0 and allocate. (NotRun).

### Applicability and remaining decisions

Later qualified tensor shape. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish ordered extents and dtype under budget under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Derive logical element cardinality from checked extents, keeping rank-zero scalar distinct from positive rank zero extent. Host byte-size check additionally uses qualified element storage and grant before allocation. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [152-sdl-tensor1-fixtures-and-paths.md](../../../../docs/implementation/152-sdl-tensor1-fixtures-and-paths.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md).

**REQ-837E3DD1D4E21AC7669C-R193-01.** Derive logical element cardinality from checked extents, keeping rank-zero scalar distinct from positive rank zero extent; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-837E3DD1D4E21AC7669C-R193-01 (NotRun; verifies REQ-837E3DD1D4E21AC7669C-R193-01).** Rank 0 gives cardinality one; [2,0] gives zero; overflowing host-size shape refuses without buffer allocation.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Tensor shape layout, checked host backing and dense qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compute per-axis count and checked total with explicit zero precheck; scalar rank zero descriptor one member, positive rank with zero any axis empty. Validate every slice axis before product. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

COO scope distinguishes rank zero and positive rank empty axes; no product/host-volume computation needed just validate each axis and coordinate ordering. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [dimension.contract.md](dimension.contract.md) · [mod.contract.md](mod.contract.md) · [tensor.contract.md](tensor.contract.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md) · [lib.contract.md](../lib.contract.md) · [sparsity.contract.md](sparsity.contract.md).

**REQ-837E3DD1D4E21AC7669C-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim. This tensor/shape role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-837E3DD1D4E21AC7669C-R195-01 (NotRun; verifies REQ-837E3DD1D4E21AC7669C-R195-01).** Shape [2,3] slices 0:2 and 0:3:2 yield [2,2]; shape [3,0] cardinality zero; invalid later axis still refuses despite earlier empty. Actual verification NotRun. Rank zero has sole empty tuple; shape [2,0,10] has none; do not allocate 0×volume or wrap product. Actual acceptance NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/tensor/shape.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-COO1-lookup-pure; MODEL-TENSOR1-shape-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-837E3DD1D4E21AC7669C-R196-01.** Preserve exact approved role crates/samueldb-model/src/tensor/shape.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-837E3DD1D4E21AC7669C-R196-01 (NotRun; verifies REQ-837E3DD1D4E21AC7669C-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/tensor/shape.contract.md membership and scope MODEL-COO1-lookup-pure; MODEL-TENSOR1-shape-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-837E3DD1D4E21AC7669C-R234-01.** Validate all dense slice axes before zero-product shortcut; rank zero cardinality one, positive zero extent zero; checked product and native conversion only for admitted retained material. Exact COO shape validates all arbitrary owner Integer coordinates against axis and zero without dense cardinality. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-837E3DD1D4E21AC7669C-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual [2,3] slice counts [2,2]; u128::MAX×0 empty preserves labels; invalid later axis refuses; >128-bit COO axes and out-of-range tuple. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.
