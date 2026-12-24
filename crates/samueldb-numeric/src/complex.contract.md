---
document_id: "SDB-DOC-430D7A56D35F88351E35"
title: "Rust contract: crates/samueldb-numeric/src/complex.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/complex.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/complex.contract.md"
implementation_path: "crates/samueldb-numeric/src/complex.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-430D7A56D35F88351E35-9E73E878F3","REQ-430D7A56D35F88351E35-53D0C7ED15","REQ-430D7A56D35F88351E35-R148-01","REQ-430D7A56D35F88351E35-R148-02","REQ-430D7A56D35F88351E35-R193-01","REQ-430D7A56D35F88351E35-R194-01","REQ-430D7A56D35F88351E35-R195-01","REQ-430D7A56D35F88351E35-R196-01","REQ-430D7A56D35F88351E35-R233-01"]
test_ids: ["TEST-430D7A56D35F88351E35-2B1D6194EB","TEST-430D7A56D35F88351E35-82B97136A0","TEST-430D7A56D35F88351E35-AB7845C4C1","TEST-430D7A56D35F88351E35-R148-01","TEST-430D7A56D35F88351E35-R148-02","TEST-430D7A56D35F88351E35-R193-01","TEST-430D7A56D35F88351E35-R194-01","TEST-430D7A56D35F88351E35-R195-01","TEST-430D7A56D35F88351E35-R196-01","TEST-430D7A56D35F88351E35-R233-01"]
referenced_requirement_ids: ["F44","P004","P099"]
prior_document_sha256: "d1a7acabf372c87bfef3335ba52437906eb6687ccd2f158f0a3f6226d2238c61"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4199a01f7178b3652e5bb7820f6d3d0fa082c7de917690527972dd896d85cbb8"
paired_requirement_tests: [{"requirement":"REQ-430D7A56D35F88351E35-R148-01","test":"TEST-430D7A56D35F88351E35-R148-01","status":"NotRun"},{"requirement":"REQ-430D7A56D35F88351E35-R148-02","test":"TEST-430D7A56D35F88351E35-R148-02","status":"NotRun"},{"requirement":"REQ-430D7A56D35F88351E35-R193-01","test":"TEST-430D7A56D35F88351E35-R193-01","status":"NotRun"},{"requirement":"REQ-430D7A56D35F88351E35-R194-01","test":"TEST-430D7A56D35F88351E35-R194-01","status":"NotRun"},{"requirement":"REQ-430D7A56D35F88351E35-R195-01","test":"TEST-430D7A56D35F88351E35-R195-01","status":"NotRun"},{"requirement":"REQ-430D7A56D35F88351E35-R196-01","test":"TEST-430D7A56D35F88351E35-R196-01","status":"NotRun"},{"requirement":"REQ-430D7A56D35F88351E35-R233-01","test":"TEST-430D7A56D35F88351E35-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select admitted complex op/descriptor/codec set, zero-division mapping and pair budget qualification."}
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
approved_design_scopes: ["CRAT-LOCAL1: D4 scoped; runtime NotRun"]
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
---

# Rust contract: crates/samueldb-numeric/src/complex.rs

**Revision 042 P004:** [Candidate refinement](../../../docs/implementation/213-p004-exact-complex-rationals.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/complex.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified ordered exact real/imaginary Rational components, operation and scoped work grant → owned exact result or typed refusal.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Require canonical Rational components and exact context; perform only admitted exact operations, with no default ordering, rounding or narrowing to a real number.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue/Inexact/OutOfBudget; no ambient float or unlimited expansion

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject unsupported precision and preserve exact synthetic expected value
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact arithmetic boundaries and executable counterexamples (R081)

Use the admitted rational pair algebra without implicit scalar ordering or projection. (1+2i)/(3+4i)=(11/25)+(2/25)i and divisor (0,0) returns a domain refusal before publication. A tight grant may reject the operation instead of dropping the imaginary part or using approximate host arithmetic.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-008), [M10-056](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-056), [M39-056](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-056).

For candidate complex values pin one component domain and context; construct ordered real/imaginary pair, require exact components for exact operations and avoid default total ordering. Test (1+i)(1−i) with exact rational components whose denominators are 1 yields (2,0); switching one component to an unqualified rounded context refuses rather than silently broadening both.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

DivideComplexRational takes two admitted real/imaginary rationals and one bounded exact context. Compute s=c²+d² and refuse zero before dividing, then form ((ac+bd)/s,(bc−ad)/s), stage both normalized components, and transfer together under one result grant. Fixture (1+i)/(1−i)=0+i; its nonzero imaginary part forbids explicit real narrowing, and division by 0+0i returns no component.

## Paired interface R093 · N07

[Integration rule N07](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n07) · [Counterpart](../../../crates/samueldb-numeric/src/sign.contract.md).

N07 ← crates/samueldb-numeric/src/sign.contract.md. ConjugateComplexRational takes P004-qualified ordered canonical components and grant, delegates imaginary negation to exact canonical arithmetic, and publishes both components together. Fixture conjugating (1,−3/2) yields (1,3/2), (1,0/1) retains canonical zero, and no component is returned if the imaginary admission/negation fails. Conjugation does not authorize numerical order, implicit real narrowing or rounded complex.

## Implementation acceptance R094-MODEL-10

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under P004, input exact (2,3) divided by (1,2) yields (8/5,−1/5) using shared computed positive norm-square 5 and emits both reduced components under one result grant. Revoke grant after forming real part: no partial complex value is retained. Zero complex divisor refuses at exact domain boundary; unsupported rounding or numerical ordering stays outside the profile.

## End-to-end schedule R100-N03-3

[Implementation schedule N03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n03) · [Step 1](../../../crates/samueldb-numeric/src/bigrational.contract.md#end-to-end-schedule-r100-n03-1) · [Step 2](../../../crates/samueldb-numeric/src/sign.contract.md#end-to-end-schedule-r100-n03-2). Documentary acceptance only; not executed.

N03 role 3/3 · Multiply original first operand by the admitted conjugate (1/2,−1/4) under P004: real 9/16, imaginary −3/4, stage both components then transfer atomically. Interrupted imaginary work returns no lone real part; complex result does not acquire mathematical ordering or implicit narrowing. Confirm both original operands and previous externally stored state unchanged on refusal.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In separately qualified P004 R100-N03, record normalized complex operands (3/2,−3/4) and conjugated (1/2,−1/4), then compare observed output to independent exact component products (9/16,−3/4). Inject imaginary-component work failure after the real component is staged. Any real-only owned output, changed source operands or retained partial result charge blocks qualification; a rounded complex result is not parity.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

For optional P004 take ordered canonical Rational components from the numeric owner and an exact operation/context with paired output grant. Validate both operands and divisor domain before component arithmetic, then transfer both normalized components to the typed caller together. Missing supported context or grant cannot yield real-part-only output, implicit scalar narrowing or a rounded complex fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

P004 admits both reduced components or none under exact operation/context. Zero complex divisor is domain refusal; work exhaustion after completing one component withholds that component and leaves no partial complex result. Dispose of private rational intermediates without narrowing imaginary output away; retry only complete qualified operands/grant, not a scalar shortcut or rounded complex fallback.

## Master clause reconciliation R119 M10-056

[Pinned master clause M10-056](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L549-L549) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m10-056). Reviewed-partial; design only, runtime NotRun.

Under qualified P004 preserve ordered real/imaginary Rational pair in construction, equality and serialization; equal magnitudes are not equal complex values. Explicit real narrowing requires imaginary canonical zero, not a tiny approximate cutoff. Compare (1,0) versus (0,1) as distinct despite norm-squared one; no ordinary total order or same-shape two-scalar reinterpretation is qualified by the exact complex profile.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later P004 exact complex candidate: canonical reduced rational components and explicit context are prerequisites, not implied by first scalar Rational arithmetic. Refuse unsupported ordering, rounded or real-narrowing behavior; any partial component must remain private. Exit needs independent identity/product/quotient and zero-domain/refusal fixtures, including atomic component transfer under [ p004 exact complex rationals](../../../docs/implementation/213-p004-exact-complex-rationals.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

For separately admitted P004 use numeric's exact Rational operations with resource/error only. The qualified caller supplies descriptor and pair domain; return exact ordered pair atomically instead of importing types/encoding to infer mathematical order or wire shape. Unavailable second component, required exact context or output grant refuses both components, with no implicit real narrowing or approximate substitution.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-P004-DIV: in admitted exact ComplexRationalV1, divide (2,−1) by (1,2); independent conjugate oracle gives (0,−1), with canonical Rational zero in real component. Capture both component values and atomic ownership after shared exact norm-square 5. Inject refusal after real part is staged and confirm no part returns; independently unauthorized real narrowing refuses despite one zero component. No rounded complex or implicit ordering qualification.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-012 · ExactComplexRational](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-012)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L43: literal candidate | Review context |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R115 | Review section |
| Serialization | L85: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R123 | Review section |
| Observability | L63: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-430D7A56D35F88351E35-9E73E878F3 | 14 | requirement_group |
| REQ-430D7A56D35F88351E35-53D0C7ED15 | 19 | requirement_group |
| TEST-430D7A56D35F88351E35-2B1D6194EB | 24 | evidence_group |
| TEST-430D7A56D35F88351E35-82B97136A0 | 63 | evidence_group |
| TEST-430D7A56D35F88351E35-AB7845C4C1 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional P004: two canonical exact rational components, admitted complex operation and charged context → atomic ordered pair, not scalar.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [213-p004-exact-complex-rationals.md](../../../docs/implementation/213-p004-exact-complex-rationals.md) · [bigrational.contract.md](bigrational.contract.md) · [arithmetic.contract.md](arithmetic.contract.md).

### Normative behaviour and paired verification

**REQ-430D7A56D35F88351E35-R148-01.** MUST charge and stage both exact rational components; multiplication uses (ac-bd,ad+bc) and division uses nonzero c²+d². Zero complex divisor refuses before component division; no partial result.

**TEST-430D7A56D35F88351E35-R148-01 (NotRun; verifies REQ-430D7A56D35F88351E35-R148-01).** NotRun: (2+3i)*(4-i)=11+10i; (1+2i)/(3+4i)=11/25+2/25 i. Qualify all exact components; divide by 0+0i refuses and returns neither.

**REQ-430D7A56D35F88351E35-R148-02.** MUST retain imaginary component and exact type identity; no default total order, real narrowing, rounded or host approximation. On insufficient second-component grant retire complete staged pair without source changes.

**TEST-430D7A56D35F88351E35-R148-02 (NotRun; verifies REQ-430D7A56D35F88351E35-R148-02).** NotRun: attempt real conversion of (3,1/7), default comparison of distinct complex values, and division output with second component hold denied; all refuse their unqualified operations, no first-component success.

### Applicability and open decisions

Not G1-V. Descriptor/encoding and admitted consumer conversion are separately owned; no persistent or transaction authority.

**Open before D4:** P004 operation and real-narrowing gates and exact pair resource proof still need qualification; no implicit wider complex math functions.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

For P004 exact Rational pairs, stage multiplication/division through the canonical arithmetic owner. For inputs (a,b) and (c,d), division denominator D=c²+d²: real=(ac+bd)/D, imaginary=(bc−ad)/D. Zero divisor detected from both components before quotient work; exact denominator positive. Reuse only charged intermediates, not host scalar floats or pair partial results. Retire all temporaries if either component fails.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [213-p004-exact-complex-rationals.md](../../../docs/implementation/213-p004-exact-complex-rationals.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-430D7A56D35F88351E35-R193-01.** Complex division MUST test the joint exact zero denominator and transfer both normalized Rational components atomically.

**TEST-430D7A56D35F88351E35-R193-01 (NotRun; verifies REQ-430D7A56D35F88351E35-R193-01).** (3−2i)/(1+2i) = −1/5 − 8/5 i, independently calculated. Force budget failure after real normalized component; transfer no pair, original immutable operands unchanged. Divide by (0,0) refuses.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select admitted complex op/descriptor/codec set, zero-division mapping and pair budget qualification..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Exact selected library cell: inherit existing Rev158 G1-V numeric src roles arithmetic.rs, bigdecimal.rs, bigint.rs, bigrational.rs, comparison.rs, conversion.rs, digit_count.rs, formatting.rs, lib.rs, limb.rs, parsing.rs, precision.rs, sign.rs; append exactly ONE existing leaf (rounding.rs for RND-Q1, complex.rs for CRAT-LOCAL1, interval.rs for IRAT-LOCAL1). Total 14 numeric source roles each. All other optional source files excluded, including other two proposed leaves; ordinary G1-V remains at 13 with all three excluded. Candidate selector names in design only: numeric-rnd-q1, numeric-crat-local1, numeric-irat-local1; each defaults off, implies g1-v in the Numeric target only, rejects joint selection. Numeric direct edges are exactly resource and error, each using existing g1-v, defaults off; no dev/build/proc-macro/external dependency, new target or graph. Reuse existing x86_64-unknown-linux-gnu library target and edition2021; tests in private cfg(test) leaf, no added source path or test target. Actual source and graph not created or observed. Inherited dependency closure: Resource g1-v selects accounting.rs, admission.rs, backpressure.rs (synchronous complete-page admission only), budget.rs, estimate.rs, lib.rs, reservation.rs, usage.rs; excludes priority.rs. Error g1-v selects diagnostic.rs, error.rs, error_category.rs, error_code.rs, error_context.rs, lib.rs, result.rs. Exact normal workspace edges Numeric→Resource, Numeric→Error, Resource→Error; Error→none. Thus 14+8+7=29 existing source roles in each isolated cell (28 inherited, one distinct new Numeric leaf). No host/build/dev/proc-macro/external additions.

Use a currently admitted RequestGrant and immutable borrowed operands. Outer owner first validates handle and scope, action and this exact selected profile, then clock/cancel/lifetime/deadline using existing native order. A local checkpoint observes scope-valid grant/stop, then admits work for actual inspection, semantic validation and arithmetic; no verdict on uninspected inputs. InvalidValue is used for proved malformed domain and the established division_by_zero reason. Withhold incomplete results on Cancelled/Deadline/Expired/ResourceExhausted; Unsupported for admitted scope with an unselected operation/profile. Use checked grant/usize bounds before arithmetic or allocation, and explicit measured retained backing via resource-owned RetainedTicket and ChargedBuffer. Each existing exact BigInt/BigRational primitive consumes charged work and returns owned canonical result or G1vError. Hold child charges across simultaneous intermediate lifetimes; never treat future scratch release as available capacity. Use fallible copies for borrowed results, including zero/one constructors; no infallible allocating Clone. Dispose or settle partially staged owned results before returning tickets; if cleanup unconfirmed retain original custody. Revalidate at final local transfer; release whole result once, never a prefix. Numeric result is not database publication; no network, storage, schema or query authority. No work uses a mutable shared cache; deterministic serial reference arithmetic. No mathematical digit-count ceiling beyond actual resource grant and host capacity.

**Exact private semantic interface CRAT-LOCAL1:** ComplexPair=(owned canonical BigRational re,im), immutable, private constructor. Operations consume borrowed canonical input with the original RequestGrant; return Result<typed output,G1vError>. Make(re:&Rat,im:&Rat)→ComplexPair makes two fallible retained copies; Embed(re:&Rat)→ComplexPair yields checked copy and Rat(0/1); Narrow(z:&Pair)→Rat only if imaginary numerator is exactly zero, otherwise Inexact (no scalar-domain substitution). Equal(a:&Pair,b:&Pair)→bool compares componentwise exact canonical pair identity, short-circuit false only after proof, never Equal from refusal. Add and Subtract→Pair componentwise; subtraction uses exact rational addition with private charged sign-inverted copy. Conjugate→Pair copies real and negates imaginary; negate canonical zero as zero. Multiply→Pair schedules p=ac,q=bd,r=ad,t=bc, then (p−q,r+t); release p/q/r/t as soon as consumed and no longer borrowed. Divide→Pair first prove (c,d) not both zero before expensive work, form c²,d², sum D>0, then numerators ac+bd and bc−ad, divide each by D. NormSquared→Rat computes a²+b². All products and sums reuse exact scalar owner kernels; no magnitude root, transcendentals, total order, conversion by display or approximate alternate. Equality uses existing exact proof; no encoding to decide. The private Pair components are owned by the result together: retain real while constructing imaginary and charge simultaneously retained intermediates; drop and settle both on failure. No partial real/tangent, partial norm or stage returned. Add/Subtract/Multiply/Divide use one staged pair result, not two independent caller transactions. Output Rat for Narrow/NormSquared is private and still subject to checked copy/transfer, not published database conversion. Computation only; public ComplexRationalV1 descriptor, wire/register and schema unavailable.

**Independent oracle CR01–05**: (3/2,−3/4)+(1/2,1/4)=(2,−1/2); subtraction=(1,−1); product=(15/16,0); quotient=(9/5,−12/5), conjugate first=(3/2,3/4), norm squared first=45/16. Embed 7/11 gives (7/11,0/1); narrow embedded returns 7/11; narrow nonreal refuses. Divide by (0/1,0/1) invalid; force insufficient second result hold after prepared first and observe unchanged source/no result or orphan charge; unknown/unselected operation refuses with zero optional dispatch.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [213-p004-exact-complex-rationals.md](../../../docs/implementation/213-p004-exact-complex-rationals.md) · [bigrational.contract.md](bigrational.contract.md) · [arithmetic.contract.md](arithmetic.contract.md) · [comparison.contract.md](comparison.contract.md) · [lib.contract.md](../../samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../samueldb-error/src/lib.contract.md) · [Cargo.toml.contract.md](../../samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../samueldb-error/Cargo.toml.contract.md).

**REQ-430D7A56D35F88351E35-R194-01.** CRAT-LOCAL1 MUST compute the listed exact local pair operations as one operation over canonical rationals and no partial/approximate output.

**TEST-430D7A56D35F88351E35-R194-01 (NotRun; verifies REQ-430D7A56D35F88351E35-R194-01).** CR01–05: use independent rational pair oracle for add/subtract/product/division/conjugation/norm, compare embedded and narrowed exact values; prove zero-divisor, nonreal narrowing, unavailable operation and post-real-result budget failure; both candidate component charges accounted. Rust acceptance NotRun.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-numeric/src/complex.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): CRAT-LOCAL1. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-430D7A56D35F88351E35-R195-01.** Preserve the approved role boundary for CRAT-LOCAL1; do not use its documented handoff to widen the component or assert execution.

**TEST-430D7A56D35F88351E35-R195-01 (NotRun; verifies REQ-430D7A56D35F88351E35-R195-01).** RV195-APPROVAL-complex.contract.md: verify this exact role against Rev194 scope membership CRAT-LOCAL1; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. numeric-crat-local1 -> tests/integration/numeric_extended_profiles.rs (relative ../../../tests/integration/numeric_extended_profiles.rs).

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [numeric_extended_profiles.contract.md](../../../tests/integration/numeric_extended_profiles.contract.md).

**REQ-430D7A56D35F88351E35-R196-01.** crates/samueldb-numeric/src/complex.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-430D7A56D35F88351E35-R196-01 (NotRun; verifies REQ-430D7A56D35F88351E35-R196-01).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/numeric_extended_profiles.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R233 actual private candidate implementation boundary

An implemented private CRAT-LOCAL1 Cartesian pair leaf uses only canonical Rational copies, existing exact add/multiply/divide/comparison, charged sign-inverted copies for subtraction, and one checkpointed complete pair handoff. No public Complex type, mathematically ordered key, codec, transcendental, implicit conversion or activated public profile. A proved nonzero imaginary part refuses narrow as Inexact; proved zero pair divisor refuses division. Retain real while forming imaginary and settle on failed second stage; norm/narrow transfer one whole Rational. Attach the approved R197 numeric_extended_profiles.rs only as a private selected cfg(test) child; ordinary compilation must never include it. Acceptance: exact CR01–05 fixtures and −1/5−8/5i signed quotient, cancellation after real component and explicit four-byte second-component memory refusal with immediate retained charge observation. Actual selected local evidence separate; default manifest unchanged.

REQ-430D7A56D35F88351E35-R233-01 / TEST-430D7A56D35F88351E35-R233-01 — runtime observation remains separate from this contract.
