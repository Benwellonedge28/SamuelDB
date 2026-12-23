---
document_id: "SDB-DOC-5855264EC6C9AD52C8DA"
title: "Rust contract: crates/samueldb-model/src/tensor/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/tensor/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/tensor/mod.contract.md"
implementation_path: "crates/samueldb-model/src/tensor/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5855264EC6C9AD52C8DA-813FFB0E44","REQ-5855264EC6C9AD52C8DA-6D2BA34116","REQ-5855264EC6C9AD52C8DA-R153-01","REQ-5855264EC6C9AD52C8DA-R153-02","REQ-5855264EC6C9AD52C8DA-R193-01","REQ-5855264EC6C9AD52C8DA-R195-01","REQ-5855264EC6C9AD52C8DA-R196-01","REQ-5855264EC6C9AD52C8DA-R234-01"]
test_ids: ["TEST-5855264EC6C9AD52C8DA-A2E94225D0","TEST-5855264EC6C9AD52C8DA-275DA258E8","TEST-5855264EC6C9AD52C8DA-5A1D7819C5","TEST-5855264EC6C9AD52C8DA-R153-01","TEST-5855264EC6C9AD52C8DA-R153-02","TEST-5855264EC6C9AD52C8DA-R193-01","TEST-5855264EC6C9AD52C8DA-R195-01","TEST-5855264EC6C9AD52C8DA-R196-01","TEST-5855264EC6C9AD52C8DA-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "037d3882df78e8dbf111b444cc6198cfc9c26380a5590bdadff42540eb215af2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c6d14602039d452c01ebbc00f6df87d820dba73c3531927202745e7daea1a548"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5855264EC6C9AD52C8DA-813FFB0E44","REQ-5855264EC6C9AD52C8DA-6D2BA34116"],"dependency":["TEST-5855264EC6C9AD52C8DA-5A1D7819C5"],"verification":["TEST-5855264EC6C9AD52C8DA-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-5855264EC6C9AD52C8DA-R153-01","test":"TEST-5855264EC6C9AD52C8DA-R153-01","status":"NotRun"},{"requirement":"REQ-5855264EC6C9AD52C8DA-R153-02","test":"TEST-5855264EC6C9AD52C8DA-R153-02","status":"NotRun"},{"requirement":"REQ-5855264EC6C9AD52C8DA-R193-01","test":"TEST-5855264EC6C9AD52C8DA-R193-01","status":"NotRun"},{"requirement":"REQ-5855264EC6C9AD52C8DA-R195-01","test":"TEST-5855264EC6C9AD52C8DA-R195-01","status":"NotRun"},{"requirement":"REQ-5855264EC6C9AD52C8DA-R196-01","test":"TEST-5855264EC6C9AD52C8DA-R196-01","status":"NotRun"},{"requirement":"REQ-5855264EC6C9AD52C8DA-R234-01","test":"TEST-5855264EC6C9AD52C8DA-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Selected tensor module roles and dense/sparse profile boundary"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-COO1-lookup-pure: D4 scoped; runtime NotRun","MODEL-TENSOR1-shape-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/tensor/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/tensor/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (dimension, shape, sparsity, tensor), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Sparse reshape by exact ordinal (R077)

Expose distinct qualified reshape with an admitted source revision and target shape proof. This module does not turn SLICE into reinterpretation, alter source storage, or confer execution, placement or catalog authority.

## Scientific axis alignment and lineage (R078)

Negotiate SCI-AXIS1 independently from TENSOR1 and COO-RESHAPE1. A qualified slice or reshape does not imply axis alignment or basis conversion; refuse unknown coordinate context.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SelectTensorReadPort takes immutable tensor descriptor, explicit dense or other qualified operation profile, scoped snapshot and selected logical axes. Verify dtype and representation policy before binding selection/provider; independently verify result coverage and leave layout hints outside logical identity. Fixture a qualified dense SDL-TENSOR1 request refuses sparse implicit-fill substitution even when shape and explicit tiles match, and failed coverage of a required dense cell cannot yield an output filled with zero.

## Paired interface R092 · N05

[Integration rule N05](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n05) · [Counterpart](../../../../crates/samueldb-types/src/array.contract.md).

N05 ← crates/samueldb-types/src/array.contract.md. BindTensorFromQualifiedCarrier requires admitted tensor descriptor, ordered axis semantics and exact logical-to-carrier mapping before exposing reads. Do not infer rank, select a reshape or accept missing coverage from cell count. Fixture six ordered cells without qualified axes refuse scientific tensor adoption; with an approved [2,3] map, index (1,0) refers to ordinal 3, not ordinal 2 as for [3,2].

## Implementation acceptance R097-MODEL-15

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified dense TENSOR1, shape [2,3] and slices [0,2) step 1 and [1,3) step 1 produce sealed shape [2,2] with logical coords (0,1),(0,2),(1,1),(1,2). Missing (1,2) in required provider proof or offering implicit sparse zero cannot yield success. Verify no dropped-axis reinterpretation and drop all staged result/storage pins on rejection.

## End-to-end schedule R100-N07-1

[Implementation schedule N07](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n07) · [Step 2](../../../../crates/samueldb-model/src/tensor/shape.contract.md#end-to-end-schedule-r100-n07-2) · [Step 3](../../../../crates/samueldb-model/src/tensor/sparsity.contract.md#end-to-end-schedule-r100-n07-3). Documentary acceptance only; not executed.

N07 role 1/3 · Admit separately qualified sparse-zero tensor lookup with descriptor shape [2,3], axis IDs x,y and requested logical coordinate (1,2). Do not dispatch qualified dense SDL-TENSOR1 as an implicit-fill engine. Scope denial or missing sparse profile refuses before chunk lookup or claiming coverage.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R100-N07 compare independently declared [2,3] shape, axis IDs x,y and coordinate (1,2) against selected qualified sparse-zero role and admitted generation evidence. Dense SDL-TENSOR1 cannot be used as absent-cell fill engine; disabled sparse role must refuse before chunk lookup, so any hidden dispatch, zero claim without coverage or mixed ownership blocks admission.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Admit dense typed read, sparse lookup or other tensor role separately by pinned descriptor, authorized scope and exact logical axes. Route qualified shape/coverage evidence to model provider seam through caller, never instantiate storage/simulator by importing the façade. Unknown representation or missing profile refuses before tile access; neither a valid shape nor a dense plan qualifies sparse implicit fill.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Qualified dense selection and separately qualified sparse lookup are separate modes; missing required dense cell is not implicit fill, and lack of sparse profile blocks sparse dispatch before chunk access. Drop pending cells and release read resources after worker drain, leaving source unchanged. Retry with exact representation/coverage evidence or explicit supported profile, not auto-selecting a fill provider after failure.

## Master clause reconciliation R120 M08-029

[Pinned master clause M08-029](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L322-L322) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m08-029). Reviewed-partial; design only, runtime NotRun.

A typed tensor descriptor remains distinct from its storage representation: dense logical axes and exact coordinate order are not a proof that provider tiles cover them. For qualified SDL-TENSOR1 bind descriptor/rank/extent and selected range before provider open, prove same-cut required coverage before release and refuse sparse fill offered to dense mode. Descriptor metadata can be inspected under an independently authorized route without admitting numerical tensor operations.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later dense SDL-TENSOR1 bounded logical read gate, distinct from independently qualified sparse representation. Missing pinned descriptor, exact dimensional coverage or release authorization refuses without filling missing cells or shifting axes. Exit with scoped typed shape, authorized complete selected coordinates and negative dense/unsupported-fill controls under [149 sdl tensor1 slice profile](../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) and [150 sdl tensor1 coordinate coverage and reduction](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Expose named logical dense/sparse routes with existing type/schema/catalog/core/error boundaries; the qualified caller supplies physical coverage and release authority. No direct storage, GPU or index provider dependency, and importing model grants no execution. If shape/type/evidence do not match requested mode, refuse before opening the route rather than silently choosing sparse fill or another compute backend.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-TENSOR-DISPATCH: admitted dense SDL-TENSOR1 shape [2,2] requires all coordinates (0,0),(0,1),(1,0),(1,1) for full selection. Independently enumerate order and capture owner reads; if last dense cell has no proof, refuse exact result rather than use sparse-zero qualification. Keep mode/shape/evidence and no retained partially filled output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L87: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R126 | Review section |
| Observability | L59: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5855264EC6C9AD52C8DA-813FFB0E44 | 12 | requirement_group |
| REQ-5855264EC6C9AD52C8DA-6D2BA34116 | 17 | requirement_group |
| TEST-5855264EC6C9AD52C8DA-A2E94225D0 | 22 | evidence_group |
| TEST-5855264EC6C9AD52C8DA-275DA258E8 | 59 | evidence_group |
| TEST-5855264EC6C9AD52C8DA-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R088; L40: SelectTensorReadPort takes immutable tensor descriptor, explicit dense or other qualified operation profile, scoped snapshot and selected logical axes. Verify dtype and representation policy before binding selection/provider; independently verify result coverage and leave layout hints outside logical identity. Fixture a qualified dense SDL-TENSOR1 request refuses sparse implicit-fill substitution even when shape and explicit tiles match, and failed coverage of a required dense cell cannot yield  […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (dimension, shape, sparsity, tensor), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-5855264EC6C9AD52C8DA-813FFB0E44, REQ-5855264EC6C9AD52C8DA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: Expose named logical dense/sparse routes with existing type/schema/catalog/core/error boundaries; the qualified caller supplies physical coverage and release authority. No direct storage, GPU or index provider dependency, and importing model grants no execution. If shape/type/evidence do not match requested mode, refuse before opening the route rather than silently choosing sparse fill or another compute backend.; existing IDs TEST-5855264EC6C9AD52C8DA-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: Qualified dense selection and separately qualified sparse lookup are separate modes; missing required dense cell is not implicit fill, and lack of sparse profile blocks sparse dispatch before chunk access. Drop pending cells and release read resources after worker drain, leaving source unchanged. Retry with exact representation/coverage evidence or explicit supported profile, not auto-selecting a fill provider after failure. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: V134-TENSOR-DISPATCH: admitted dense SDL-TENSOR1 shape [2,2] requires all coordinates (0,0),(0,1),(1,0),(1,1) for full selection. Independently enumerate order and capture owner reads; if last dense cell has no proof, refuse exact result rather than use sparse-zero qualification. Keep mode/shape/evidence and no retained partially filled output.; existing IDs TEST-5855264EC6C9AD52C8DA-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5855264EC6C9AD52C8DA-813FFB0E44, REQ-5855264EC6C9AD52C8DA-6D2BA34116 and existing verification identifiers TEST-5855264EC6C9AD52C8DA-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Tensor facade routes dense logical slice and independently qualified sparse modes. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [149-sdl-tensor1-slice-profile.md](../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [shape.contract.md](shape.contract.md).

### Normative behaviour and paired acceptance

**REQ-5855264EC6C9AD52C8DA-R153-01.** MUST not substitute sparse fill for missing dense data

**TEST-5855264EC6C9AD52C8DA-R153-01 (NotRun; verifies REQ-5855264EC6C9AD52C8DA-R153-01).** Dense 2×2 requested, one coordinate missing; sparse fill=0 available elsewhere cannot complete dense slice. (NotRun).

**REQ-5855264EC6C9AD52C8DA-R153-02.** MUST qualify axis order and selected mode before dispatch

**TEST-5855264EC6C9AD52C8DA-R153-02 (NotRun; verifies REQ-5855264EC6C9AD52C8DA-R153-02).** Valid dense descriptor with reordered axes X,Y→Y,X without admitted mapping refuses; no GPU/provider fallback opened. (NotRun).

### Applicability and remaining decisions

Later SDL-TENSOR1; sparse independent. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish tensor facade routes dense logical slice and independently qualified sparse modes under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose dimension and shape descriptors separately from tensor values and sparse fill semantics. Enabling dense slice must not enable sparse defaults. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-5855264EC6C9AD52C8DA-R193-01.** Expose dimension and shape descriptors separately from tensor values and sparse fill semantics; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-5855264EC6C9AD52C8DA-R193-01 (NotRun; verifies REQ-5855264EC6C9AD52C8DA-R193-01).** Dense descriptor profile imports tensor namespace; sparse-fill query still refuses with no injected zero values.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Selected tensor module roles and dense/sparse profile boundary.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose dense shape/dimension/value only, no sparse fill/reshape or provider access under dense selection. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Separate COO fixture helper from dense values selector and sparse storage provider; expose only shape/coordinate/lookup operation. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [dimension.contract.md](dimension.contract.md) · [shape.contract.md](shape.contract.md) · [tensor.contract.md](tensor.contract.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md) · [lib.contract.md](../lib.contract.md) · [sparsity.contract.md](sparsity.contract.md).

**REQ-5855264EC6C9AD52C8DA-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim. This tensor/mod role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-5855264EC6C9AD52C8DA-R195-01 (NotRun; verifies REQ-5855264EC6C9AD52C8DA-R195-01).** Dense helper creates rank-preserving empty [2,0]; sparse mode cannot be accessed via dense facade. Actual verification NotRun. Selected COO helper resolves supplied explicit/fill cases, no dense materialization or sparse mutation route exposed. Actual acceptance NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/tensor/mod.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-COO1-lookup-pure; MODEL-TENSOR1-shape-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-5855264EC6C9AD52C8DA-R196-01.** Preserve exact approved role crates/samueldb-model/src/tensor/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-5855264EC6C9AD52C8DA-R196-01 (NotRun; verifies REQ-5855264EC6C9AD52C8DA-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/tensor/mod.contract.md membership and scope MODEL-COO1-lookup-pure; MODEL-TENSOR1-shape-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-5855264EC6C9AD52C8DA-R234-01.** Separate isolated dense finite native shape and arbitrary owner-typed sparse COO lookup selectors; no sparse expansion or provider. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-5855264EC6C9AD52C8DA-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual dense slice and sparse fill/explicit independently selected; ordinary graph remains separate. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.
