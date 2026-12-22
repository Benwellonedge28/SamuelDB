---
document_id: "SDB-DOC-E202F80A6074083ACBA5"
title: "§20: Security Architecture"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M20-security-architecture"
contract_level: 5
design_path: "docs/implementation/master-trace/M20-security-architecture.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F19","F22","F23","F24","F28","F75","F82"]
prior_document_sha256: "2ca9ec84bbbf168e2ef0b2ee0473c849f8911e3fb84a954c8b244442dba8429e"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "518687ae4dd7a78e32ae9a820e3a8da24bd132ad7972037782750e5e4d7f0ec2"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §20: Security Architecture

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1053-L1075). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M20-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1053-L1053) | Security must be designed into the core. | Cross-cutting | [Security Model](../../security/SECURITY_MODEL.md): Security model establishes core scoped authorization and defensive gates. |
| [M20-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1055-L1055) | Required components: | Cross-cutting | [F82: Defensive assurance and foundational compatibility gates](../features/F82.md): Defensive assurance assesses required control families and evidence. |
| [M20-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1057-L1057) | - Authentication. | Existing | [Authentication](../../security/AUTHENTICATION.md): Authenticated principal scope precedes resource/operation use. |
| [M20-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1058-L1058) | - Authorization. | Existing | [Authorization](../../security/AUTHORIZATION.md): Effective policy checks action, scope and denial. |
| [M20-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1059-L1059) | - RBAC. | Existing | [Authorization](../../security/AUTHORIZATION.md): Role-based grants are authority-checked and scoped. |
| [M20-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1060-L1060) | - ABAC. | Existing | [Authorization](../../security/AUTHORIZATION.md): Attribute checks bind verified context and policy epoch. |
| [M20-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1061-L1061) | - Fine-grained permissions. | Existing | [F23: RBAC/ABAC, scoped masking and live revocation](../features/F23.md): Object/row/column checks enforce least privilege. |
| [M20-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1062-L1062) | - Tenant isolation. | Existing | [Tenant Isolation](../../security/TENANT_ISOLATION.md): Tenant namespaces, policy and evidence remain isolated. |
| [M20-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1063-L1063) | - Row-level security. | Existing | [F23: RBAC/ABAC, scoped masking and live revocation](../features/F23.md): Row controls persist through query/derived surfaces. |
| [M20-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1064-L1064) | - Column-level security. | Existing | [F23: RBAC/ABAC, scoped masking and live revocation](../features/F23.md): Projection and masking retain authorized column obligations. |
| [M20-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1065-L1065) | - Encryption at rest. | Existing | [F22: Authenticated at-rest envelope and key rotation](../features/F22.md): Protected scoped envelope, qualified key and nonce semantics. |
| [M20-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1066-L1066) | - Encryption in transit. | Existing | [F24: W1 network handshake, TLS and streaming credits](../features/F24.md): Negotiated qualified TLS precedes network data admission. |
| [M20-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1067-L1067) | - Key management. | Existing | [Key Management](../../security/KEY_MANAGEMENT.md): Wrapped keys, roles, provider and restore approval separated. |
| [M20-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1068-L1068) | - Key rotation. | Existing | [F22: Authenticated at-rest envelope and key rotation](../features/F22.md): Verified activation, scope and previous-version restore safeguards. |
| [M20-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1069-L1069) | - Secrets management. | Added | [M20: Secret references, custody and admission](../master-subdesigns/M20-secrets-custody-and-admission.md): Separates secret references, providers, leases and nonleaking rotations. |
| [M20-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1070-L1070) | - Audit logging. | Existing | [F28: Classification, retention, residency and audit evidence](../features/F28.md): Scoped operation evidence avoids payload disclosure. |
| [M20-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1071-L1071) | - Integrity verification. | Existing | [F75: Continuous integrity, repair and regional disaster recovery](../features/F75.md): Qualified checks distinguish authenticated bytes and logical evidence. |
| [M20-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1072-L1072) | - Secure backup. | Existing | [F19: Local backup and exact point-in-time restore](../features/F19.md): Scoped custody/access required before backup/restore qualification. |
| [M20-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1073-L1073) | - Data masking. | Existing | [F23: RBAC/ABAC, scoped masking and live revocation](../features/F23.md): Authorized outputs enforce masking transformations and scoped evidence. |
| [M20-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1074-L1074) | - Data classification. | Existing | [F28: Classification, retention, residency and audit evidence](../features/F28.md): Classification versions bind retention and allowed destinations. |
| [M20-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1075-L1075) | - Privacy controls. | Existing | [F82: Defensive assurance and foundational compatibility gates](../features/F82.md): Deletion, redaction and least-privilege checks remain defensive gates. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
