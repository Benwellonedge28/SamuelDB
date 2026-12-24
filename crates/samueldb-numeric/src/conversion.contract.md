---
document_id: "SDB-DOC-8392ACC49D5F011211CD"
title: "Rust contract: crates/samueldb-numeric/src/conversion.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/conversion.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/conversion.contract.md"
implementation_path: "crates/samueldb-numeric/src/conversion.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8392ACC49D5F011211CD-813FFB0E44","REQ-8392ACC49D5F011211CD-6D2BA34116","REQ-8392ACC49D5F011211CD-R148-01","REQ-8392ACC49D5F011211CD-R148-02","REQ-8392ACC49D5F011211CD-R214-01","REQ-8392ACC49D5F011211CD-R232-01"]
test_ids: ["TEST-8392ACC49D5F011211CD-A2E94225D0","TEST-8392ACC49D5F011211CD-8DBAC4B228","TEST-8392ACC49D5F011211CD-36E14C9B42","TEST-8392ACC49D5F011211CD-R148-01","TEST-8392ACC49D5F011211CD-R148-02","TEST-8392ACC49D5F011211CD-R214-01","TEST-8392ACC49D5F011211CD-R232-01"]
referenced_requirement_ids: ["F05","F06","F07","F44","P099"]
prior_document_sha256: "50391d6beb3162d614be0b71a7c9fb99ece1b1a8ad4268345579f5c98aeed9cc"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ce91b8d7e75fc8f27e33fe2cf4eb2feddc041f167bad783aaf0f2abad11ae950"
paired_requirement_tests: [{"requirement":"REQ-8392ACC49D5F011211CD-R148-01","test":"TEST-8392ACC49D5F011211CD-R148-01","status":"NotRun"},{"requirement":"REQ-8392ACC49D5F011211CD-R148-02","test":"TEST-8392ACC49D5F011211CD-R148-02","status":"NotRun"},{"requirement":"REQ-8392ACC49D5F011211CD-R214-01","test":"TEST-8392ACC49D5F011211CD-R214-01","status":"Pass"},{"requirement":"REQ-8392ACC49D5F011211CD-R232-01","test":"TEST-8392ACC49D5F011211CD-R232-01","status":"NotRun"}]
r214_evidence: {"scope":"G1-V N10 explicit HalfEven refusal only","status":"Pass","positive_rounded_profile":"NotRun","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-numeric/src/conversion.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/conversion.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A typed exact source and named target context yield a proven exact conversion or an explicitly rounded result with flags.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check target semantics and divisibility before materializing; preserve original exact value unless caller selects a qualified lossy operation.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
5/2 in exact integer mode returns Inexact and 1/3 exact decimal mode returns NonTerminating without auto-rounding.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** 7/40 converts to exact decimal 0.175; an explicit rounded conversion is visibly distinct from exact-only refusal.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V exact conversion gate (R060)

Exact Rational→Decimal factors the reduced positive denominator under budget by repeated divisions by 2 and 5. Produce normalized decimal only for denominator exhausted to 1; NonTerminating requires actually verified remaining other factor. Exhausted grant cannot imply nontermination or silently round. −3/4 yields coefficient −75 and exponent −2; 1/3 exact refuses NonTerminating; if proof cannot run under grant report ResourceExhausted. Conversions require explicit caller intent and do not change stored descriptor or display scale.

## Canonical exact numeric text and casts (R071)

DECINT1 is explicit exact-only conversion of canonical Decimal to Integer. Zero returns zero. A nonzero normalized coefficient at exponent < 0 is nonintegral; fail with the registered exact-conversion reason without expanding powers. For nonnegative exponent compare arbitrary exponent against output/work grant before any host-size narrowing. Only admitted coefficient × 10^exponent may allocate. No rounding, saturation or transfer of display metadata.

## Exact arithmetic boundaries and executable counterexamples (R081)

For exact Rational→Integer, prove normalized denominator divides the numerator before allocating an output; 6/3→2, 3/2 refuses rather than truncating. Explicit quantization is a separate result path with declared target, rounding mode and status; one must not use its success to claim an exact cast.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-015](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-015), [M10-046](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-046), [M10-064](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-064), [M10-070](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-070), [M39-061](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-061), [M39-072](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-072), [M40-013](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-013).

