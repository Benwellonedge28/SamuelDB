---
document_id: "SDB-DOC-3FFD58631CAA36E68AD3"
title: "Rust contract: crates/samueldb-numeric/src/comparison.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 194
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/comparison.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/comparison.contract.md"
implementation_path: "crates/samueldb-numeric/src/comparison.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3FFD58631CAA36E68AD3-9E73E878F3","REQ-3FFD58631CAA36E68AD3-53D0C7ED15","REQ-3FFD58631CAA36E68AD3-R148-01","REQ-3FFD58631CAA36E68AD3-R148-02","REQ-3FFD58631CAA36E68AD3-R172-01","REQ-3FFD58631CAA36E68AD3-R187-01","REQ-3FFD58631CAA36E68AD3-R194-01"]
test_ids: ["TEST-3FFD58631CAA36E68AD3-2B1D6194EB","TEST-3FFD58631CAA36E68AD3-A7E75369AE","TEST-3FFD58631CAA36E68AD3-D1764D4AC7","TEST-3FFD58631CAA36E68AD3-R148-01","TEST-3FFD58631CAA36E68AD3-R148-02","TEST-3FFD58631CAA36E68AD3-R172-01","TEST-3FFD58631CAA36E68AD3-R187-01","TEST-3FFD58631CAA36E68AD3-R194-01"]
referenced_requirement_ids: ["F05","F06","F07","F44","P009","P099"]
prior_document_sha256: "799e8d33b47abd9f2d15674c54503bf154e594f2978210d832e3bdde6bbf03ad"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "64c77674db6f86e5fd76deac5f7a48d3961c7cac4cb30ea8537674bd4f8f9790"
paired_requirement_tests: [{"requirement":"REQ-3FFD58631CAA36E68AD3-R148-01","test":"TEST-3FFD58631CAA36E68AD3-R148-01","status":"NotRun"},{"requirement":"REQ-3FFD58631CAA36E68AD3-R148-02","test":"TEST-3FFD58631CAA36E68AD3-R148-02","status":"NotRun"},{"requirement":"REQ-3FFD58631CAA36E68AD3-R172-01","test":"TEST-3FFD58631CAA36E68AD3-R172-01","status":"NotRun"},{"requirement":"REQ-3FFD58631CAA36E68AD3-R187-01","test":"TEST-3FFD58631CAA36E68AD3-R187-01","status":"NotRun"},{"requirement":"REQ-3FFD58631CAA36E68AD3-R194-01","test":"TEST-3FFD58631CAA36E68AD3-R194-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# Rust contract: crates/samueldb-numeric/src/comparison.rs

**Revision 044 P009:** [Candidate refinement](../../../docs/implementation/251-p009-cross-type-numeric-comparison.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/comparison.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Two numbers in a qualified same or explicitly converted context yield an exact ordering result.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve sign before magnitude, use checked rational comparisons and sparse decimal comparison without silently coercing through floating point.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Incompatible domains or work refusal do not become Less, Equal or Greater by fallback.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** 9 × 10^100000 compares below 1 × 10^100001 under a grant too small to render either expansion.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact affine uncertainty envelopes (R072)

Compare measurement points only with an admitted common basis and compatible classes. A closed uncertainty envelope is containment evidence, not a rule that overlapping observations compare equal. No total ordering of uncertainty objects is implied by point comparator eligibility; refuse unqualified interval/equality projections.

## Numeric façade, canonical text and expression boundaries (R082)

Return mathematical order only for admitted domains, via explicit conversion when required; comparator qualification is independent of presentation-scale/opaque representation identity. For Decimal 1.0 and 1.00 the exact numeric order yields equality, while a format-preserving round trip may retain different metadata. Sign/zero comparison occurs before charged magnitude comparison; no float or raw wire-byte comparison.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-011](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-011), [M10-036](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-036), [M10-045](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-045), [M39-060](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-060).

Use sign then high-to-low normalized limb comparison for integers, reversing magnitude order for negatives, and compare fractions with exact denominator-positive evidence and budgeted cross-products/reduction. Floats compare only in the qualified finite-value comparison context; no approximate key fallback. Fixture −10<−2, 2/3<3/4, and unknown float exception ordering refuses instead of inventing total order.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CompareDecimal takes two canonical Decimals in one exact context and a bounded digit-work grant. Order signs first; compare e+digits(abs(coefficient))−1 as exact integers; only if equal compare coefficient streams right-padded logically with zero to the longer coefficient length, reversing for negatives. Fixture 12×10^4 > 119×10^3 even with equal adjusted exponents; comparing very distant exponents needs no alignment, but unresolved digit-work exhaustion returns no ordering.

## Paired interface R091 · G02

[Integration rule G02](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g02) · [Counterpart](../../../crates/samueldb-numeric/src/conversion.contract.md).

G02 ← crates/samueldb-numeric/src/conversion.contract.md. CompareExactP009(preparedPair,comparisonGrant) checks both identities and their signed canonical proof, compares signs then charged exact cross-products as needed, and leaves storage values/tags unchanged. Fixture Decimal 0.1 < 3602879701896397×2^-55; unqualified Float-special or insufficient exact work yields no Less/Equal/Greater and cannot produce a common storage key.

## Implementation acceptance R094-MODEL-06

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Exact Decimal comparison fixture −9999×10^99 < −1×10^103 is false: adjusted exponent 102 < 103 makes the first magnitude smaller, so expected Greater. Compare without exponent-alignment allocation; losing permission or comparator work never yields Equal. Accept only relation enum under the qualified exact comparator and zero retained comparison scratch at return.

## End-to-end schedule R099-N02-2

[Implementation schedule N02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n02) · [Step 1](../../../crates/samueldb-numeric/src/bigdecimal.contract.md#end-to-end-schedule-r099-n02-1) · [Step 3](../../../crates/samueldb-encoding/src/canonical.contract.md#end-to-end-schedule-r099-n02-3). Documentary acceptance only; not executed.

N02 role 2/3 · Compare adjusted exponents for A/B (both 9), then pad only virtual digits to compare 125 versus 130, reverse for negatives: A > B. Materializing an aligned giant Decimal is not required. Revoke order-work grant during equal-exponent comparison and expect no Less/Equal/Greater and no widening; drop private digit scratch.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R099-N02 preserve complete observed comparison result and both operand descriptors. Independent exact magnitudes are 1,250,000,000 and 1,300,000,000, so signed A>B despite equal adjusted exponent 9. Exhaust compare work while examining coefficient digits and prove no transferred ordering enum and closed private work; accidentally reporting Equal on exhaustion or reusing byte-order comparison blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require canonical operands and explicitly admitted type/comparison context from the owning type/caller boundary; mixed-domain use needs the named exact qualification and charged arithmetic before comparison. Return only a typed order result to the caller, not mutated values, byte ordering, or equality proof in another domain. Missing comparator edition, unqualified unit/context or exact work must stop comparison rather than selecting a display or float ordering.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Return equality only when exact typed comparison establishes equality under the pinned comparator. Incompatible domains or insufficient exact work do not yield Equal, Less or Greater and cannot seed a key or ordering decision. Close private comparison work, preserve originals, and retry only with eligible context/budget (or separately authorized explicit conversion); canonical CV1 byte equality/order is not a fallback ordering.

## Master clause reconciliation R119 M10-069

[Pinned master clause M10-069](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L565-L565) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m10-069). Reviewed-partial; design only, runtime NotRun.

Choose comparison operation by declared domain and context before any algorithm: same-domain Decimal comparator can use effective exponent and virtual digits, while explicit P009 compares exact finite stored values through budgeted rational proof. Numerically equal input tags need not become the same storage identity or legal implicit cast. Unknown compatibility or a resource limit cannot become Equal even if approximate host comparison would say so.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required for admitted same-domain exact comparisons: Integer key order and exact Decimal/Rational semantics must not depend on canonical-frame byte order or host rounding. If workload/descriptor context is unavailable, refuse exact compare/scan rather than returning Equal. Exit with signed wide Integer order, Decimal adjusted exponent and Rational comparison under bounded grants in [g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md); optional mixed P009 is not required here.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Qualified numeric contexts and checked work enter through admitted value/operation inputs; numeric's direct edges remain resource/error only. It returns exact comparator outcome, not index order encoding or cross-model precedence. Types/model callers own nullable/hidden and comparator-selection semantics. No dependency on encoding/query/index to determine order, and uncertain exact comparison refuses rather than canonical byte order or approximate host comparison.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-DEC-ORDER: compare Decimal(−123,9) and Decimal(−122,9); both adjusted leading exponents are 11, but independent exact order is first Less. Approve only if comparison charges digit work and releases scratch, and no fabricated Equals on refusal before the decisive digit. Record scoped comparator identity and observed result, not a comparison of presented or encoded bytes.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-011

**Decimal adjusted exp order.**

- **Input and exact expected result:** Let E=2^100; compare (91,E-1) and (101,E-2). Both adjusted leading exponents E; virtual digit streams 910 and 101 imply first greater.
- **Scope, failure and reviewer evidence:** Unqualified work refuses cleanly; adequate coefficient-size grant must not materialize either power of ten.

### LN-NUM-012

**Decimal negative order.**

- **Input and exact expected result:** At E=2^100, compare (-91,E-1) and (-101,E-2); same adjusted exponent and reversed magnitudes imply first smaller.
- **Scope, failure and reviewer evidence:** Check negative sign routing and coefficient-size evidence; no host-sized exponent conversion or implicit rounded comparison.

### LN-NUM-020

**Rational compare cross product.**

- **Input and exact expected result:** Let A=2^96; compare A/(A+1) with (A+1)/(A+2); first is smaller because right cross-product exceeds left by one.
- **Scope, failure and reviewer evidence:** Require exact product work or ResourceExhausted; neither float equality nor broad subtraction may stand in for the ordered verdict.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-011 · ExactCrossTypeNumericProjection](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-011)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L67: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3FFD58631CAA36E68AD3-9E73E878F3 | 14 | requirement_group |
| REQ-3FFD58631CAA36E68AD3-53D0C7ED15 | 19 | requirement_group |
| TEST-3FFD58631CAA36E68AD3-2B1D6194EB | 24 | evidence_group |
| TEST-3FFD58631CAA36E68AD3-A7E75369AE | 67 | evidence_group |
| TEST-3FFD58631CAA36E68AD3-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Canonical mathematical operands and admitted typed comparator context + work hold → exact Less/Equal/Greater or typed refusal. Nullable/key-domain semantics remain upper layer.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [251-p009-cross-type-numeric-comparison.md](../../../docs/implementation/251-p009-cross-type-numeric-comparison.md) · [bigrational.contract.md](bigrational.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md).

### Normative behaviour and paired verification

**REQ-3FFD58631CAA36E68AD3-R148-01.** MUST compare same-domain values deterministically: sign and zero before magnitude; rational exact cross-products; decimal compare adjusted leading position and only virtual trailing zeros. Budget failure is no order.

**TEST-3FFD58631CAA36E68AD3-R148-01 (NotRun; verifies REQ-3FFD58631CAA36E68AD3-R148-01).** NotRun: -123*10^50 compared with -1229*10^49 is Less, using equal adjusted exponent and bounded significant digits; compare -13/17 and -3/4 as Less using exact products 52>51 with sign reversal.

**REQ-3FFD58631CAA36E68AD3-R148-02.** MUST require explicit P009 admission for cross-type comparator; exact stored value equality does not rewrite representation, display scale or cast rights. Mixed unsupported domains or exhausted rational conversion refuse; no byte or host-float fallback.

**TEST-3FFD58631CAA36E68AD3-R148-02 (NotRun; verifies REQ-3FFD58631CAA36E68AD3-R148-02).** NotRun: bind P009 and compare exact decimal c=125,e=-3 with Rational 1/8 -> Equal; compare under unqualified mixed profile -> refuse; verify source type identity and bytes unchanged.

### Applicability and open decisions

Numeric owns mathematical comparator; types owns registered comparator IDs, query null/missing, index key serialization belongs encoding/index owner.

**Open before D4:** Confirm P009 type/operator binding, rational intermediate bounds, exact ordering oracle and implementation evidence.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 typed local G1-V candidate only for canonical Integer key and Integer SUM. Wider Decimal/Rational notes refer only to separate unselected future qualifiers. No source, graph, encoding or comparator profile activation.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [251-p009-cross-type-numeric-comparison.md](../../../docs/implementation/251-p009-cross-type-numeric-comparison.md).

**REQ-3FFD58631CAA36E68AD3-R172-01.** The numeric comparator used by GROUP0 MUST compare exact canonical Integer signs, then limb lengths/significant words for same-sign magnitudes, reversing magnitude order for negatives; equality requires exact value. The grouping owner places explicit typed Null last and never feeds it to numeric comparison. Mixed types, missing cells and an exhausted comparison grant do not produce equality or order.

**TEST-3FFD58631CAA36E68AD3-R172-01 (NotRun; verifies REQ-3FFD58631CAA36E68AD3-R172-01).** NotRun: Sort keys -257,-256,-1,0,1,255,256,257 and Null with duplicated -256; expect numeric ascending Null last even where encoding order differs. Reject Decimal 256.0 and compare-with-insufficient-grant without merging.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

The new proposed ordering cell uses only existing exact canonical Integer comparison. Compare signs, magnitudes and significant limbs according to Numeric contract, reverse magnitude order for negatives. Numeric returns mathematical relation only after required comparison work succeeds; Query owns explicit NULL-last and ordinal tie handling. Numeric does not compare ordinal, NULL, encoded payload or projections. An exhausted comparison grant is a refusal, never Equal or a partially computed relation.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md).

