---
document_id: "SDB-DOC-2B85DCB93306A2882821"
title: "Rust contract: crates/samueldb-numeric/src/arithmetic.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/arithmetic.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/arithmetic.contract.md"
implementation_path: "crates/samueldb-numeric/src/arithmetic.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2B85DCB93306A2882821-813FFB0E44","REQ-2B85DCB93306A2882821-6D2BA34116","REQ-2B85DCB93306A2882821-R148-01","REQ-2B85DCB93306A2882821-R148-02","REQ-2B85DCB93306A2882821-R158-01","REQ-2B85DCB93306A2882821-R194-01","REQ-2B85DCB93306A2882821-R232-01"]
test_ids: ["TEST-2B85DCB93306A2882821-A2E94225D0","TEST-2B85DCB93306A2882821-880BE89DB8","TEST-2B85DCB93306A2882821-B707C7B799","TEST-2B85DCB93306A2882821-R148-01","TEST-2B85DCB93306A2882821-R148-02","TEST-2B85DCB93306A2882821-R158-01","TEST-2B85DCB93306A2882821-R194-01","TEST-2B85DCB93306A2882821-R232-01"]
referenced_requirement_ids: ["F05","F06","F07","F44","P006","P099"]
prior_document_sha256: "37b9a7a8c763803cafa5506c5ab38a2f3fa9f3a5526219ff3ac69a5f8aeab59c"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d67ed9cdd8c8bfc838e2cb564c00c50de82003961099fc63a5e9ec9619a3895c"
paired_requirement_tests: [{"requirement":"REQ-2B85DCB93306A2882821-R148-01","test":"TEST-2B85DCB93306A2882821-R148-01","status":"NotRun"},{"requirement":"REQ-2B85DCB93306A2882821-R148-02","test":"TEST-2B85DCB93306A2882821-R148-02","status":"NotRun"},{"requirement":"REQ-2B85DCB93306A2882821-R158-01","test":"TEST-2B85DCB93306A2882821-R158-01","status":"NotRun"},{"requirement":"REQ-2B85DCB93306A2882821-R194-01","test":"TEST-2B85DCB93306A2882821-R194-01","status":"NotRun"},{"requirement":"REQ-2B85DCB93306A2882821-R232-01","test":"TEST-2B85DCB93306A2882821-R232-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# Rust contract: crates/samueldb-numeric/src/arithmetic.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/arithmetic.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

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

## PAR-SUM1 separate deterministic numeric reduction (R063 candidate)

At an admitted exact complete ordered logical input with stable unique ordinals, construct reduction tree by adjacent pairs per level, promoting lone last node unchanged. Workers receive disjoint owned values and pre-reserved work, never native layout or unchecked borrowed state. Integer, Decimal and Rational operations are exact across all tree nodes; no rounding per partition. Any separately admitted finite binary BigFloat mode decodes exactly to dyadic rationals, sums exactly, then rounds once in the named final context. This is not parity with repeated rounded scalar addition and is not SQL PAR-LOCAL-AGG1. Prove complete ordinals, no duplicates or missing elements, fixed budget independent of arrival and current authorized publication before exposing one exact result. Refuse nonfinite/unqualified context at admission.

## Exact arithmetic boundaries and executable counterexamples (R081)

Dispatch by the admitted operand descriptor and operation; do not convert from exact into rounded arithmetic to avoid exceeding budget. Determine division domain before allocating quotient scratch. For exact integers, distinguish denominator zero (domain failure), legal nonzero divisor with insufficient work grant (resource refusal), and true zero quotient; none can return a partial value or mutate retained input.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-010), [M10-014](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-014), [M39-059](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-059), [M40-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-006), [M40-007](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-007), [M40-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-008).

Exact integer DivRem truncates quotient toward zero and remainders follow the dividend sign with a=q×b+r and abs(r)<abs(b). GCD uses Euclidean remainder of positive magnitudes with checked work and nonnegative result. Fixtures (-7,3) gives (-2,-1), GCD(-54,24)=6, and divisor zero gives InvalidValue with reason division_by_zero before division work.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M10-061](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m10-061).

