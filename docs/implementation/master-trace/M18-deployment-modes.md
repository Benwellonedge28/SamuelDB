---
document_id: "SDB-DOC-A5EB60D694D9F1F941F5"
title: "§18: Deployment Modes"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M18-deployment-modes"
contract_level: 5
design_path: "docs/implementation/master-trace/M18-deployment-modes.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F20","F26","F29","F35","F75","F77"]
prior_document_sha256: "98d8f596e5fefa3800f2cea9cab4db1ae4cf6331ada373914092a8fa69fa8b1e"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fa1aab2356009d5fb7db6343aae45aaaa1c1dee1dfc7334dd02802743d477307"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §18: Deployment Modes

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L955-L965). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M18-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L955-L955) | SamuelDB must support progressively more complex deployment modes. | Cross-cutting | [Profiles, defaults and effective configuration](../01-profiles-and-defaults.md): Mode progression is explicit across independently qualified profiles. |
| [M18-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L957-L957) | 1. Embedded, single-process database. | Existing | [F20: Native embedded deployment and air-gapped operation](../features/F20.md): Embedded qualified open uses only authorized local provider and identity. |
| [M18-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L958-L958) | 2. Standalone database server. | Existing | [F26: Standalone readiness, support and audit](../features/F26.md): Standalone stages startup and data admission separately. |
| [M18-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L959-L959) | 3. Replicated database. | Existing | [F29: Durable replicated log and quorum commit](../features/F29.md): One-group replication follows durable voting evidence. |
| [M18-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L960-L960) | 4. Partitioned distributed database. | Existing | [F77: Elastic sharding and source-aware distributed query](../features/F77.md): Partitioned routing/deployment uses typed map and scoped shards. |
| [M18-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L961-L961) | 5. Multi-region database. | Existing | [F75: Continuous integrity, repair and regional disaster recovery](../features/F75.md): Regional qualification names scope, placement, and failure assumptions. |
| [M18-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L962-L962) | 6. Elastic distributed database. | Existing | [F77: Elastic sharding and source-aware distributed query](../features/F77.md): Elastic planning and transitions are separately gated. |
| [M18-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L963-L963) | 7. Edge-connected database deployments. | Existing | [F35: Offline synchronization and scoped conflict resolution](../features/F35.md): Connected edge sync preserves offline admission and provisional status. |
| [M18-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L965-L965) | A deployment must load only the components required for its mode. | Cross-cutting | [Profiles, defaults and effective configuration](../01-profiles-and-defaults.md): Effective capability and deployment configuration gate unrelated components. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
