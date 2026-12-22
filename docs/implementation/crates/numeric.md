---
document_id: "SDB-DOC-2B6A8BAACB2E1F1C0C02"
title: "Implementation contract: samueldb-numeric"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 195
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
requirement_ids: ["REQ-2B6A8BAACB2E1F1C0C02-R148-01","REQ-2B6A8BAACB2E1F1C0C02-R148-02","REQ-2B6A8BAACB2E1F1C0C02-R194-01","REQ-2B6A8BAACB2E1F1C0C02-R195-01"]
test_ids: ["TEST-2B6A8BAACB2E1F1C0C02-EFF5EF978D","TEST-2B6A8BAACB2E1F1C0C02-R148-01","TEST-2B6A8BAACB2E1F1C0C02-R148-02","TEST-2B6A8BAACB2E1F1C0C02-R194-01","TEST-2B6A8BAACB2E1F1C0C02-R195-01"]
referenced_requirement_ids: ["F05","F06","F07","F43","F44","F45","F50"]
prior_document_sha256: "bb1adf51d90525a55400c4d551ad47cf6f41ffb56c8fc6298b6f803627536c94"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b5f776aadfd2d92528723acce02e380c42c3a1f26c2857781de31cd007e584ff"
paired_requirement_tests: [{"requirement":"REQ-2B6A8BAACB2E1F1C0C02-R148-01","test":"TEST-2B6A8BAACB2E1F1C0C02-R148-01","status":"NotRun"},{"requirement":"REQ-2B6A8BAACB2E1F1C0C02-R148-02","test":"TEST-2B6A8BAACB2E1F1C0C02-R148-02","status":"NotRun"},{"requirement":"REQ-2B6A8BAACB2E1F1C0C02-R194-01","test":"TEST-2B6A8BAACB2E1F1C0C02-R194-01","status":"NotRun"},{"requirement":"REQ-2B6A8BAACB2E1F1C0C02-R195-01","test":"TEST-2B6A8BAACB2E1F1C0C02-R195-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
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


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Exact selected library cell: inherit existing Rev158 G1-V numeric src roles arithmetic.rs, bigdecimal.rs, bigint.rs, bigrational.rs, comparison.rs, conversion.rs, digit_count.rs, formatting.rs, lib.rs, limb.rs, parsing.rs, precision.rs, sign.rs; append exactly ONE existing leaf (rounding.rs for RND-Q1, complex.rs for CRAT-LOCAL1, interval.rs for IRAT-LOCAL1). Total 14 numeric source roles each. All other optional source files excluded, including other two proposed leaves; ordinary G1-V remains at 13 with all three excluded. Candidate selector names in design only: numeric-rnd-q1, numeric-crat-local1, numeric-irat-local1; each defaults off, implies g1-v in the Numeric target only, rejects joint selection. Numeric direct edges are exactly resource and error, each using existing g1-v, defaults off; no dev/build/proc-macro/external dependency, new target or graph. Reuse existing x86_64-unknown-linux-gnu library target and edition2021; tests in private cfg(test) leaf, no added source path or test target. Actual source and graph not created or observed. Inherited dependency closure: Resource g1-v selects accounting.rs, admission.rs, backpressure.rs (synchronous complete-page admission only), budget.rs, estimate.rs, lib.rs, reservation.rs, usage.rs; excludes priority.rs. Error g1-v selects diagnostic.rs, error.rs, error_category.rs, error_code.rs, error_context.rs, lib.rs, result.rs. Exact normal workspace edges Numeric→Resource, Numeric→Error, Resource→Error; Error→none. Thus 14+8+7=29 existing source roles in each isolated cell (28 inherited, one distinct new Numeric leaf). No host/build/dev/proc-macro/external additions.

Use a currently admitted RequestGrant and immutable borrowed operands. Outer owner first validates handle and scope, action and this exact selected profile, then clock/cancel/lifetime/deadline using existing native order. A local checkpoint observes scope-valid grant/stop, then admits work for actual inspection, semantic validation and arithmetic; no verdict on uninspected inputs. InvalidValue is used for proved malformed domain and the established division_by_zero reason. Withhold incomplete results on Cancelled/Deadline/Expired/ResourceExhausted; Unsupported for admitted scope with an unselected operation/profile. Use checked grant/usize bounds before arithmetic or allocation, and explicit measured retained backing via resource-owned RetainedTicket and ChargedBuffer. Each existing exact BigInt/BigRational primitive consumes charged work and returns owned canonical result or G1vError. Hold child charges across simultaneous intermediate lifetimes; never treat future scratch release as available capacity. Use fallible copies for borrowed results, including zero/one constructors; no infallible allocating Clone. Dispose or settle partially staged owned results before returning tickets; if cleanup unconfirmed retain original custody. Revalidate at final local transfer; release whole result once, never a prefix. Numeric result is not database publication; no network, storage, schema or query authority. No work uses a mutable shared cache; deterministic serial reference arithmetic. No mathematical digit-count ceiling beyond actual resource grant and host capacity.

**Selection boundary:** public baseline facade stays unchanged; candidate code may route only private typed unit fixtures inside its leaf and the exact kernel caller. The private operation/result shapes in leaf contracts are semantic signatures to implement, with no stable Rust ABI promise. They do not publish new public numeric type or query capability. This closes design questions for mathematical computation within an explicitly admitted local grant, not for wider P004, N-INTERVAL1 or quantization. Independent oracle and deterministic source-level negative checks are acceptance criteria before claiming implementation conformance. If implementing a cell requires an absent dependency/module, return to this register and stop rather than expand the graph.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-numeric/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-numeric/src/lib.contract.md) · [rounding.contract.md](../../../crates/samueldb-numeric/src/rounding.contract.md) · [complex.contract.md](../../../crates/samueldb-numeric/src/complex.contract.md) · [interval.contract.md](../../../crates/samueldb-numeric/src/interval.contract.md) · [05-numeric-algorithms.md](../05-numeric-algorithms.md) · [error_code.contract.md](../../../crates/samueldb-error/src/error_code.contract.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md) · [lib.contract.md](../../../crates/samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../../crates/samueldb-error/src/lib.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-error/Cargo.toml.contract.md).

**REQ-2B6A8BAACB2E1F1C0C02-R194-01.** Each mathematical cell MUST select exactly its own additional existing leaf over the immutable baseline 13 and may not compose with another optional cell or change the G1-V public surface.

**TEST-2B6A8BAACB2E1F1C0C02-R194-01 (NotRun; verifies REQ-2B6A8BAACB2E1F1C0C02-R194-01).** Enumerate baseline 13 and each isolated 14-source library selection, compare two exact direct dependency edges and zero new targets/edges. All three joint selections and default-feature exposure of optional operations fail qualification; unchanged baseline exact Rational 1/3→Decimal refuses NonTerminating.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

Three further isolated Numeric-local first cells (proposed only): BF-LOCAL1 (bigfloat+rounding), DAG-AD-LOCAL1 (symbolic+expression), UNIT-MEAS-LOCAL1 (units+measurement_context+interval). Each defines real typed mathematical computation, not public profile refusal; see leaf contracts for exact data, algorithms and oracle. They add all five remaining Numeric leaves to scoped coverage on approval, but do not change existing G1-V or earlier RND-Q1/CRAT-LOCAL1/IRAT-LOCAL1. Shared rounding/interval helpers selected privately under new cell, not joint selectors. Use existing x86_64-unknown-linux-gnu, edition2021, default-off g1-v Numeric baseline 13 source roles (arithmetic, bigdecimal, bigint, bigrational, comparison, conversion, digit_count, formatting, lib, limb, parsing, precision, sign) plus only listed existing optional leaves for this candidate, all other optional siblings cfg-excluded. Numeric→Resource, Numeric→Error; Resource→Error; Error→none, all existing g1-v dependency profiles defaults disabled; no build/dev/proc-macro/external edges or new targets. Resource 8 roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error 7 diagnostic, error, error_category, error_code, error_context, lib, result. Actual graph and runtime NotRun. Candidate selector defaults off and is mutually exclusive with other optional Numeric cells; selecting a shared leaf privately inside this candidate does not enable a prior approved selector or broaden another cell.

The local typed operation uses the currently admitted RequestGrant and existing G1vError/resource owners. Validate controlling scope/profile and current clock/stop/grant in the documented native priority before inspecting admitted payload; return only the disposition reached on charged observations. Proved malformed domain uses InvalidValue; unsupported selected operation/profile Unsupported; exact scalar nontermination/inexact as existing; a missed inspection or allocation/work hold is ResourceExhausted, never a guessed semantic result. Native checked counters and fallible Vec/limb backing use exact measured capacity with original RetainedTicket and ChargedBuffer; every independently retained copy has its own held charge. Keep all intermediates and outputs private; peak accounting includes simultaneous live backing, checked before each acquisition. Dispose scratch before refund and retain unresolved custody if disposal unconfirmed. Hold no effectful locks across compute or cleanup; final local transfer rechecks admission and stop, transfers one complete owned result, with no partial publication or inference of database commit. Do not use native float, hidden allocation, infallible allocating Clone, unchecked code, fixed mathematical limits, or provider callbacks. No persistent/external format selected.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [bigfloat.contract.md](../../../crates/samueldb-numeric/src/bigfloat.contract.md) · [symbolic.contract.md](../../../crates/samueldb-numeric/src/symbolic.contract.md) · [expression.contract.md](../../../crates/samueldb-numeric/src/expression.contract.md) · [units.contract.md](../../../crates/samueldb-numeric/src/units.contract.md) · [measurement_context.contract.md](../../../crates/samueldb-numeric/src/measurement_context.contract.md) · [lib.contract.md](../../../crates/samueldb-numeric/src/lib.contract.md) · [230-p003-rounded-binary-float.md](../230-p003-rounded-binary-float.md) · [231-p005-symbolic-canonicalization.md](../231-p005-symbolic-canonicalization.md) · [232-p006-exact-forward-ad.md](../232-p006-exact-forward-ad.md) · [191-exact-measurement-unit-profiles.md](../191-exact-measurement-unit-profiles.md).

**REQ-2B6A8BAACB2E1F1C0C02-R195-01.** Each new Numeric candidate MUST select only its exact named optional leaves and preserve baseline and previous scope gates.

**TEST-2B6A8BAACB2E1F1C0C02-R195-01 (NotRun; verifies REQ-2B6A8BAACB2E1F1C0C02-R195-01).** Inspect BF-LOCAL1 15 Numeric+15 dependencies=30 roles; DAG-AD-LOCAL1 same; UNIT-MEAS-LOCAL1 16+15=31. No mixed selection, new edge, wider public export or actual graph claim.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
