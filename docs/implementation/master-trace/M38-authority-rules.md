---
document_id: "SDB-DOC-7324E69698716F87238E"
title: "§38: Authority Rules"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M38-authority-rules"
contract_level: 5
design_path: "docs/implementation/master-trace/M38-authority-rules.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "1cbe62a81b9942cad7a8769d2c2b143a2a15add053663af5e4b920b3c94a4f0e"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5beb3010d1cb69ed1cea0d895ae28c49c8776271068148ab5e183ec2c1b3d7c0"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §38: Authority Rules

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2437-L2454). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M38-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2437-L2437) | The following responsibilities must have one owner. | Cross-cutting | [Layer Boundaries](../../architecture/LAYER_BOUNDARIES.md): Unique responsible owners and no duplicate subsystem authorities. |
| [M38-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2439-L2439) | - Numeric value semantics: samueldb-numeric. | Existing | [Implementation contract: samueldb-numeric](../crates/numeric.md): numeric crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2440-L2440) | - General type semantics: samueldb-types. | Existing | [Implementation contract: samueldb-types](../crates/types.md): types crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2441-L2441) | - Canonical representation: samueldb-encoding. | Existing | [Implementation contract: samueldb-encoding](../crates/encoding.md): encoding crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2442-L2442) | - Catalog metadata: samueldb-catalog. | Existing | [Implementation contract: samueldb-catalog](../crates/catalog.md): catalog crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2443-L2443) | - Schema definitions: samueldb-schema. | Existing | [Implementation contract: samueldb-schema](../crates/schema.md): schema crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2444-L2444) | - Resource accounting: samueldb-resource. | Existing | [Implementation contract: samueldb-resource](../crates/resource.md): resource crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2445-L2445) | - Provider registration: samueldb-registry. | Existing | [Implementation contract: samueldb-registry](../crates/registry.md): registry crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2446-L2446) | - Local transaction semantics: samueldb-transaction. | Existing | [Implementation contract: samueldb-transaction](../crates/transaction.md): transaction crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2447-L2447) | - Version visibility: samueldb-mvcc. | Existing | [Implementation contract: samueldb-mvcc](../crates/mvcc.md): mvcc crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2448-L2448) | - Durable logging: samueldb-wal. | Existing | [Implementation contract: samueldb-wal](../crates/wal.md): wal crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2449-L2449) | - Recovery orchestration: samueldb-recovery. | Existing | [Implementation contract: samueldb-recovery](../crates/recovery.md): recovery crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2450-L2450) | - Security policies: samueldb-security. | Existing | [Implementation contract: samueldb-security](../crates/security.md): security crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2451-L2451) | - Logical query plans: samueldb-query. | Existing | [Implementation contract: samueldb-query](../crates/query.md): query crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2452-L2452) | - Distributed coordination: samueldb-distributed. | Existing | [Implementation contract: samueldb-distributed](../crates/distributed.md): distributed crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M38-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2454-L2454) | No subsystem may independently recreate one of these authorities. | Cross-cutting | [Layer Boundaries](../../architecture/LAYER_BOUNDARIES.md): Unique responsible owners and no duplicate subsystem authorities. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
