---
document_id: "SDB-DOC-422AB9BD980A58441169"
title: "Contract: tests/integration/numeric_extended_profiles.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
status: "draft"
implementation_status: "not-started"
component: "tests/integration/numeric_extended_profiles.rs"
contract_level: 5
design_path: "tests/integration/numeric_extended_profiles.contract.md"
implementation_path: "tests/integration/numeric_extended_profiles.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-422AB9BD980A58441169-R148-01","REQ-422AB9BD980A58441169-R148-02"]
test_ids: ["TEST-422AB9BD980A58441169-440AC05233","TEST-422AB9BD980A58441169-760654B77B","TEST-422AB9BD980A58441169-02A73CB9E1","TEST-422AB9BD980A58441169-R148-01","TEST-422AB9BD980A58441169-R148-02"]
referenced_requirement_ids: ["P001","P002","P003","P004","P099"]
prior_document_sha256: "8816e9d6518786e06fbf661ac05be8048db5cc809d71c5896bc5fe335f312904"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2d11bc6fbdf0ba8e02b0b3add2052a188be25dcd6a362c254c568e6107c43df1"
paired_requirement_tests: [{"requirement":"REQ-422AB9BD980A58441169-R148-01","test":"TEST-422AB9BD980A58441169-R148-01","status":"NotRun"},{"requirement":"REQ-422AB9BD980A58441169-R148-02","test":"TEST-422AB9BD980A58441169-R148-02","status":"NotRun"}]
---

# Contract: tests/integration/numeric_extended_profiles.rs

**Proposed test source, design only.** Owner: testkit. [P001](../../docs/implementation/211-p001-unbounded-intervals.md) · [P002](../../docs/implementation/212-p002-disjoint-interval-sets.md) · [P004](../../docs/implementation/213-p004-exact-complex-rationals.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Canonical exact numeric text and casts (R071)

Round trip 1e100000000000000000000 in 23 bytes with a large exponent object but no huge power; exact integer expansion refuses under a 1 KiB output grant. 123e-2 is nonintegral; -123e2 becomes -12300. Reject -0, 120e-2 and 6/8 in the corresponding strict type. Verify 3, 3e0 and 3/1 remain distinct serialized types.

## Independent integration oracles (R082)

Carry exact rational 1/3 and a rounded binary result with explicit context through compatible typed carriers. Check equality and representations under their own declared domains; never upgrade rounded value to presumed exact 1/3. Unsupported carrier must refuse before losing precision.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M36-008](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-008), [M38-002](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m38-002), [M39-011](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-011).

Trace result 1/3 over one pure numeric operation and optional typed query projection. Numeric owns value/context; query cannot substitute host-float approximation, while numeric cannot own planning or dispatch. Changing only query frame or renderer leaves the same admitted exact arithmetic result; unsupported context remains refusal rather than another owner taking over.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under an admitted square exact interval fixture [-1,2] through the defined interval multiplication operation, independent four endpoint products are 1,-2,-2,4, so interval product [-2,4] (not mathematical pointwise square). Reject substitution of narrower [0,4] without separately requested qualified square operation. Report exact operator identity and proof of attained endpoints.

## Paired interface R090 · E11

[Integration rule E11](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e11) · [Counterpart](../../tests/integration/exact_intervals_and_units.contract.md).

E11 carrier half paired with exact_intervals_and_units: round-trip exact point 5883/20 K and an independently typed displacement 5883/20 K through approved carrier. Values can be numerically equal while roles differ. If an adapter cannot carry role/immutable descriptor it refuses typed transfer or carries explicitly opaque bytes only under separately admitted mode, rather than normalizing physics away.

## Implementation acceptance R097-TESTS-11

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D11 positive: explicitly select finite rounded binary P003 p=3 ties-even; exact 11/8 rounds to 3/2, while exact rational lane retains 11/8. Negative supply a profile declaring required exact rational value through a carrier lacking that exact type; refuse rather than output 3/2 as exact. Release private limbs/grants and emit context, transformed vs original value and typed result.

## End-to-end schedule R099-V01-2

[Implementation schedule V01](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v01) · [Step 1](../../fuzz/fuzz_targets/numeric_parse.contract.md#end-to-end-schedule-r099-v01-1) · [Step 3](../../tests/integration/numeric_roundtrip.contract.md#end-to-end-schedule-r099-v01-3). Documentary acceptance only; not executed.

V01 fault hook: after exact rational 1/8 is bound, set a separate compatible exact Decimal conversion grant too small for work and stop before output publication. Resource refusal must not escape as rounded decimal or mathematical nontermination. With sufficient work, conversion produces exact 0.125; retain a second 1/3 case as genuine NonTerminating. Release conversion-private storage.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R099-V01-2 sign-off compares exact Rational 1/8 and approved Decimal 0.125 control against separate one-under-work grant and exact 1/3 NonTerminating fixture. Persist same numeric target/context and independent finite-expansion oracle. Missing actual reservation, algebra stop point or no-release observer leaves Incomplete, not nontermination inferred from exhausted mathematical runtime.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require qualified exact base from samueldb-numeric/src/arithmetic.rs and optional rounded/numeric extensions through samueldb-numeric/src/bigfloat.rs or named descriptor owner. Bind exact context, declared round-point and independent rational oracle before evaluating against carrier. Precision conformance consumes result type/context and work/no-value observations distinctly; missing mode or rounding observer blocks claimed extended capabilities, never causes fallback to host float.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R099-V01-2: 1/8 exact finite Decimal conversion may succeed at sufficient grant; a reached insufficient-work case yielding approximate or partial result is Fail, not mathematical NonTerminating. Missing work-stop or conversion context observer leaves Incomplete. Preserve immutable reduced/byte oracle and exact configured grants, free private intermediates and rerun the same operation with independently named control budgets.

## Master clause reconciliation R117 M40-007

[Pinned master clause M40-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2808-L2808) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m40-007). Reviewed-partial; design only, runtime NotRun.

