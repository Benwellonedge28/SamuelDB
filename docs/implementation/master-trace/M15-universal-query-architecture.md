---
document_id: "SDB-DOC-F3D7C1C2C2189950B10C"
title: "§15: Universal Query Architecture"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M15-universal-query-architecture"
contract_level: 5
design_path: "docs/implementation/master-trace/M15-universal-query-architecture.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F04","F07","F14","F15","F16","F17","F24","F25","F34","F38","F39","F40","F41","F42","F43","F59","F66","F68","F73","F74"]
prior_document_sha256: "8d0018921da8318fe428a56c6283c0ebfb98d2e64e066958ec268bad53deb5b4"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3fc9476999de33ec5cf5506745b9be9ada890b80c551614d0dcce5ab4a326d96"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §15: Universal Query Architecture

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L789-L869). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M15-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L789-L789) | SamuelDB should support several query interfaces that compile into shared logical query representations. | Cross-cutting | [F59: Cross-model typed queries and joins](../features/F59.md): Qualified frontends share typed logical representation and authority boundaries. |
| [M15-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L791-L791) | Interfaces: | Cross-cutting | [Developer ecosystem profiles and deterministic documentation generation](../46-developer-contracts-and-doc-generation.md): Concrete frontend and driver profiles are negotiated per capability. |
| [M15-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L793-L793) | - SamuelDB SQL. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): G2 SQL defines binder, supported grammar and exact evaluation. |
| [M15-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L794-L794) | - Relational queries. | Existing | [F15: Typed relational rows and commit-time integrity](../features/F15.md): Typed relational model and ordinary transaction integrity support queries. |
| [M15-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L795-L795) | - Document queries. | Existing | [F38: Typed document operations and query](../features/F38.md): Document paths and scoped typed operators are explicit. |
| [M15-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L796-L796) | - Graph queries. | Existing | [F39: Graph nodes, relationships and bounded traversal](../features/F39.md): Graph queries use scoped nodes, edges and bounded traversal. |
| [M15-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L797-L797) | - Key-value operations. | Existing | [F16: Versioned key-value operations and conditional effects](../features/F16.md): KV operations bind typed keys, scoped snapshots and conditional effects. |
| [M15-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L798-L798) | - Vector queries. | Existing | [F42: Exact vector retrieval and opt-in ANN](../features/F42.md): Exact and opt-in approximate vector retrieval have separate evidence. |
| [M15-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L799-L799) | - Tensor queries. | Existing | [F43: Tensor, scientific and specialist typed values](../features/F43.md): Tensor-typed values and operator qualification are explicit. |
| [M15-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L800-L800) | - Time-series queries. | Existing | [F40: Time-series, bounded windows and bitemporal history](../features/F40.md): Temporal windows and bitemporal typed behavior are specified. |
| [M15-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L801-L801) | - Streaming queries. | Existing | [F34: CDC bootstrap, transactional outbox and backpressure](../features/F34.md): Streaming subscriptions expose scoped position, credit and completeness. |
| [M15-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L802-L802) | - SDK query APIs. | Existing | [F25: Rust SDK and typed REST adapter](../features/F25.md): Typed API and SDK contracts preserve client value and outcome semantics. |
| [M15-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L806-L835) | Fenced 15.1 Query pipeline artifact; 28 content lines. Query Input / v | Cross-cutting | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Reference pipeline covers parse/spans, semantic binder, logical/physical planning, execution and result. |
| [M15-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L839-L839) | - Joins. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Qualified inner join and reference parity preserve multiplicity and NULL semantics. |
| [M15-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L840-L840) | - Aggregation. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): COUNT and exact SUM include empty and NULL semantics. |
| [M15-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L841-L841) | - Filtering. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Bound predicates accept only TRUE with typed comparison. |
| [M15-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L842-L842) | - Sorting. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Sort uses named comparator and explicit NULL/ordering guarantees. |
| [M15-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L843-L843) | - Grouping. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Exact typed group aggregate retains scope, multiplicity and declared context. |
| [M15-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L844-L844) | - Recursive queries. | Existing | [F73: Temporal relationship, dependency and recursive engine](../features/F73.md): Bounded recursive frontier and cycle semantics support qualified recursion. |
| [M15-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L845-L845) | - Window functions. | Added | [M15 subdesign: analytical window functions](../master-subdesigns/M15-analytical-window-functions.md): Adds analytical OVER contract, different from time-series aggregation windows. |
| [M15-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L846-L846) | - Temporal queries. | Existing | [F73: Temporal relationship, dependency and recursive engine](../features/F73.md): Qualified recorded snapshot and valid-time predicates distinguish corrections. |
| [M15-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L847-L847) | - Graph traversal. | Existing | [F39: Graph nodes, relationships and bounded traversal](../features/F39.md): Traversal is bounded and checks permitted endpoints before expansion. |
| [M15-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L848-L848) | - Vector similarity. | Existing | [F42: Exact vector retrieval and opt-in ANN](../features/F42.md): Metric/dimension and qualified ANN labels are explicit. |
| [M15-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L849-L849) | - Spatial queries. | Existing | [F41: Spatial values, CRS identity and exact planar predicates](../features/F41.md): Exact planar predicate and CRS compatibility are profile-qualified. |
| [M15-025](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L850-L850) | - Streaming queries. | Existing | [F34: CDC bootstrap, transactional outbox and backpressure](../features/F34.md): Subscription output handles credits, incomplete terminals and scoped cursors. |
| [M15-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L851-L851) | - Prepared statements. | Added | [M15 subdesign: prepared statements and reusable bindings](../master-subdesigns/M15-prepared-statements.md): Adds prepared lifecycle, bound parameters and cached-context invalidation. |
| [M15-027](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L852-L852) | - Query cancellation. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Cancel stops bounded execution and releases pins/spill without false complete result. |
| [M15-028](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L853-L853) | - Query explain plans. | Existing | [F74: Specialized adaptive controllers](../features/F74.md): Explain preserves authority, redacts reasons and distinguishes measured and estimated cost. |
| [M15-029](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L854-L854) | - Query profiling. | Added | [M15: Bounded query profiling and execution evidence](../master-subdesigns/M15-query-profiling.md): Adds safe measured-read profiling with named budgets and separate estimates. |
| [M15-030](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L858-L858) | Define explicitly: | Cross-cutting | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Correctness criteria are explicit in binding, reference evaluation and parity tests. |
| [M15-031](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L860-L860) | - Null semantics. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): UNKNOWN filtering and NULL aggregate/sort semantics are specified. |
| [M15-032](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L861-L861) | - Comparison rules. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Named typed comparators, cast qualification and ordering preserve query equality semantics. |
| [M15-033](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L862-L862) | - Collations. | Existing | [F14: Transactional catalog, schema identity and DDL](../features/F14.md): Collation and comparator versions invalidate inappropriate plan/index reuse. |
| [M15-034](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L863-L863) | - Time zones. | Existing | [F68: Temporal, calendar and measurement contexts](../features/F68.md): Time-zone and calendar tables carry versioned context and explicit ambiguity. |
| [M15-035](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L864-L864) | - Date and time behavior. | Existing | [F40: Time-series, bounded windows and bitemporal history](../features/F40.md): Qualified effective/recorded dates, intervals and boundaries are tested. |
| [M15-036](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L865-L865) | - Numeric conversion. | Existing | [F07: Reduced rationals and strict typed conversion](../features/F07.md): Exact numeric conversion and unsupported representation behavior are explicit. |
| [M15-037](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L866-L866) | - Determinism. | Existing | [F66: Query and calculation reproducibility receipts](../features/F66.md): Recorded typed configuration and reference evidence distinguish reproducibility. |
| [M15-038](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L867-L867) | - Ordering guarantees. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Comparator-qualified ORDER BY, NULL policy and unpromised ties are explicit. |
| [M15-039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L868-L868) | - Error propagation. | Existing | [F04: Error identity, retry windows and canonical request digest](../features/F04.md): Typed evidence distinguishes safe refusal from unknown decision. |
| [M15-040](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L869-L869) | - Query cancellation behavior. | Existing | [F24: W1 network handshake, TLS and streaming credits](../features/F24.md): Cancel/stream cleanup preserves original write truth and terminal completeness. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