Evaluate exact P006 dual operations only after derivative qualification; use product tangent u'v+uv' and quotient tangent (u'v−uv')/v² with exact nonzero v. Reserve both primal and tangent work, publish neither when budget fails. Fixture 1/x at x=2 yields primal 1/2 and tangent −1/4, while x=0 yields typed domain refusal.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

DivRemInteger takes normalized dividend, nonzero divisor and two-output reservation; align positive divisor by bit length and compare at descending offsets, setting quotient bits only for successful subtracts. Apply a negative quotient sign only when operand signs differ and quotient is nonzero and put dividend sign on nonzero remainder; neither output publishes alone. Fixtures −7/−3=(2,−1), 2/5=(0,2), and valid 0/0 refuses InvalidValue with reason division_by_zero rather than a zero-domain shortcut.

## Paired interface R091 · G05

[Integration rule G05](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g05) · [Counterpart](../../../crates/samueldb-numeric/src/expression.contract.md).

G05 → crates/samueldb-numeric/src/expression.contract.md. ComputeExactDualOp(ruleEdition,validatedDualInputs,grant) performs the enabled rational value+tangent operation with shared budget and atomic result ownership. For quotient verify denominator nonzero before either lane; parent can never receive a primal-only result. Fixture 1/x at x=2 yields (1/2,−1/4); at x=0 refuses with the qualified domain outcome.

## Implementation acceptance R094-MODEL-03

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

For exact integer DivRem, fixture 7/(−5) yields q=−1,r=2 and 7=q(−5)+r; compare the pair atomically. A grant permitting the quotient but insufficient for remainder ownership publishes neither; divisor zero under fully authorized input is InvalidValue with reason division_by_zero, distinct from exhausted work. Both paths preserve original operands and release intermediate reservation.

## End-to-end schedule R099-N01-2

[Implementation schedule N01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n01) · [Step 1](../../../crates/samueldb-numeric/src/limb.contract.md#end-to-end-schedule-r099-n01-1) · [Step 3](../../../crates/samueldb-encoding/src/encoder.contract.md#end-to-end-schedule-r099-n01-3). Documentary acceptance only; not executed.

N01 role 2/3 · Under that charged fixture, perform exact positive-magnitude division, then apply truncation-to-zero sign and dividend remainder sign: q=−2147483648, r=−1. Interrupt after quotient computed, before both outputs qualify: both candidate ownerships remain private and drop; validate a=q×b+r on success. No independent first-component success.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Seal R099-N01 DivRem evidence with a=−4294967297 and b=2, observed pair (−2147483648,−1), and independent exact oracle q·b+r=a with abs(r)<abs(b) and remainder sign matching a. Fault after q is staged, before paired validation, and observe no owned quotient or remainder transferred plus scratch release. A quotient-only receipt or denominator-zero reclassification after unexamined work blocks acceptance.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Accept normalized numeric operands and the complete checked dual-result/resource reservation from numeric/resource before exact DivRem begins. Determine division domain and quotient/remainder ownership before making either output visible; hand the pair to its typed caller only when both exact results are normalized. No codec or row state is needed to prove arithmetic; missing budget or a zero divisor must not yield a partial quotient or infer a terminal database outcome.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

InvalidValue with reason division_by_zero applies after admitted operand/domain checks and proof of zero divisor, whereas ResourceExhausted reflects refused budget rather than a demonstrated invalid divisor. In either branch no DivRem component is transferred and private arithmetic work closes; retry after budget change can reattempt unchanged valid inputs, but zero-divisor refusal cannot be repaired by silent fallback or an old staged quotient.

## Master clause reconciliation R118 M10-066

[Pinned master clause M10-066](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L562-L562) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m10-066). Reviewed-partial; design only, runtime NotRun.