Select conversion by source/target identity and explicit exactness declaration. Reduced Rational expands as finite Decimal only when the denominator contains no prime factors other than 2 and 5, subject to output budget; rounded Float requires named context/status. Fixture 1/8→exact Decimal 0.125, 1/3→NonTerminating for exact Decimal, and Float precision exhaustion cannot justify a lossy fallback.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ToTerminatingDecimal takes a verified reduced rational pair and target context. Count factors of 2 and 5 in positive denominator under charged divisions; after proof residual equals one, let s=max(p,q) and return normalized numerator×2^(s−p)×5^(s−q), exponent −s. Fixture 3/40 yields coefficient 75, exponent −3; 3/14 gives NonTerminating only after residual 7 is witnessed, whereas interruption before witness is budget/cancel refusal, not NonTerminating.

## Paired interface R091 · G02

[Integration rule G02](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g02) · [Counterpart](../../../crates/samueldb-numeric/src/comparison.contract.md).

G02 → crates/samueldb-numeric/src/comparison.contract.md. PrepareP009ExactOperands(qualifiedDomains,finiteInputs,grant) validates the named mixed-type comparison, then preserves each stored mathematical value as exact sign/numerator/positive denominator evidence. This is not a semantic cast or recovery of a preround value; unaffordably large power expansion refuses without inventing a bound or equality.

## Implementation acceptance R094-MODEL-07

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Fixture normalized Rational −7/125 converts to canonical Decimal coefficient −56, exponent −3; −7/126 reduces to −1/18 and cannot terminate. Under authorized budget stop before residual denominator verification, require resource or cancellation outcome and no NonTerminating proof. No partial expansion, scale annotation or approximate fallback may be published.

## End-to-end schedule R098-N03-1

[Implementation schedule N03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n03) · [Step 2](../../../crates/samueldb-numeric/src/rounding.contract.md#end-to-end-schedule-r098-n03-2) · [Step 3](../../../crates/samueldb-encoding/src/type_encoding.contract.md#end-to-end-schedule-r098-n03-3). Documentary acceptance only; not executed.

N03 role 1/3 · For exact normalized Rational N03 1/6, factor denominator 6 to residual 3 before NonTerminating is justified. Inject lost work between removal of 2 and residual proof: return resource/cancel refusal, no status of NonTerminating and no rounded value. Exact 1/8 independently yields Decimal (125,−3) and no display authority; do not create an implicit retry into quantization.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record separate observations for R098-N03 exact positive 1/8→Decimal(125,−3) and exact negative 1/6→NonTerminating only after reduced residual factor 3 is witnessed. Compare to independently calculated integer factorization and signed coefficient/exponent, and stop the grant before residual inspection. Any guessed NonTerminating, switched rounded result, or transferred result ownership after interruption blocks exact conversion signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume canonical numeric source plus explicitly authorized source/target modes and checked work context; compare semantics before selecting the exact conversion path. For Rational-to-Decimal prove residual denominator qualification under the same budget before assigning NonTerminating, then hand canonical mathematical result only to types/caller. No default display scale, rounded fallback or destination schema writes; inaccessible factoring evidence is a resource refusal, not proof the fraction never terminates.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For exact Rational→Decimal, distinguish NonTerminating (a non-1 residual denominator actually proved after removing factors 2 and 5) from ResourceExhausted (proof calculation could not run to completion). Both leave original quotient and no converted value; release private factorization work. More authorized work can allow a new attempt after exhaustion, but the same exact nonterminating request cannot become success by an implicit rounded retry.

## Master clause reconciliation R119 M10-046

[Pinned master clause M10-046](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L531-L531) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m10-046). Reviewed-partial; design only, runtime NotRun.