**REQ-3FFD58631CAA36E68AD3-R187-01.** Numeric MUST return exact Integer comparison or refusal, never a rounded tie or guessed order under an insufficient grant.

**TEST-3FFD58631CAA36E68AD3-R187-01 (NotRun; verifies REQ-3FFD58631CAA36E68AD3-R187-01).** O-12: compare -2^128-1, -2^128, 2^128, 2^128+1; equal-prefix positive limbs require exact inspection. Deny needed comparison work and assert no comparison relation.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Compare borrowed canonical magnitudes for RND-Q1 exact r<d and r versus d−r; comparisons are fallible and check the work hold before significant limbs. CRAT-LOCAL1 exact equality compares canonical component values independently, properly distinguishing an uninspected component and proved inequality. IRAT-LOCAL1 exact endpoint order uses existing scalar Rational compare, never float or byte order. Every returned Ordering is an exact proved result; cancellation or resource refusal never maps to Equal. No mathematical order for Pair/Interval carriers, no new exported comparator or tie-break based on source identity.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [bigint.contract.md](bigint.contract.md) · [bigrational.contract.md](bigrational.contract.md) · [rounding.contract.md](rounding.contract.md) · [complex.contract.md](complex.contract.md) · [interval.contract.md](interval.contract.md).

**REQ-3FFD58631CAA36E68AD3-R194-01.** All candidate ordering/equality MUST rely on completed existing exact scalar comparisons; refused work cannot produce a scalar or composite equality.

**TEST-3FFD58631CAA36E68AD3-R194-01 (NotRun; verifies REQ-3FFD58631CAA36E68AD3-R194-01).** Use rationals (2^128+1)/3 and 2^128/3 to distinguish exact endpoint order independently of host Float; injected work refusal before decisive comparison produces no ordering or extrema. Complex inequality may short-circuit a proved unequal first component only.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
