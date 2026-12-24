---
document_id: "SDB-DOC-D29964F1030ECCDAC596"
title: "Rust contract: crates/samueldb-types/src/array.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/array.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/array.contract.md"
implementation_path: "crates/samueldb-types/src/array.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D29964F1030ECCDAC596-813FFB0E44","REQ-D29964F1030ECCDAC596-6D2BA34116","REQ-D29964F1030ECCDAC596-R148-01","REQ-D29964F1030ECCDAC596-R148-02","REQ-D29964F1030ECCDAC596-R193-01","REQ-D29964F1030ECCDAC596-R195-01","REQ-D29964F1030ECCDAC596-R196-01","REQ-D29964F1030ECCDAC596-R196-02","REQ-D29964F1030ECCDAC596-R235-01","REQ-D29964F1030ECCDAC596-R236-01"]
test_ids: ["TEST-D29964F1030ECCDAC596-A2E94225D0","TEST-D29964F1030ECCDAC596-054E306228","TEST-D29964F1030ECCDAC596-988B5DEC8E","TEST-D29964F1030ECCDAC596-R148-01","TEST-D29964F1030ECCDAC596-R148-02","TEST-D29964F1030ECCDAC596-R193-01","TEST-D29964F1030ECCDAC596-R195-01","TEST-D29964F1030ECCDAC596-R196-01","TEST-D29964F1030ECCDAC596-R196-02","TEST-D29964F1030ECCDAC596-R235-01","TEST-D29964F1030ECCDAC596-R236-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "29e717cb3809be332f8cee80eb1fc8729b114cf74fa51482c4501a723fd353fb"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "780fc73008c99dcf6f852904afca7e78febeb117d2ab5a96b766fc36deca431e"
paired_requirement_tests: [{"requirement":"REQ-D29964F1030ECCDAC596-R148-01","test":"TEST-D29964F1030ECCDAC596-R148-01","status":"NotRun"},{"requirement":"REQ-D29964F1030ECCDAC596-R148-02","test":"TEST-D29964F1030ECCDAC596-R148-02","status":"NotRun"},{"requirement":"REQ-D29964F1030ECCDAC596-R193-01","test":"TEST-D29964F1030ECCDAC596-R193-01","status":"NotRun"},{"requirement":"REQ-D29964F1030ECCDAC596-R195-01","test":"TEST-D29964F1030ECCDAC596-R195-01","status":"NotRun"},{"requirement":"REQ-D29964F1030ECCDAC596-R196-01","test":"TEST-D29964F1030ECCDAC596-R196-01","status":"NotRun"},{"requirement":"REQ-D29964F1030ECCDAC596-R196-02","test":"TEST-D29964F1030ECCDAC596-R196-02","status":"NotRun"},{"requirement":"REQ-D29964F1030ECCDAC596-R235-01","test":"TEST-D29964F1030ECCDAC596-R235-01","status":"NotRun"},{"requirement":"REQ-D29964F1030ECCDAC596-R236-01","test":"TEST-D29964F1030ECCDAC596-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve exact list/array versus tensor shape policy, descriptor and codec registry; zero/rank profile still qualified separately."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun."}
approved_design_scopes: ["COLLECTION-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-types/src/array.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/array.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Element descriptor, bounded ordered items and optional shape policy yield a typed array preserving ordinal identity.

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check declared count/shape and each child type before constructing the value; budget actual elements rather than silently shortening.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Invalid element, count mismatch or excessive length refuses the array, not a partial prefix.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** An array [2,1,2] retains sequence and duplicates, while a string inside an integer array rejects.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

In a qualified array profile, validate rank metadata and checked product of declared axis extents against ordinal element count; an absent shape uses the profile's sequence rules, not tensor inference. Validate each ordinal against the pinned exact element descriptor, and never reorder or deduplicate. Fixture: declared [2,3] with six valid values preserves duplicate ordinals; a seventh item, checked-product overflow or a value at ordinal five with a wrong type yields no admitted array.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-017](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-017), [M08-018](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-018).

Check fixed-array declared cardinality exactly before construction; qualified lists use variable length bounded by resource policy rather than implicit conversion to arrays. Both preserve multiplicity/order and require exact element types. Fixture array length 2 with [x,x] succeeds while [x] rejects; list [x] remains a distinct typed value.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BuildRankedArray takes registered logical array shape, exact typed elements and bounded workspace, validates all dimensions and then counts with zero-before-multiplication semantics where profile allows. Declare axis/ordinal order in validated result, not physical slots. Fixture [0,2] with zero elements stays rank two; [2] supplied as one element or wrong exact payload type rejects no matter how size-compatible padding looks.

## Paired interface R092 · N05

[Integration rule N05](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n05) · [Counterpart](../../../crates/samueldb-model/src/tensor/mod.contract.md).

N05 → crates/samueldb-model/src/tensor/mod.contract.md. BuildOrderedArrayValue takes validated ordered element type, permitted structural count and charged storage; preserve ordinals and descriptor, never infer axes, units or tensor authority. Fixture six exact Integer cells may form a validated sequence, but [2,3] and [3,2] interpretations are not supplied by it.

## Implementation acceptance R096-MODEL-23

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under a separately qualified fixed-length exact Integer array descriptor length 2, ordered values [4,4] are valid and preserve duplicates; [4] refuses rather than filling the missing element or converting to variable list. Exact element identities checked before full-value transfer; scratch for valid first child is released if later child is wrong type.

## End-to-end schedule R098-N08-3

[Implementation schedule N08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n08) · [Step 1](../../../crates/samueldb-model/src/tensor/dimension.contract.md#end-to-end-schedule-r098-n08-1) · [Step 2](../../../crates/samueldb-model/src/tensor/tensor.contract.md#end-to-end-schedule-r098-n08-2). Documentary acceptance only; not executed.

N08 role 3/3 · Build owned result array only when N08 complete typed coordinate-to-cell evidence matches shape [2,2], dtype and ordered ordinals. A partial producer or same four cells with axes x,y swapped cannot substitute for the pinned descriptor. Successful retained array has [11,12,21,22] in designated order and no physics claim; on refusal release temporary assembly without altering captured source.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

At R098-N08 accept complete owned rank-two [2,2] result with ordinal values [11,12,21,22], correct axes and pinned dtype, compared against independent coordinate-to-ordinal enumeration. Swap axes using same rank/count and same unversioned value bytes or interrupt after third cell: require no owned full array. Duplicate cells, hidden reorder and partial array ownership block signoff even if shape length matches.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Before constructing a typed array require registered element descriptor, admitted fixed length or variable-sequence role and effective resource policy from the caller. Validate every element and authorized ordinal/count before transferring immutable ordered value; preserve repeated members. Missing array layout/element domain stops this path, without inferring scientific axes, adopting an implicit numeric fill, or assuming a canonical array wire format exists.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

An eligible fixed-length array of exact declared element type accepts repeated values and preserves ordinal order; a wrong count or late wrong-tag component cannot truncate, pad, infer axes or become a variable list. Reject entire private assembled value and release working reservations. Retry with the complete authorized descriptor and typed entries; independently qualified array/list conversion is a different request.

## Master clause reconciliation R119 M08-017

[Pinned master clause M08-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L307-L307) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m08-017). Reviewed-partial; design only, runtime NotRun.

A qualified fixed array constructor checks exact element count before retaining the array, and checks element identity at each ordinal before exposing any valid prefix. For descriptor length two, [x,x] is valid and distinct from the one-element list [x]. If backing array shape is embedded in scientific metadata, element count alone cannot verify rank, dimension identities or any mutation semantics; unknown shape stops that optional handoff.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later independently qualified structural/tensor array roles: registered exact descriptor and full ordered child shape must qualify; G1-V descriptor-bound row admission never grants arbitrary arrays. Missing shape or wrong dtype refuses without fill, host narrowing or tuple/row fallback. Exit for bounded positive-rank typed slice consumer after exact child count, dtype and coordinate parity under [150 sdl tensor1 coordinate coverage and reduction](../../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md); generic arrays remain separately qualified.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Types may use core/numeric/registry/error, but a validated array remains ordered values; do not depend on model or storage to infer tensor axes/tiles. Caller binds qualified element/extent proof and model separately establishes tensor coordinate/context/coverage. Missing element descriptor or shape validation stops transfer; the upper-layer tensor interpretation must not be repaired by type-layer layout guesses.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-ARRAY-ORDINALS: for separately qualified fixed typed array length three, [7,7,−1] preserves both occurrences of 7 and exact order. Independent fixture compares ordinals and type proofs, not a set of values. A two-cell input or valid third cell under wrong scalar domain refuses entire owned result; retain actual count/results and private assembly cleanup, without inferring tensor axes from cardinality.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-003 · HomogeneousArray](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-003)
- [TYPE-EXT-016 · MatrixView](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-016)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L71: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D29964F1030ECCDAC596-813FFB0E44 | 12 | requirement_group |
| REQ-D29964F1030ECCDAC596-6D2BA34116 | 17 | requirement_group |
| TEST-D29964F1030ECCDAC596-A2E94225D0 | 22 | evidence_group |
| TEST-D29964F1030ECCDAC596-054E306228 | 61 | evidence_group |
| TEST-D29964F1030ECCDAC596-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume a qualified element descriptor, declared fixed extent or separately qualified variable list, ordered typed children, and scoped grant evidence; return one checked owned logical collection or typed refusal. Types owns descriptor/ordinal identity; caller owns model tensor axes and encoding owns physical byte framing.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [M08-composite-and-temporal-types.md](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [value.contract.md](value.contract.md) · [validation.contract.md](validation.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

### Normative behaviour and paired verification

**REQ-D29964F1030ECCDAC596-R148-01.** MUST validate declared fixed extent and every exact element domain before transferring the array; order and duplicates persist; no implicit array/list, tensor or numeric conversion.

**TEST-D29964F1030ECCDAC596-R148-01 (NotRun; verifies REQ-D29964F1030ECCDAC596-R148-01).** In a separately qualified fixed Integer array of length 4, [3,-2,3,0] retains ordinals 0..3; length 3 or Decimal(0) in position 3 refuses before output; independent fixture checks transferred children count and exact sequence.

**REQ-D29964F1030ECCDAC596-R148-02.** MUST check effective extent, work, retained state and nesting against admitted evidence before allocation or incremental acquisition; late child failure/cancellation releases only privately staged children and never transfers a prefix.

**TEST-D29964F1030ECCDAC596-R148-02 (NotRun; verifies REQ-D29964F1030ECCDAC596-R148-02).** Grant exactly three child slots against a four-element array; inject exhaustion and cancellation on final child. No completed array or private retained hold remains; compare prior accounting and child ownership separately.

### Applicability and open decisions

General array/list and tensor are optional, not enabled by G1-V full-row Sequence; no storage/durable authority or comparator assignment; inherit resource admission and exact descriptor policies.

**Open before D4:** Qualified shape/extent representation, checked traversal implementation and separate wider codec/profile proof remain open.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

For fixed shape, validate extents and element descriptor first, scan for any zero extent once all metadata is validated; if any, logical product is zero without multiplying potentially huge nonzero factors. Otherwise compute product with checked arithmetic (rank policy independently selected), compare declared item count before child allocation. A zero extent implies zero logical slots; no fabricated elements. If shape not required, independently admitted list semantics use exact ordered count and each typed element. Validate and charge each child; publish array only after complete count/shape and all ownership transfers. Neither a finite host usize nor grant is a semantic dimension cap.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-D29964F1030ECCDAC596-R193-01.** Array construction MUST reject count/shape mismatch before publication and preserve ordinal identity independently of storage layout.

**TEST-D29964F1030ECCDAC596-R193-01 (NotRun; verifies REQ-D29964F1030ECCDAC596-R193-01).** Qualified shape [2,3] requires six elements; five or seven refuses. For [2,0,3] with qualified zero-extent support, no elements allowed; shape metadata distinguishes it from [0,6]. A final-child type mismatch retires all private staging. Under a separately qualified zero-extent shape descriptor, checked shape [2^40,2^40,0] with zero elements does not require intermediate product 2^80 or allocation; charge metadata independently.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve exact list/array versus tensor shape policy, descriptor and codec registry; zero/rank profile still qualified separately..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

COLLECTION-LOCAL1 common private scalar descriptor/admission and custody is defined in Types owner contract. Array/List carrier = ordered complete Vec<Value> with descriptor and private shape variant List or Array(Vec<BigInt> extents). For qualified fixed array shape, all extents exact nonnegative; rank≥1 in this local cell; zero allowed, detect after validating all metadata before product. Otherwise compute exact BigInt product under checked limb grant and compare with supplied exact input count before host slot conversion/reserve. List uses exact input count, no shape claim. Row-major ordinal order flat, bounds index i≥0 and i<count under checked native conversion; no tensor reshape/transpose/broadcast, no implicit scalar. Constructors accept one borrowed admitted complete slice and own distinct copies only on full success; immutable indexed read returns borrowed validated Value tied to carrier lifetime. For explicit copied read charge separately. No semantic cap; finite source extent and measured vector/child capacity bound only. Charge shape metadata and each child plus peak staging.

Use existing native x86_64-unknown-linux-gnu and edition2021, default-off g1-v Types baseline 9 roles (lib, optional, record, scalar, type_descriptor, type_id, type_version, validation, value) plus only declared optional leaves. Types→Core, Numeric, Registry, Error; Core→Error, Resource, Registry; Registry→Error, Resource; Numeric→Resource, Error; Resource→Error; Error→none. All dependencies existing g1-v defaults off, including Numeric's exact 13 roles, Core 11, Registry 7 (discovery excluded), Resource 8 (priority excluded), Error 7. No direct Types→Resource edge: original resource-owned capabilities via Core narrow re-export. No dev/build/proc-macro/external edges, new source, actual manifest change or target. Private same-leaf unit fixtures, no public Value enum extension. Candidate selectors mutually exclusive and off by default. Actual graph/runtime NotRun.

The local typed operation uses the currently admitted RequestGrant and existing G1vError/resource owners. Validate controlling scope/profile and current clock/stop/grant in the documented native priority before inspecting admitted payload; return only the disposition reached on charged observations. Proved malformed domain uses InvalidValue; unsupported selected operation/profile Unsupported; exact scalar nontermination/inexact as existing; a missed inspection or allocation/work hold is ResourceExhausted, never a guessed semantic result. Native checked counters and fallible Vec/limb backing use exact measured capacity with original RetainedTicket and ChargedBuffer; every independently retained copy has its own held charge. Keep all intermediates and outputs private; peak accounting includes simultaneous live backing, checked before each acquisition. Dispose scratch before refund and retain unresolved custody if disposal unconfirmed. Hold no effectful locks across compute or cleanup; final local transfer rechecks admission and stop, transfers one complete owned result, with no partial publication or inference of database commit. Do not use native float, hidden allocation, infallible allocating Clone, unchecked code, fixed mathematical limits, or provider callbacks. No persistent/external format selected.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [value.contract.md](value.contract.md) · [scalar.contract.md](scalar.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [composite.contract.md](composite.contract.md) · [map.contract.md](map.contract.md).

**REQ-D29964F1030ECCDAC596-R195-01.** Private array/list MUST preserve metadata and exact ordinal identity, validate zero/nonzero shape product and copy all children before retaining collection.

**TEST-D29964F1030ECCDAC596-R195-01 (NotRun; verifies REQ-D29964F1030ECCDAC596-R195-01).** CL01: [2,3] six Int values indexed 0..5; five values invalid. [2^40,2^40,0] no slots and retained shape witness, metadata charged. Failure on last child returns no array. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-types/src/array.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): COLLECTION-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D29964F1030ECCDAC596-R196-01.** Preserve exact approved role crates/samueldb-types/src/array.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D29964F1030ECCDAC596-R196-01 (NotRun; verifies REQ-D29964F1030ECCDAC596-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-types/src/array.contract.md membership and scope COLLECTION-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Own Doc1 homogeneous Seq child list and ordinal accessor. Count derived from complete measured backing after construction, compare arbitrary nonnegative exact index to length before checked usize access, no string-to-index conversion. Every child exact declared descriptor.

DOC1-TYPED proposed default-off Types selector doc1-typed, implies existing g1-v in Types and selects exactly baseline 9 (lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value) plus array,map,composite. All other optional Types siblings excluded; no collection-local1 co-selection. Existing direct normal Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; dependency selectors g1-v defaults off, existing native x86_64-unknown-linux-gnu edition2021. 12 Types + 46 inherited dependency roles =58 exact source roles. Scope exposes only descriptor-qualified DocDescriptor, DocValue and immutable borrowed DocDescView/DocView (semantic names), distinct from baseline closed Value; Model can select exact doc1-typed dependency and own path operations, cannot activate generic public Value, CV1, persistence, schema DDL or provider. No actual source/build/manifest, no runtime test.

Exact grant uses original RequestGrant/RetainedTicket/ChargedBuffer via Core narrow reexport, not direct Types→Resource. Construct under admitted owner scope/profile and descriptor edition. Check current authority/stop/grant before charged inspection; no semantic verdict on uninspected payload. Backing is native checked fallible measured Vec capacity, each independently retained key/leaf/child record charged; preserve charge through complete output transfer. Owned copy requires fresh admission, not allocating Clone. Atomic local construction and transfer; no public partial DocValue, no recursive destructor or unbounded native stack. Dispose private failed arena/child backing before refund; retain unresolved cleanup custody. Scope has arbitrary logical depth/count within actual granted work/host limits, no hardcoded semantic maxima. Serialization N/A local borrowed typed document: public nested codec, storage and external descriptor registry held.

Carrier: DocDescriptor separate immutable arena of descriptor nodes (each has nullable bool, kind Scalar with existing exact scalar descriptor | Object, declared ordered list of distinct checked Text member keys, each child descriptor index and optional flag | Seq with one homogeneous child descriptor index). Object names exact raw UTF8 bytes, canonical member order ascending byte comparison, no name normalization. Descriptor node IDs internal native indices, all child indices < parent index in admitted complete postorder input, root last and every node reachable, no cycles/dangling references; sharing same descriptor subtree allowed because immutable; validate every node and required scalar role using existing owner. Scope/version identity exact, no global ID/format assignment.

DocValue immutable arena separate from descriptor, root last, flat node array with child indices < parent index and exact descriptor node attachment. Value nodes Null (only if descriptor nullable), Scalar(existing immutable exact G1-V Value variant except Null), Object (ordered unique exact Text member key + child index from declared member, no undeclared field), Sequence (ordered child indices of same declared homogeneous child descriptor). Missing is absence of a declared optional member, not node; required member absent invalid. No sharing of actual value nodes within tree; each nonroot index has exactly one incoming parent occurrence, every node reachable, no dangling/cycle. This is tree value semantics with flat arena; descriptor may reuse child descriptors, value children own independent charged copies. Validate complete spans in postorder, recording parent occurrence counts under checked allocated scratch; descriptor-linked type match, scalar validation, optional/required/null checks, declared membership and child type complete before transfer. Objects sort keys by raw UTF8 with charged stable insertion, reject duplicates; sequence retains exact ordinal, not shape conversion. Use flat charged Vec<Node>, Object and Sequence children in their own charged backing; scalar bytes/numeric buffers retain own existing ticket. Drop traverses flat ownership, no recursive value destructor. No source structure mutation.

Accessors: DocDescView.kind/nullable, member_decl(&CheckedText)→Option<MemberDecl {optional,bool child:DocDescView}> only for Object, and seq_child→DocDescView only for Seq; invalid kind typed refusal, undeclared name None but Model treats unknown descriptor per profile, not observed Missing. DocView.state→Null|Scalar(&Value)|Object|Seq; descriptor() exact DocDescView, member(&CheckedText)→Result<Missing|Present(DocView)> only declared exact member on present Object, Missing only when declared optional absent; seq_len returns exact nonnegative count from measured arena using checked u64 on target and exposes no internal index; seq_index(&BigInt canonical nonnegative) compares exact against length before native conversion, returns Missing when >=length else borrowed Present(DocView). Null data never returned as Missing here, wrong container refuses, required absence constructor invalid. Accessors are checked borrowed non-authorizing views, tied to original carrier lifetime. Model ensures prefix/object authorization before any allowlisted accessor, owns Null/Missing descent semantics, typed Member/Index steps and public result release. Scope proof, not key/name string, grants access. Complete clone_owned(&DocValue,admitted grant) creates new independent payload and arena by charged postorder scan preserving witness/attachment/shape, no uncharged copies. Complete constructor also accepts newly assembled private tree input with explicit matching existing descriptor, so a separately authorized Model replacement stage can use it; this does not itself design patch/update effects or permit a write.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [value.contract.md](value.contract.md) · [map.contract.md](map.contract.md) · [composite.contract.md](composite.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

**REQ-D29964F1030ECCDAC596-R196-02.** Document Sequence MUST preserve exact ordinal and homogeneous child descriptor, distinguish out-of-range Missing from wrong type or prohibited caller scope.

**TEST-D29964F1030ECCDAC596-R196-02 (NotRun; verifies REQ-D29964F1030ECCDAC596-R196-02).** DTA01 Seq(Integer)[1,2] index0 returns 1; index2 and 2^128 Missing after exact bound compare; negative invalid, Text index not accepted; foreign descriptor child invalid. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R235 actual selected local owner integration

Implement private Array/List with scalar descriptor, charged exact ordered shape metadata and copied immutable Values. Validate all extent signs before detecting zero, then exact arbitrary-width product versus actual count where nonzero, and exact native ordinal conversion only after comparison. Full child validation precedes copied backing, and cancellation/late failure settles partial shape/value owners. Isolated CL01 fixture checks [2,3], count mismatch, zero extent [2^40,2^40,0], List and late-stop refusal under original owner grant. No public array type/codec. Scratch test fixture requires an independently approved Core factory before ordinary unit attachment; no delivered new edge.

REQ-D29964F1030ECCDAC596-R235-01 / TEST-D29964F1030ECCDAC596-R235-01 — runtime observation remains separate from this contract.


## R236 actual selected owner integration

DOC1-TYPED shares this registered source but does not select flat COLLECTION-LOCAL1 implementation. Exact nonnegative Integer Index validation precedes borrowed sequence descriptor access; compare against measured actual sequence length using existing arbitrary precision Numeric comparator before native ordinal conversion. Out-of-range nonnegative yields Missing to the owner view, negative invalid, no truncated/wrapped native index. Descriptor-only validation is available even when value ancestry is absent. No array reshape, generic indexing or public raw ordinal. External fixture validates negative and 2^64 index plus first exact ordinal and complete missing/refusal behavior.

REQ-D29964F1030ECCDAC596-R236-01 / TEST-D29964F1030ECCDAC596-R236-01 — runtime observation remains separate from this contract.
