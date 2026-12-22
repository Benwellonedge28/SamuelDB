---
document_id: "SDB-DOC-E392D3EF90BE4902D636"
title: "Implementation contract: samueldb-platform"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-assessed"
component: "platform"
contract_level: 2
design_path: "docs/implementation/crates/platform.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["error","resource"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-E392D3EF90BE4902D636-R153-01","REQ-E392D3EF90BE4902D636-R153-02"]
test_ids: ["TEST-E392D3EF90BE4902D636-EFF5EF978D","TEST-E392D3EF90BE4902D636-R153-01","TEST-E392D3EF90BE4902D636-R153-02"]
referenced_requirement_ids: ["F03","F09","F20","F50"]
prior_document_sha256: "ca21e24b0b8de11209aa21605b217e77a5b9dac47615023e571daade447564e0"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "65b20cb18accc6bab6ee0345a818fd7a7f53cd8794f29d95285ea2decb42d626"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-E392D3EF90BE4902D636-EFF5EF978D"],"dependency":["TEST-E392D3EF90BE4902D636-EFF5EF978D"],"failure":["TEST-E392D3EF90BE4902D636-EFF5EF978D"],"verification":["TEST-E392D3EF90BE4902D636-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-E392D3EF90BE4902D636-R153-01","test":"TEST-E392D3EF90BE4902D636-R153-01","status":"NotRun"},{"requirement":"REQ-E392D3EF90BE4902D636-R153-02","test":"TEST-E392D3EF90BE4902D636-R153-02","status":"NotRun"}]
---

# Implementation contract: samueldb-platform

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** HostCapabilities,StorageHost,Clock,EntropySource,Scheduler.
**Behavior:** Return qualified safe primitive handles and exact I/O outcomes; optional acceleration only after negotiation.
**Allowed direct internal dependencies:** [error](error.md), [resource](resource.md).
**Feature work:** [F03](../FEATURE-REGISTER.md#f03), [F09](../FEATURE-REGISTER.md#f09), [F20](../FEATURE-REGISTER.md#f20), [F50](../FEATURE-REGISTER.md#f50).
**Authority contracts:** [17-hardware-and-deployment-automation](../17-hardware-and-deployment-automation.md).

## Acceptance and failure handling
Simulated clocks/fault primitives produce deterministic traces; unsupported barriers refuse durable.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-platform/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-platform/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-platform/src/platform.rs` | **platform:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/memory.rs` | **memory:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/filesystem.rs` | **filesystem:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/processor.rs` | **processor:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/network.rs` | **network:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/accelerator.rs` | **accelerator:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/capabilities.rs` | **capabilities:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/provider.rs` | **provider:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |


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
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | L7: literal candidate | Review context |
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
| Open issues | L13: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-E392D3EF90BE4902D636-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `error`, `resource`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** HostCapabilities,StorageHost,Clock,EntropySource,Scheduler.; existing IDs TEST-E392D3EF90BE4902D636-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** HostCapabilities,StorageHost,Clock,EntropySource,Scheduler.; existing IDs TEST-E392D3EF90BE4902D636-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Simulated clocks/fault primitives produce deterministic traces; unsupported barriers refuse durable.; existing IDs TEST-E392D3EF90BE4902D636-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Simulated clocks/fault primitives produce deterministic traces; unsupported barriers refuse durable.; existing IDs TEST-E392D3EF90BE4902D636-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified safe host primitive evidence -> scoped capability observations and port abstractions for storage, clocks, entropy, scheduling and optional accelerator.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-platform/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-platform/src/lib.contract.md) · [platform.contract.md](../../../crates/samueldb-platform/src/platform.contract.md) · [330-r049-platform-qualification-contract.md](../330-r049-platform-qualification-contract.md).

### Normative behaviour and paired acceptance

**REQ-E392D3EF90BE4902D636-R153-01.** The crate MUST separate measured primitive qualification from profile deployment and MUST NOT treat a detected provider as a complete coherent bundle.

**TEST-E392D3EF90BE4902D636-R153-01 (NotRun; verifies REQ-E392D3EF90BE4902D636-R153-01).** NotRun: Present measured network and CPU evidence but absent durable directory barrier; platform reports missing barrier and no writer-readiness conclusion.

**REQ-E392D3EF90BE4902D636-R153-02.** The crate MUST maintain Safe Rust and resource/error dependency ceiling even for optional provider alternatives.

**TEST-E392D3EF90BE4902D636-R153-02 (NotRun; verifies REQ-E392D3EF90BE4902D636-R153-02).** NotRun: Review alternate host adapter graph that hides native linkage behind a feature and imports storage semantics; qualification remains blocked.

### Applicability and remaining decisions

Platform is reusable primitive authority; core/composition negotiate lifecycle and owner storage/transaction constructs logical guarantees.

**Open before D4:** Host-specific containment, sync, parity and resource safety evidence awaits implementation.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