When converting finite exact source to an explicitly qualified rounded target, retain original exact value identity and report qualified rounding status; converting back recovers only the stored rounded mathematical value, not discarded source digits. Example rounded finite binary approximation to exact Decimal 0.1 cannot round-trip into a claim that the original rational was unchanged. Missing rounding context blocks conversion rather than inheriting an ambient mode.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later explicit DECINT1 exact Decimal-to-Integer conversion is separately qualified, not an implicit typed-slot default. Require exact integral proof under charged exponent/digit work; unproved or inexact input gives no converted Integer or rounding fallback. Exit with positive integral and negative fractional/resource controls using canonical Decimal semantics and named capability described in [ numeric error and scale reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Numeric may depend directly on resource/error only; exact DECINT1 and Rational→Decimal consume native numeric inputs and named operation/work context, not catalog/schema slot flags. Caller binds type and permission through the authorized upper interface, and later types/encoding as appropriate consume the normalized result. Unavailable divisibility/exactness evidence stops the conversion; do not import codec to infer admissibility or configure a schema-specific rounding rule.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-RAT-TO-DEC, only on the explicitly requested exact conversion path: normalized −13/200 yields Decimal(−65,−3), independently verified by multiplication by 1000. For 1/14, residual 7 proves NonTerminating only after authorized factoring; stop earlier to require ResourceExhausted/cancel with no proof of nontermination or rounded fallback. Record factor progress/typed status with payload-safe evidence.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-021

**Terminating wide rational.**

- **Input and exact expected result:** Convert reduced 7/(2^65*5^67); s=67 and exact Decimal (28,-67).
- **Scope, failure and reviewer evidence:** Insufficient factoring proof or output grant yields ResourceExhausted; record p=65,q=67 and exact equality without implicit presentation scale.

### LN-NUM-022

**Nonterminating after proof.**

- **Input and exact expected result:** Convert 1/(2^65*3); after removing 65 factors of two proven residual 3 yields NonTerminating.
- **Scope, failure and reviewer evidence:** Stop before residual is established and expected result is ResourceExhausted instead; retain only scoped factoring evidence, no partial Decimal.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-013 · Primitive Fixed unsigned export view U32](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-013)
- [TYPE-PRI-014 · Primitive Fixed unsigned export view U64](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-014)
- [TYPE-PRI-015 · Primitive Fixed signed export view I32](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-015)
- [TYPE-PRI-016 · Primitive Fixed signed export view I64](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-016)
- [TYPE-NUM-008 · TerminatingDecimalRationalView](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-008)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L81: Failure decisions R112 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-numeric/src/conversion.rs | Review section |
| Observability | L69: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8392ACC49D5F011211CD-813FFB0E44 | 12 | requirement_group |
| REQ-8392ACC49D5F011211CD-6D2BA34116 | 17 | requirement_group |
| TEST-8392ACC49D5F011211CD-A2E94225D0 | 22 | evidence_group |
| TEST-8392ACC49D5F011211CD-8DBAC4B228 | 69 | evidence_group |
| TEST-8392ACC49D5F011211CD-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Qualified exact source type, explicit destination domain and exactness/rounding context + resource grant → mathematical value or typed refusal; conversion does not imply schema coercion.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [bigrational.contract.md](bigrational.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md) · [rounding.contract.md](rounding.contract.md) · [precision.contract.md](precision.contract.md).

### Normative behaviour and paired verification

**REQ-8392ACC49D5F011211CD-R148-01.** MUST prove divisibility before exact Integer conversion and reduced denominator factorization for finite Decimal conversion. Only denominators reducible to powers of 2 and 5 terminate; ResourceExhausted before proof is not NonTerminating.

**TEST-8392ACC49D5F011211CD-R148-01 (NotRun; verifies REQ-8392ACC49D5F011211CD-R148-01).** NotRun: -11/80 -> Decimal(-1375,-4); 11/6 -> NonTerminating only after residual factor 3 proved; cancel before factorization proof and expect resource/cancel refusal, never NonTerminating.

