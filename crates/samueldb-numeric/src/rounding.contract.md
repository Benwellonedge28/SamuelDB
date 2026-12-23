---
document_id: "SDB-DOC-E9B9D7BFED4116198E2C"
title: "Rust contract: crates/samueldb-numeric/src/rounding.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/rounding.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/rounding.contract.md"
implementation_path: "crates/samueldb-numeric/src/rounding.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E9B9D7BFED4116198E2C-813FFB0E44","REQ-E9B9D7BFED4116198E2C-6D2BA34116","REQ-E9B9D7BFED4116198E2C-R148-01","REQ-E9B9D7BFED4116198E2C-R148-02","REQ-E9B9D7BFED4116198E2C-R155-01","REQ-E9B9D7BFED4116198E2C-R165-01","REQ-E9B9D7BFED4116198E2C-R193-01","REQ-E9B9D7BFED4116198E2C-R194-01","REQ-E9B9D7BFED4116198E2C-R195-01","REQ-E9B9D7BFED4116198E2C-R233-01","REQ-E9B9D7BFED4116198E2C-R235-01"]
test_ids: ["TEST-E9B9D7BFED4116198E2C-A2E94225D0","TEST-E9B9D7BFED4116198E2C-045C4D0ACB","TEST-E9B9D7BFED4116198E2C-988B5DEC8E","TEST-E9B9D7BFED4116198E2C-R148-01","TEST-E9B9D7BFED4116198E2C-R148-02","TEST-E9B9D7BFED4116198E2C-R155-01","TEST-E9B9D7BFED4116198E2C-R165-01","TEST-E9B9D7BFED4116198E2C-R193-01","TEST-E9B9D7BFED4116198E2C-R194-01","TEST-E9B9D7BFED4116198E2C-R195-01","TEST-E9B9D7BFED4116198E2C-R233-01","TEST-E9B9D7BFED4116198E2C-R235-01"]
referenced_requirement_ids: ["F06","F44","P099"]
prior_document_sha256: "00744e8ad09318a51c85cd0b63b16459b5e14c752b14ef084a48ea49d4a4a56b"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a048304502b6bdb255eb5450564ed9afcc3ea2494d06d3889fda75f8891b7cd1"
paired_requirement_tests: [{"requirement":"REQ-E9B9D7BFED4116198E2C-R148-01","test":"TEST-E9B9D7BFED4116198E2C-R148-01","status":"NotRun"},{"requirement":"REQ-E9B9D7BFED4116198E2C-R148-02","test":"TEST-E9B9D7BFED4116198E2C-R148-02","status":"NotRun"},{"requirement":"REQ-E9B9D7BFED4116198E2C-R155-01","test":"TEST-E9B9D7BFED4116198E2C-R155-01","status":"NotRun"},{"requirement":"REQ-E9B9D7BFED4116198E2C-R165-01","test":"TEST-E9B9D7BFED4116198E2C-R165-01","status":"NotRun"},{"requirement":"REQ-E9B9D7BFED4116198E2C-R193-01","test":"TEST-E9B9D7BFED4116198E2C-R193-01","status":"NotRun"},{"requirement":"REQ-E9B9D7BFED4116198E2C-R194-01","test":"TEST-E9B9D7BFED4116198E2C-R194-01","status":"NotRun"},{"requirement":"REQ-E9B9D7BFED4116198E2C-R195-01","test":"TEST-E9B9D7BFED4116198E2C-R195-01","status":"NotRun"},{"requirement":"REQ-E9B9D7BFED4116198E2C-R233-01","test":"TEST-E9B9D7BFED4116198E2C-R233-01","status":"NotRun"},{"requirement":"REQ-E9B9D7BFED4116198E2C-R235-01","test":"TEST-E9B9D7BFED4116198E2C-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Scoped D4 candidate for internal exact quotient increment decision only; independent review and owner scope approval pending, broader rounding held","remaining_gate":"Internal arithmetic rule is fully specified for valid admitted q,r,d,sign and one of five documented modes; confirm exact reuse of Numeric resource/error edges and owner approval. Broader mode/flag representation and rounding feature activation remain separate."}
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
approved_design_scopes: ["RND-Q1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-numeric/src/rounding.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/rounding.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F06](../../../docs/implementation/features/F06.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact quotient/remainder, sign and declared rounding context yield one rounded value plus precision flags.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Compare twice the nonnegative remainder to the divisor, apply explicit mode and tie parity, then restore sign and normalize zero.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown mode, invalid divisor or exhausted context refuses instead of selecting a host or locale default.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** HalfEven rounds -2.5 to -2 and -3.5 to -4 at units, recording inexactness for both.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact arithmetic boundaries and executable counterexamples (R081)

Determine midpoint parity on the preincrement magnitude quotient and restore the original sign only after applying the declared mode. At unit quantum nearest-even gives −5/2→−2 and −7/2→−4; toward negative gives −5/2→−3, toward zero gives −2. A zeroed output is canonical zero, but an inexact-to-zero case retains the profile's rounding status.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-023](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-023), [M10-042](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-042), [M39-058](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-058), [M40-012](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-012).

Require explicit target scale/precision and rounding mode; select increment using exact remainder comparison and signed direction at the single declared boundary, and report inexact status. Fixture nearest-even 2.5→2, 3.5→4, −2.5→−2; an exact-only request for 2.5 at integral scale refuses. Do not let two sequential rounding steps stand in for the named direct operation.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

QuantizeDecimal takes a canonical operand, named exponent and explicitly admitted mode with grant. When coarsening, perform exact scaled div/rem, compare 2r with positive divisor before parity/directed tie rule, apply sign only afterward, and preserve any declared scale separately from normalized value. Fixture nearest-even 9.95 quantized to tenths yields exact numeric 10 with Inexact/Rounded status; presentation uses one decimal only when display scale 1 is separately declared and admissible; under an exact-only conversion same nonzero remainder refuses and does not call rounded result a cast.

## Paired interface R089 · N02

[Integration rule N02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n02) · [Counterpart](../../../crates/samueldb-encoding/src/type_encoding.contract.md).

N02 → crates/samueldb-encoding/src/type_encoding.contract.md. QuantizeExactDecimal(value,quantum,mode,grant) returns canonical Decimal plus exact status and only explicitly authorized presentation metadata. Example 9.95 at tenths nearest-even yields canonical coefficient 1, exponent 1 and Inexact/Rounded; a requested display scale 1 may render 10.0, but the quantization quantum alone is not a durable D1C field. Exact-only 9.95→tenths refuses rather than returning the rounded result.

## Implementation acceptance R094-MODEL-08

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

At separately qualified decimal quantization in exact units, fixture −2.55 to one decimal gives −2.6 in ties-to-even and −2.5 toward zero; both Inexact/Rounded. Check parity on unrounded magnitude and apply sign afterward. A caller requiring exact rather than rounded conversion gets no converted value for this remainder, and canceled temporary quotient cannot escape as staged result.

## End-to-end schedule R098-N03-2

[Implementation schedule N03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n03) · [Step 1](../../../crates/samueldb-numeric/src/conversion.contract.md#end-to-end-schedule-r098-n03-1) · [Step 3](../../../crates/samueldb-encoding/src/type_encoding.contract.md#end-to-end-schedule-r098-n03-3). Documentary acceptance only; not executed.

N03 role 2/3 · A separately explicit rounded profile can take the immutable admitted 1/6 value with quantum hundredths and nearest-even, not the failed exact-conversion handle. Compare exact remainder and produce Decimal (17,−2) with Inexact/Rounded; cancel after quotient 16 before checked remainder/rounding decision and both quotient and flags are withheld. Exact failure continues to carry its original classification.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Under only the separately enabled decimal quantization context, record R098-N03 input 1/6, hundredth quantum, exact unrounded quotient 16 and remainder over divisor above half, then observed normalized result (17,−2) with Inexact/Rounded. Compare against independently computed 100/6 and exact threshold. Cancellation before remainder proof returning 16, any rounded success on exact-only path, or surviving candidate lease blocks qualification.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require an independently admitted rounding context, owned exact input and scoped result grant before staging quotient and remainder. Evaluate signed tie/direction once, normalize output, then deliver value plus exactness flags to its named caller; presentation and persistence belong to higher layers. Missing mode or target precision cannot be filled by host defaults, and exact-conversion refusal must not automatically open this optional operation.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Under explicit quantization, an exact zero remainder produces an exact result; a nonzero remainder under admitted rounded mode yields the named mode's value with its exact status. Under exact-only conversion the latter refuses Inexact instead of calling rounded result a cast. If the grant expires before midpoint/parity decision, release partial quotient/remainder with no flags or output; another mode needs a new explicit request, not automatic fallback.

## Master clause reconciliation R118 M10-023

[Pinned master clause M10-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L498-L498) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m10-023). Reviewed-partial; design only, runtime NotRun.

Bind mode and target quantum/context before computing rounded quotient; compare the exact remainder without reconstructing accuracy from rendered digits. Directed modes depend on original sign: −1.21 to tenths is −1.2 toward zero and −1.3 toward negative. Both require explicit status and a separately qualified mode; Inexact on exact-only conversion does not become a rounding request and failing after quotient calculation cannot publish it plus flags.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Separately qualified explicit decimal quantization within the later G1-V optional kernel scope: it is not a mandatory first exact scalar operation and cannot backfill exact conversion refusal. Missing named mode or exact midpoint/status proof blocks transfer of rounded output. Exit after positive/negative tie, sign, exactness and cancel/work controls under [86 g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md), leaving exact-only paths unchanged.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Numeric can execute one explicitly admitted context using resource/error. SQL/SDL binder and SDK choose whether rounded use is allowed, but numerical kernel must not import those or a governance/format provider to guess mode. Return exactness/status to caller, distinct from metadata/persistence. Missing quotient, remainder or parity proof blocks transfer, and exact-only refusal cannot fall back to rounding by default.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-QUANT-DIR: in explicitly admitted quantum tenths, input −2.41 toward negative gives −2.5 and toward zero gives −2.4, both inexact; independent signed interval bounds establish the distinction. Retain requested rounding/context, observed exact normalized values and status. Same source in exact-only path must refuse instead of invoking this quantizer; canceled remainder decision returns neither tentative rounded value nor flags.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-023

**Quantize wide tie even.**

- **Input and exact expected result:** Optional explicit quantization: A=2^96, convert Decimal (-(10*A+5),-1) to exponent 0 with nearest ties to even; exact rounded Integer coefficient -A, both Inexact and Rounded.
- **Scope, failure and reviewer evidence:** Underbudget twice-remainder comparison refuses without value; do not activate optional quantization in first storage casts. Verify parity and exact half remainder.

### LN-NUM-024

**Quantize no double round.**

- **Input and exact expected result:** Optional nearest ties to even at exponent 0: Decimal (10^104+549,-3) equals 10^101+0.549 and rounds directly to 10^101+1; rounding first to tenths yields a different result.
- **Scope, failure and reviewer evidence:** Return stable Inexact/Rounded only from the one named step; if operation not qualified, do not fallback to an IEEE or staged cast.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-006 · DecimalAtExplicitQuantum](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-006)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L45: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E9B9D7BFED4116198E2C-813FFB0E44 | 12 | requirement_group |
| REQ-E9B9D7BFED4116198E2C-6D2BA34116 | 17 | requirement_group |
| TEST-E9B9D7BFED4116198E2C-A2E94225D0 | 22 | evidence_group |
| TEST-E9B9D7BFED4116198E2C-045C4D0ACB | 61 | evidence_group |
| TEST-E9B9D7BFED4116198E2C-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Admitted exact quotient/remainder magnitude, sign and named rounded context → one rounded normalized result plus exact status, or refusal; no rounding inside exact cast.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [bigdecimal.contract.md](bigdecimal.contract.md) · [precision.contract.md](precision.contract.md) · [conversion.contract.md](conversion.contract.md) · [bigfloat.contract.md](bigfloat.contract.md).

### Normative behaviour and paired verification

**REQ-E9B9D7BFED4116198E2C-R148-01.** MUST compare 2r and divisor exactly and apply selected rule with tie parity and sign; perform one rounding, reapply sign only after magnitude choice. Exact zero remainder preserves exact status, never falsely mark lost precision.

**TEST-E9B9D7BFED4116198E2C-R148-01 (NotRun; verifies REQ-E9B9D7BFED4116198E2C-R148-01).** NotRun: HalfEven quantize 4.25 to tenths ->4.2 and 4.35->4.4; -4.25->-4.2; explicit Ceiling(-4.21 to tenths)->-4.2. Inexact status where loss occurs, exact case 4.2 stays exact.

**REQ-E9B9D7BFED4116198E2C-R148-02.** MUST refuse unknown/missing mode and work exhaustion before midpoint proof; no default under precision/resource refusal. Preserve declared display scale separately from normalized result; flags transferred only with whole value.

**TEST-E9B9D7BFED4116198E2C-R148-02 (NotRun; verifies REQ-E9B9D7BFED4116198E2C-R148-02).** NotRun: 9.95 to tenths under HalfEven yields normalized (1,1) and inexact/rounded; explicitly declared display scale 1 may render 10.0. Cancel before parity proof and assert neither result nor status transfers.

### Applicability and open decisions

Rounding does not select policy, display scale, schema cast or transaction publication; P003 has separately negotiated exponent bounds.

**Open before D4:** Review exact status fields and mode registration; prove tie, negative, carry and zero cases with independent oracle before qualification.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

### G1V-N10 release applicability
N10 is conditional on explicitly qualified optional decimal quantization, not required first exact G1-V. Disabled quantization refuses; exact conversion NonTerminating/Inexact does not authorize rounded fallback. With independently qualified named HalfEven context, N10 quantum 0 means target exponent zero (unit 10^0), and its results are normalized Decimal with Inexact/Rounded.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [conversion.contract.md](conversion.contract.md).

**REQ-E9B9D7BFED4116198E2C-R155-01.** MUST preserve required exact conversion refusal and leave optional quantization disabled until explicitly qualified.

**TEST-E9B9D7BFED4116198E2C-R155-01 (NotRun; verifies REQ-E9B9D7BFED4116198E2C-R155-01).** Default G1-V 1/3 conversion refuses NonTerminating; explicitly request disabled HalfEven 2.5, refuses Unsupported. Separately qualified context exponent 0 returns normalized Decimal(2,0) with Inexact/Rounded and no expanded runtime capability (NotRun).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-E9B9D7BFED4116198E2C-R165-01.** A required exact-conversion path MUST return existing exact refusal or resource-exhaustion semantics without invoking rounding or applying a default mode. Optional mode is independently qualified and truncation may not masquerade as exact.

**TEST-E9B9D7BFED4116198E2C-R165-01 (NotRun; verifies REQ-E9B9D7BFED4116198E2C-R165-01).** NotRun: Attempt exact Rational 1/3 conversion with a named quantization preference and insufficient context for a separate optional call. Exact conversion stays nonterminating or bounded refusal, never approximate decimal output.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

An exact rational quotient yields nonnegative retained magnitude q and remainder r (0≤r<d,d>0). For named target quantum, compare r with d−r to determine less/equal/greater-than-half without forming 2r (equivalent exact relation); charge actual compare/subtraction. TowardZero leaves q, Floor increments only for negative inexact, Ceiling only positive inexact, HalfEven increments on greater or tie with odd q, HalfAway on greater/tie. Restore sign and canonicalize zero; emit result/status only after normalization and applicable range check. This supplies no implicit rounding for exact G1-V conversion. For the tightly scoped internal quotient decision only, the semantic output is (increment magnitude by one, remainder nonzero); an exact remainder always returns (false,false). In the other cases, the increment table is TowardZero=false; Floor=negative; Ceiling=not negative; HalfAway=cmp≥0; HalfEven=cmp>0 or cmp=0 and quotient odd, where cmp compares r to d−r. This is equivalent to comparing 2r with d because d−r is nonnegative; no additional representation, public profile, persistence or provider edge is required for this private arithmetic decision. Actual typed value construction, output flags, exponent checks and admission remain owned by the qualified caller. No API/feature activation inferred.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [230-p003-rounded-binary-float.md](../../../docs/implementation/230-p003-rounded-binary-float.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [bigint.contract.md](bigint.contract.md) · [comparison.contract.md](comparison.contract.md).

**REQ-E9B9D7BFED4116198E2C-R193-01.** Rounding MUST make tie decisions on retained magnitude parity and sign-sensitive directed modes before restoring sign.

**TEST-E9B9D7BFED4116198E2C-R193-01 (NotRun; verifies REQ-E9B9D7BFED4116198E2C-R193-01).** At quantum 1, −5/2 HalfEven→−2, HalfAway→−3, Floor→−3, Ceiling→−2; −1/4 TowardZero→canonical zero with inexact; for r=0 all modes preserve exact value. Unknown mode refuses. Independently enumerate q=0..7, d=1..9, r=0..d−1, both signs, all five modes and compare equivalent direct 2r-vs-d oracle. No code/runtime execution is claimed.

**Design handoff disposition:** Scoped D4 candidate for internal exact quotient increment decision only; independent review and owner scope approval pending, broader rounding held.

**Remaining qualification gate:** Internal arithmetic rule is fully specified for valid admitted q,r,d,sign and one of five documented modes; confirm exact reuse of Numeric resource/error edges and owner approval. Broader mode/flag representation and rounding feature activation remain separate..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Exact selected library cell: inherit existing Rev158 G1-V numeric src roles arithmetic.rs, bigdecimal.rs, bigint.rs, bigrational.rs, comparison.rs, conversion.rs, digit_count.rs, formatting.rs, lib.rs, limb.rs, parsing.rs, precision.rs, sign.rs; append exactly ONE existing leaf (rounding.rs for RND-Q1, complex.rs for CRAT-LOCAL1, interval.rs for IRAT-LOCAL1). Total 14 numeric source roles each. All other optional source files excluded, including other two proposed leaves; ordinary G1-V remains at 13 with all three excluded. Candidate selector names in design only: numeric-rnd-q1, numeric-crat-local1, numeric-irat-local1; each defaults off, implies g1-v in the Numeric target only, rejects joint selection. Numeric direct edges are exactly resource and error, each using existing g1-v, defaults off; no dev/build/proc-macro/external dependency, new target or graph. Reuse existing x86_64-unknown-linux-gnu library target and edition2021; tests in private cfg(test) leaf, no added source path or test target. Actual source and graph not created or observed. Inherited dependency closure: Resource g1-v selects accounting.rs, admission.rs, backpressure.rs (synchronous complete-page admission only), budget.rs, estimate.rs, lib.rs, reservation.rs, usage.rs; excludes priority.rs. Error g1-v selects diagnostic.rs, error.rs, error_category.rs, error_code.rs, error_context.rs, lib.rs, result.rs. Exact normal workspace edges Numeric→Resource, Numeric→Error, Resource→Error; Error→none. Thus 14+8+7=29 existing source roles in each isolated cell (28 inherited, one distinct new Numeric leaf). No host/build/dev/proc-macro/external additions.

Use a currently admitted RequestGrant and immutable borrowed operands. Outer owner first validates handle and scope, action and this exact selected profile, then clock/cancel/lifetime/deadline using existing native order. A local checkpoint observes scope-valid grant/stop, then admits work for actual inspection, semantic validation and arithmetic; no verdict on uninspected inputs. InvalidValue is used for proved malformed domain and the established division_by_zero reason. Withhold incomplete results on Cancelled/Deadline/Expired/ResourceExhausted; Unsupported for admitted scope with an unselected operation/profile. Use checked grant/usize bounds before arithmetic or allocation, and explicit measured retained backing via resource-owned RetainedTicket and ChargedBuffer. Each existing exact BigInt/BigRational primitive consumes charged work and returns owned canonical result or G1vError. Hold child charges across simultaneous intermediate lifetimes; never treat future scratch release as available capacity. Use fallible copies for borrowed results, including zero/one constructors; no infallible allocating Clone. Dispose or settle partially staged owned results before returning tickets; if cleanup unconfirmed retain original custody. Revalidate at final local transfer; release whole result once, never a prefix. Numeric result is not database publication; no network, storage, schema or query authority. No work uses a mutable shared cache; deterministic serial reference arithmetic. No mathematical digit-count ceiling beyond actual resource grant and host capacity.

**Exact private semantic signature:** DecideIncrement(q:&BigInt,r:&BigInt,d:&BigInt,negative:bool,mode:RoundMode,grant:&mut RequestGrant) → Result<RoundDecision,G1vError>. RoundMode is the closed internal five-case enum TowardZero/Floor/Ceiling/HalfEven/HalfAway; no ordinal or wire meaning. RoundDecision carries two booleans increment and inexact. q,r are canonical nonnegative magnitudes; d must be strictly positive; r<d. q=0,r=0 still legal even with negative input sign (this is magnitude metadata, no negative-zero output). Unknown outer mode refuses prior to entering typed function; type-invalid values cannot enter through safe constructors. Once admitted charge sign inspection and exact r<d proof; violated conditions yield InvalidValue. No inspection shortcut when work grant is missing. If r=0 return (false,false) for every admitted mode, including negative input sign. Otherwise compute d−r under a charged scratch hold only for half modes, compare r to d−r (equivalent to compare 2r with d), then take q parity from first magnitude limb if any (empty=even). Directed modes need neither midpoint nor allocation. For r>0 return (increment,true): TowardZero false; Floor negative; Ceiling !negative; HalfAway cmp≥Equal; HalfEven cmp>Equal or cmp=Equal and q odd. Release midpoint scratch before final boolean result transfer; no retained numeric output; no arithmetic increment or rounding flags done here. Caller may choose increment and produce canonical rounded value only in an independently qualified rounded profile, not in this cell. Complexity O(max limb lengths) comparison and subtraction in half modes; checked grant, no q×d or q+1 allocation. The private helper has no persistence or Serialization; external rounded value/status stays unselected.

**Oracle schedule QD01:** exhaustive q=0..7, d=1..9, every 0≤r<d, two signs, five modes compares the decision to independent exact 2r/d relation. QD02: q=2^128+1,d=2^130,r=2^129, negative=true, HalfEven→(true,true); same q−1→(false,true). QD03: q=0,r=0,d=1 all modes→(false,false); zero or negative divisor magnitude, or r≥d refuses only after proved invalid; deny scratch before midpoint in half-mode returns ResourceExhausted even if would be a tie; a directed mode under adequate proof work but no midpoint hold still succeeds; cancellation before transfer returns no decision. No canonical bytes assigned.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [bigint.contract.md](bigint.contract.md) · [limb.contract.md](limb.contract.md) · [comparison.contract.md](comparison.contract.md) · [precision.contract.md](precision.contract.md) · [lib.contract.md](../../samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../samueldb-error/src/lib.contract.md) · [Cargo.toml.contract.md](../../samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../samueldb-error/Cargo.toml.contract.md).

**REQ-E9B9D7BFED4116198E2C-R194-01.** The private quotient decision MUST validate admitted exact magnitudes, then select exactly one Boolean increment and inexact pair by the closed table, with no quantized output.

**TEST-E9B9D7BFED4116198E2C-R194-01 (NotRun; verifies REQ-E9B9D7BFED4116198E2C-R194-01).** QD01–03: compare all 3600 small decisions and wide tie against independent arithmetic; verify domain errors, exact zeros, directed-mode distinct scratch use, exhausted midpoint and late stop separately. Actual Rust tests NotRun.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-numeric/src/rounding.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): RND-Q1. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E9B9D7BFED4116198E2C-R195-01.** Preserve the approved role boundary for RND-Q1; do not use its documented handoff to widen the component or assert execution.

**TEST-E9B9D7BFED4116198E2C-R195-01 (NotRun; verifies REQ-E9B9D7BFED4116198E2C-R195-01).** RV195-APPROVAL-rounding.contract.md: verify this exact role against Rev194 scope membership RND-Q1; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## R233 actual private candidate implementation boundary

An implemented private RND-Q1 quotient-decision leaf follows the approved R194/R195 table. The helper accepts a checkpoint supplied by the admitting outer owner, validates q/r/d signs and r<d with checked work, uses only exact d−r and parity for midpoint decisions, then rechecks stop before transferring the two Boolean result. Directed modes acquire no midpoint. It does not construct a rounded number, implement the public HalfEven quantization request or activate a profile. The selected local unit graph must explicitly include only this one absent leaf plus the existing 13 Numeric owners, with all combined optional modes refused. Acceptance: QD01 3,600 independent exhaustive decisions, QD02 two 129-bit quotient ties, QD03 zero/refused domains, scratch exhaustion, directed no-memory success and late injected Cancelled; immediate accounting proves no retained midpoint. Actual selected local evidence is separate; repository default selectors unchanged.

REQ-E9B9D7BFED4116198E2C-R233-01 / TEST-E9B9D7BFED4116198E2C-R233-01 — runtime observation remains separate from this contract.


## R235 actual selected local owner integration

RND-Q1 private decision mode, increment/inexact pair and exact decision helper are now visible only to the immediate Numeric parent/sibling for the separately admitted BF-LOCAL1 selector. No public rounding activation or new quantization API, no widened shared mode; default G1-V still returns Unsupported for named rounded requests.

REQ-E9B9D7BFED4116198E2C-R235-01 / TEST-E9B9D7BFED4116198E2C-R235-01 — runtime observation remains separate from this contract.
