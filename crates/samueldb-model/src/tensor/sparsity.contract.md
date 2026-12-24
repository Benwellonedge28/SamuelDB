---
document_id: "SDB-DOC-8425E7ADE6B90C151616"
title: "Rust contract: crates/samueldb-model/src/tensor/sparsity.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/tensor/sparsity.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/tensor/sparsity.contract.md"
implementation_path: "crates/samueldb-model/src/tensor/sparsity.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8425E7ADE6B90C151616-9E73E878F3","REQ-8425E7ADE6B90C151616-53D0C7ED15","REQ-8425E7ADE6B90C151616-R153-01","REQ-8425E7ADE6B90C151616-R153-02","REQ-8425E7ADE6B90C151616-R165-01","REQ-8425E7ADE6B90C151616-R193-01","REQ-8425E7ADE6B90C151616-R195-01","REQ-8425E7ADE6B90C151616-R196-01","REQ-8425E7ADE6B90C151616-R196-02","REQ-8425E7ADE6B90C151616-R234-01"]
test_ids: ["TEST-8425E7ADE6B90C151616-2B1D6194EB","TEST-8425E7ADE6B90C151616-30DEB9A871","TEST-8425E7ADE6B90C151616-85D3849F55","TEST-8425E7ADE6B90C151616-R153-01","TEST-8425E7ADE6B90C151616-R153-02","TEST-8425E7ADE6B90C151616-R165-01","TEST-8425E7ADE6B90C151616-R193-01","TEST-8425E7ADE6B90C151616-R195-01","TEST-8425E7ADE6B90C151616-R196-01","TEST-8425E7ADE6B90C151616-R196-02","TEST-8425E7ADE6B90C151616-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P039","P099"]
prior_document_sha256: "5e68f98a0d9beaeb7c673707624ed477d4da5676e1006e123c43d0eb9e308881"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "868205248ffda80d9f115e6e484c3355bf4cfc15dbfff2f075c4406b13985455"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-8425E7ADE6B90C151616-9E73E878F3","REQ-8425E7ADE6B90C151616-53D0C7ED15"],"dependency":["TEST-8425E7ADE6B90C151616-85D3849F55"],"verification":["TEST-8425E7ADE6B90C151616-85D3849F55"]}}
paired_requirement_tests: [{"requirement":"REQ-8425E7ADE6B90C151616-R153-01","test":"TEST-8425E7ADE6B90C151616-R153-01","status":"NotRun"},{"requirement":"REQ-8425E7ADE6B90C151616-R153-02","test":"TEST-8425E7ADE6B90C151616-R153-02","status":"NotRun"},{"requirement":"REQ-8425E7ADE6B90C151616-R165-01","test":"TEST-8425E7ADE6B90C151616-R165-01","status":"NotRun"},{"requirement":"REQ-8425E7ADE6B90C151616-R193-01","test":"TEST-8425E7ADE6B90C151616-R193-01","status":"NotRun"},{"requirement":"REQ-8425E7ADE6B90C151616-R195-01","test":"TEST-8425E7ADE6B90C151616-R195-01","status":"NotRun"},{"requirement":"REQ-8425E7ADE6B90C151616-R196-01","test":"TEST-8425E7ADE6B90C151616-R196-01","status":"NotRun"},{"requirement":"REQ-8425E7ADE6B90C151616-R196-02","test":"TEST-8425E7ADE6B90C151616-R196-02","status":"NotRun"},{"requirement":"REQ-8425E7ADE6B90C151616-R234-01","test":"TEST-8425E7ADE6B90C151616-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Sparse fill policy and coverage identity exact profile"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["MODEL-COO1-lookup-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/tensor/sparsity.rs

**Revision 044 P039:** [Candidate refinement](../../../../docs/implementation/255-p039-coo-sparse-tensor.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/tensor/sparsity.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned sparse shape, type/fill profile, checked coordinate, scoped generation coverage and budget → explicit typed value, qualified fill or typed refusal.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate exact shape, coordinate and fill domain, then prove same-generation coverage before inferring absence or fill.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse invalid shape/coordinate, unqualified fill or incomplete coverage rather than inferring zero.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Invalid extent, shape product overflow or wrong space refuses allocation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Sparse reshape by exact ordinal (R077)

Map each stored coordinate to exact row-major mixed-radix ordinal; decode with reverse DivRem in target axes. Zero-total shape has no coordinates; rank zero has exactly ordinal zero with empty tuple. Validate duplicate and out-of-range entries and preserve explicit zero when fill is nonzero. No densification.

## Scientific axis alignment and lineage (R078)

Move ordinal tuple positions through verified permutation, not label hashing. A proven absent covered coordinate retains fill, and explicit zero survives nonzero fill. Missing input chunk is a failure, not absent data.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-051](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-051), [M09-053](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-053), [M39-131](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-131).

A qualified sparse tensor binds ordered rank/axis extents, duplicate coordinate policy, chunk cover and typed fill. Only fully verified omitted cells can convey fill; a missing chunk witness does not. Dense and sparse assembly must agree cellwise on the same admitted target descriptor, including zero-extent axes; no unqualified sparse vector inference.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-031](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-031), [M31-008](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-008).

Keep explicit stored values, qualified implicit fill and unknown/uncovered chunks distinguishable. Check canonical coordinates against logical shape, reject duplicates and validate chunk-generation proof before activating lookup. Fixture a valid absent coordinate in a verified implicit-zero region returns the declared zero, but a missing required chunk or unknown coverage refuses instead of supplying a zero.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ResolveSparseCell takes qualified layout and checked logical coordinate plus sealed coverage proof; return validated explicit cell, authorized declared fill when proven absent, or a typed refusal. A failed or stale page proof is not implicit fill. Fixture known covered absence returns zero under the sparse-zero profile, while a valid but uncovered coordinate returns incomplete/unavailable; dense SDL-TENSOR1 does not inherit the fill behavior.

## Paired interface R090 · A07

[Integration rule A07](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a07) · [Counterpart](../../../../crates/samueldb-model/src/tensor/dimension.contract.md).

A07 ← crates/samueldb-model/src/tensor/dimension.contract.md. ReadCheckedSparseCoordinate takes checked axis witness, qualified sparse descriptor, immutable generation and exact coverage proof. Validate witness shape/order/incarnation before returning explicit value or declared fill for a proven absent coordinate. Fixture admissible (1,2) yields zero only when absence and fill are both qualified; missing required chunk or axis reorder does not substitute zero.

## Implementation acceptance R095-MODEL-22

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

In a qualified sparse-zero representation with sealed complete chunk witness and shape [2,4], validate (1,3) first and accept implicit zero only when exact generation proves it omitted. Expired/missing required chunk evidence at (1,3) refuses instead of returning zero, and (1,4) rejects before provider dispatch; neither case keeps a validated coordinate-value result.

## End-to-end schedule R100-N07-3

[Implementation schedule N07](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n07) · [Step 1](../../../../crates/samueldb-model/src/tensor/mod.contract.md#end-to-end-schedule-r100-n07-1) · [Step 2](../../../../crates/samueldb-model/src/tensor/shape.contract.md#end-to-end-schedule-r100-n07-2). Documentary acceptance only; not executed.

N07 role 3/3 · Using approved sparse generation, exact typed fill zero is returned for (1,2) only if full relevant generation coverage proves that specific coordinate omitted. Inject loss of required chunk proof or an outdated generation witness: no inferred zero and no returned result. Valid sparse lookup performs no repair or dense expansion.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

In approved sparse-zero fixture R100-N07 record ordered descriptor/axes, coordinate (1,2), and verified covering chunk generation. Independently inspect manifest and absent coordinate to justify implicit zero only in the complete generation. Remove required witness or inject same-shaped stale page: expect typed refusal, no retained fill or generation update. Equality by shape or dense count without exact coverage blocks acceptance.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require descriptor-qualified sparse layout/fill, exact checked coordinate and authorized immutable chunk-generation coverage. Verify expected generation and coordinate membership before emitting explicit value or proven omission-based fill to the caller. A missing or stale required chunk is not absence; qualified dense reads remain separate and cannot inherit sparse fill. No direct storage, index repair or numeric approximation hidden in model.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Proven omission inside fully verified authorized same-generation sparse coverage may return declared typed fill, while stale/missing chunk proof refuses cell read and yields no zero by default. On failed proof discard private candidate and block coverage claim; keep actual referenced storage governed by owner pins. Retry must reacquire exact generation coverage, not turn absent proof into Sparse zero or dense scan results unconditionally.

## Master clause reconciliation R119 M09-053

[Pinned master clause M09-053](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L429-L429) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-053). Reviewed-partial; design only, runtime NotRun.

The logical sparse descriptor binds shape, axis order, representation and exact implicit fill. Distinguish explicit stored zero (when representation allows it), omission within verified covering chunk generation and absent/unverified chunk: the first two may return same numeric value but only with distinct coverage evidence. Dense-to-sparse migration needs qualified fill/shape mapping; explicit dense reads cannot inherit a sparse default to repair missing cells.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later separately qualified sparse tensor candidate: logical shape, fill semantics and complete same-generation relevant chunk proof must all match. Unknown or absent required chunks are unavailable, not zero; reject unaudited sparse lookup rather than using dense SDL-TENSOR1 as a fill fallback. Exit with ordered coordinate/duplicate and coverage controls under [M09 tensor and sparse vector](../../../../docs/implementation/master-subdesigns/M09-tensor-and-sparse-vector.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

A qualified sparse descriptor and same-generation coverage proof arrive through the typed model and provider owner's caller boundary. Verify coordinate and meaning of declared fill before returning explicit or omitted value; no direct storage/index repair deployment from model. Missing chunk/witness cannot be interpreted as implicit zero or healed by guessing, and dense scope never borrows sparse absence semantics.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-SPARSE-FILL: explicitly qualified sparse zero descriptor shape [2,5] at pinned generation G, (1,4) absent in a verified complete covering chunk, yields declared typed zero. Remove that chunk witness without changing shape and require no ordinary cell result or fill proof. Include independent coverage-manifest lookup, current scope and read-call trace; qualification does not extend to dense SDL-TENSOR1 or guessing missing coordinates.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-004 · SparseCOOTensor](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-004)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L85: Failure decisions R112 | Review section |
| Serialization | L31: literal candidate | Review context |
| Compatibility | L97: Release qualification relevance R124 | Review section |
| Observability | L73: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8425E7ADE6B90C151616-9E73E878F3 | 14 | requirement_group |
| REQ-8425E7ADE6B90C151616-53D0C7ED15 | 19 | requirement_group |
| TEST-8425E7ADE6B90C151616-2B1D6194EB | 24 | evidence_group |
| TEST-8425E7ADE6B90C151616-30DEB9A871 | 73 | evidence_group |
| TEST-8425E7ADE6B90C151616-85D3849F55 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L50–55, Implementation handoff R086; L54: ResolveSparseCell takes qualified layout and checked logical coordinate plus sealed coverage proof; return validated explicit cell, authorized declared fill when proven absent, or a typed refusal. A failed or stale page proof is not implicit fill. Fixture known covered absence returns zero under the sparse-zero profile, while a valid but uncovered coordinate returns incomplete/unavailable; dense SDL-TENSOR1 does not inherit the fill behavior. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Validate exact shape, coordinate and fill domain, then prove same-generation coverage before inferring absence or fill.; existing IDs REQ-8425E7ADE6B90C151616-9E73E878F3, REQ-8425E7ADE6B90C151616-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R130; L108: A qualified sparse descriptor and same-generation coverage proof arrive through the typed model and provider owner's caller boundary. Verify coordinate and meaning of declared fill before returning explicit or omitted value; no direct storage/index repair deployment from model. Missing chunk/witness cannot be interpreted as implicit zero or healed by guessing, and dense scope never borrows sparse absence semantics.; existing IDs TEST-8425E7ADE6B90C151616-85D3849F55 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R112; L90: Proven omission inside fully verified authorized same-generation sparse coverage may return declared typed fill, while stale/missing chunk proof refuses cell read and yields no zero by default. On failed proof discard private candidate and block coverage claim; keep actual referenced storage governed by owner pins. Retry must reacquire exact generation coverage, not turn absent proof into Sparse zero or dense scan results unconditionally. | Review applicability and completeness |
| Acceptance evidence | L110–115, Implementation evidence packet R132; L114: V132-SPARSE-FILL: explicitly qualified sparse zero descriptor shape [2,5] at pinned generation G, (1,4) absent in a verified complete covering chunk, yields declared typed zero. Remove that chunk witness without changing shape and require no ordinary cell result or fill proof. Include independent coverage-manifest lookup, current scope and read-call trace; qualification does not extend to dense SDL-TENSOR1 or guessing missing coordinates.; existing IDs TEST-8425E7ADE6B90C151616-85D3849F55 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8425E7ADE6B90C151616-9E73E878F3, REQ-8425E7ADE6B90C151616-53D0C7ED15 and existing verification identifiers TEST-8425E7ADE6B90C151616-85D3849F55 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Sparse descriptor, coordinate and same-generation coverage → explicit value or qualified fill. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [M09-tensor-and-sparse-vector.md](../../../../docs/implementation/master-subdesigns/M09-tensor-and-sparse-vector.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [dimension.contract.md](dimension.contract.md).

### Normative behaviour and paired acceptance

**REQ-8425E7ADE6B90C151616-R153-01.** MUST infer fill only from qualified complete coverage

**TEST-8425E7ADE6B90C151616-R153-01 (NotRun; verifies REQ-8425E7ADE6B90C151616-R153-01).** Shape [3,3], fill 2, coordinate(1,1) absent from complete gen5 evidence yields 2; evidence for gen4 cannot substitute. (NotRun).

**REQ-8425E7ADE6B90C151616-R153-02.** MUST reject explicit duplicate coordinate or invalid bounds

**TEST-8425E7ADE6B90C151616-R153-02 (NotRun; verifies REQ-8425E7ADE6B90C151616-R153-02).** Two entries at (0,1) with different values, or (3,0) for extent3, refuse unless separately qualified duplicate semantics; no guessed summation. (NotRun).

### Applicability and remaining decisions

Later separately qualified sparse profile. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish sparse descriptor, coordinate and same-generation coverage under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [149-sdl-tensor1-slice-profile.md](../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md).

**REQ-8425E7ADE6B90C151616-R165-01.** Sparse lookup MUST NOT let duplicate coordinates normalize by last-write order or infer fill absent whole applicable scoped coverage; declared typed fill differs from explicit coordinate value even when numerical payload matches.

**TEST-8425E7ADE6B90C151616-R165-01 (NotRun; verifies REQ-8425E7ADE6B90C151616-R165-01).** NotRun: Under admitted COO profile, duplicate coordinate with values 2 and 7 refuses; exact coordinate with value 0 is explicit, unmatched coordinate returns typed fill only when coverage independently complete.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Only a same-generation closed coordinate-coverage witness authorizes declared fill for an absent sparse entry. Store fill as exact typed value, never presume zero or inherit from older shape. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md).

**REQ-8425E7ADE6B90C151616-R193-01.** Only a same-generation closed coordinate-coverage witness authorizes declared fill for an absent sparse entry; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-8425E7ADE6B90C151616-R193-01 (NotRun; verifies REQ-8425E7ADE6B90C151616-R193-01).** Missing cell with stale-generation extent coverage remains unresolved; same-generation complete absence uses declared fill only.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Sparse fill policy and coverage identity exact profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate complete supplied canonical increasing COO list and exclude explicit value equal exact fill. Binary search exact tuple with checked midpoint; absent qualified tuple yields declared fill only after complete validation. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [255-p039-coo-sparse-tensor.md](../../../../docs/implementation/255-p039-coo-sparse-tensor.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [dimension.contract.md](dimension.contract.md) · [shape.contract.md](shape.contract.md) · [tensor.contract.md](tensor.contract.md) · [mod.contract.md](mod.contract.md).

**REQ-8425E7ADE6B90C151616-R195-01.** This tensor/sparsity role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-8425E7ADE6B90C151616-R195-01 (NotRun; verifies REQ-8425E7ADE6B90C151616-R195-01).** [([0,1],9),([1,2],-1)] fill7: [1,0] returns7, [0,1] returns9, duplicates or stored fill7 reject rather than replace. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/tensor/sparsity.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-COO1-lookup-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8425E7ADE6B90C151616-R196-01.** Preserve exact approved role crates/samueldb-model/src/tensor/sparsity.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8425E7ADE6B90C151616-R196-01 (NotRun; verifies REQ-8425E7ADE6B90C151616-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/tensor/sparsity.contract.md membership and scope MODEL-COO1-lookup-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. model-coo1-lookup-pure -> tests/integration/sparse_views_and_ocr_exports.rs (relative ../../../../tests/integration/sparse_views_and_ocr_exports.rs).

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [sparse_views_and_ocr_exports.contract.md](../../../../tests/integration/sparse_views_and_ocr_exports.contract.md).

**REQ-8425E7ADE6B90C151616-R196-02.** crates/samueldb-model/src/tensor/sparsity.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-8425E7ADE6B90C151616-R196-02 (NotRun; verifies REQ-8425E7ADE6B90C151616-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/sparse_views_and_ocr_exports.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-8425E7ADE6B90C151616-R234-01.** Complete caller-supplied exact canonical increasing COO coordinates, typed value/declared fill equality rejects stored fill; no duplicate tuple, binary lookup returns exact borrowed explicit or fill only after complete validation. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-8425E7ADE6B90C151616-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual explicit9, fill7, duplicate and stored-fill refusal, out-of-shape rejection, >128-bit axes lookup without dense allocation. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.


## Revision 237 — approved fixture-only graph correction

Attach exactly existing tests/integration/sparse_views_and_ocr_exports.rs only as private cfg(test) child under model-coo1-lookup-pure + explicit model-fixture-verification; ordinary graph and public exports unchanged.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
