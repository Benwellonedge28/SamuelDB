---
document_id: "SDB-DOC-9320CF97CE78F565D74B"
title: "Implementation contract: samueldb-observability"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-assessed"
component: "observability"
contract_level: 2
design_path: "docs/implementation/crates/observability.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-9320CF97CE78F565D74B-R154-01","REQ-9320CF97CE78F565D74B-R154-02"]
test_ids: ["TEST-9320CF97CE78F565D74B-EFF5EF978D","TEST-9320CF97CE78F565D74B-R154-01","TEST-9320CF97CE78F565D74B-R154-02"]
referenced_requirement_ids: ["F26","F28","F52","F55"]
prior_document_sha256: "a79c7459f2a6fea6fc7b87b39aa77ab21209dce1d4aa4c34c1c2bccda4f062f5"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3a2c0c9bc3017a45cd4390920df57019a2b9a5eb419eb4855f93f15c67776f81"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-9320CF97CE78F565D74B-EFF5EF978D"],"dependency":["TEST-9320CF97CE78F565D74B-EFF5EF978D"],"failure":["TEST-9320CF97CE78F565D74B-EFF5EF978D"],"verification":["TEST-9320CF97CE78F565D74B-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-9320CF97CE78F565D74B-R154-01","test":"TEST-9320CF97CE78F565D74B-R154-01","status":"NotRun"},{"requirement":"REQ-9320CF97CE78F565D74B-R154-02","test":"TEST-9320CF97CE78F565D74B-R154-02","status":"NotRun"}]
---

# Implementation contract: samueldb-observability

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** TraceId,RedactionPolicy,MetricKey,DiagnosticSnapshot.
**Behavior:** Bound cardinality and redact typed telemetry/events. No raw values or secrets become metric labels.
**Allowed direct internal dependencies:** [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F26](../FEATURE-REGISTER.md#f26), [F28](../FEATURE-REGISTER.md#f28), [F52](../FEATURE-REGISTER.md#f52), [F55](../FEATURE-REGISTER.md#f55).
**Authority contracts:** [11-backup-migration-ops](../11-backup-migration-ops.md), [15-adaptive-governance-and-integrity](../15-adaptive-governance-and-integrity.md).

## Acceptance and failure handling
Measure recovery/lag without disclosure; avoid observable metadata for denied objects.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-observability/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-observability/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-observability/src/metrics.rs` | **metrics:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-observability/src/logging.rs` | **logging:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-observability/src/tracing.rs` | **tracing:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-observability/src/health.rs` | **health:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-observability/src/diagnostics.rs` | **diagnostics:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-observability/src/redaction.rs` | **redaction:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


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
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L13: literal candidate | Review context |
| Privacy | L7: literal candidate | Review context |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L13: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L1: Implementation contract: samueldb-observability | Review section |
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
| TEST-9320CF97CE78F565D74B-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** TraceId,RedactionPolicy,MetricKey,DiagnosticSnapshot.; existing IDs TEST-9320CF97CE78F565D74B-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** TraceId,RedactionPolicy,MetricKey,DiagnosticSnapshot.; existing IDs TEST-9320CF97CE78F565D74B-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Measure recovery/lag without disclosure; avoid observable metadata for denied objects.; existing IDs TEST-9320CF97CE78F565D74B-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Measure recovery/lag without disclosure; avoid observable metadata for denied objects.; existing IDs TEST-9320CF97CE78F565D74B-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

TraceId, redaction, metric key and diagnostic snapshot → scoped evidence projection. Design boundary, not a verified Rust API.

Controlling and related design paths: [core.md](core.md) · [11-backup-migration-ops.md](../11-backup-migration-ops.md) · [15-adaptive-governance-and-integrity.md](../15-adaptive-governance-and-integrity.md) · [resource.md](resource.md) · [error.md](error.md).

### Normative behaviour and paired acceptance

**REQ-9320CF97CE78F565D74B-R154-01.** MUST keep evidence projection independent of terminal decision and policy ownership

**TEST-9320CF97CE78F565D74B-R154-01 (NotRun; verifies REQ-9320CF97CE78F565D74B-R154-01).** Owner outcome Unknown tagged in trace and metric, diagnostic must not infer commit or disclose denied identifiers. (NotRun).

**REQ-9320CF97CE78F565D74B-R154-02.** MUST independently qualify each outbound sink and bound resource costs

**TEST-9320CF97CE78F565D74B-R154-02 (NotRun; verifies REQ-9320CF97CE78F565D74B-R154-02).** Sink A authorized, sink B denied; failure of A does not route to B; bounded queue/drop status observable without exceeding grant. (NotRun).

### Applicability and remaining decisions

Local evidence and independent optional export. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
