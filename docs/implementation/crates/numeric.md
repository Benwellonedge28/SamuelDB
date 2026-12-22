---
document_id: "SDB-DOC-2B6A8BAACB2E1F1C0C02"
title: "Implementation contract: samueldb-numeric"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
status: "draft"
implementation_status: "not-assessed"
component: "numeric"
contract_level: 2
design_path: "docs/implementation/crates/numeric.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-2B6A8BAACB2E1F1C0C02-R148-01","REQ-2B6A8BAACB2E1F1C0C02-R148-02"]
test_ids: ["TEST-2B6A8BAACB2E1F1C0C02-EFF5EF978D","TEST-2B6A8BAACB2E1F1C0C02-R148-01","TEST-2B6A8BAACB2E1F1C0C02-R148-02"]
referenced_requirement_ids: ["F05","F06","F07","F43","F44","F45","F50"]
prior_document_sha256: "bb1adf51d90525a55400c4d551ad47cf6f41ffb56c8fc6298b6f803627536c94"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e2b760067a001e35fe2f6dae30b97e0b4bbfe5a279bc2ba7b70d5d774b2dfaaa"
paired_requirement_tests: [{"requirement":"REQ-2B6A8BAACB2E1F1C0C02-R148-01","test":"TEST-2B6A8BAACB2E1F1C0C02-R148-01","status":"NotRun"},{"requirement":"REQ-2B6A8BAACB2E1F1C0C02-R148-02","test":"TEST-2B6A8BAACB2E1F1C0C02-R148-02","status":"NotRun"}]
---

