---
document_id: "SDB-DOC-D2C5A0FB7433CF0044A1"
title: "Trace the 107 requested items to individual feature dossiers"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/50-detailed-checklist-traceability"
contract_level: 3
design_path: "docs/implementation/50-detailed-checklist-traceability.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F02","F03","F04","F05","F06","F07","F08","F09","F11","F12","F13","F14","F15","F16","F17","F18","F19","F20","F21","F22","F23","F24","F25","F26","F27","F28","F29","F30","F31","F32","F33","F34","F35","F38","F39","F40","F41","F42","F43","F44","F45","F47","F48","F49","F50","F51","F52","F53","F54","F55","F56","F57","F58","F59","F60","F61","F63","F64","F65","F66","F68","F69","F70","F72","F73","F74","F75","F76","F77","F78","F79","F80","F81","F82"]
prior_document_sha256: "8cdad06796412578efb200683421d2cf6519555ea007a3b695a845c607cb7097"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d8d2475947985077d8b788593548b6fbd8a8e76763ac58da14a14682a2694c66"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Trace the 107 requested items to individual feature dossiers

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Make active traceability explicitly use wire-only and safe buffered I/O; note candidate mapped/PMEM capability is not promised.


Revision 008 companion to [the original coverage audit](48-user-capability-coverage-audit.md). “Designed/Expanded” describes Revision 006 to 007 design coverage, never engine implementation. Clicking each ID opens the detailed specification and acceptance fixtures for the feature. A checklist row can require multiple feature contracts.