Numerical test owner exercises all four sign combinations of 7 and 3 in the exact integer division contract; independent reference checks q truncates toward zero, n=q·d+r, |r|<|d| and nonzero r follows n. Include zero remainder at −6/3, distinguished from divisor-zero refusal. Preserve actual typed quotient and remainder and use separate budget controls rather than accepting output parsed from display.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later P001 unbounded intervals, P002 disjoint interval sets and P004 exact complex rationals, each distinct from G1-V base scalar fixture. Numeric owner must prove context identity and matching exact input/work/result/refusal witnesses. Unknown type/context explicitly unsupported; no host-float fallback or implicit downgrade. Requalify changed numerical method/descriptor/precision or target portability proof while retaining independently matched exact baseline evidence.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use exact value model from samueldb-numeric/src/arithmetic.rs and separately admitted rounded context via samueldb-numeric/src/bigfloat.rs where applicable. Test rational oracle cannot round a failure into a claimed number or relabel rounded output as exact. Missing target carrier/context or insufficient grant refuses typed output, preserving mode attribution; absent measurement is Incomplete, not an assumed numeric result.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR11 fixture: separately admitted P004 exact complex rationals multiply (1+2i) by (3−i), independent algebra gives 5+5i. Negative route through carrier lacking exact component types refuses before any lossy approximation; explicit isolated rounding profile not interchangeable. Retain registered domain, reduced rational components, limb/work grant and result/refusal kind distinct from text display. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-010

**Decimal alignment divergent.**

- **Input and exact expected result:** For explicit later exact arithmetic carrier atop verified base kernels, compare Decimal(1,E) and Decimal(1,0) with E=10^40, expecting Greater. Adding same two values requires aligned coefficient 10^E+1, independently known larger than fixture output expansion limit, so that exact operation refuses without attempting allocation. Comparison and addition lanes carry same value identities.
- **Scope, failure and reviewer evidence:** Qualify base numeric check independently of optional interval/complex or carrier profile. Preserve exact changed-operation budgets, intermediate counters and no rounded sum; resource exhaustion not mathematical undefinedness or globally unsupported value. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L76: Dependency and authority boundary R129 | Review section |
| Does not own | L76: Dependency and authority boundary R129 | Review section |
| Requirements | L16: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L14: literal candidate | Review context |
| Dependencies | L52: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L22: Implementation handoff R087 | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/numeric_extended_profiles.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L3: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L44: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L58: Failure decisions R115 | Review section |
| Recovery | L58: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L70: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/numeric_extended_profiles.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L16: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-422AB9BD980A58441169-440AC05233 | 5 | evidence_group |
| TEST-422AB9BD980A58441169-760654B77B | 46 | evidence_group |
| TEST-422AB9BD980A58441169-02A73CB9E1 | 82 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Independent test target drives explicitly selected extended numeric profile only, using exact mathematical references, declared context and the caller-owned typed/encoding gate. It may verify a future implementation without enabling that implementation for G1-V.

Controlling and related design paths: [86-g1v-exact-numeric-kernels.md](../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [22-canonical-value-profile-draft.md](../../docs/design/22-canonical-value-profile-draft.md) · [211-p001-unbounded-intervals.md](../../docs/implementation/211-p001-unbounded-intervals.md) · [212-p002-disjoint-interval-sets.md](../../docs/implementation/212-p002-disjoint-interval-sets.md) · [213-p004-exact-complex-rationals.md](../../docs/implementation/213-p004-exact-complex-rationals.md).

### Normative behaviour and paired verification

**REQ-422AB9BD980A58441169-R148-01.** MUST pair each extended oracle with exact profile/version/context and distinguish exact Rational from explicitly rounded binary Float. No implicit cast or optional profile replacement merely to produce output.

**TEST-422AB9BD980A58441169-R148-01 (NotRun; verifies REQ-422AB9BD980A58441169-R148-01).** Reference 1/3 remains rational numerator 1, denominator 3. Approximate result from a separately qualified finite binary context is inexact and has explicit context/flags; bypassed or unavailable context refuses rather than producing host f64 equality, even if display text is similar.

**REQ-422AB9BD980A58441169-R148-02.** MUST evaluate strict numeric parsing, sparse exponent comparison and expansion refusal separately from the extended family gate. Validate actual supported operations before recording success; a mathematically valid input is not always physically materializable.

**TEST-422AB9BD980A58441169-R148-02 (NotRun; verifies REQ-422AB9BD980A58441169-R148-02).** Use canonical 1e100000000000000000000 versus 2e100000000000000000000: compare by leading significant digits under bounded work; integer materialization under a 1 KiB grant refuses. Explicit exact 123e-2→Integer fails nonintegral, -123e2→Integer -12300 succeeds if admitted. Keep optional interval and complex profile evidence independent.

### Applicability and open decisions

This harness cannot grant storage, query, extension or conversion authority; independent verification only.

**Open before D4:** Open: qualified exact finite-float context and every extended carrier profile, provider/host parity, tests of resource cleanup and optional profile rejection.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
