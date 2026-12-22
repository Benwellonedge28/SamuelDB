---
document_id: "SDB-DOC-60475CECE104FFAFFCB1"
title: "Implementation contract: samueldb-resource"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 147
status: "draft"
implementation_status: "not-assessed"
component: "resource"
contract_level: 2
design_path: "docs/implementation/crates/resource.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-60475CECE104FFAFFCB1-R147-01","REQ-60475CECE104FFAFFCB1-R147-02"]
test_ids: ["TEST-60475CECE104FFAFFCB1-EFF5EF978D","TEST-60475CECE104FFAFFCB1-R147-01","TEST-60475CECE104FFAFFCB1-R147-02"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "a5da4f50ba14a6e5d281a79da9e09ed2150eb436fd6722669e6b5734a4e0d2c3"
source_revision: "Rev145"
coverage_status: "R147 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "56a409b2cc7d955e24216c159c32a5c4edbe358dfb352c81421d03e058bc429b"
paired_requirement_tests: [{"requirement":"REQ-60475CECE104FFAFFCB1-R147-01","test":"TEST-60475CECE104FFAFFCB1-R147-01","status":"NotRun"},{"requirement":"REQ-60475CECE104FFAFFCB1-R147-02","test":"TEST-60475CECE104FFAFFCB1-R147-02","status":"NotRun"}]
---

# Implementation contract: samueldb-resource

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Grant,Reservation,Scope,WorkUnits.
**Behavior:** Atomically reserve parent+child dimensions, charge usage and release on drop. Explicit exhausted/cancel failure; no implicit large allocation.
**Allowed direct internal dependencies:** [error](error.md).
**Feature work:** [F02](../FEATURE-REGISTER.md#f02).
**Authority contracts:** [01-profiles-and-defaults](../01-profiles-and-defaults.md).

## Acceptance and failure handling
Concurrent children cannot over-allocate; cancellation returns reservations and records bounded diagnostic.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-resource/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-resource/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-resource/src/budget.rs` | **budget:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-resource/src/reservation.rs` | **reservation:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-resource/src/accounting.rs` | **accounting:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-resource/src/estimate.rs` | **estimate:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-resource/src/usage.rs` | **usage:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-resource/src/priority.rs` | **priority:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-resource/src/admission.rs` | **admission:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-resource/src/backpressure.rs` | **backpressure:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L6: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: Implementation contract: samueldb-resource | Review section |
| Security | L6: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L7: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L13: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L1: Implementation contract: samueldb-resource | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L1: Implementation contract: samueldb-resource | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-60475CECE104FFAFFCB1-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Resource authority accepts scoped measured policy and checked dimensional requests; budget→admission→reservation/accounting→usage/backpressure/priority. The error crate is the sole direct internal dependency ceiling; no writer/policy/commit authority.

Controlling sources: [G1-V resources/errors/CV1](../87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../02-core-api-identities.md) · [profile and budget policy](../01-profiles-and-defaults.md) · [G1-V independent fixtures](../88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../308-numeric-error-and-scale-reconciliation.md).

### Normative behaviour and paired acceptance

**REQ-60475CECE104FFAFFCB1-R147-01.** MUST make admission atomic over parent and every child dimension; separate held/retained from consumed work; transfer ownership without double refund, preserve pins and protected lanes. An estimate, ranking, observation or credit alone cannot confer a grant.

**TEST-60475CECE104FFAFFCB1-R147-01 (NotRun; verifies REQ-60475CECE104FFAFFCB1-R147-01).** Independently evaluate capacity 10 competing 6+6, late second-dimension refusal, 5/4/2 transfer cleanup, and pinned root LV7; assert valid conservation and prior consumption even on cancel/failure.

**REQ-60475CECE104FFAFFCB1-R147-02.** MUST validate scope/epoch and cancellation, check arithmetic and preserve deterministic safe refusal. Physical resource budgets constrain actual work, not semantic numeric range; supported incremental processing charged continuously, else refusal.

**TEST-60475CECE104FFAFFCB1-R147-02 (NotRun; verifies REQ-60475CECE104FFAFFCB1-R147-02).** Exercise sparse exponent comparison vs prohibited expansion, valid oversized decode, two-client protected lane and stale credit. No unauthorized bytes/work, holds or success; compare measured/estimated and scoped counters.

### Applicability, inherited policy and residual decisions

No protocol or physical allocator ownership is added; underlying qualified adapters and eventual build tests remain with their respective owners.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Concrete Rust types, performance and runtime proof remain open; D4 review of precise implementation surfaces and profile-specific edges remains required.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.