**REQ-8392ACC49D5F011211CD-R148-02.** MUST keep exact-only conversion separate from named rounded operation. For qualified DECINT1 conversion of decimal c,e to Integer, use exact divisibility and checked exponent/limb growth; fail Inexact or ResourceExhausted, never guess display scale.

**TEST-8392ACC49D5F011211CD-R148-02 (NotRun; verifies REQ-8392ACC49D5F011211CD-R148-02).** NotRun: normalized (-12,-1) refuses exact Integer as Inexact; (27,3) produces 27000 under sufficient grant; enormous positive exponent refuses without materialization under insufficient grant. No rounding or host narrowing.

### Applicability and open decisions

Numeric returns a candidate exact result; types/schema/binder own cast permission; codec owns wire bytes, and provenance is maintained by caller.

**Open before D4:** Concrete DECINT1 binding, resource estimate and final exactness status need targeted run; optional rounded context separately qualified.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## R214 — Named N10 exact-only refusal

**REQ-8392ACC49D5F011211CD-R214-01.** The exact-only native G1-V owner exposes the typed request variant DecimalQuantizationRequest::HalfEven { value: &BigDecimal, quantum: &BigInt }, where quantum is the exponent of the target power of ten, and quantize_decimal(request, &mut RequestGrant) -> Result<BigDecimal>. This is only an explicitly named capability-refusal boundary, not a positive rounding algorithm. Selection of this variant MUST return ErrorCode::Unsupported in OperationPhase::Scope before reading either borrowed value or quantum, checking mathematical contents, consuming work, acquiring backing, or calling any exact or rounded operation. No output or rounding flags exist on the refusal; the error projection is NoNewPublication with no reason. Resource, grant and original operand custody remain unchanged. The prior exact rational_to_decimal_exact pathway is independent; 1/3 still proves NonTerminating under sufficient grant.

**TEST-8392ACC49D5F011211CD-R214-01 (Pass; verifies REQ-8392ACC49D5F011211CD-R214-01).** Observed numeric unit n10_named_half_even_refused_before_payload_or_resource_work: 2.5, 3.5, -2.5, -3.5, 2.4 and -2.6 at exact quantum zero under sufficient and zero work/output grant each return Unsupported, Scope, NoNewPublication and no reason. Compare full ledger and original grant snapshots before/after plus original signed coefficient/exponent and quantum. Existing exact decimal tie and Rational conversion tests remain separate.

Full-document historical statuses remain independent of this scoped native observation. No positive quantization or rounded status is qualified.


## R232 exact bounded factorization and custody

Exact Rational→Decimal MUST remove factors of two then five from one privately charged denominator scratch until complete factor proof. A non-unit remainder gives NonTerminating only after work proves the bounded complete reduction; an interrupted check returns resource refusal. Independently settle this scratch before scaling. With p,q counts and s=max(p,q), allocate one checked enclosing magnitude for n×2^(s−p)×5^(s−q): upper bound extra bits=(s−p)+3×(s−q), convert only after checked representational calculations. Charge every in-place multiplication, normalize sign and exponent without truncation, and transfer only the complete exact value. Reduced fractions with s>0 cannot contain another factor ten in the scaled coefficient, so use strict canonical moved admission; s=0 may be an integer with trailing decimal zeros and must invoke Decimal normalization. No rounding, semantic width cap, widened public type or profile. Acceptance: exact −1/2^256→(−5^256,−256) compared with independent exact Python limbs under 160-byte memory/retained budget; one work unit short and a too-small output grant refuse with no residual retained result. A 3×2^256 denominator yields NonTerminating only under sufficient factor work; source remains unchanged. All prior exact/domain and N10 refusal fixtures retain their meaning.

REQ-8392ACC49D5F011211CD-R232-01 / TEST-8392ACC49D5F011211CD-R232-01 — runtime observation remains separate from this contract.