# Implementation contract: samueldb-numeric

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** BigInt,BigDecimal,BigRational,NumericContext,Exactness.
**Behavior:** Implement arithmetic, coercion, comparison and flags with checked limb work; return explicit domain/budget errors.
**Allowed direct internal dependencies:** [resource](resource.md), [error](error.md).
**Feature work:** [F05](../FEATURE-REGISTER.md#f05), [F06](../FEATURE-REGISTER.md#f06), [F07](../FEATURE-REGISTER.md#f07), [F43](../FEATURE-REGISTER.md#f43), [F44](../FEATURE-REGISTER.md#f44), [F45](../FEATURE-REGISTER.md#f45), [F50](../FEATURE-REGISTER.md#f50).
**Authority contracts:** [05-numeric-algorithms](../05-numeric-algorithms.md).

## Acceptance and failure handling
Oracle beyond 128 bits; exact division, normalized equivalents, midpoint rules and refusal of oversized expansion.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-numeric/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-numeric/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-numeric/src/sign.rs` | **sign:** Implement named checked arithmetic/domain rule via exact numeric context; preserve flags, type and budget, never go through ambient machine floating point. | Independent numeric oracle, negative/zero/boundary and resource-failure fixtures. |
| `crates/samueldb-numeric/src/limb.rs` | **limb:** Implement named checked arithmetic/domain rule via exact numeric context; preserve flags, type and budget, never go through ambient machine floating point. | Independent numeric oracle, negative/zero/boundary and resource-failure fixtures. |
| `crates/samueldb-numeric/src/bigint.rs` | Signs and checked little-endian limbs -> normalized exact integer operations and budgeted division. | Beyond u128, signed remainder oracle and limb allocation refusals. |
| `crates/samueldb-numeric/src/bigdecimal.rs` | Coefficient/exponent -> normalized value with presentation scale kept separately by schema. | Exact 1/8, refused 1/3 and sparse exponent comparison. |
| `crates/samueldb-numeric/src/bigrational.rs` | Numerator/denominator -> reduced pair with positive denominator; validate division and context. | 6/-8, zero/one, denominator zero and cross-cancellation. |
| `crates/samueldb-numeric/src/bigfloat.rs` | Exact rational + negotiated radix/precision/mode -> separately typed finite rounded value and flags. | First profile rejects NaN/inf; tie and context comparison against oracle. |
| `crates/samueldb-numeric/src/complex.rs` | **complex:** Implement named checked arithmetic/domain rule via exact numeric context; preserve flags, type and budget, never go through ambient machine floating point. | Independent numeric oracle, negative/zero/boundary and resource-failure fixtures. |
| `crates/samueldb-numeric/src/interval.rs` | **interval:** Implement named checked arithmetic/domain rule via exact numeric context; preserve flags, type and budget, never go through ambient machine floating point. | Independent numeric oracle, negative/zero/boundary and resource-failure fixtures. |
| `crates/samueldb-numeric/src/symbolic.rs` | **symbolic:** Implement named checked arithmetic/domain rule via exact numeric context; preserve flags, type and budget, never go through ambient machine floating point. | Independent numeric oracle, negative/zero/boundary and resource-failure fixtures. |
| `crates/samueldb-numeric/src/expression.rs` | **expression:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-numeric/src/rounding.rs` | Quotient, remainder, sign, divisor and context -> one rounded result plus Flags, using 05 mode table. | Half-even signs and ties plus exact zero/flag checks. |
| `crates/samueldb-numeric/src/precision.rs` | **precision:** Implement named checked arithmetic/domain rule via exact numeric context; preserve flags, type and budget, never go through ambient machine floating point. | Independent numeric oracle, negative/zero/boundary and resource-failure fixtures. |
| `crates/samueldb-numeric/src/arithmetic.rs` | **arithmetic:** Implement named checked arithmetic/domain rule via exact numeric context; preserve flags, type and budget, never go through ambient machine floating point. | Independent numeric oracle, negative/zero/boundary and resource-failure fixtures. |
| `crates/samueldb-numeric/src/comparison.rs` | **comparison:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-numeric/src/conversion.rs` | **conversion:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-numeric/src/parsing.rs` | **parsing:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-numeric/src/formatting.rs` | **formatting:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-numeric/src/digit_count.rs` | Normalized magnitude and budget -> exact digit count with checked computation; no materialized fill of arbitrary exponent. | Zero, powers and just-below powers of radix. |
| `crates/samueldb-numeric/src/units.rs` | **units:** Implement named checked arithmetic/domain rule via exact numeric context; preserve flags, type and budget, never go through ambient machine floating point. | Independent numeric oracle, negative/zero/boundary and resource-failure fixtures. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-2B6A8BAACB2E1F1C0C02-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Numeric owner defines exact immutable Integer/Decimal/Rational and explicit arithmetic, comparison, precision/rounding and bounded text ports; optional domains independently qualify. Direct internal dependencies resource/error only.

Controlling and related design paths: [86-g1v-exact-numeric-kernels.md](../86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../05-numeric-algorithms.md) · [88-g1v-acceptance-and-release-order.md](../88-g1v-acceptance-and-release-order.md) · [lib.contract.md](../../../crates/samueldb-numeric/src/lib.contract.md) · [conversion.contract.md](../../../crates/samueldb-numeric/src/conversion.contract.md) · [comparison.contract.md](../../../crates/samueldb-numeric/src/comparison.contract.md) · [precision.contract.md](../../../crates/samueldb-numeric/src/precision.contract.md).

### Normative behaviour and paired verification

**REQ-2B6A8BAACB2E1F1C0C02-R148-01.** MUST enforce G1-V canonical scalar representation and exact algorithms, with explicit resource refusal and typed domain/error precedence. Preserve arbitrary-width mathematical identity and separately declared presentation metadata. No implicit cross-type or rounded fallback.

**TEST-2B6A8BAACB2E1F1C0C02-R148-01 (NotRun; verifies REQ-2B6A8BAACB2E1F1C0C02-R148-01).** NotRun: integrated reference checks: 2^160+1 stays exact; -18/-24 ->3/4; Rational 7/40 -> Decimal(175,-3); 3/0 ->InvalidValue/division_by_zero. Under too-small output grant valid oversized arithmetic refuses and comparison can still succeed.

**REQ-2B6A8BAACB2E1F1C0C02-R148-02.** MUST qualify each optional domain/profile separately and preserve exact status/type/lineage. Partial staged result or flags do not transfer on resource failure/cancel; no codec, schema, catalog, provider or application edge can grant numeric semantics.

**TEST-2B6A8BAACB2E1F1C0C02-R148-02 (NotRun; verifies REQ-2B6A8BAACB2E1F1C0C02-R148-02).** NotRun: request disabled P003 and P004 through G1-V and prove zero optional dispatch; under separately qualified P003 p=3 HalfEven 9/8 ->1 with inexact status; optional P004 result with one incomplete component withheld. Verify no direct internal edges beyond reviewed resource/error.

### Applicability and open decisions

Types own descriptor/equality domain, encoding owns CV1, resource owns grants and transaction/core own actual publication. Numeric pure arithmetic cannot authorize record effects.

**Open before D4:** No D4 or runtime certification: implement and verify independently charged exact kernels, qualify optional profiles/descriptor mappings and review concrete crate API/build evidence.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
