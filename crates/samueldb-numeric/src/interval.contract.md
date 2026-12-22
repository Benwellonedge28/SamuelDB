---
document_id: "SDB-DOC-F718AB88F11026F6F158"
title: "Rust contract: crates/samueldb-numeric/src/interval.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/interval.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/interval.contract.md"
implementation_path: "crates/samueldb-numeric/src/interval.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F718AB88F11026F6F158-F7DBDA700C","REQ-F718AB88F11026F6F158-DBDCF8E3CB","REQ-F718AB88F11026F6F158-R148-01","REQ-F718AB88F11026F6F158-R148-02"]
test_ids: ["TEST-F718AB88F11026F6F158-14F7D18269","TEST-F718AB88F11026F6F158-880BE89DB8","TEST-F718AB88F11026F6F158-A6A0BF138A","TEST-F718AB88F11026F6F158-R148-01","TEST-F718AB88F11026F6F158-R148-02"]
referenced_requirement_ids: ["F44","P001","P002","P099"]
prior_document_sha256: "20b3dfab0e19e69e87210afffb1f82b47977c768a313996439eb52c72cb5b711"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ef3fb7cbb7343ec778c941293627630e40c72a83571bfbd627e6c1d3c58f07a6"
paired_requirement_tests: [{"requirement":"REQ-F718AB88F11026F6F158-R148-01","test":"TEST-F718AB88F11026F6F158-R148-01","status":"NotRun"},{"requirement":"REQ-F718AB88F11026F6F158-R148-02","test":"TEST-F718AB88F11026F6F158-R148-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-numeric/src/interval.rs

**Revision 042 P002:** [Candidate refinement](../../../docs/implementation/212-p002-disjoint-interval-sets.md). Existing authority remains controlling.

**Revision 042 P001:** [Candidate refinement](../../../docs/implementation/211-p001-unbounded-intervals.md). Existing authority remains controlling.

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/190-exact-rational-intervals.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/interval.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Numeric value, source/target context and declared resources → checked exact/rounded result

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use typed unit/precision/representation, checked finite computations and explicit rounding/flags

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue/Inexact/OutOfBudget; no ambient float or unlimited expansion

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject unsupported precision and preserve exact synthetic expected value
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact affine uncertainty envelopes (R072)

First measurement envelope is one finite exact closed interval [lo,hi] containing the measured point. Singleton is valid evidence of a singleton range only; Unknown uncertainty is tagged separately and cannot be encoded as [x,x]. Positive affine slope preserves ordering. Do not infer confidence, independence, distribution or covariance from a closed range.

## Exact arithmetic boundaries and executable counterexamples (R081)

If zero belongs to either nonempty operand and zero is a product extremum, include it even when endpoint-pair checks alone find no included witness; for {0}×(1,2), output {0}. Conversely [0,1)∪(1,2] has a hole at 1 and must refuse one-interval union; the separately requested hull may include 1. Excluded zero at divisor boundary is not silently converted into a finite reciprocal.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-057](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-057), [M39-057](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-057).

Bind both endpoints under one comparable numerical context and validate containment/ordering before construction. For approximate interval arithmetic outward direction needs explicit qualified endpoint rounding; never use nearest rounding to claim containment. Test exact [1,2]+[−3,−1]=[−2,1]; division over an interval containing zero is outside the qualified exact division domain rather than finite arbitrary output.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

IntersectRationalIntervals takes validated canonical endpoints, own finite or separately negotiated unbounded profile, inclusion flags and grant. Choose maximum lower/minimum upper, using logical AND for inclusions when same bound; if reversed or tied with an open side emit the profile's canonical Empty. Fixture [0,2]∩[2,3] yields singleton [2,2], [0,2)∩[2,3] is Empty, and a closed infinity must refuse input rather than get normalized into an open bound.

## Paired interface R092 · N08

[Integration rule N08](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n08) · [Counterpart](../../../crates/samueldb-numeric/src/measurement_context.contract.md).

N08 → crates/samueldb-numeric/src/measurement_context.contract.md. BuildFiniteClosedUncertainty takes point and validated ordered finite exact endpoints with one numerical context. Require lo≤point≤hi and retain both inclusive endpoints; an explicit unknown-uncertainty variant never enters this interval constructor. Fixture point 2 with [1,3] passes, [3,4] refuses, and a singleton cannot be fabricated from absence of uncertainty evidence.

## Implementation acceptance R094-MODEL-11

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified finite exact intervals, (−2,−1]×[2,3) yields (−6,−2] because lower endpoint is unattained and upper attained. Verify tied/zero membership behavior only under its profile; finite division of [1,2] by (0,1] refuses rather than widening to infinity. A separately admitted P001 engine is needed for a valid open-infinite result and no extra endpoint is emitted on failure.

## End-to-end schedule R102-N05-1

[Implementation schedule N05](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n05) · [Step 2](../../../crates/samueldb-types/src/composite.contract.md#end-to-end-schedule-r102-n05-2) · [Step 3](../../../crates/samueldb-numeric/src/digit_count.contract.md#end-to-end-schedule-r102-n05-3). Documentary acceptance only; not executed.

N05 role 1/3 · In optional finite N-INTERVAL1 multiply [−12,−10] by [1,3], yielding exact [−36,−10] with both endpoints attained and canonical rational representation. Stop before validating all comparison products or while budget is exhausted and return no approximate widened interval. A different context or invalid reversed bounds is not normalized into this result.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Qualify finite N-INTERVAL1 multiplication against R102-N05 [−12,−10]×[1,3] with independently enumerated four endpoint products −12,−36,−10,−30. Verify inclusive endpoints [−36,−10], both attained, and exact Rational tag evidence. Control [1,2]÷(0,1] must refuse under finite profile; any implicit unbounded widening, approximate bound, or candidate returned after cancellation blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume exact qualified Rational endpoints, inclusion evidence and explicit finite N-INTERVAL1 versus separately qualified unbounded P001 operation. Check endpoint topology/domain and resource admission before evaluating and normalizing results, then hand exact interval/Empty to the typed caller. An excluded zero divisor endpoint can block finite division; no automatic unbounded promotion, implicit wider hull or numeric comparator authorization.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

The finite interval kernel distinguishes canonical Empty from a nonempty divisor containing zero: validate the invalid nonempty divisor even if the numerator is Empty, and refuse rather than returning Empty as an arithmetic shortcut. A divisor touching excluded zero also cannot produce a finite quotient under N-INTERVAL1 with a nonempty numerator. Drop private endpoint work; only an explicit separately qualified P001 request may seek an unbounded result, never automatic retry.

## Master clause reconciliation R118 M10-057

[Pinned master clause M10-057](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L550-L550) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m10-057). Reviewed-partial; design only, runtime NotRun.

For finite exact intersection select maximum lower/minimum upper, combining ties by endpoint inclusion, not by sampling or representational length. Example [0,1]∩(1,2] normalizes Empty, while [0,1]∩[1,2] is singleton [1,1]. Distinguish Empty result from invalid input interval, and check exact work/flags before transfer. Separate P001 unbounded endpoints do not silently qualify finite interval operations.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later N-INTERVAL1 finite Rational candidate: qualified endpoints and interval exactness are separate from first scalar Rational arithmetic. Missing interval descriptor, containment/bounds proof or supported divisor semantics refuses finite operation without widening, sampling or switching to P001 automatically. Exit needs independently checked closed/open, Empty, product extrema and zero-domain controls under [ exact rational intervals](../../../docs/implementation/190-exact-rational-intervals.md); initial scalar gates remain separate.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use existing resource/error edges and canonical Rational operations for exact finite interval proof and owned result; caller supplies separately qualified P001 versus finite profile rather than consulting a registry/storage dependency from numeric. Missing bound or admitted divisor proof refuses whole value; do not widen, transfer a partial interval, or add a types dependency to infer a replacement context.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-INTERVAL-PRODUCT: finite exact N-INTERVAL1 computes [−2,0)×(−3,1]=[−2,6). Independent exact endpoint oracle has lower −2 attained (−2 times 1), upper 6 unattained (−3 excluded). Record canonical bound/inclusion tuple and grant-close trace; treating all endpoint products as included or producing one bound when interrupted blocks this profile. No unbounded/splitting inference.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-013 · FiniteExactInterval](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-013)
- [TYPE-NUM-014 · UnboundedExactInterval](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-014)
- [TYPE-NUM-015 · ExactDisjointIntervalSet](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-015)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Inputs, outputs and ownership | Review section |
| Ownership | L13: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R129 | Review section |
| Requirements | L18: Behavior and invariants | Review section |
| Invariants | L18: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R110 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L13: Inputs, outputs and ownership | Review section |
| Behaviour | L18: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R088 | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L51: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L23: Failure and safety | Review section |
| Security | L23: Failure and safety | Review section |
| Errors | L23: Failure and safety | Review section |
| Recovery | L83: Failure decisions R113 | Review section |
| Serialization | L115: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L71: Implementation sign-off evidence R104 | Review section |
| Testing | L28: Observable acceptance | Review section |
| Acceptance criteria | L28: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F718AB88F11026F6F158-F7DBDA700C | 18 | requirement_group |
| REQ-F718AB88F11026F6F158-DBDCF8E3CB | 23 | requirement_group |
| TEST-F718AB88F11026F6F158-14F7D18269 | 28 | evidence_group |
| TEST-F718AB88F11026F6F158-880BE89DB8 | 71 | evidence_group |
| TEST-F718AB88F11026F6F158-A6A0BF138A | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional N-INTERVAL1 finite exact Rational intervals; separately qualified P001 for unbounded; admitted endpoints/inclusion flags and operation → Empty or canonical interval/refusal.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [190-exact-rational-intervals.md](../../../docs/implementation/190-exact-rational-intervals.md) · [211-p001-unbounded-intervals.md](../../../docs/implementation/211-p001-unbounded-intervals.md) · [bigrational.contract.md](bigrational.contract.md) · [comparison.contract.md](comparison.contract.md).

