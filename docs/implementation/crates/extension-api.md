---
document_id: "SDB-DOC-80356A4A9BACFBAE1ACB"
title: "Implementation contract: samueldb-extension-api"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-assessed"
component: "extension-api"
contract_level: 2
design_path: "docs/implementation/crates/extension-api.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["registry","types","core","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-80356A4A9BACFBAE1ACB-R153-01","REQ-80356A4A9BACFBAE1ACB-R153-02"]
test_ids: ["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D","TEST-80356A4A9BACFBAE1ACB-R153-01","TEST-80356A4A9BACFBAE1ACB-R153-02"]
referenced_requirement_ids: ["F53","F57"]
prior_document_sha256: "9b4c365f5e716208d1ecba6f3db1b9d870afb7854ae4d499f8240f380aa89dd5"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "77a6252188b07233be3906a440e30471986b37023b1818383078ca5075bf1e8a"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D"],"dependency":["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D"],"failure":["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D"],"verification":["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-80356A4A9BACFBAE1ACB-R153-01","test":"TEST-80356A4A9BACFBAE1ACB-R153-01","status":"NotRun"},{"requirement":"REQ-80356A4A9BACFBAE1ACB-R153-02","test":"TEST-80356A4A9BACFBAE1ACB-R153-02","status":"NotRun"}]
---

# Implementation contract: samueldb-extension-api

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** ExtensionManifest,HostCapability,PluginState,FuelBudget.
**Behavior:** Approve and stage versioned provider/plugin capabilities. Host lifecycle scoped; no unrestricted effects in replay.
**Allowed direct internal dependencies:** [registry](registry.md), [types](types.md), [core](core.md), [security](security.md), [resource](resource.md), [error](error.md).
**Feature work:** [F53](../FEATURE-REGISTER.md#f53), [F57](../FEATURE-REGISTER.md#f57).
**Authority contracts:** [16-extensions-foreign-interfaces](../16-extensions-foreign-interfaces.md).

## Acceptance and failure handling
Reject unsafe grants, duplicate type owner, incompatible ABI and resource overuse.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-extension-api/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-extension-api/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-extension-api/src/extension.rs` | **extension:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-extension-api/src/manifest.rs` | **manifest:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-extension-api/src/version.rs` | **version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-extension-api/src/capability.rs` | **capability:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-extension-api/src/permission.rs` | **permission:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-extension-api/src/lifecycle.rs` | **lifecycle:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-extension-api/src/compatibility.rs` | **compatibility:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |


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
| Data model | L13: literal candidate | Review context |
| Interfaces | L1: Implementation contract: samueldb-extension-api | Review section |
| Behaviour | L13: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L1: Implementation contract: samueldb-extension-api | Review section |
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
| TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `registry`, `types`, `core`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** ExtensionManifest,HostCapability,PluginState,FuelBudget.; existing IDs TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** ExtensionManifest,HostCapability,PluginState,FuelBudget.; existing IDs TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Reject unsafe grants, duplicate type owner, incompatible ABI and resource overuse.; existing IDs TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Reject unsafe grants, duplicate type owner, incompatible ABI and resource overuse.; existing IDs TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Extension-api approves inert candidate manifests and stages versioned plugin capabilities through scoped lifecycle; active generation, exact dependency evidence, host grant, bound invocation and FuelBudget qualify calls separately. Registry retains type/provider authority.

Controlling and related design paths: [manifest.contract.md](../../../crates/samueldb-extension-api/src/manifest.contract.md) · [lifecycle.contract.md](../../../crates/samueldb-extension-api/src/lifecycle.contract.md) · [compatibility.contract.md](../../../crates/samueldb-extension-api/src/compatibility.contract.md) · [capability.contract.md](../../../crates/samueldb-extension-api/src/capability.contract.md) · [pure_eval.contract.md](../../../crates/samueldb-extension-api/src/pure_eval.contract.md) · [16-extensions-foreign-interfaces.md](../16-extensions-foreign-interfaces.md).

### Normative behaviour and paired acceptance

**REQ-80356A4A9BACFBAE1ACB-R153-01.** The extension boundary MUST reject unsupported capability and resource overuse independently of signature validity and MUST NOT fall back to native execution.

**TEST-80356A4A9BACFBAE1ACB-R153-01 (NotRun; verifies REQ-80356A4A9BACFBAE1ACB-R153-01).** NotRun: Submit trusted exact manifest for an otherwise matching pure candidate that demands ambient file access; assert no activation. For an admitted purely typed candidate with one-short charged step, assert no result or host effect and no native fallback.

**REQ-80356A4A9BACFBAE1ACB-R153-02.** Same-version provider activation MUST preserve registry ownership and qualified interface/codec/comparison semantics across pinned old values; duplicate type owner or incompatible artifact MUST refuse.

**TEST-80356A4A9BACFBAE1ACB-R153-02 (NotRun; verifies REQ-80356A4A9BACFBAE1ACB-R153-02).** NotRun: Register qualified existing type owner A with pinned old values, stage candidate B under same type name claiming replacement without matching owner/evidence and with changed comparator semantics. Assert no active generation change, older pinned data remains interpreted by A and no second owner registered.

### Applicability and remaining decisions

An immutable manifest is description, not invocation permission; compatibility evidence does not authorize provider replacement. Pure evaluation is distinct from capability-bearing extensions, and unsupported profiles remain disabled.

**Open before D4:** Actual Safe Rust guest/runtime and resource meter implementation, registry ownership evidence, exact version tuples and activation CAS qualification remain pending. No active deployment or D4 status inferred.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
