---
document_id: "SDB-DOC-55ADC5F2902272E24E0A"
title: "Implementation contract: samueldb-error"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 147
status: "draft"
implementation_status: "not-assessed"
component: "error"
contract_level: 2
design_path: "docs/implementation/crates/error.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: []
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-55ADC5F2902272E24E0A-R147-01","REQ-55ADC5F2902272E24E0A-R147-02"]
test_ids: ["TEST-55ADC5F2902272E24E0A-EFF5EF978D","TEST-55ADC5F2902272E24E0A-R147-01","TEST-55ADC5F2902272E24E0A-R147-02"]
referenced_requirement_ids: ["F04"]
prior_document_sha256: "dda5c18cba7abfbc4d7c470c669a15c9c6884d282df7197d0f7b79d5dad032fc"
source_revision: "Rev145"
coverage_status: "R147 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "39da41e10067ce1be0e309e0dc04ab60ff57c9857331157adb20a3d1fcce0282"
paired_requirement_tests: [{"requirement":"REQ-55ADC5F2902272E24E0A-R147-01","test":"TEST-55ADC5F2902272E24E0A-R147-01","status":"NotRun"},{"requirement":"REQ-55ADC5F2902272E24E0A-R147-02","test":"TEST-55ADC5F2902272E24E0A-R147-02","status":"NotRun"}]
---

# Implementation contract: samueldb-error

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Result,ErrorClass,RetryAdvice,SafeDetail.
**Behavior:** Take typed failure and context; classify by commit phase, redact and return safe advice. Never inspect storage state to infer success.
**Allowed direct internal dependencies:** none.
**Feature work:** [F04](../FEATURE-REGISTER.md#f04).
**Authority contracts:** [01-profiles-and-defaults](../01-profiles-and-defaults.md), [02-core-api-identities](../02-core-api-identities.md).

## Acceptance and failure handling
Map uncertain persistence to Resolve, not NewTx; cross-tenant failures avoid revealing object existence.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-error/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-error/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-error/src/error.rs` | **error:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-error/src/error_code.rs` | **error code:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-error/src/error_context.rs` | **error context:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-error/src/error_category.rs` | **error category:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-error/src/diagnostic.rs` | **diagnostic:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-error/src/result.rs` | **result:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | L7: literal candidate | Review context |
| Errors | L1: Implementation contract: samueldb-error | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L7: literal candidate | Review context |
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
| TEST-55ADC5F2902272E24E0A-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Leaf error authority consumes inert caller evidence and projects class/code/context/result; no internal dependencies. One disposition remains authoritative across error, category, code, context, diagnostic and result.

Controlling sources: [G1-V resources/errors/CV1](../87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../02-core-api-identities.md) · [profile and budget policy](../01-profiles-and-defaults.md) · [G1-V independent fixtures](../88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../308-numeric-error-and-scale-reconciliation.md).

### Normative behaviour and paired acceptance

**REQ-55ADC5F2902272E24E0A-R147-01.** MUST preserve no-admission, definitive abort, known volatile success, known durable decision and unresolved outcome as distinct owner facts; projection cannot confer authority or invoke a new operation. Scope/profile precedes protected payload, observable envelope/reserve precedes typed validation, publication dominates later delivery fault.

**TEST-55ADC5F2902272E24E0A-R147-01 (NotRun; verifies REQ-55ADC5F2902272E24E0A-R147-01).** Run paired LV5 cancel-before/after and independently count root switches; test lost durable reply separately under G2. Confirm same local symptom differs in disposition, resolve original scoped key only.

**REQ-55ADC5F2902272E24E0A-R147-02.** MUST enforce approved detail fields/budgets before rendering, exact typed code/phase identity independent of localized text and zero internal crate dependencies. Unknown required mapping refuses; mandatory Numeric/Resource/Scope precedence follows 87 and 308.

**TEST-55ADC5F2902272E24E0A-R147-02 (NotRun; verifies REQ-55ADC5F2902272E24E0A-R147-02).** Compare unauthorized payload variants; public allowed projection bytes match. Divide-by-zero InvalidValue/structured reason, and valid oversized input ResourceExhausted. Compile closure and confirm no storage/protocol/security dependency.

### Applicability, inherited policy and residual decisions

No protocol or physical allocator ownership is added; underlying qualified adapters and eventual build tests remain with their respective owners.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Concrete Rust types, performance and runtime proof remain open; D4 review of precise implementation surfaces and profile-specific edges remains required.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.