After authorized profile and required admission/typed operand checks, prove the denominator zero before the private quotient/remainder stage. In the named G1-V convention emit InvalidValue with division_by_zero reason (including 0/0), not a new transport class or generic retry hint. If unavailable budget prevented inspection, report only resource refusal; a deliberate zero-valued numerator permits no bypass of the divisor check.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required for its exact reference operations: DivRem's complete signed pair and charged scratch must agree with the exact oracle, not truncated-width or quotient-only results. Until positive and bounded failure categories qualify, do not expose successful exact calculation. Exit only after negative inputs, explicit zero-divisor refusal and no partial result under resource/cancel evidence; see [g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) and [g1v acceptance and release order](../../../docs/implementation/88-g1v-acceptance-and-release-order.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Numeric owns exact operation/domain selection and uses admitted resource/error boundaries, not transaction cancellation outcomes or storage publication. Its safe stop releases only operation-owned scratch and withholds both DivRem outputs if either is incomplete. A numeric success is not commit evidence, and actual write/receipt authority remains with caller's transaction owner; no need for a direct numeric→core/transaction/codec edge.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-DIV-PAIR: exact −29/(−6) returns quotient 4 and remainder −5, independently checked by 4×(−6)+(−5)=−29 and abs(−5)<6. Inject cessation after quotient computation: neither result ownership transfers. Separately authorized valid 0/0 must report InvalidValue with numeric reason division_by_zero; record result pair, refusal precedence and release of temporary grant without guessed terminal transaction status.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-005

**Opposite sign small residual.**

- **Input and exact expected result:** Add -(2^128+11) and 2^128+9; expected -2, sign Negative, limbs [2].
- **Scope, failure and reviewer evidence:** Insufficient intermediate work refuses before publication; archive both sign and magnitude and verify no staged result on refusal.

### LN-NUM-008

**Integer division small dividend.**

- **Input and exact expected result:** a=-(2^64-1), b=2^65; expected canonical q=0,r=-(2^64-1), checked by absolute bound.
- **Scope, failure and reviewer evidence:** Preempt before a charged work step and check no partial quotient or abandoned reservation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L128: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L83: Failure decisions R112 | Review section |
| Serialization | L67: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L71: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2B85DCB93306A2882821-813FFB0E44 | 12 | requirement_group |
| REQ-2B85DCB93306A2882821-6D2BA34116 | 17 | requirement_group |
| TEST-2B85DCB93306A2882821-A2E94225D0 | 22 | evidence_group |
| TEST-2B85DCB93306A2882821-880BE89DB8 | 71 | evidence_group |
| TEST-2B85DCB93306A2882821-B707C7B799 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Admitted operation identifier, canonical Integer/Decimal/Rational operands, explicit numeric context, and scoped work/output holds → one exact typed arithmetic result or structured refusal; paired quotient/remainder is atomic.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [bigint.contract.md](bigint.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md) · [bigrational.contract.md](bigrational.contract.md) · [precision.contract.md](precision.contract.md).

### Normative behaviour and paired verification

**REQ-2B85DCB93306A2882821-R148-01.** MUST dispatch only the named mathematical operation under the selected admitted type. Integer DivRem truncates toward zero, sign of remainder follows dividend, |r|<|b| and a=q*b+r. Reserve both outputs, and refuse zero divisor as InvalidValue/division_by_zero before arithmetic work.

**TEST-2B85DCB93306A2882821-R148-01 (NotRun; verifies REQ-2B85DCB93306A2882821-R148-01).** NotRun: calculate +29/-6 -> q=-4,r=5; -29/-6 -> q=4,r=-5; validate identities independently. Supply 0/0 and expect InvalidValue/division_by_zero without either output; do not infer zero quotient.

**REQ-2B85DCB93306A2882821-R148-02.** MUST route admitted exact operations to normalized kernels, never a host Float or automatic quantization path. If checked limb work or output reservation fails, keep inputs unchanged and retire only owned scratch; no partial pair or stale prior result.

**TEST-2B85DCB93306A2882821-R148-02 (NotRun; verifies REQ-2B85DCB93306A2882821-R148-02).** NotRun: stage an exact DivRem whose quotient fits but remainder output reservation fails; assert neither result transfers, original operands intact, all untransferred holds released; retry with complete explicit grant returns both.

### Applicability and open decisions

Transaction publication/error ordering remains with caller; resource and error ports supply budget/refusal. Codec and index semantics are not arithmetic responsibilities.

**Open before D4:** Concrete Safe Rust operation/context types, independently charged division complexity and cancellation proof remain implementation and D4 review work.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

### Selected native exact kernel operation boundary