| Checklist ID | Requirement | Previous audit status | Detailed feature specifications |
|---|---|---|---|
| 1.01 | Relational | Designed | [F15](features/F15.md), [F14](features/F14.md), [F17](features/F17.md) |
| 1.02 | Document | Designed | [F38](features/F38.md), [F59](features/F59.md) |
| 1.03 | Graph | Designed | [F39](features/F39.md), [F73](features/F73.md) |
| 1.04 | Key-value | Designed | [F16](features/F16.md) |
| 1.05 | Time-series | Designed | [F40](features/F40.md), [F68](features/F68.md) |
| 1.06 | Vector and similarity search | Designed | [F42](features/F42.md), [F72](features/F72.md) |
| 1.07 | Tensor and scientific | Designed | [F43](features/F43.md), [F45](features/F45.md) |
| 1.08 | Spatial/geospatial | Expanded | [F41](features/F41.md), [F78](features/F78.md) |
| 1.09 | Event model and interoperable custom types | Designed | [F80](features/F80.md), [F53](features/F53.md), [F57](features/F57.md) |
| 1.10 | Combine models without separate database authorities | Designed | [F59](features/F59.md), [F15](features/F15.md) |
| 1.11 | Embeddings, semantic retrieval, AI indexes and model metadata | Expanded | [F72](features/F72.md), [F42](features/F42.md) |
| 1.12 | Knowledge graphs and tensor storage without mandatory AI runtime | Expanded | [F72](features/F72.md), [F43](features/F43.md), [F73](features/F73.md) |
| 1.13 | Arbitrary-precision integers, decimals and rationals | Designed | [F05](features/F05.md), [F06](features/F06.md), [F07](features/F07.md) |
| 1.14 | Arbitrary-precision float, complex, intervals and symbolic | Designed | [F44](features/F44.md), [F45](features/F45.md) |
| 1.15 | Units and scientific measurements | Designed | [F68](features/F68.md), [F45](features/F45.md), [F43](features/F43.md) |
| 1.16 | Native relationships, traversal and integrity | Designed | [F39](features/F39.md), [F73](features/F73.md) |
| 1.17 | Dependency tracking and recursive queries | Expanded | [F73](features/F73.md), [F14](features/F14.md) |
| 1.18 | Temporal relationships and temporal joins | Expanded | [F73](features/F73.md), [F68](features/F68.md) |
| 1.19 | Valid time + recorded time, bitemporal records, historical queries, time travel and event histories | Designed | [F12](features/F12.md), [F40](features/F40.md), [F73](features/F73.md), [F80](features/F80.md) |
| 2.01 | Learn query optimization from execution statistics | Expanded | [F17](features/F17.md), [F52](features/F52.md), [F74](features/F74.md) |
| 2.02 | Recommend and permission-bound create/drop indexes | Expanded | [F18](features/F18.md), [F52](features/F52.md), [F74](features/F74.md) |
| 2.03 | Adaptive storage and partitioning | Expanded | [F48](features/F48.md), [F49](features/F49.md), [F52](features/F52.md), [F74](features/F74.md), [F77](features/F77.md) |
| 2.04 | Adaptive compression and caching | Expanded | [F49](features/F49.md), [F79](features/F79.md), [F74](features/F74.md) |
| 2.05 | Predict storage, memory and computation workloads | Expanded | [F26](features/F26.md), [F52](features/F52.md), [F74](features/F74.md) |
| 2.06 | Detect unusual workloads, corruption indicators and degradation | Expanded | [F26](features/F26.md), [F74](features/F74.md), [F75](features/F75.md) |
| 2.07 | Automated compaction, vacuum, stats and index maintenance | Expanded | [F12](features/F12.md), [F18](features/F18.md), [F52](features/F52.md), [F74](features/F74.md) |
| 2.08 | Explain selected execution strategy | Expanded | [F17](features/F17.md), [F52](features/F52.md), [F74](features/F74.md) |
| 2.09 | Adaptation never changes semantics/precision/transaction guarantees | Designed | [F05](features/F05.md), [F13](features/F13.md), [F52](features/F52.md), [F74](features/F74.md) |
| 3.01 | Continuous backup and point-in-time recovery | Designed | [F19](features/F19.md), [F75](features/F75.md) |
| 3.02 | Automatic corruption detection and data integrity verification | Expanded | [F09](features/F09.md), [F51](features/F51.md), [F75](features/F75.md) |
| 3.03 | Safe self-healing and replica consistency verification | Expanded | [F29](features/F29.md), [F75](features/F75.md) |
| 3.04 | Crash-safe transactions | Designed | [F11](features/F11.md), [F13](features/F13.md) |
| 3.05 | Automatic failover | Designed | [F29](features/F29.md), [F30](features/F30.md), [F31](features/F31.md), [F75](features/F75.md) |
| 3.06 | Geographic disaster recovery | Expanded | [F58](features/F58.md), [F75](features/F75.md) |
| 3.07 | Immutable audit records | Designed | [F28](features/F28.md), [F51](features/F51.md), [F66](features/F66.md) |
| 3.08 | Data versioning and historical restoration | Designed | [F12](features/F12.md), [F19](features/F19.md), [F64](features/F64.md) |
| 3.09 | Verified backup/restore and measured RPO/RTO | Designed | [F19](features/F19.md), [F58](features/F58.md), [F75](features/F75.md) |
| 4.01 | ACID and MVCC | Designed | [F11](features/F11.md), [F12](features/F12.md), [F13](features/F13.md) |
| 4.02 | Serializable and snapshot isolation | Designed | [F12](features/F12.md), [F13](features/F13.md), [F76](features/F76.md) |
| 4.03 | Optimistic and pessimistic concurrency | Expanded | [F13](features/F13.md), [F76](features/F76.md) |
| 4.04 | Nested transactions and savepoints | Expanded | [F12](features/F12.md), [F76](features/F76.md) |
| 4.05 | Distributed transactions | Designed | [F33](features/F33.md) |
| 4.06 | Atomic multi-model operations | Designed | [F15](features/F15.md), [F59](features/F59.md), [F13](features/F13.md) |
| 4.07 | Deadlock detection and resolution | Expanded | [F76](features/F76.md) |
| 4.08 | Cancellation and idempotency | Designed | [F04](features/F04.md), [F12](features/F12.md), [F24](features/F24.md) |
| 4.09 | Conflict detection and resolution | Designed | [F13](features/F13.md), [F35](features/F35.md), [F65](features/F65.md) |
| 4.10 | Long-running transactions | Designed | [F02](features/F02.md), [F12](features/F12.md), [F76](features/F76.md) |
| 4.11 | Transaction history and auditing | Designed | [F11](features/F11.md), [F28](features/F28.md), [F66](features/F66.md), [F76](features/F76.md) |
| 4.12 | Partition, node failure and concurrent update behavior | Designed | [F13](features/F13.md), [F29](features/F29.md), [F30](features/F30.md), [F31](features/F31.md), [F33](features/F33.md) |
| 5.01 | Global replication and distributed consensus | Designed | [F29](features/F29.md), [F30](features/F30.md), [F31](features/F31.md) |
| 5.02 | Automatic sharding and dynamic splits/merges | Expanded | [F32](features/F32.md), [F77](features/F77.md) |
| 5.03 | Distributed query execution | Expanded | [F31](features/F31.md), [F59](features/F59.md), [F77](features/F77.md) |
| 5.04 | Multi-region deployment and cross-region transaction scope | Designed | [F32](features/F32.md), [F33](features/F33.md), [F58](features/F58.md), [F75](features/F75.md) |
| 5.05 | Edge sync and offline-first operation | Designed | [F20](features/F20.md), [F35](features/F35.md) |
| 5.06 | Conflict reconciliation | Designed | [F35](features/F35.md), [F65](features/F65.md) |
| 5.07 | Geo-aware placement and residency | Designed | [F28](features/F28.md), [F32](features/F32.md), [F77](features/F77.md) |
| 5.08 | Elastic scaling | Expanded | [F32](features/F32.md), [F74](features/F74.md), [F77](features/F77.md) |
| 5.09 | Node discovery and membership | Designed | [F30](features/F30.md) |
| 5.10 | Distributed backup and recovery | Expanded | [F19](features/F19.md), [F58](features/F58.md), [F75](features/F75.md) |
| 5.11 | Same logical model across deployment environments | Designed | [F01](features/F01.md), [F20](features/F20.md), [F61](features/F61.md) |
| 6.01 | Authentication, RBAC and ABAC | Designed | [F21](features/F21.md), [F23](features/F23.md), [F82](features/F82.md) |
| 6.02 | Transit/storage encryption; key management and rotation | Designed | [F22](features/F22.md), [F24](features/F24.md), [F82](features/F82.md) |
| 6.03 | Tenant isolation, classification and masking | Designed | [F21](features/F21.md), [F23](features/F23.md), [F28](features/F28.md) |
| 6.04 | Audit trails, retention, residency and privacy deletion | Designed | [F28](features/F28.md), [F51](features/F51.md), [F70](features/F70.md), [F82](features/F82.md) |
| 6.05 | Malicious extensions and compromised credential protections | Expanded | [F21](features/F21.md), [F53](features/F53.md), [F63](features/F63.md), [F82](features/F82.md) |
| 6.06 | Query abuse, denial of service and supply-chain controls | Expanded | [F02](features/F02.md), [F53](features/F53.md), [F56](features/F56.md), [F82](features/F82.md) |
| 7.01 | Geographic coordinates, geometry and spatial indexes | Designed | [F41](features/F41.md), [F78](features/F78.md) |
| 7.02 | Topology, spatial joins and geographic queries | Expanded | [F41](features/F41.md), [F78](features/F78.md), [F68](features/F68.md) |
| 7.03 | Event sourcing and durable event logs | Expanded | [F40](features/F40.md), [F80](features/F80.md) |
| 7.04 | CDC, streaming subscriptions and replay | Designed | [F34](features/F34.md), [F80](features/F80.md) |
| 7.05 | Merkle, content-addressed records, proofs, verifiable history and tamper evidence without blockchain | Designed | [F51](features/F51.md), [F64](features/F64.md), [F66](features/F66.md), [F75](features/F75.md) |
| 7.06 | Memory-resident data and caching | Designed | [F03](features/F03.md), [F79](features/F79.md) |
| 7.07 | Persistent memory, mapped storage, spill and pluggable memory providers | Expanded | [F49](features/F49.md), [F50](features/F50.md), [F79](features/F79.md) |
| 7.08 | Simulation, scientific histories, physical observations and digital twin evolution | Expanded | [F43](features/F43.md), [F57](features/F57.md), [F65](features/F65.md), [F68](features/F68.md), [F80](features/F80.md) |
| 7.09 | Columnar execution, materialized views, OLAP, aggregation | Designed | [F47](features/F47.md), [F69](features/F69.md) |
| 7.10 | Parallel analytics and hybrid OLTP/OLAP | Designed | [F47](features/F47.md), [F59](features/F59.md), [F69](features/F69.md), [F77](features/F77.md) |
| 8.01 | Rust SDK and compatible C API | Designed | [F25](features/F25.md), [F54](features/F54.md), [F81](features/F81.md) |
| 8.02 | Python SDK | Designed | [F25](features/F25.md), [F54](features/F54.md), [F81](features/F81.md) |
| 8.03 | JavaScript and TypeScript SDKs | Designed | [F54](features/F54.md), [F81](features/F81.md) |
| 8.04 | Java SDK | Designed | [F54](features/F54.md), [F81](features/F81.md) |
| 8.05 | Go SDK | Designed | [F54](features/F54.md), [F81](features/F81.md) |
| 8.06 | SQL, graph, document, vector and tensor query frontends | Designed | [F17](features/F17.md), [F38](features/F38.md), [F39](features/F39.md), [F42](features/F42.md), [F43](features/F43.md), [F59](features/F59.md), [F60](features/F60.md), [F81](features/F81.md) |
| 8.07 | REST and streaming APIs | Designed | [F24](features/F24.md), [F25](features/F25.md), [F34](features/F34.md), [F81](features/F81.md) |
| 8.08 | CLI, migration and administration | Designed | [F26](features/F26.md), [F27](features/F27.md), [F55](features/F55.md), [F58](features/F58.md), [F81](features/F81.md) |
| 8.09 | Extension SDK | Designed | [F53](features/F53.md), [F63](features/F63.md), [F81](features/F81.md) |
| 8.10 | Schema and query development tools | Designed | [F55](features/F55.md), [F81](features/F81.md) |
| 8.11 | Documentation generator | Expanded | [F81](features/F81.md) |
| 8.12 | Independent of Vimbai and storage/CPU/topology-transparent application boundaries | Designed | [F01](features/F01.md), [F20](features/F20.md), [F25](features/F25.md), [F27](features/F27.md), [F50](features/F50.md), [F61](features/F61.md), [F81](features/F81.md) |
| 9.01 | Canonical data encoding | Designed | [F08](features/F08.md) |
| 9.02 | Schema evolution and transactional metadata | Designed | [F14](features/F14.md), [F60](features/F60.md) |
| 9.03 | Resource accounting | Designed | [F02](features/F02.md) |
| 9.04 | Capability discovery and explicit errors | Designed | [F01](features/F01.md), [F04](features/F04.md) |
| 9.05 | Versioned storage formats | Designed | [F08](features/F08.md), [F09](features/F09.md), [F56](features/F56.md) |
| 9.06 | Deterministic numerics and exactness | Designed | [F05](features/F05.md), [F06](features/F06.md), [F07](features/F07.md), [F44](features/F44.md) |
| 9.07 | Crash consistency | Designed | [F09](features/F09.md), [F11](features/F11.md), [F13](features/F13.md) |
| 9.08 | Extension contracts | Designed | [F01](features/F01.md), [F53](features/F53.md), [F63](features/F63.md) |
| 9.09 | Compatibility guarantees and upgrade strategy | Designed | [F56](features/F56.md), [F58](features/F58.md), [F61](features/F61.md), [F64](features/F64.md), [F82](features/F82.md) |
| 9.10 | Observability | Designed | [F26](features/F26.md), [F52](features/F52.md), [F74](features/F74.md) |
| 10.01 | Store supported categories, mixed computing/data/query/execute models | Designed | [F15](features/F15.md), [F16](features/F16.md), [F38](features/F38.md), [F39](features/F39.md), [F40](features/F40.md), [F41](features/F41.md), [F42](features/F42.md), [F43](features/F43.md), [F57](features/F57.md), [F59](features/F59.md), [F60](features/F60.md) |
| 10.02 | Preserve precision/integrity and adapt to workloads | Designed | [F05](features/F05.md), [F06](features/F06.md), [F07](features/F07.md), [F08](features/F08.md), [F51](features/F51.md), [F52](features/F52.md), [F74](features/F74.md) |
| 10.03 | Embedded to global deployment, onboard future technology via interfaces | Designed | [F01](features/F01.md), [F20](features/F20.md), [F29](features/F29.md), [F32](features/F32.md), [F50](features/F50.md), [F53](features/F53.md), [F63](features/F63.md), [F77](features/F77.md) |
| 10.04 | Classical, quantum, AI, scientific, hardware and hybrid data | Designed | [F43](features/F43.md), [F57](features/F57.md), [F72](features/F72.md), [F80](features/F80.md) |
| 10.05 | Data/compatibility across generations and stable programming/data interfaces | Designed | [F01](features/F01.md), [F25](features/F25.md), [F54](features/F54.md), [F56](features/F56.md), [F58](features/F58.md), [F61](features/F61.md), [F64](features/F64.md), [F81](features/F81.md) |
| A.01 | Native Rust, no arbitrary semantic limits, hardware independent and extensible | Designed | [F01](features/F01.md), [F02](features/F02.md), [F03](features/F03.md), [F05](features/F05.md), [F06](features/F06.md), [F07](features/F07.md), [F50](features/F50.md), [F53](features/F53.md) |
| A.02 | One authoritative catalog, type system and transaction/consistency authority | Designed | [F11](features/F11.md), [F13](features/F13.md), [F14](features/F14.md) |
| A.03 | One canonical representation, resource accounting and security policy | Designed | [F02](features/F02.md), [F08](features/F08.md), [F21](features/F21.md), [F23](features/F23.md) |
| A.04 | Pluggable storage/index/query/deployment, interoperable models, no crate explosion | Designed | [F03](features/F03.md), [F18](features/F18.md), [F20](features/F20.md), [F48](features/F48.md), [F49](features/F49.md), [F53](features/F53.md), [F59](features/F59.md) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L6: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L6: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L6: literal candidate | Review context |
| Traceability | L1: Trace the 107 requested items to individual feature dossiers | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
