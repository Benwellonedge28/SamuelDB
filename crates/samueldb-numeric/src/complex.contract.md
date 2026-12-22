---
document_id: "SDB-DOC-430D7A56D35F88351E35"
title: "Rust contract: crates/samueldb-numeric/src/complex.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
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
requirement_ids: ["REQ-430D7A56D35F88351E35-9E73E878F3","REQ-430D7A56D35F88351E35-53D0C7ED15","REQ-430D7A56D35F88351E35-R148-01","REQ-430D7A56D35F88351E35-R148-02"]
test_ids: ["TEST-430D7A56D35F88351E35-2B1D6194EB","TEST-430D7A56D35F88351E35-82B97136A0","TEST-430D7A56D35F88351E35-AB7845C4C1","TEST-430D7A56D35F88351E35-R148-01","TEST-430D7A56D35F88351E35-R148-02"]
referenced_requirement_ids: ["F44","P004","P099"]
prior_document_sha256: "d1a7acabf372c87bfef3335ba52437906eb6687ccd2f158f0a3f6226d2238c61"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "087df13917c4e306c005ab6b726b361e83831f54aed63eed78d1f076852173d1"
paired_requirement_tests: [{"requirement":"REQ-430D7A56D35F88351E35-R148-01","test":"TEST-430D7A56D35F88351E35-R148-01","status":"NotRun"},{"requirement":"REQ-430D7A56D35F88351E35-R148-02","test":"TEST-430D7A56D35F88351E35-R148-02","status":"NotRun"}]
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
