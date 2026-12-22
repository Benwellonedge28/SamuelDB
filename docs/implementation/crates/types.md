---
document_id: "SDB-DOC-A348F852B79094E60FFC"
title: "Implementation contract: samueldb-types"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
status: "draft"
implementation_status: "not-assessed"
component: "types"
contract_level: 2
design_path: "docs/implementation/crates/types.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","numeric","registry","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-A348F852B79094E60FFC-R148-01","REQ-A348F852B79094E60FFC-R148-02"]
test_ids: ["TEST-A348F852B79094E60FFC-EFF5EF978D","TEST-A348F852B79094E60FFC-R148-01","TEST-A348F852B79094E60FFC-R148-02"]
referenced_requirement_ids: ["F06","F07","F08","F43","F44","F57"]
prior_document_sha256: "2d3b61d42f0713c2259441940bbcc2d0f4435fe8d2f168db233027e99b341a85"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9fa6bf082ae041b4d11f6d2f7453f4e90fa40e4889e73896fa4d5e8a29fafd41"
paired_requirement_tests: [{"requirement":"REQ-A348F852B79094E60FFC-R148-01","test":"TEST-A348F852B79094E60FFC-R148-01","status":"NotRun"},{"requirement":"REQ-A348F852B79094E60FFC-R148-02","test":"TEST-A348F852B79094E60FFC-R148-02","status":"NotRun"}]
---

# Implementation contract: samueldb-types

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** TypeId,Value,TypeDescriptor,ComparatorId,FieldId.
**Behavior:** Map typed values and equality/options; distinguish null/missing/tombstone. Register limited extensions.
**Allowed direct internal dependencies:** [core](core.md), [numeric](numeric.md), [registry](registry.md), [error](error.md).
**Feature work:** [F06](../FEATURE-REGISTER.md#f06), [F07](../FEATURE-REGISTER.md#f07), [F08](../FEATURE-REGISTER.md#f08), [F43](../FEATURE-REGISTER.md#f43), [F44](../FEATURE-REGISTER.md#f44), [F57](../FEATURE-REGISTER.md#f57).
**Authority contracts:** [05-numeric-algorithms](../05-numeric-algorithms.md), [08-model-feature-contracts](../08-model-feature-contracts.md).

## Acceptance and failure handling
On same type and comparator/order domain compare consistently; unknown operator must not reinterpret bytes.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-types/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-types/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-types/src/type_id.rs` | **type id:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-types/src/type_descriptor.rs` | **type descriptor:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-types/src/type_version.rs` | **type version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-types/src/value.rs` | **value:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-types/src/scalar.rs` | **scalar:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/composite.rs` | **composite:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/optional.rs` | **optional:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/reference.rs` | **reference:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/array.rs` | **array:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/map.rs` | **map:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/record.rs` | **record:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-types/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-types/src/extension.rs` | **extension:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L6: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L13: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| TEST-A348F852B79094E60FFC-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Types owner governs registered logical identities, immutable descriptors, exact domain carriers and equality/role checks; direct dependency ceiling core/numeric/registry/error. Numeric owns kernels, encoding owns framing, catalog/schema binds and publishes, model/transaction owns effects.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [type_descriptor.contract.md](../../../crates/samueldb-types/src/type_descriptor.contract.md) · [type_id.contract.md](../../../crates/samueldb-types/src/type_id.contract.md) · [type_version.contract.md](../../../crates/samueldb-types/src/type_version.contract.md) · [record.contract.md](../../../crates/samueldb-types/src/record.contract.md) · [validation.contract.md](../../../crates/samueldb-types/src/validation.contract.md) · [value.contract.md](../../../crates/samueldb-types/src/value.contract.md) · [M08-composite-and-temporal-types.md](../master-subdesigns/M08-composite-and-temporal-types.md) · [73-d1c-rows-keys-and-reads.md](../73-d1c-rows-keys-and-reads.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../472-r141-universal-data-type-catalog-and-contracts.md) · [numeric.md](numeric.md).

### Normative behaviour and paired verification

**REQ-A348F852B79094E60FFC-R148-01.** MUST expose only qualified exact G1-V roles: Integer/Text/Bytes keys, declared scalar values and explicitly allowed Null only in nullable full rows; no arbitrary composite, extension, temporal or numeric-domain coercion under minimal G1-V. Maintain qualifier and comparator proof.

**TEST-A348F852B79094E60FFC-R148-01 (NotRun; verifies REQ-A348F852B79094E60FFC-R148-01).** Independently inspect typed role table for Integer(-3), Text(aa), Bytes(00), Boolean(false), Decimal(12,-1), Rational(2/3), explicit Null. Only first three key types admitted; standalone Null, arbitrary typed map and Boolean key refuse. Negative admission must show zero provider calls.

**REQ-A348F852B79094E60FFC-R148-02.** MUST keep logical validated type/output independent from physical representation and effect ownership; reject mismatch of pinned descriptor/version/scope, duplicate/missing fields, wrong primary key or unsupported required operation. No fallback to encoded byte ordering, host label alias or guessed edition.

**TEST-A348F852B79094E60FFC-R148-02 (NotRun; verifies REQ-A348F852B79094E60FFC-R148-02).** Under descriptor ordered IDs 7,2,3, compare full row candidate with duplicate ID2, then wrong scope, then correct fields but mismatched separate key. All refuse with no provider staging; positively accepted candidate ordered [7,2,3]. Exact Integer key order -2,1,257 independent of complete frame ordering.

### Applicability and open decisions

Per-owner hierarchy only; broader catalog entries remain conditional; G1-V no durable receipts/storage/network/SQL. Explicit inherited resource, error, registered comparison and Safe Rust contracts.

**Open before D4:** Actual type API/descriptor and comparator registry representation, per-profile target closure, independent codec and row integration fixtures and D4 semantic review remain open.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