For the first G1-V numeric cell, use canonical immutable borrowed BigInt, BigDecimal or BigRational inputs and an owned scoped numeric work/output grant. Return the named exact owner result or G1vError; no result enum that silently changes type. The required closed mathematical operations are Integer add/subtract/multiply and DivRem; Decimal add/subtract/multiply and comparison; Rational add/multiply/divide and comparison; the explicit Rational→exact Decimal conversion is in conversion. Integer comparison, canonical constructors and strict Integer lexical entry are independent named functions. No additional operation is activated by deriving it mathematically from available kernels; a separately admitted Rational subtraction may use sign inversion and exact addition, but first-cell availability is limited to the named set. G1-V does not silently activate DECINT1, cross-type comparison, NUMTEXT1, floating, intervals, symbolic or optional quantization; N10 tests Unsupported in the exact first build. Explicit named operation is validated before inspecting unauthorized payload. Reserve both DivRem outputs before ownership transfer; zero divisor only after admitted inspection proves zero, uses existing InvalidValue/division_by_zero, mathematical proof of nontermination uses NonTerminating through conversion, denied scope/profile remains refusal, bounded capacity/work failure is ResourceExhausted (legacy OutOfBudget wording denotes this shared first-profile resource class, not an additional public code). Any cancellation/expiry prior to completed local numeric output drops only scratch/private result; no partial pair, unchanged borrowed operands or shared mutable numeric cache. Charge work according to actual owner kernels; numeric result success is not transaction effects or CV1 encoding truth.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [bigint.contract.md](bigint.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md) · [bigrational.contract.md](bigrational.contract.md) · [conversion.contract.md](conversion.contract.md) · [precision.contract.md](precision.contract.md).

**REQ-2B85DCB93306A2882821-R158-01.** MUST dispatch each admitted exact operation in its own typed domain and return an entire result only after complete checked work/output reservation.

**TEST-2B85DCB93306A2882821-R158-01 (NotRun; verifies REQ-2B85DCB93306A2882821-R158-01).** NotRun: DivRem(-29,6) yields (-4,-5) under adequate grant; force second output reservation failure, no quotient or remainder escapes. Request optional N10 rounded path in exact-only first profile and assert Unsupported, not approximate Decimal or host-float fallback.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

When invoked by an admitted candidate leaf, reserve only the named primitive operation (existing canonical Rational add, multiply, divide; exact BigInt subtraction for rounding and sign-normalized copy for Rational negation). If Rational subtraction is required, form a charged canonical copy of rhs numerator with reversed nonzero sign, retaining canonical positive denominator, then Rational add. No unqualified new scalar opcode or private helper exported as baseline. Return each fully normalized owning result or G1vError; caller keeps composite stage private and settles all retained intermediate tickets. A primitive success alone cannot publish Pair, Interval or RoundDecision. No implicit scalar conversions, approximate arithmetic or storage effects.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [bigrational.contract.md](bigrational.contract.md) · [complex.contract.md](complex.contract.md) · [interval.contract.md](interval.contract.md) · [rounding.contract.md](rounding.contract.md).

**REQ-2B85DCB93306A2882821-R194-01.** Shared arithmetic MUST preserve exact scalar contracts and never reinterpret an intermediate success as completed composite output.

**TEST-2B85DCB93306A2882821-R194-01 (NotRun; verifies REQ-2B85DCB93306A2882821-R194-01).** CRAT-LOCAL1 exact subtract 3/2−1/2=1 via sign-inverted copy and add; stop after rhs copy, before add: no completed pair. IRAT-LOCAL1 extrema use same exact kernel, no newly exposed baseline Rational subtraction operation.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R232 exact bounded factorization and custody

Exact small-factor stripping no longer allocates an owning quotient on each iteration. The retired private arithmetic div_small owning wrapper has no remaining selected callers; unsigned small division remains the limb-owned primitive, shared with private digit grouping and bounded factorization. No change to signed Integer DivRem, exact quotient, existing multiplication or GCD interface or semantics. Acceptance: run all existing signed arithmetic/independent wide Python oracle, rational reduction and conversion controls against the unchanged registered profiles.

REQ-2B85DCB93306A2882821-R232-01 / TEST-2B85DCB93306A2882821-R232-01 — runtime observation remains separate from this contract.
