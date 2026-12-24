---
document_id: "SDB-DOC-C9EB756AA1F028C597D4"
title: "Rust contract: crates/samueldb-numeric/src/bigrational.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/bigrational.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/bigrational.contract.md"
implementation_path: "crates/samueldb-numeric/src/bigrational.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C9EB756AA1F028C597D4-813FFB0E44","REQ-C9EB756AA1F028C597D4-6D2BA34116","REQ-C9EB756AA1F028C597D4-R148-01","REQ-C9EB756AA1F028C597D4-R148-02","REQ-C9EB756AA1F028C597D4-R158-01","REQ-C9EB756AA1F028C597D4-R171-01","REQ-C9EB756AA1F028C597D4-R172-01","REQ-C9EB756AA1F028C597D4-R194-01","REQ-C9EB756AA1F028C597D4-R216-01","REQ-C9EB756AA1F028C597D4-R229-01","REQ-C9EB756AA1F028C597D4-R232-01"]
test_ids: ["TEST-C9EB756AA1F028C597D4-A2E94225D0","TEST-C9EB756AA1F028C597D4-8DBAC4B228","TEST-C9EB756AA1F028C597D4-36E14C9B42","TEST-C9EB756AA1F028C597D4-R148-01","TEST-C9EB756AA1F028C597D4-R148-02","TEST-C9EB756AA1F028C597D4-R158-01","TEST-C9EB756AA1F028C597D4-R171-01","TEST-C9EB756AA1F028C597D4-R172-01","TEST-C9EB756AA1F028C597D4-R194-01","TEST-C9EB756AA1F028C597D4-R216-01","TEST-C9EB756AA1F028C597D4-R229-01","TEST-C9EB756AA1F028C597D4-R232-01"]
referenced_requirement_ids: ["F07","P004","P099"]
prior_document_sha256: "9cbaca3e0cac8bca613c0a7fde978fa40e1e170482984e8dae1a30e50e698156"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "69a09d1edb56e0c828f4a124e410cbec9ffecb5360b8fa05ca1c0535218af58e"
paired_requirement_tests: [{"requirement":"REQ-C9EB756AA1F028C597D4-R148-01","test":"TEST-C9EB756AA1F028C597D4-R148-01","status":"NotRun"},{"requirement":"REQ-C9EB756AA1F028C597D4-R148-02","test":"TEST-C9EB756AA1F028C597D4-R148-02","status":"NotRun"},{"requirement":"REQ-C9EB756AA1F028C597D4-R158-01","test":"TEST-C9EB756AA1F028C597D4-R158-01","status":"NotRun"},{"requirement":"REQ-C9EB756AA1F028C597D4-R171-01","test":"TEST-C9EB756AA1F028C597D4-R171-01","status":"NotRun"},{"requirement":"REQ-C9EB756AA1F028C597D4-R172-01","test":"TEST-C9EB756AA1F028C597D4-R172-01","status":"NotRun"},{"requirement":"REQ-C9EB756AA1F028C597D4-R194-01","test":"TEST-C9EB756AA1F028C597D4-R194-01","status":"NotRun"},{"requirement":"REQ-C9EB756AA1F028C597D4-R216-01","test":"TEST-C9EB756AA1F028C597D4-R216-01","status":"NotRun"},{"requirement":"REQ-C9EB756AA1F028C597D4-R229-01","test":"TEST-C9EB756AA1F028C597D4-R229-01","status":"NotRun"},{"requirement":"REQ-C9EB756AA1F028C597D4-R232-01","test":"TEST-C9EB756AA1F028C597D4-R232-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# Rust contract: crates/samueldb-numeric/src/bigrational.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/bigrational.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F07](../../../docs/implementation/features/F07.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A signed numerator and nonzero denominator yield a coprime exact fraction with positive denominator.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Normalize denominator sign and reduce by GCD, then cross-cancel multiplication operands to reduce transient growth.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Zero denominator returns InvalidValue; nonterminating exact decimal conversion returns NonTerminating, not a float approximation.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** 6/-8 normalizes to -3/4, zero to 0/1, and 77/45 multiplied by 15/22 gives 7/6.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V exact rational construction (R060)

Move sign to numerator, reduce by exact nonnegative gcd and use canonical 0/1. Construction under admitted typed operands with zero denominator yields InvalidValue/division_by_zero. A strict binary decoder cannot silently reduce bytes; a constructor can reduce admitted terms. −3/4 and 6/−8 have identical canonical value, but binary 2/4 is invalid as strict input rather than a second spelling. Hold operands unchanged when work cannot be reserved.

## Canonical exact numeric text and casts (R071)

Strict exact text validates positive denominator and unit gcd for the full bounded input before returning the numerator/denominator; zero canonicalizes only through the normalizing import API, whereas strict zero accepts only 0/1. A truncated gcd budget yields resource failure, not presumed reduction.

## Exact arithmetic boundaries and executable counterexamples (R081)

Check nonzero denominator before canonicalizing zero; 0/0 is invalid and 0/(−7) reduces to 0/1. Cancel opposite numerator/denominator factors before multiplication and charge actual intermediate/GCD work. (14/15)·(25/49)=10/21; implementation may not represent equality as success if its actual work grant is exhausted before proof.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-028](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-028), [M10-029](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-029), [M10-030](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-030), [M10-031](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-031), [M10-032](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-032), [M10-034](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-034), [M10-035](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-035), [M39-053](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-053), [M40-009](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-009).

Maintain arbitrary signed numerator and positive denominator, reduce with nonnegative GCD, and require zero as 0/1. Cross-cancel multiplication and use checked addition/subtraction via common multiples before normalization. Fixtures −2/−4 becomes 1/2, 1/6+1/3=1/2, 1/6−1/3=−1/6, and zero denominator or work exhaustion returns no result.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

MultiplyFraction takes two canonical numerator/positive denominator pairs with a charged GCD/product context. Cancel numerator 1 against denominator 2 and numerator 2 against denominator 1 before multiplying, retaining sign only in the numerator; zero produces 0/1 after both input descriptors qualify. Fixture (21/10)×(25/14)=15/4; for DivideFraction with second numerator zero return InvalidValue/ division_by_zero before reciprocal creation, leaving converted candidates unexposed.

## Paired interface R089 · N01

[Integration rule N01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n01) · [Counterpart](../../../crates/samueldb-encoding/src/numeric_encoding.contract.md).

N01 → crates/samueldb-encoding/src/numeric_encoding.contract.md. NormalizeRational(n,d,work) consumes charged exact Integers, validates d≠0 before any reduction, moves sign to n, computes GCD, and outputs owned canonical numerator/positive denominator. This is the constructor path, not the strict frame validator. Fixture (−2,−4) produces (1,2) and 0/0 refuses, while caller inputs remain unchanged on exhaustion.

## Implementation acceptance R094-MODEL-05

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Fixture exact rational subtraction 7/30−11/42=−1/35 exercises nontrivial common denominator and cancellation; expect positive reduced denominator and uniquely signed numerator. Test losing work grant before final GCD: intermediate fraction is not an admissible output, typed resource refusal leaves no retained rational or changed operands.

## End-to-end schedule R100-N03-1

[Implementation schedule N03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n03) · [Step 2](../../../crates/samueldb-numeric/src/sign.contract.md#end-to-end-schedule-r100-n03-2) · [Step 3](../../../crates/samueldb-numeric/src/complex.contract.md#end-to-end-schedule-r100-n03-3). Documentary acceptance only; not executed.

N03 role 1/3 · Normalize P004 fixture real/imag pairs (3/2,−6/8) and (1/2,1/4), giving (3/2,−3/4) and (1/2,1/4) in canonical exact rational components. This constructor normalization is explicit and separate from strict encoded input. Cancellation during final reduction withholds complete operand witness and releases untransferred scratch.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Require independent GCD oracle and observed constructor results for R100-N03's normalization (−6,8)→(−3,4); record numerator/denominator signs and exact canonical pair before handoff. Separately probe canonical reader with the unreduced pair, which must not borrow constructor success as acceptance. A nonzero private-result count or normalized decoded value on strict refusal blocks qualification, as does evidence from normalization alone.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require exact normalized Integer input and granted GCD/limb work; reject denominator zero, move sign to numerator, then reduce and hand whole canonical fraction to types or encoding consumers. A strict decoder must first establish canonicality of received bytes separately; the reduced kernel result is not proof that input bytes were canonical. Refuse missing budget/domain proof without exposing an unreduced or approximated fraction.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

The explicit rational constructor may reduce (−2,−4) to (1,2), but strict canonical decode cannot admit the original pair and a denominator zero refuses before reduction. Interrupted GCD proves neither canonicality nor invalid denominator. Release private candidates and preserve source evidence; retry with a complete authorized grant or correct exact datum, not unverified reduced form or implicit decimal conversion.

## Master clause reconciliation R117 M10-035

[Pinned master clause M10-035](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L516-L516) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m10-035). Reviewed-partial; design only, runtime NotRun.

For exact multiplication normalize each input first, then apply cross-cancellation via gcd before multiplying, preserving sign in numerator only. Stress fixture (21/100)×(50/63)=1/6, which has cross-cancellation in both directions. An alternative provider may change operation order only if it preserves canonical reduced result and failure semantics; inability to complete either cross-GCD or final ownership transfer cannot release the intermediate fraction as a qualified exact result.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: Rational is one of the admitted first scalar domains, so unproved reduced form, positive denominator or exact canonical zero blocks typed Rational use and first-slice qualification. Keep such operations unavailable rather than approximating. Exit needs independent reduction/comparison and authorized budget refusal at normalized fraction boundary, preserving typed zero/division semantics under [g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Reserve normalization and GCD work through the existing resource/error dependencies, producing exact positive-denominator reduced fractions for types/encoding consumers. Numeric cannot infer canonical received frame admissibility by importing encoding, and strict decoder must not use constructor reduction as original-byte proof. Zero denominator or insufficient reduction budget withholds owned fraction and keeps caller's prior value intact.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-RAT-CROSS: multiply 14/15 by −25/49; independent oracle is −10/21, with positive denominator and no common divisor. Record normalized parts and exact invariant, then stop work before final canonical handoff to show pair is atomic. If an intermediate product survives cancellation as an owned value, refuse signoff despite matching unaffected control.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-016

**Rational negative denominator.**

- **Input and exact expected result:** Reduce ((-21)*2^80,(-35)*2^80); exact canonical pair (3,5).
- **Scope, failure and reviewer evidence:** Denominator zero returns InvalidValue for admitted input including zero numerator; record positive denominator and gcd=1 for success.

### LN-NUM-017

**Rational zero after sum.**

- **Input and exact expected result:** For d=2^96+1 add 7/d and -7/d; normalized result 0/1 irrespective of d.
- **Scope, failure and reviewer evidence:** Do not retain original wide denominator on zero; preserve original owners and release gcd/sum staging on refusal.

### LN-NUM-018

**Rational cross cancel product.**

- **Input and exact expected result:** Let A=2^96; multiply (A+1)/A by A/(A+1); independently exact output 1/1.
- **Scope, failure and reviewer evidence:** Record opposite cancellation and bounded intermediate evidence; ResourceExhausted must not leave a nonreduced product published.

### LN-NUM-019

**Rational division sign.**

- **Input and exact expected result:** A=2^96; evaluate ((A+1)/3) divided by (-(A+1)/5); expected -5/3.
- **Scope, failure and reviewer evidence:** Zero right Rational is InvalidValue when admitted; verify canonical positive denominator, exact cancellation and no partial reciprocal result.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-007 · Rational](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-007)
- [TYPE-NUM-024 · AllocationRatio](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-024)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L33: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L81: Failure decisions R115 | Review section |
| Serialization | L53: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R122 | Review section |
| Observability | L69: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C9EB756AA1F028C597D4-813FFB0E44 | 12 | requirement_group |
| REQ-C9EB756AA1F028C597D4-6D2BA34116 | 17 | requirement_group |
| TEST-C9EB756AA1F028C597D4-A2E94225D0 | 22 | evidence_group |
| TEST-C9EB756AA1F028C597D4-8DBAC4B228 | 69 | evidence_group |
| TEST-C9EB756AA1F028C597D4-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Signed numerator n, positive denominator d, admitted exact context → reduced canonical pair; pre-normalization constructors accept denominator sign while strict decoders do not.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [bigint.contract.md](bigint.contract.md) · [comparison.contract.md](comparison.contract.md) · [conversion.contract.md](conversion.contract.md).

### Normative behaviour and paired verification

**REQ-C9EB756AA1F028C597D4-R148-01.** MUST reject zero denominator before reduction; normalize sign onto numerator and GCD-reduce, with zero precisely 0/1. Arithmetic normalization does not retroactively validate noncanonical wire bytes.

**TEST-C9EB756AA1F028C597D4-R148-01 (NotRun; verifies REQ-C9EB756AA1F028C597D4-R148-01).** NotRun: construct -18/-24 -> 3/4; construct 0/-19 -> 0/1; construct 0/0 -> InvalidValue/division_by_zero. Present -18/-24 as strict encoded pair and ensure decoder rejects original noncanonical representation.

**REQ-C9EB756AA1F028C597D4-R148-02.** MUST cross-cancel multiplication/division and reduce exact sums; stage entire pair and grant both coordinates before transfer. Resource failure during gcd/normalization is not a proven invalid datum.

**TEST-C9EB756AA1F028C597D4-R148-02 (NotRun; verifies REQ-C9EB756AA1F028C597D4-R148-02).** NotRun: 35/44 * 22/21 = 5/6. Deny final denominator retention after staging numerator and observe no transferred fraction, complete scratch cleanup and unchanged sources.

### Applicability and open decisions

Rational has no ambient rounding context. Canonical codec and type identity are consumer responsibilities; no durable state in kernel.

**Open before D4:** Independent GCD, cross-cancellation and checked capacity implementation proof; resource model for large adversarial denominators.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

The selected G1-V canonical Rational carrier privately owns normalized BigInt numerator and strictly positive denominator (never borrowed temporary quotient). Before normalization inspect admitted denominator; zero yields InvalidValue/division_by_zero even for numerator zero; otherwise move denominator sign to numerator. Compute gcd(|n|,d) with the exact Euclidean reference: while b≠0, admitted nonnegative DivRem(a,b) yields r, replace pair (a,b)←(b,r) under checked scratch retention; halt only at b=0. No approximate logarithm or uncharged loop. gcd(0,d)=d; normalize zero as (0,1) without division-by-zero. Divide numerator and denominator by proven gcd with zero remainders; discard incomplete candidate on resource/cancel/expiry. Cross-cancel multiplication per 86 using separate gcd of each numerator magnitude/opposite denominator before products (zero numerator allowed); divide by rational whose numerator is proven nonzero, reciprocal sign normalized. Add via denominator gcd and reduce result. Charge intermediate work and output retention, no partial reduction or original operand mutation. Strict decoder validates canonical reduced state and rejects alternate representation; explicit mathematical constructors may normalize. Encoding owns bytes and distinct Rational domain even when denominator one.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [bigint.contract.md](bigint.contract.md) · [arithmetic.contract.md](arithmetic.contract.md) · [conversion.contract.md](conversion.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-C9EB756AA1F028C597D4-R158-01.** MUST reduce exact fraction via bounded Euclidean gcd before returning owned canonical Rational.

**TEST-C9EB756AA1F028C597D4-R158-01 (NotRun; verifies REQ-C9EB756AA1F028C597D4-R158-01).** NotRun: normalize (-84,-30) to (14,5) and (0,-30) to (0,1); interrupt a nontrivial gcd iteration and assert no Rational result, no retained scratch leak. Denominator zero with numerator zero refuses before zero canonicalization.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Candidate local typed G1-V global aggregate with Integer-only SUM; Decimal/Rational aggregate details apply solely to a separate, unselected future profile. Reuses checked exact scalar kernels under the existing graph; no SQL grouping activation, implementation, format, precision default or new numerical conversion. Sequential folding uses frozen source order; NULL policy belongs to aggregation, not scalar owner math.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-C9EB756AA1F028C597D4-R171-01.** A separately qualified future Rational SUM MUST use owner exact addition with checked shared-denominator work, canonical reduction, positive denominator and both-coordinate charge; failed GCD or product budget retains the previous private state and emits neither partial coordinate nor Decimal fallback.

**TEST-C9EB756AA1F028C597D4-R171-01 (NotRun; verifies REQ-C9EB756AA1F028C597D4-R171-01).** NotRun: At fixed scoped order add 1/6 and 1/3 and compare 1/2. Add −1/2 and verify present 0/1; separately deny the reduction grant before the final add and require no complete output or approximate value.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 typed local G1-V candidate only for canonical Integer key and Integer SUM. Wider Decimal/Rational notes refer only to separate unselected future qualifiers. No source, graph, encoding or comparator profile activation.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md).

**REQ-C9EB756AA1F028C597D4-R172-01.** A separately admitted future Rational SUM MUST bound GCD workspace, reduced denominator multipliers, numerator products/sum and final normalization per prefix and charge the replacement numerator/denominator together before release. Measured final pair width alone MUST NOT justify transient work or reorder.

**TEST-C9EB756AA1F028C597D4-R172-01 (NotRun; verifies REQ-C9EB756AA1F028C597D4-R172-01).** NotRun: With synthetic canonical fractions 1/101,1/103,−1/101,−1/103, refuse an intentionally denied denominator product/reduction budget at the second prefix although full sum is zero. Under adequate grant obtain canonical present 0/1. Neither case activates Rational SUM in GROUP0.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Candidate leaf borrows this same private canonical Rational owner. Its sign/zero inspection checks canonical numerator; negative copy reverses nonzero numerator sign with new charge and independently copied positive denominator. Normalized 0/1 copy never substitutes integer zero and cannot discard denominator storage accounting. No stage shares borrowed storage as independently owned output. Existing exact Rational addition/multiply/divide, normalization and comparison remain sole numerical authority; CRAT-LOCAL1 and IRAT-LOCAL1 do not duplicate a rational codec or publicly expose new constructors. Temporary reciprocal and negated copies use the same granted work/retained custody; no mutation of source.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [arithmetic.contract.md](arithmetic.contract.md) · [complex.contract.md](complex.contract.md) · [interval.contract.md](interval.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-C9EB756AA1F028C597D4-R194-01.** Candidate-owned Rational copies MUST be independently charged canonical values; zero, negate and reciprocal use existing exact semantics.

**TEST-C9EB756AA1F028C597D4-R194-01 (NotRun; verifies REQ-C9EB756AA1F028C597D4-R194-01).** Borrow Rat(−3/4), need negate +3/4 as owned copy, deny output denominator hold after numerator work. No copied Rational or composite result transfer, source remains −3/4 with original ticket. Rat zero copy is 0/1, no negative zero.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 216 — Exact attempt lineage of both rational members

**REQ-C9EB756AA1F028C597D4-R216-01.** `matches_attempt` MUST require both numerator and denominator to match original Resource-owned AttemptLineage independently. Rational zero is not backing-free: canonical numerator zero has no magnitude, denominator one does and must match exact attempt. Mixed same-ledger canonical pair never qualifies a complete exact-attempt scalar. Existing checked release settles both members; no normalization, permission, wire or release authority follows from matching.

**TEST-C9EB756AA1F028C597D4-R216-01.** Actual `tests::exact_attempt_lineage_rejects_same_ledger_mixed_numeric_members` checks genuine, mixed sibling and zero-rational cases and exact settled charges. Actual standalone Value fixture checks mixed canonical rational rejection, canonical zero with charged denominator and charged copy.

The specific scoped local checks do not assert overall production qualification or mutate existing profile activation; broad runtime evidence remains NotRun.


## Rev229 — atomic private typed batch and original custody

**REQ-C9EB756AA1F028C597D4-R229-01.** MUST preserve independently charged exact numerator and denominator through original BigInt custody, never refunding unknown. No new rational or terminal proof.

**TEST-C9EB756AA1F028C597D4-R229-01 (NotRun in design; verifies REQ-C9EB756AA1F028C597D4-R229-01).** Actual scalar custody fixture: exact Rational retained backing, subsequent release/admission/snapshot refused. Prior numeric regression. Actual scoped local evidence separately registered.


## R232 exact bounded factorization and custody

Strict reduced-pair admission MUST independently settle its privately calculated divisor and both consumed member owners on a failed scope, validation or resource check; no denominator-sign adjustment or GCD repair occurs in this received path. Success preserves the original reduced numerator and positive denominator. Acceptance: direct (2,4),(1,0),(1,−2),(0,2), foreign numerator and canonical negative fraction tests verify no outstanding private member charge after refusal.

REQ-C9EB756AA1F028C597D4-R232-01 / TEST-C9EB756AA1F028C597D4-R232-01 — runtime observation remains separate from this contract.