### Normative behaviour and paired verification

**REQ-F718AB88F11026F6F158-R148-01.** MUST preserve inclusion semantics using exact endpoint comparisons. Intersection ties require both bound inclusions; product extrema include an attained zero when either nonempty operand contains zero. Validate all endpoints before operation.

**TEST-F718AB88F11026F6F158-R148-01 (NotRun; verifies REQ-F718AB88F11026F6F158-R148-01).** NotRun: intersect (-1,4] with [4,9) -> [4,4]; [-1,4) with [4,9) -> Empty; product (2,3) and [0,0] -> [0,0] even though first endpoints excluded.

**REQ-F718AB88F11026F6F158-R148-02.** MUST validate nonempty divisor containing zero even for Empty numerator. Finite division by excluded-zero endpoint for nonempty numerator refuses under N-INTERVAL1; do not silently widen, split or select P001.

**TEST-F718AB88F11026F6F158-R148-02 (NotRun; verifies REQ-F718AB88F11026F6F158-R148-02).** NotRun: Empty/[−1,1] refuses invalid divisor rather than Empty; [2,3]/(0,1] refuses finite-scope; [2,3]/[2,4] returns [1/2,3/2]. Reject closed infinity in finite profile.

### Applicability and open decisions

Not G1-V. Types own profile and encoding owns canonical Empty/endpoint bytes; no implicit scalar ordering or approximation.

**Open before D4:** Separate finite/unbounded/split capability review and charged extrema/reciprocal oracle required; broader outward-rounded contexts not claimed.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
