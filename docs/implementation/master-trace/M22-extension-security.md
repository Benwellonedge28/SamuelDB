---
document_id: "SDB-DOC-DD221F9D1C9F6BF4AA4C"
title: "§22: Extension Security"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M22-extension-security"
contract_level: 5
design_path: "docs/implementation/master-trace/M22-extension-security.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F53"]
prior_document_sha256: "6b3cf35d7a0b62de746b8dc0a2391c3e3dd08d2e10f54c0874217f080b07c811"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2147f708a1dba64f7a1cb6ec30f7b27c9cccb5ddfe04127f42a4f1b45a9a4875"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §22: Extension Security

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1098-L1111). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M22-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1098-L1098) | Extensions must have: | Cross-cutting | [Extension Security](../../security/EXTENSION_SECURITY.md): Opt-in manifest/sandbox boundary coordinates extension security. |
| [M22-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1100-L1100) | - Identity. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Stable extension identity binds provider and catalog scope. |
| [M22-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1101-L1101) | - Version. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Version/ABI and manifest compatibility are checked before activation. |
| [M22-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1102-L1102) | - Declared capabilities. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Declared feature set is scoped and deny-by-default. |
| [M22-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1103-L1103) | - Permissions. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Explicit grants, no ambient host privilege. |
| [M22-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1104-L1104) | - Compatibility metadata. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Host/version and layout contract validated independently. |
| [M22-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1105-L1105) | - Resource requirements. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Fuel, buffers and resource grants are enforced. |
| [M22-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1106-L1106) | - Integrity verification. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Signed manifest and trusted artifact digest gate activation. |
| [M22-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1107-L1107) | - Registration policy. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Registration and activation are staged under catalog authority. |
| [M22-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1109-L1109) | Untrusted extensions must not receive unrestricted access to the host process. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Deny unrestricted network, filesystem or host effects. |
| [M22-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1111-L1111) | The extension architecture must allow future sandboxing and isolated execution. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Isolated, Safe Rust-compatible adapter qualification and cleanup. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
