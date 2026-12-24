---
document_id: "SDB-DOC-F9EB5FFFEAC5D8CA96FB"
title: "Rust contract: crates/samueldb-numeric/src/bigdecimal.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/bigdecimal.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/bigdecimal.contract.md"
implementation_path: "crates/samueldb-numeric/src/bigdecimal.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F9EB5FFFEAC5D8CA96FB-9E73E878F3","REQ-F9EB5FFFEAC5D8CA96FB-53D0C7ED15","REQ-F9EB5FFFEAC5D8CA96FB-R148-01","REQ-F9EB5FFFEAC5D8CA96FB-R148-02","REQ-F9EB5FFFEAC5D8CA96FB-R158-01","REQ-F9EB5FFFEAC5D8CA96FB-R171-01","REQ-F9EB5FFFEAC5D8CA96FB-R172-01","REQ-F9EB5FFFEAC5D8CA96FB-R216-01","REQ-F9EB5FFFEAC5D8CA96FB-R229-01","REQ-F9EB5FFFEAC5D8CA96FB-R232-01"]
test_ids: ["TEST-F9EB5FFFEAC5D8CA96FB-2B1D6194EB","TEST-F9EB5FFFEAC5D8CA96FB-48C4A42302","TEST-F9EB5FFFEAC5D8CA96FB-B707C7B799","TEST-F9EB5FFFEAC5D8CA96FB-R148-01","TEST-F9EB5FFFEAC5D8CA96FB-R148-02","TEST-F9EB5FFFEAC5D8CA96FB-R158-01","TEST-F9EB5FFFEAC5D8CA96FB-R171-01","TEST-F9EB5FFFEAC5D8CA96FB-R172-01","TEST-F9EB5FFFEAC5D8CA96FB-R216-01","TEST-F9EB5FFFEAC5D8CA96FB-R229-01","TEST-F9EB5FFFEAC5D8CA96FB-R232-01"]
referenced_requirement_ids: ["F06","P099"]
prior_document_sha256: "c7dbae0b1bbe75f9870a2e48b7ba05237af5b8acebfb47b926f162bf97c54364"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0c33839d20ea87afad75a1ae81ea458636876ddfd64f73340591cfb154eaacfa"
paired_requirement_tests: [{"requirement":"REQ-F9EB5FFFEAC5D8CA96FB-R148-01","test":"TEST-F9EB5FFFEAC5D8CA96FB-R148-01","status":"NotRun"},{"requirement":"REQ-F9EB5FFFEAC5D8CA96FB-R148-02","test":"TEST-F9EB5FFFEAC5D8CA96FB-R148-02","status":"NotRun"},{"requirement":"REQ-F9EB5FFFEAC5D8CA96FB-R158-01","test":"TEST-F9EB5FFFEAC5D8CA96FB-R158-01","status":"NotRun"},{"requirement":"REQ-F9EB5FFFEAC5D8CA96FB-R171-01","test":"TEST-F9EB5FFFEAC5D8CA96FB-R171-01","status":"NotRun"},{"requirement":"REQ-F9EB5FFFEAC5D8CA96FB-R172-01","test":"TEST-F9EB5FFFEAC5D8CA96FB-R172-01","status":"NotRun"},{"requirement":"REQ-F9EB5FFFEAC5D8CA96FB-R216-01","test":"TEST-F9EB5FFFEAC5D8CA96FB-R216-01","status":"NotRun"},{"requirement":"REQ-F9EB5FFFEAC5D8CA96FB-R229-01","test":"TEST-F9EB5FFFEAC5D8CA96FB-R229-01","status":"NotRun"},{"requirement":"REQ-F9EB5FFFEAC5D8CA96FB-R232-01","test":"TEST-F9EB5FFFEAC5D8CA96FB-R232-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-numeric/src/bigdecimal.rs

**G1-V seam:** G1-V comparison uses the adjusted leading exponent and a bounded virtual suffix; exponent distance can refuse addition without invalidating comparison of the same inputs. [Profile contract](../../../docs/implementation/86-g1v-exact-numeric-kernels.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/bigdecimal.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F06](../../../docs/implementation/features/F06.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A signed coefficient and wide base-10 exponent yield a normalized decimal, separate from display scale.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Remove trailing powers of ten, canonicalize zero, and compare sparse magnitudes using virtual trailing zeros instead of materializing exponent shifts.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unrepresentable requested alignment/output under budget returns resource refusal, while 1/3 in an exact decimal division returns NonTerminating.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** 12.30 and 12.3 have equal normalized values while scale 2 displays 12.30 and 1/8 divides exactly to 0.125.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V exact decimal construction (R060)

Admitted typed finite decimal is signed arbitrary-width coefficient times 10 to a signed arbitrary-width exponent. Constructor removes factors of ten, adjusting exponent, and stores zero only as coefficient/exponent zero. Requested presentation scale is independent optional metadata, not part of canonical equality or CV1 value; it cannot be reconstructed from normalized bytes alone. 12.3450 with admitted display scale 4 is coefficient 12345, exponent −3 and scale metadata 4. Its strict decode is not a normalizing constructor and rejects a redundant factor or alternate zero. Budget checks before expansion remain mandatory.

## Canonical exact numeric text and casts (R071)

Canonical text emits normalized coefficient and signed exponent, including for enormous positive exponent; no decimal zero padding or change of exponent to mirror presentation scale. Zero emits 0e0 independent of user display scale. Typed exact-text-only APIs do not accept 120e-2 as canonical for 12e-1; import normalization is another capability.

## Exact arithmetic boundaries and executable counterexamples (R081)

For equal adjusted leading exponents, compare coefficient digit streams with virtual zeros only to the longer coefficient length. Ordering −123×10^−2 below −12×10^−1 reverses positive magnitude comparison. A value with a huge sparse exponent must not allocate a power-of-ten expansion for comparison; an operation that truly requires charged expansion may independently refuse.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-019](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-019), [M10-020](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-020), [M10-022](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-022), [M10-024](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-024), [M10-027](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-027), [M39-052](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-052), [M40-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-005), [M40-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-010).

Use arbitrary coefficient and arbitrary signed base-10 exponent, strip coefficient factors of ten and put zero at exponent zero; declared scale remains metadata. Exact addition aligns terms only within checked growth budget, and comparison compares sign/magnitude without forcing large exponent expansion where a bounded proof suffices. Fixture 12.3450 and 12.345 share canonical value but preserve independent display declarations; a tiny positive Decimal is not rounded into zero by a default context.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AlignAndAddDecimal takes two normalized coefficient/exponent pairs and an operation grant. If a coefficient is zero, reuse the other's mathematical value under owned retention without exponent alignment. Otherwise compute exact exponent difference, reserve digit/limb growth before bounded host conversion, scale only the operand with greater exponent, add, then strip coefficient factors of ten and adjust exponent. Fixture 999×10^-2 plus 1×10^-2 gives (1,1); same-sign inputs separated by unqualified huge exponent distance refuse before constructing a power.

## Paired interface R090 · A02

[Integration rule A02](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a02) · [Counterpart](../../../crates/samueldb-encoding/src/canonical.contract.md).

A02 → crates/samueldb-encoding/src/canonical.contract.md. FreezeDecimalPair(coefficient,signedExponent,grant) performs checked common-factor normalization before transferring the owned mathematical pair, with no display-scale authority. Fixture (1230,−2) gives (123,−1) and supplied zero gives (0,0); insufficient work cannot publish an unreduced pair for a strict encoder.

## Implementation acceptance R094-MODEL-04

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Test exact aligned addition with signs and trailing-digit cancellation: Decimal(1001,−3)+Decimal(−1,−3)=Decimal(1,0), retaining no rounded or presentation metadata. In a case requiring unqualified coefficient expansion under grant, produce ResourceExhausted before allocating padded digits, while exact descriptor comparison remains separately testable. No zero or partial Decimal on either failure.

## End-to-end schedule R099-N02-1

[Implementation schedule N02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n02) · [Step 2](../../../crates/samueldb-numeric/src/comparison.contract.md#end-to-end-schedule-r099-n02-2) · [Step 3](../../../crates/samueldb-encoding/src/canonical.contract.md#end-to-end-schedule-r099-n02-3). Documentary acceptance only; not executed.

N02 role 1/3 · Freeze two exact normalized Decimals A=(−125,7) and B=(−13,8) as immutable charged operands, preserving separate coefficient and exponent; neither has display-scale authority. Require exact sign and pair normalization before comparison. Interrupted admission must not create a partial comparison candidate from A alone.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Bind the exact qualified numeric build and profile to independently evaluated R099-N02 input triples: A=(−125,7) and B=(−13,8) each have adjusted exponent 9, and A>B. Collect separately observed ordering and work-ledger evidence that comparison allocated no exponent-aligned Decimal carrier. Under budget loss before virtual-digit completion, no comparison is transferred and staged scratch returns to baseline; accidental Equal or rounded fallback blocks.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Admit coefficient and arbitrary signed exponent as canonical Integers, pin exact context and reserve growth, then normalize both as one Decimal result for typed callers. Numeric value excludes schema/display scale and the engine does not own row metadata; an explicit presentation layer may preserve separately authorized scale. Missing exact context, unsupported expansion or unavailable normalization work must not authorize an implicit rounding provider or partial pair.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A verified nonzero coefficient may be normalized by removing factors of ten under exact mathematical rules, while strict decoding refuses the same unfolded pair as a wire identity. Alignment work that exceeds the current grant returns no constructed arithmetic value rather than classifying the pair as an invalid Decimal. Discard candidate powers and coefficients without changing originals; fresh charged exact operation or separately admitted import is required, not implicit rounding.

## Master clause reconciliation R117 M10-021

[Pinned master clause M10-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L496-L496) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m10-021). Reviewed-partial; design only, runtime NotRun.

Make the scale/exponent distinction explicit at both ingress and result: arithmetic uses signed arbitrary-width exponent E, not a host-width display count; an admitted signed arithmetic scale S adapter supplies E=−S with exact sign inversion. Normalize coefficient and exponent under grant before typed handoff. Fixture S=−2 and coefficient 12 means 1200, canonical (12,2), while optional display metadata cannot alter the typed comparator. A failed host conversion for presentation is not a failed exact Decimal value.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: typed Decimal cells and exact kernel checks depend on normalized coefficient and arbitrary signed exponent under charge. Missing exact arithmetic/normalization or inferred display scale blocks the Decimal-bearing first slice; do not substitute Float or fixed machine scale. Exit with exact arithmetic and typed canonical proof, including exponent-distance/resource refusal and separate presentation metadata, under [g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Numeric may receive bounded work through resource/error and complete its own exact coefficient/exponent arithmetic. It must not read schema/catalog to infer precision or significant trailing zeros; the scoped caller supplies any explicit context, and authorized presentation metadata is an upper-layer concern. Missing exact alignment/normalization or unqualified rounding denies the requested operation, not a fallback Float or fixed scale.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-DEC-CARRY: Decimal(+999,−2)+Decimal(1,−2) gives normalized Decimal(1,1); independent exact fixed-rational sum is 10. Capture normalized typed pair and lack of inferred display metadata. For an admitted tiny/huge exponent difference beyond work grant, observe refusal before creating alignment powers and independently check same-input comparison can still qualify when comparability fits its own grant.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-009

**Decimal normalize wide exponent.**

- **Input and exact expected result:** Normalize coefficient -125000 and exponent 2^80-3; strip three decimal factors to (-125,2^80).
- **Scope, failure and reviewer evidence:** Reserve exact exponent arithmetic without host-width conversion; insufficient grant leaves original coefficient/exponent unchanged.

### LN-NUM-010

**Decimal zero exponent discard.**

- **Input and exact expected result:** Normalize (0,-2^160); canonical output is (0,0) without power expansion.
- **Scope, failure and reviewer evidence:** Scope and typed admission precede the zero shortcut; reviewer compares zero pair and lack of exponent-driven allocation.

### LN-NUM-013

**Decimal alignment cancel.**

- **Input and exact expected result:** At E=2^90 add (25,E) and (-251,E-1); align by distance 1 to compute (-1,E-1).
- **Scope, failure and reviewer evidence:** Grant for a one-place expansion supports operation regardless of huge absolute exponent; refusal releases intermediate alignment span.

### LN-NUM-014

**Decimal alignment refusal.**

- **Input and exact expected result:** Add (1,2^100) and (1,0) under policy explicitly insufficient for the alignment span; exact mathematical sum differs from greater operand by 1.
- **Scope, failure and reviewer evidence:** Return ResourceExhausted with no rounded replacement; an independently granted compare can still order the same inputs.

### LN-NUM-015

**Decimal product no alignment.**

- **Input and exact expected result:** Multiply (125,2^100) by (8,-2^100); coefficient 1000 becomes 1 and exponent 3 after normalization.
- **Scope, failure and reviewer evidence:** Budget coefficient work and signed exponent sum, not absolute expanded values; record exact pair and scratch closure.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-004 · Decimal](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-004)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L3: literal candidate | Review context |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L83: Failure decisions R115 | Review section |
| Serialization | L31: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L71: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F9EB5FFFEAC5D8CA96FB-9E73E878F3 | 14 | requirement_group |
| REQ-F9EB5FFFEAC5D8CA96FB-53D0C7ED15 | 19 | requirement_group |
| TEST-F9EB5FFFEAC5D8CA96FB-2B1D6194EB | 24 | evidence_group |
| TEST-F9EB5FFFEAC5D8CA96FB-48C4A42302 | 71 | evidence_group |
| TEST-F9EB5FFFEAC5D8CA96FB-B707C7B799 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Normalized signed arbitrary-width coefficient c and exponent e encode exact c*10^e; scale metadata, if explicitly requested and authorized, travels separately.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [comparison.contract.md](comparison.contract.md) · [digit_count.contract.md](digit_count.contract.md) · [conversion.contract.md](conversion.contract.md) · [rounding.contract.md](rounding.contract.md).

### Normative behaviour and paired verification

**REQ-F9EB5FFFEAC5D8CA96FB-R148-01.** MUST canonicalize zero to (0,0), and nonzero coefficients by stripping factors of 10 and incrementing the arbitrary signed exponent. Two normalized mathematical equals must compare equal without changing declared presentation scale.

**TEST-F9EB5FFFEAC5D8CA96FB-R148-01 (NotRun; verifies REQ-F9EB5FFFEAC5D8CA96FB-R148-01).** NotRun: normalize (-1234500,-5) -> (-12345,-3) and (0,10^40) -> (0,0); compare to separately supplied equivalent values. Explicit display scale 5 is not reconstructed from normalized pair.

**REQ-F9EB5FFFEAC5D8CA96FB-R148-02.** MUST compare using adjusted leading exponents and virtual digit suffixes; add/subtract aligns only after checked exponent distance and reservation. Multiply coefficients and add exponents without alignment. Refuse materialization over budget without forbidding sparse comparison.

**TEST-F9EB5FFFEAC5D8CA96FB-R148-02 (NotRun; verifies REQ-F9EB5FFFEAC5D8CA96FB-R148-02).** NotRun: compare 17*10^100000 to 169*10^99999; first is greater without expanding either. Adding 1 to first under a 100-digit output budget refuses while comparison remains admitted.

### Applicability and open decisions

Types/schema own declared presentation and type admissibility; codec independently rejects noncanonical received pairs. No implicit decimal rounding or fixed precision policy.

**Open before D4:** Exact charged normalization, sparse digit iterator costs, and conversion/audit evidence are open for target qualification.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

Define the numeric-owned canonical Decimal carrier as private immutable pair (BigInt coefficient, BigInt exponent), move ownership of both checked buffers, not an independent host scale or machine-exponent type. Constructor accepts admitted exact numeric operands, canonical zero becomes (0,0) without exponent expansion, otherwise repeatedly divides coefficient by 10 only when exact remainder zero; update arbitrary-width exponent by the exact count of removed factors. Do not release/replace input ownership until complete normalized candidate and charge transfer are proven. Adjusted leading exponent for nonzero comparison is computed as an exact BigInt sum with an exact decimal digit count minus one, never narrowed to the exponent/index host type. For matching adjusted exponents, stream digits of absolute coefficients most-significant first, append virtual zeros only through longer coefficient's finite digit extent, charge each inspected digit and reverse ordering for negatives. Equal normalized coefficient/exponent implies same Decimal value, not same declared domain as Integer. For add/subtract inspect exact exponent difference and decide whether aligned work/limb capacity can safely fit before converting any bounded expansion count to host index; if not, ResourceExhausted, not InvalidValue of either operand. Multiplication does not align exponents. Optional display scale remains outside this carrier's equality/canonical bytes, no ambient precision.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [bigint.contract.md](bigint.contract.md) · [digit_count.contract.md](digit_count.contract.md) · [comparison.contract.md](comparison.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-F9EB5FFFEAC5D8CA96FB-R158-01.** MUST retain an arbitrary-width signed exponent as exact numeric state and distinguish sparse comparison from aligned arithmetic expansion.

**TEST-F9EB5FFFEAC5D8CA96FB-R158-01 (NotRun; verifies REQ-F9EB5FFFEAC5D8CA96FB-R158-01).** NotRun: construct Decimal(123,E-2), Decimal(124,E-2), E=10^45, compare Less within digit budget; addition requiring ungrantable exponent distance refuses ResourceExhausted in a separate fixture (e.g. add Decimal(1,0)); normalized original inputs and exact comparator outcome unaffected.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Candidate local typed G1-V global aggregate with Integer-only SUM; Decimal/Rational aggregate details apply solely to a separate, unselected future profile. Reuses checked exact scalar kernels under the existing graph; no SQL grouping activation, implementation, format, precision default or new numerical conversion. Sequential folding uses frozen source order; NULL policy belongs to aggregation, not scalar owner math.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-F9EB5FFFEAC5D8CA96FB-R171-01.** A separately qualified future Decimal SUM MUST use only exact owner addition at each admitted reference-order step; check signed arbitrary-width exponent difference, aligned materialization and normalized retained size before host narrowing or result transfer. Neither successful comparison nor equal-looking display scale qualifies a refused alignment.

**TEST-F9EB5FFFEAC5D8CA96FB-R171-01 (NotRun; verifies REQ-F9EB5FFFEAC5D8CA96FB-R171-01).** NotRun: Sum 1e100000000000000000000 and 1 with limited alignment grant: typed resource refusal and no partial value, despite successful qualifying sparse comparison. Separately add 1.20 and −1.2 to get a present canonical (0,0) without inferred display scale.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 typed local G1-V candidate only for canonical Integer key and Integer SUM. Wider Decimal/Rational notes refer only to separate unselected future qualifiers. No source, graph, encoding or comparator profile activation.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-F9EB5FFFEAC5D8CA96FB-R172-01.** A separately admitted future Decimal SUM MUST bound exponent alignment, scratch and replacement-retained coefficient at each reference-order prefix under the corresponding grant, not estimate from final cancellation or from sparse comparison. Failure preserves prior private state, publishes no subtotal, and does not authorize reorder or rounded spill.

**TEST-F9EB5FFFEAC5D8CA96FB-R172-01 (NotRun; verifies REQ-F9EB5FFFEAC5D8CA96FB-R172-01).** NotRun: For [1e100000000000000000000,1,−1e100000000000000000000], final mathematical sum is 1 but the first alignment cannot fit a deliberately bounded grant. Refuse exact execution; do not reorder to cancel first or report 1. This fixture is outside initial Integer SUM.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 216 — Exact attempt lineage of both decimal members

**REQ-F9EB5FFFEAC5D8CA96FB-R216-01.** `matches_attempt` MUST require both coefficient and exponent to match original Resource-owned AttemptLineage independently. Same canonical numeric value and same ledger are insufficient; a canonical mixed pair can be valid under existing same-ledger constructor but not qualify any exact attempt result. Canonical decimal zero retains neither child backing and is neutral. Existing checked release settles each numeric child; no new rounding, format or permission semantics.

**TEST-F9EB5FFFEAC5D8CA96FB-R216-01.** Actual `tests::exact_attempt_lineage_rejects_same_ledger_mixed_numeric_members` compares genuine attempt-owned coefficient/exponent, mixed same-ledger siblings and zero; matching does not change accounting. Actual standalone Value fixture validates decimal charged copy into independent attempt.

The specific scoped local checks do not assert overall production qualification or mutate existing profile activation; broad runtime evidence remains NotRun.


## Rev229 — atomic private typed batch and original custody

**REQ-F9EB5FFFEAC5D8CA96FB-R229-01.** MUST preserve independently charged canonical coefficient and exponent unresolved by original BigInt owner. No refund, recomputation or terminal proof.

**TEST-F9EB5FFFEAC5D8CA96FB-R229-01 (NotRun in design; verifies REQ-F9EB5FFFEAC5D8CA96FB-R229-01).** Actual scalar custody fixture: exact Decimal retained backing with coefficient/exponent, later release/admission/snapshot refused. Prior numeric regression. Actual scoped local evidence separately registered.


## R232 exact bounded factorization and custody

Normalization of a nonzero coefficient MUST copy once into charged private magnitude and repeatedly strip exact factors of ten there, then combine the checked count with the arbitrary-width exponent. Do not retain successive discarded quotient allocations, modify the input, infer a precision cap, approximate or change canonical zero. Work remains charged for every factor test/division and significant-length scan; checked count/extent failure refuses. Strict received pair still MUST NOT normalize; it disposes both original moved member charges on malformed, foreign or insufficient-work admission. Acceptance: −123×10^100 with exponent −3 normalizes to (−123,97) using only 64 admitted memory/retained bytes. One work unit below measured completion leaves no retained result; direct invalid-pair tests verify immediate owner accounting after refusal.

REQ-F9EB5FFFEAC5D8CA96FB-R232-01 / TEST-F9EB5FFFEAC5D8CA96FB-R232-01 — runtime observation remains separate from this contract.
