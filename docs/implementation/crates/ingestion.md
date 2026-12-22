---
document_id: "SDB-DOC-3F46A78684F7C8E5E749"
title: "Implementation contract: samueldb-ingestion"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-assessed"
component: "ingestion"
contract_level: 2
design_path: "docs/implementation/crates/ingestion.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["schema","catalog","model","transaction","security","stream","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-3F46A78684F7C8E5E749-R154-01","REQ-3F46A78684F7C8E5E749-R154-02"]
test_ids: ["TEST-3F46A78684F7C8E5E749-EFF5EF978D","TEST-3F46A78684F7C8E5E749-R154-01","TEST-3F46A78684F7C8E5E749-R154-02"]
referenced_requirement_ids: ["F36","F37"]
prior_document_sha256: "73e3276d9e98324f660396abe0feeb68e044d5ffe78515a61c9f2604f5ecf019"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4b3d4843099189320af89094e00ef4e09994abcb69e88211d5647e8693d437df"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-3F46A78684F7C8E5E749-EFF5EF978D"],"dependency":["TEST-3F46A78684F7C8E5E749-EFF5EF978D"],"failure":["TEST-3F46A78684F7C8E5E749-EFF5EF978D"],"verification":["TEST-3F46A78684F7C8E5E749-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-3F46A78684F7C8E5E749-R154-01","test":"TEST-3F46A78684F7C8E5E749-R154-01","status":"NotRun"},{"requirement":"REQ-3F46A78684F7C8E5E749-R154-02","test":"TEST-3F46A78684F7C8E5E749-R154-02","status":"NotRun"}]
---

# Implementation contract: samueldb-ingestion

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** SourceManifest,StageBatch,RejectedRecord,LineageLink.
**Behavior:** Stage verified sources and exact mapping; write only approved schema and qualified replay-safe batch or atomic staging publish.
**Allowed direct internal dependencies:** [schema](schema.md), [catalog](catalog.md), [model](model.md), [transaction](transaction.md), [security](security.md), [stream](stream.md), [resource](resource.md), [error](error.md).
**Feature work:** [F36](../FEATURE-REGISTER.md#f36), [F37](../FEATURE-REGISTER.md#f37).
**Authority contracts:** [13-sync-cdc-and-ingestion](../13-sync-cdc-and-ingestion.md).

## Acceptance and failure handling
Abort/resume gives no duplicate effects; provenance/diagnostics scoped; bad precision rejected.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-ingestion/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-ingestion/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-ingestion/src/source.rs` | **source:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-ingestion/src/import.rs` | **import:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-ingestion/src/bulk.rs` | **bulk:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-ingestion/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-ingestion/src/pipeline.rs` | **pipeline:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L7: literal candidate | Review context |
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
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L13: literal candidate | Review context |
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
| TEST-3F46A78684F7C8E5E749-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `schema`, `catalog`, `model`, `transaction`, `security`, `stream`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** SourceManifest,StageBatch,RejectedRecord,LineageLink.; existing IDs TEST-3F46A78684F7C8E5E749-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** SourceManifest,StageBatch,RejectedRecord,LineageLink.; existing IDs TEST-3F46A78684F7C8E5E749-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Abort/resume gives no duplicate effects; provenance/diagnostics scoped; bad precision rejected.; existing IDs TEST-3F46A78684F7C8E5E749-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Abort/resume gives no duplicate effects; provenance/diagnostics scoped; bad precision rejected.; existing IDs TEST-3F46A78684F7C8E5E749-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized pinned source, approved mapping and typed bounded staging -> lineage and durable disposition through owners.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-ingestion/Cargo.toml.contract.md) · [import.contract.md](../../../crates/samueldb-ingestion/src/import.contract.md) · [validation.contract.md](../../../crates/samueldb-ingestion/src/validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-3F46A78684F7C8E5E749-R154-01.** Ingestion MUST retain source/mapping/attempt identity across resumable batches and distinguish stage from accepted publication.

**TEST-3F46A78684F7C8E5E749-R154-01 (NotRun; verifies REQ-3F46A78684F7C8E5E749-R154-01).** NotRun: Lose batch receipt reply after commit and resume same ID; no duplicate accepted row or fabricated incomplete-stage success.

**REQ-3F46A78684F7C8E5E749-R154-02.** Ingestion MUST reject precision-losing conversion or unknown mapping without destination mutation.

**TEST-3F46A78684F7C8E5E749-R154-02 (NotRun; verifies REQ-3F46A78684F7C8E5E749-R154-02).** NotRun: Offer rational denominator 3 mapped to finite decimal without explicit exact carrier; refuse import, destination count unchanged.

### Applicability and remaining decisions

Ingestion does not own schema semantics, transaction commit, storage or source trust grants.

**Open before D4:** Runtime parsing, lineage, safe processor and resumable publication evidence remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
