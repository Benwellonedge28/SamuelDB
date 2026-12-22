---
document_id: "SDB-DOC-21B215EE441B5529D109"
title: "G1-V exact numeric kernels and operations"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 172
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/86-g1v-exact-numeric-kernels"
contract_level: 3
design_path: "docs/implementation/86-g1v-exact-numeric-kernels.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-21B215EE441B5529D109-R171-01","REQ-21B215EE441B5529D109-R172-01"]
test_ids: ["TEST-21B215EE441B5529D109-R171-01","TEST-21B215EE441B5529D109-R172-01"]
referenced_requirement_ids: []
prior_document_sha256: "167b4c48e22fb907a52b1bf667cc7fc9fbecc4beae296e6c64fb934cdc2d57b3"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5e82ef7e630dcca0609b22c73f1c6209c8684482aa67320fecf2160da61b0d71"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-21B215EE441B5529D109-R171-01","test":"TEST-21B215EE441B5529D109-R171-01","status":"NotRun"},{"requirement":"REQ-21B215EE441B5529D109-R172-01","test":"TEST-21B215EE441B5529D109-R172-01","status":"NotRun"}]
---

# G1-V exact numeric kernels and operations

**Revision 046 refinement:** [Exact scoped decision](308-numeric-error-and-scale-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Design only.** Refines [numeric algorithms](05-numeric-algorithms.md) for a Safe Rust scalar reference path. Exact results or explicit typed failures only; no default decimal scale, silent IEEE conversion, or platform-dependent limb serialization. All charge arithmetic requires [the resource and codec rules](87-g1v-resources-errors-and-cv1.md).

## Types and canonical state

- Integer: sign zero/positive/negative and little-endian base-2^32 magnitude limbs. Zero has empty magnitude, nonzero has nonzero highest limb. Parsing is bounded ASCII minus-or-unsigned digits in the strict integer entry point; import with explicit normalization may accept plus and leading zeros. Accumulate via multiply-by-ten/add-digit using checked capacity. Negative textual zero maps to the same exact zero.
- Decimal: Integer coefficient times 10^Integer exponent, with signed arbitrary-width exponent. Normalize nonzero by dividing coefficient by ten while divisible and adding corresponding count to the exponent. Zero always uses coefficient 0 and exponent 0. Presentation scale is optional metadata outside equality and CV1. A conversion may only annotate a scale when explicitly requested and within policy; no scale inferred back from normalized bytes.
- Rational: normalized Integer numerator and strictly positive denominator, divided by gcd of their absolute values (rational zero 0/1). Denominator 0 returns InvalidValue before normalization, including 0/0. Use the sign of numerator only after moving denominator sign. Do not compare rational values with Decimal without explicit, named conversion.

## Algorithms and fallibility

| Operation | Reference algorithm and prohibited shortcut |
|---|---|
| Integer add/subtract | Compare absolute limb lengths then most-significant limbs. Same sign: add with u64 carry. Opposite signs: subtract smaller magnitude from larger using unsigned borrow, then normalize. Do not wrap an unsigned borrow or keep negative zero. |
| Integer multiply | Allocate checked result span after budget. Schoolbook inner accumulator = existing u32 slot + u32×u32 + prior u32 carry, which is at most 2^64−1; handle terminal carry in the next allocated slot. Normalize after finishing. |
| Integer quotient/remainder | Divide positive magnitudes with most-significant-bit shift/subtract reference: align divisor to remainder’s highest bit, conditionally subtract and set quotient bit, descend. Avoid any unbounded shift allocation; checked reservation includes worst charged intermediate spans. Reapply quotient sign; remainder sign is dividend’s. Verify a=q·b+r and absolute r less than absolute b. Denominator zero is InvalidValue. |
| Decimal compare | Compare signs, handle zero first. Compare adjusted leading exponents `e + (coefficient decimal digits - 1)` as exact Integers. When equal, compare coefficient digit streams most-significant first, extending the shorter by virtual zeros only up to the longer coefficient length. Reverse for negative operands. Never materialize powers of ten merely to compare. |
| Decimal add/subtract/multiply | Add/subtract align at smaller exponent only after comparing exact exponent distance against granted work/output using safe bound before host-size conversion; multiply coefficients and add exponents without aligning. Normalize each output. Operation refuses if unqualified expansion; comparison can still succeed on same inputs. |
| Rational add and multiply/divide | Add via g=gcd(d1,d2), combine `n1*(d2/g)+n2*(d1/g)` and denominator `d1*(d2/g)`, then reduce. For multiply cancel each numerator against the opposite denominator before products. Divide by nonzero rational using its reciprocal, normalize denominator sign and use cross cancellation. Compare by budgeted exact cross-products, with sign/zero short-circuit. |
| Exact rational-to-decimal | Factor the reduced positive denominator by repeated removal of twos and fives with bounded work. Any remaining factor other than 1 yields NonTerminating. With p factors of 2, q of 5, s=max(p,q), return Decimal(n×2^(s−p)×5^(s−q),−s), normalized. Exhausted factoring budget is ResourceExhausted, not proof of nontermination. |
| Explicit decimal quantization | G1-V optional numeric kernel, not implicit storage cast. Divide exact scaled magnitude into quotient and remainder at named exponent, compare twice remainder to positive divisor under grant, and select the named rounding rule in [numeric algorithms](05-numeric-algorithms.md). Reapply sign; return Inexact/Rounded flags with result. Required exact conversion never calls this path; no double rounding. |

Keep input values unchanged on errors and release scratch grants. Decimal subtraction treats sign change of zero canonically. Optimize only behind the same exact oracle and budget semantics. No configured precision cap becomes an accidental SQL or data-model constraint. The first slice need not implement BigFloat, complex, intervals, symbolic or mixed implicit coercions. A resource bound may refuse an operation even when a different operation on the same value fits.

Ownership: [BigInt](../../crates/samueldb-numeric/src/bigint.contract.md), [BigDecimal](../../crates/samueldb-numeric/src/bigdecimal.contract.md), [BigRational](../../crates/samueldb-numeric/src/bigrational.contract.md), [conversion](../../crates/samueldb-numeric/src/conversion.contract.md). Numeric kernels do not decide transaction outcomes, policy, or persisted schema.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L10: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: Types and canonical state | Review section |
| Interfaces | L26: literal candidate | Review context |
| Behaviour | L1: G1-V exact numeric kernels and operations | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L5: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L26: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 156 — G1-V semantic reconciliation

### Approved first-profile lexical decision (R156)
Interpret and supersede any prior strict-entry grammar ambiguity: G1-V exact Integer lexical entry accepts complete ASCII -?(0|[1-9][0-9]*) only, with 0 and -0 normalized canonical zero. All other leading zeros, plus, whitespace and Unicode minus are InvalidValue after inspection; ungranted work is ResourceExhausted, no prefix result. Separately admitted import may normalize alternative spellings; NUMTEXT1 independently rejects -0. See parsing.contract.md R156 for exact finite-span/charged lexical and accumulation algorithm. Existing arbitrary-width normalized Integer/Decimal/Rational algorithms, optional quantization and no implicit conversion remain controlling.

Controlling design references: [parsing.contract.md](../../crates/samueldb-numeric/src/parsing.contract.md) · [308-numeric-error-and-scale-reconciliation.md](308-numeric-error-and-scale-reconciliation.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Candidate local typed G1-V global aggregate with Integer-only SUM; Decimal/Rational aggregate details apply solely to a separate, unselected future profile. Reuses checked exact scalar kernels under the existing graph; no SQL grouping activation, implementation, format, precision default or new numerical conversion. Sequential folding uses frozen source order; NULL policy belongs to aggregation, not scalar owner math.

Controlling design references: [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [222-p054-exact-sql-grouping.md](222-p054-exact-sql-grouping.md).

**REQ-21B215EE441B5529D109-R171-01.** The first typed global aggregate candidate MUST permit COUNT(*) and COUNT(field) as canonical arbitrary-width nonnegative Integer and SUM(field) only for an explicitly bound Integer column under the checked BigInt add. Existing exact Decimal and Rational add remain available scalar designs; neither qualifies SUM in this first cell. Compare no representations through host floating point; no implicit cross-family promotions, quantization or optional numeric kernels. SUM keeps seen-non-null separate from value; empty or null-only yields typed Null, not canonical zero.

**TEST-21B215EE441B5529D109-R171-01 (NotRun; verifies REQ-21B215EE441B5529D109-R171-01).** NotRun: Compare empty source, [Null], and [1,−1,Null]. COUNT(*)/COUNT(field) yield (0,0),(1,0),(3,2), while SUM yields Null, Null, present canonical Integer zero. Repeat with foreign expected Decimal descriptor and reject mismatched Integer without conversion.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 typed local G1-V candidate only for canonical Integer key and Integer SUM. Wider Decimal/Rational notes refer only to separate unselected future qualifiers. No source, graph, encoding or comparator profile activation.

Controlling design references: [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [222-p054-exact-sql-grouping.md](222-p054-exact-sql-grouping.md) · [251-p009-cross-type-numeric-comparison.md](251-p009-cross-type-numeric-comparison.md).

**REQ-21B215EE441B5529D109-R172-01.** The typed GROUP0 selected key MUST reuse Integer equality and signed ordering over canonical values and add a single SQL-style typed Null bucket after all Integer groups. The GROUP0 key and SUM state retain independent exact types and rows of genuinely empty grouped source produce no groups; initial SUM remains Integer-only. No encoding or cross-family comparator establishes grouping equivalence.

**TEST-21B215EE441B5529D109-R172-01 (NotRun; verifies REQ-21B215EE441B5529D109-R172-01).** NotRun: Permute source scan with key −1, 0, 0, Null and exact Integer values while preserving sorted-group result expectations. Require order [-1,0,Null], zero merged, Null preserved. An authorized complete empty input yields no grouped row.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
