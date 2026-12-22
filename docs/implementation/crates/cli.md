---
document_id: "SDB-DOC-587B1CE75825A5054B94"
title: "Implementation contract: samueldb-cli"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-assessed"
component: "cli"
contract_level: 2
design_path: "docs/implementation/crates/cli.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["client","core","config","backup","migration","observability","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-587B1CE75825A5054B94-R154-01","REQ-587B1CE75825A5054B94-R154-02"]
test_ids: ["TEST-587B1CE75825A5054B94-EFF5EF978D","TEST-587B1CE75825A5054B94-R154-01","TEST-587B1CE75825A5054B94-R154-02"]
referenced_requirement_ids: ["F20","F26","F55","F58"]
prior_document_sha256: "3d72827b0702373937924f8a913d1f4690884ba06c76e0cd3ebfce4635e429fd"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b4a3a548df39e4dc4635f69340bccb37db41cebd68cee97ec1bde67a83fe8e70"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-587B1CE75825A5054B94-EFF5EF978D"],"dependency":["TEST-587B1CE75825A5054B94-EFF5EF978D"],"failure":["TEST-587B1CE75825A5054B94-EFF5EF978D"],"verification":["TEST-587B1CE75825A5054B94-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-587B1CE75825A5054B94-R154-01","test":"TEST-587B1CE75825A5054B94-R154-01","status":"NotRun"},{"requirement":"REQ-587B1CE75825A5054B94-R154-02","test":"TEST-587B1CE75825A5054B94-R154-02","status":"NotRun"}]
---

# Implementation contract: samueldb-cli

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Command,TypedExit,Preview,OperationReceipt.
**Behavior:** Parse reproducible public commands; pass actual scopes and outcome, never edit store files behind engine.
**Allowed direct internal dependencies:** [client](client.md), [core](core.md), [config](config.md), [backup](backup.md), [migration](migration.md), [observability](observability.md), [error](error.md).
**Feature work:** [F20](../FEATURE-REGISTER.md#f20), [F26](../FEATURE-REGISTER.md#f26), [F55](../FEATURE-REGISTER.md#f55), [F58](../FEATURE-REGISTER.md#f58).
**Authority contracts:** [10-wire-sdk-and-studio](../10-wire-sdk-and-studio.md), [17-hardware-and-deployment-automation](../17-hardware-and-deployment-automation.md).

## Acceptance and failure handling
Denied admin, JSON exact output, staged preview and canceled job distinction.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-cli/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-cli/src/main.rs` | **main:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cli/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-cli/src/commands/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-cli/src/commands/database.rs` | **database:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cli/src/commands/schema.rs` | **schema:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-cli/src/commands/query.rs` | **query:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cli/src/commands/user.rs` | **user:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-cli/src/commands/backup.rs` | **backup:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-cli/src/commands/restore.rs` | **restore:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-cli/src/commands/cluster.rs` | **cluster:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cli/src/commands/status.rs` | **status:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | **diagnostics:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |
| `crates/samueldb-cli/src/output.rs` | **output:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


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
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L13: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L10: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L8: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L10: literal candidate | Review context |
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
| TEST-587B1CE75825A5054B94-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `client`, `core`, `config`, `backup`, `migration`, `observability`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Command,TypedExit,Preview,OperationReceipt.; existing IDs TEST-587B1CE75825A5054B94-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Command,TypedExit,Preview,OperationReceipt.; existing IDs TEST-587B1CE75825A5054B94-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Denied admin, JSON exact output, staged preview and canceled job distinction.; existing IDs TEST-587B1CE75825A5054B94-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Denied admin, JSON exact output, staged preview and canceled job distinction.; existing IDs TEST-587B1CE75825A5054B94-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Public CLI adapter projects owner operations, previews and typed receipts.

Controlling and related design paths: [10-wire-sdk-and-studio.md](../10-wire-sdk-and-studio.md) · [197-scope-preserving-cli-rest.md](../197-scope-preserving-cli-rest.md).

### Normative behaviour and paired acceptance

**REQ-587B1CE75825A5054B94-R154-01.** MUST route all mutation effects through owner-authorized interfaces, never direct disk changes behind engine

**TEST-587B1CE75825A5054B94-R154-01 (NotRun; verifies REQ-587B1CE75825A5054B94-R154-01).** NotRun: run schema command with rejected owner authorization and assert store bytes unchanged

**REQ-587B1CE75825A5054B94-R154-02.** MUST distinguish previews, submitted unknown outcomes and proven receipts in public command responses

**TEST-587B1CE75825A5054B94-R154-02 (NotRun; verifies REQ-587B1CE75825A5054B94-R154-02).** NotRun: simulate lost mutation response following a completed preview, assert no preview token is treated as commit evidence

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
