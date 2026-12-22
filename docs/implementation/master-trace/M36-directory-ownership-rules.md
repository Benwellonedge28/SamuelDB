---
document_id: "SDB-DOC-ACAAACD5B49D6AE2C4A0"
title: "§36: Directory Ownership Rules"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M36-directory-ownership-rules"
contract_level: 5
design_path: "docs/implementation/master-trace/M36-directory-ownership-rules.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "c30b8818ed3457ec8acff23db9204caedf1cf1ce588644305da92df38faf6e6c"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "882dbb6551878c3b0ed9ffc9250e64ee2f7adb1b73495253636203c8f112006f"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §36: Directory Ownership Rules

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2351-L2379). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M36-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2351-L2351) | The repository must maintain strict ownership boundaries. | Cross-cutting | [Layer Boundaries](../../architecture/LAYER_BOUNDARIES.md): Unique responsible owners and no duplicate subsystem authorities. |
| [M36-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2353-L2353) | / Directory or crate / Owns / Must not own / | Cross-cutting | [Layer Boundaries](../../architecture/LAYER_BOUNDARIES.md): Unique responsible owners and no duplicate subsystem authorities. |
| [M36-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2355-L2355) | / core / Database lifecycle and foundational identity / Storage algorithms / | Existing | [Implementation contract: samueldb-core](../crates/core.md): core crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2356-L2356) | / error / Shared error contracts / Subsystem-specific business logic / | Existing | [Implementation contract: samueldb-error](../crates/error.md): error crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2357-L2357) | / resource / Budgets and resource accounting / Query planning decisions / | Existing | [Implementation contract: samueldb-resource](../crates/resource.md): resource crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2358-L2358) | / registry / Provider discovery and registration / Provider implementations / | Existing | [Implementation contract: samueldb-registry](../crates/registry.md): registry crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2359-L2359) | / types / Canonical type semantics / Database storage / | Existing | [Implementation contract: samueldb-types](../crates/types.md): types crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2360-L2360) | / numeric / Numerical semantics / Query execution / | Existing | [Implementation contract: samueldb-numeric](../crates/numeric.md): numeric crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2361-L2361) | / encoding / Canonical serialization / Storage policy / | Existing | [Implementation contract: samueldb-encoding](../crates/encoding.md): encoding crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2362-L2362) | / catalog / Database object metadata / Duplicate schema authority / | Existing | [Implementation contract: samueldb-catalog](../crates/catalog.md): catalog crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2363-L2363) | / schema / Schema definitions and evolution / Transaction implementation / | Existing | [Implementation contract: samueldb-schema](../crates/schema.md): schema crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2364-L2364) | / model / Data model representations / Independent storage engines / | Existing | [Implementation contract: samueldb-model](../crates/model.md): model crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2365-L2365) | / storage API / Storage contracts / Query semantics / | Existing | [Implementation contract: samueldb-storage-api](../crates/storage-api.md): storage-api crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2366-L2366) | / storage implementations / Physical storage strategies / Transaction authority / | Existing | [Implementation contract: samueldb-storage-native](../crates/storage-native.md): storage-native crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2367-L2367) | / WAL / Durable log mechanics / Application accounting rules / | Existing | [Implementation contract: samueldb-wal](../crates/wal.md): wal crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2368-L2368) | / MVCC / Version visibility / Query-language semantics / | Existing | [Implementation contract: samueldb-mvcc](../crates/mvcc.md): mvcc crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2369-L2369) | / transaction / Transaction coordination / Storage file format / | Existing | [Implementation contract: samueldb-transaction](../crates/transaction.md): transaction crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2370-L2370) | / recovery / Recovery orchestration / Independent WAL definitions / | Existing | [Implementation contract: samueldb-recovery](../crates/recovery.md): recovery crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2371-L2371) | / query / Query planning and execution / Duplicate type system / | Existing | [Implementation contract: samueldb-query](../crates/query.md): query crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2372-L2372) | / index API / Index contracts / Authoritative data / | Existing | [Implementation contract: samueldb-index-api](../crates/index-api.md): index-api crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2373-L2373) | / security / Security and policy authority / Application-specific authorization rules / | Existing | [Implementation contract: samueldb-security](../crates/security.md): security crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2374-L2374) | / distributed / Distributed coordination / Duplicate local transaction semantics / | Existing | [Implementation contract: samueldb-distributed](../crates/distributed.md): distributed crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2375-L2375) | / sync / Offline synchronization / Silent conflict resolution / | Existing | [Implementation contract: samueldb-sync](../crates/sync.md): sync crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2376-L2376) | / adaptive / Recommendations and controlled optimization / Data semantics / | Existing | [Implementation contract: samueldb-adaptive](../crates/adaptive.md): adaptive crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-025](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2377-L2377) | / platform / Hardware and OS abstraction / Hardware-specific assumptions in core / | Existing | [Implementation contract: samueldb-platform](../crates/platform.md): platform crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2378-L2378) | / observability / Logs, metrics and traces / Sensitive-data disclosure / | Existing | [Implementation contract: samueldb-observability](../crates/observability.md): observability crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |
| [M36-027](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2379-L2379) | / extension API / Stable extension contracts / Unrestricted host access / | Existing | [Implementation contract: samueldb-extension-api](../crates/extension-api.md): extension-api crate contract gives unique authority, dependency boundary and responsibilities it cannot assume. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
