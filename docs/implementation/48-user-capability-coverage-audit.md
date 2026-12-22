---
document_id: "SDB-DOC-92345A84B41B80E7388A"
title: "Checklist audit: user-supplied universal SamuelDB capability list"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/48-user-capability-coverage-audit"
contract_level: 3
design_path: "docs/implementation/48-user-capability-coverage-audit.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "94b92749b7c69a2ddc5de0ccbcf6d102b95cf50c1d437190ccdb52a84212a4c1"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "462412b482a9c263179ded1d69ba97cbf889569e114c18a202a3c9e17398c8cd"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Checklist audit: user-supplied universal SamuelDB capability list

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Keep checklist stable but qualify C via wire-only and alternate memory providers as unavailable unless Safe Rust and durability qualify.

**Revision 007 • coverage of the ten supplied sections plus architecture decisions.** Repository baseline: GitHub main at 7f3fa81720bb4f64adade9c1f4fef7de55958b6e, observed tree contained only LICENSE, README.md, SAMUELDB-DESIGN.md. No engine, SDK, build, conformance suite or enabled capability is claimed. “Designed” means Revision 006 already contained a substantive contract for the named item. “Expanded” means design existed in part, or insufficiently specified for this item; Revision 007 adds the target design. All entries are still design only. Illustrative external images in the supplied list are not requirements or repository contents.

| ID | Requested capability / boundary | Rev006 status | Authoritative design after Rev007 |
|---|---|---|---|
| 1.01 | Relational | Designed | [Models](08-model-feature-contracts.md), [catalog](06-catalog-schema-and-constraints.md) |
| 1.02 | Document | Designed | [Models](08-model-feature-contracts.md) |
| 1.03 | Graph | Designed | [Models](08-model-feature-contracts.md), [relationships](38-temporal-relationships-and-recursion.md) |
| 1.04 | Key-value | Designed | [Models](08-model-feature-contracts.md) |
| 1.05 | Time-series | Designed | [Models](08-model-feature-contracts.md), [time contexts](31-temporal-and-measurement-contexts.md) |
| 1.06 | Vector and similarity search | Designed | [Query indexes](07-query-runtime-and-indexes.md), [retrieval](37-native-ai-data-and-retrieval.md) |
| 1.07 | Tensor and scientific | Designed | [Models](08-model-feature-contracts.md), [advanced numeric](../design/28-advanced-numerical-profiles.md) |
| 1.08 | Spatial/geospatial | Expanded | [Topology and spatial joins](43-geospatial-topology-and-spatial-joins.md) |
| 1.09 | Event model and interoperable custom types | Designed | [Models](08-model-feature-contracts.md), [extension contract](16-extensions-foreign-interfaces.md) |
| 1.10 | Combine models without separate database authorities | Designed | [Query](07-query-runtime-and-indexes.md), [models](08-model-feature-contracts.md) |
| 1.11 | Embeddings, semantic retrieval, AI indexes and model metadata | Expanded | [Native AI data](37-native-ai-data-and-retrieval.md) |
| 1.12 | Knowledge graphs and tensor storage without mandatory AI runtime | Expanded | [Native AI data](37-native-ai-data-and-retrieval.md), [relationships](38-temporal-relationships-and-recursion.md) |
| 1.13 | Arbitrary-precision integers, decimals and rationals | Designed | [Exact numerical algorithms](05-numeric-algorithms.md) |
| 1.14 | Arbitrary-precision float, complex, intervals and symbolic | Designed | [Exact numerical algorithms and named advanced profiles](05-numeric-algorithms.md), [advanced numeric](../design/28-advanced-numerical-profiles.md) |
| 1.15 | Units and scientific measurements | Designed | [Time and measurement contexts](31-temporal-and-measurement-contexts.md) |
| 1.16 | Native relationships, traversal and integrity | Designed | [Model contract](08-model-feature-contracts.md), [recursive rules](38-temporal-relationships-and-recursion.md) |
| 1.17 | Dependency tracking and recursive queries | Expanded | [Dependency graph and recursion](38-temporal-relationships-and-recursion.md) |
| 1.18 | Temporal relationships and temporal joins | Expanded | [Historical relationship joins](38-temporal-relationships-and-recursion.md) |
| 1.19 | Valid time + recorded time, bitemporal records, historical queries, time travel and event histories | Designed | [Bitemporal catalog](06-catalog-schema-and-constraints.md), [time contexts](31-temporal-and-measurement-contexts.md), [durable event histories](45-event-sourcing-and-digital-twins.md) |
| 2.01 | Learn query optimization from execution statistics | Expanded | [Adaptive controller](39-adaptive-systems-control.md) |
| 2.02 | Recommend and permission-bound create/drop indexes | Expanded | [Adaptive controller](39-adaptive-systems-control.md), [index lifecycle](07-query-runtime-and-indexes.md) |
| 2.03 | Adaptive storage and partitioning | Expanded | [Adaptation](39-adaptive-systems-control.md), [elastic state](42-elastic-sharding-and-distributed-query.md) |
| 2.04 | Adaptive compression and caching | Expanded | [Adaptive controller](39-adaptive-systems-control.md) |
| 2.05 | Predict storage, memory and computation workloads | Expanded | [Adaptive controller](39-adaptive-systems-control.md) |
| 2.06 | Detect unusual workloads, corruption indicators and degradation | Expanded | [Adaptive alarms](39-adaptive-systems-control.md), [integrity scrub](40-resilience-scrub-repair-and-dr.md) |
| 2.07 | Automated compaction, vacuum, stats and index maintenance | Expanded | [Maintenance policy](39-adaptive-systems-control.md) |
| 2.08 | Explain selected execution strategy | Expanded | [Explainability and equivalence tests](39-adaptive-systems-control.md) |
| 2.09 | Adaptation never changes semantics/precision/transaction guarantees | Designed | [Guardrails](15-adaptive-governance-and-integrity.md), [controller vetoes](39-adaptive-systems-control.md) |
| 3.01 | Continuous backup and point-in-time recovery | Designed | [Backup and PITR](11-backup-migration-ops.md), [continuous capture qualification](40-resilience-scrub-repair-and-dr.md) |
| 3.02 | Automatic corruption detection and data integrity verification | Expanded | [Integrity scrub](40-resilience-scrub-repair-and-dr.md) |
| 3.03 | Safe self-healing and replica consistency verification | Expanded | [Verified repair and scoped replica comparisons](40-resilience-scrub-repair-and-dr.md) |
| 3.04 | Crash-safe transactions | Designed | [Local WAL](04-wal-and-local-commit.md), [crash matrix](../design/24-crash-recovery-matrix.md) |
| 3.05 | Automatic failover | Designed | [Raft-style authority](12-replication-and-placement.md), [regional distinction](40-resilience-scrub-repair-and-dr.md) |
| 3.06 | Geographic disaster recovery | Expanded | [Regional fences and recovery](40-resilience-scrub-repair-and-dr.md) |
| 3.07 | Immutable audit records | Designed | [Authenticated evidence/retention](15-adaptive-governance-and-integrity.md) |
| 3.08 | Data versioning and historical restoration | Designed | [MVCC/WAL](04-wal-and-local-commit.md), [restoration](11-backup-migration-ops.md) |
| 3.09 | Verified backup/restore and measured RPO/RTO | Designed | [Restoration and measured objectives](40-resilience-scrub-repair-and-dr.md) |
| 4.01 | ACID and MVCC | Designed | [Transactions](04-wal-and-local-commit.md) |
| 4.02 | Serializable and snapshot isolation | Designed | [Snapshot and predicate validation](04-wal-and-local-commit.md) |
| 4.03 | Optimistic and pessimistic concurrency | Expanded | [Explicit concurrency profiles](41-locking-nested-transactions-and-audit.md) |
| 4.04 | Nested transactions and savepoints | Expanded | [Closed nesting vs savepoints](41-locking-nested-transactions-and-audit.md) |
| 4.05 | Distributed transactions | Designed | [Fenced participants and coordination](12-replication-and-placement.md) |
| 4.06 | Atomic multi-model operations | Designed | [Model and transaction scope](08-model-feature-contracts.md) |
| 4.07 | Deadlock detection and resolution | Expanded | [Wait-for edges, qualified victim policy](41-locking-nested-transactions-and-audit.md) |
| 4.08 | Cancellation and idempotency | Designed | [Outcome/retry API](02-core-api-identities.md), [local commit](04-wal-and-local-commit.md) |
| 4.09 | Conflict detection and resolution | Designed | [Serializable validation](04-wal-and-local-commit.md), [offline conflicts](13-sync-cdc-and-ingestion.md) |
| 4.10 | Long-running transactions | Designed | [Snapshot/resource limits](01-profiles-and-defaults.md), [pessimistic leases](41-locking-nested-transactions-and-audit.md) |
| 4.11 | Transaction history and auditing | Designed | [Governance evidence](15-adaptive-governance-and-integrity.md), [scoped audit](41-locking-nested-transactions-and-audit.md) |
| 4.12 | Partition, node failure and concurrent update behavior | Designed | [Quorum and states](12-replication-and-placement.md), [crash behavior](04-wal-and-local-commit.md) |
| 5.01 | Global replication and distributed consensus | Designed | [Group and placement](12-replication-and-placement.md), [global scope](42-elastic-sharding-and-distributed-query.md) |
| 5.02 | Automatic sharding and dynamic splits/merges | Expanded | [Elastic topology state](42-elastic-sharding-and-distributed-query.md) |
| 5.03 | Distributed query execution | Expanded | [Coordinator and bounded exact merge](42-elastic-sharding-and-distributed-query.md) |
| 5.04 | Multi-region deployment and cross-region transaction scope | Designed | [Profiles and cross-shard protocol](12-replication-and-placement.md), [regional recovery](40-resilience-scrub-repair-and-dr.md) |
| 5.05 | Edge sync and offline-first operation | Designed | [Offline dispositions](13-sync-cdc-and-ingestion.md), [embedded profile](17-hardware-and-deployment-automation.md) |
| 5.06 | Conflict reconciliation | Designed | [Scoped offline resolution](13-sync-cdc-and-ingestion.md) |
| 5.07 | Geo-aware placement and residency | Designed | [Placement and movement](12-replication-and-placement.md), [elastic rules](42-elastic-sharding-and-distributed-query.md) |
| 5.08 | Elastic scaling | Expanded | [Bounded policy and topology transitions](42-elastic-sharding-and-distributed-query.md) |
| 5.09 | Node discovery and membership | Designed | [Cluster trust and membership](12-replication-and-placement.md) |
| 5.10 | Distributed backup and recovery | Expanded | [Coherent cut vs independent shards](40-resilience-scrub-repair-and-dr.md) |
| 5.11 | Same logical model across deployment environments | Designed | [Capability negotiation](01-profiles-and-defaults.md), [interchange](22-lossless-interchange.md) |
| 6.01 | Authentication, RBAC and ABAC | Designed | [Principal, policy and enforcement](09-security-and-crypto-profile.md) |
| 6.02 | Transit/storage encryption; key management and rotation | Designed | [Crypto and keys](09-security-and-crypto-profile.md), [wire and TLS](10-wire-sdk-and-studio.md) |
| 6.03 | Tenant isolation, classification and masking | Designed | [Security profiles](09-security-and-crypto-profile.md), [life cycle](15-adaptive-governance-and-integrity.md) |
| 6.04 | Audit trails, retention, residency and privacy deletion | Designed | [Governance](15-adaptive-governance-and-integrity.md), [defensive controls](47-security-assurance-and-foundation-gates.md) |
| 6.05 | Malicious extensions and compromised credential protections | Expanded | [Sandbox](16-extensions-foreign-interfaces.md), [credential assurance](47-security-assurance-and-foundation-gates.md) |
| 6.06 | Query abuse, denial of service and supply-chain controls | Expanded | [Budgets](01-profiles-and-defaults.md), [qualified security evidence](47-security-assurance-and-foundation-gates.md) |
| 7.01 | Geographic coordinates, geometry and spatial indexes | Designed | [Spatial model](08-model-feature-contracts.md) |
| 7.02 | Topology, spatial joins and geographic queries | Expanded | [Topology and spatial joins](43-geospatial-topology-and-spatial-joins.md) |
| 7.03 | Event sourcing and durable event logs | Expanded | [Event stream and reducer contract](45-event-sourcing-and-digital-twins.md) |
| 7.04 | CDC, streaming subscriptions and replay | Designed | [Streams and bounded replay](13-sync-cdc-and-ingestion.md) |
| 7.05 | Merkle, content-addressed records, proofs, verifiable history and tamper evidence without blockchain | Designed | [Merkle profile](15-adaptive-governance-and-integrity.md), [signed independent archive](25-independent-archive-reader.md) |
| 7.06 | Memory-resident data and caching | Designed | [Volatile provider](14-storage-provider-qualification.md), [memory scope](44-memory-and-storage-media.md) |
| 7.07 | Persistent memory, mapped storage, spill and pluggable memory providers | Expanded | [Media/provider qualification](44-memory-and-storage-media.md) |
| 7.08 | Simulation, scientific histories, physical observations and digital twin evolution | Expanded | [Twin and event profiles](45-event-sourcing-and-digital-twins.md) |
| 7.09 | Columnar execution, materialized views, OLAP, aggregation | Designed | [Provider qualification](14-storage-provider-qualification.md), [incremental exact views](32-incremental-exact-views.md) |
| 7.10 | Parallel analytics and hybrid OLTP/OLAP | Designed | [Query](07-query-runtime-and-indexes.md), [qualified distributed fragments and exact merge](42-elastic-sharding-and-distributed-query.md) |
| 8.01 | Rust SDK and compatible C API | Designed | [SDK and bindings](10-wire-sdk-and-studio.md), [release lanes](46-developer-contracts-and-doc-generation.md) |
| 8.02 | Python SDK | Designed | [SDK and bindings](10-wire-sdk-and-studio.md) |
| 8.03 | JavaScript and TypeScript SDKs | Designed | [SDK and bindings](10-wire-sdk-and-studio.md), [generated public type map](46-developer-contracts-and-doc-generation.md) |
| 8.04 | Java SDK | Designed | [SDK and bindings](10-wire-sdk-and-studio.md) |
| 8.05 | Go SDK | Designed | [SDK and bindings](10-wire-sdk-and-studio.md) |
| 8.06 | SQL, graph, document, vector and tensor query frontends | Designed | [Typed IR and operators](07-query-runtime-and-indexes.md), [profiles and SDK release](46-developer-contracts-and-doc-generation.md) |
| 8.07 | REST and streaming APIs | Designed | [Wire/REST and flow control](10-wire-sdk-and-studio.md) |
| 8.08 | CLI, migration and administration | Designed | [Tooling](10-wire-sdk-and-studio.md), [migration](11-backup-migration-ops.md) |
| 8.09 | Extension SDK | Designed | [Scoped extension contract](16-extensions-foreign-interfaces.md) |
| 8.10 | Schema and query development tools | Designed | [Studio](../design/37-studio-and-developer-tooling.md) |
| 8.11 | Documentation generator | Expanded | [Deterministic documentation generation](46-developer-contracts-and-doc-generation.md) |
| 8.12 | Independent of Vimbai and storage/CPU/topology-transparent application boundaries | Designed | [Core API and flags](02-core-api-identities.md), [consumer boundary](../design/14-vimbai-migration.md) |
| 9.01 | Canonical data encoding | Designed | [CV1](../design/22-canonical-value-profile-draft.md) |
| 9.02 | Schema evolution and transactional metadata | Designed | [Catalog and schema](06-catalog-schema-and-constraints.md) |
| 9.03 | Resource accounting | Designed | [Scoped budgets](01-profiles-and-defaults.md) |
| 9.04 | Capability discovery and explicit errors | Designed | [Core API](02-core-api-identities.md) |
| 9.05 | Versioned storage formats | Designed | [F1 file formats](03-native-storage-protocol.md), [format registries](20-format-and-wire-registries.md) |
| 9.06 | Deterministic numerics and exactness | Designed | [Exact numeric algorithms](05-numeric-algorithms.md) |
| 9.07 | Crash consistency | Designed | [Durable commit and recovery](04-wal-and-local-commit.md) |
| 9.08 | Extension contracts | Designed | [Extension registry](16-extensions-foreign-interfaces.md) |
| 9.09 | Compatibility guarantees and upgrade strategy | Designed | [Deployment and conformance](17-hardware-and-deployment-automation.md), [release gates](18-conformance-and-implementation-order.md) |
| 9.10 | Observability | Designed | [Operational evidence and redacted monitoring](11-backup-migration-ops.md), [security gates](47-security-assurance-and-foundation-gates.md) |
| 10.01 | Store supported categories, mixed computing/data/query/execute models | Designed | [Advanced/future model and query](08-model-feature-contracts.md) |
| 10.02 | Preserve precision/integrity and adapt to workloads | Designed | [Numerics](05-numeric-algorithms.md), [guarded adaptation](39-adaptive-systems-control.md) |
| 10.03 | Embedded to global deployment, onboard future technology via interfaces | Designed | [Deployment](17-hardware-and-deployment-automation.md), [extension contracts](16-extensions-foreign-interfaces.md) |
| 10.04 | Classical, quantum, AI, scientific, hardware and hybrid data | Designed | [Future computing profiles](../design/38-future-computing-profiles.md), [native AI data](37-native-ai-data-and-retrieval.md) |
| 10.05 | Data/compatibility across generations and stable programming/data interfaces | Designed | [Roadmap](../design/16-roadmap-compatibility.md), [independent archive](25-independent-archive-reader.md), [SDK](46-developer-contracts-and-doc-generation.md) |
| A.01 | Native Rust, no arbitrary semantic limits, hardware independent and extensible | Designed | [Core and profiles](01-profiles-and-defaults.md), [format constraints](03-native-storage-protocol.md), [deployment](17-hardware-and-deployment-automation.md) |
| A.02 | One authoritative catalog, type system and transaction/consistency authority | Designed | [Foundation](../design/01-foundations.md), [catalog](06-catalog-schema-and-constraints.md), [transaction](04-wal-and-local-commit.md) |
| A.03 | One canonical representation, resource accounting and security policy | Designed | [CV1](../design/22-canonical-value-profile-draft.md), [budgets](01-profiles-and-defaults.md), [security](09-security-and-crypto-profile.md) |
| A.04 | Pluggable storage/index/query/deployment, interoperable models, no crate explosion | Designed | [Authority and dependency rules](../architecture/LAYER_BOUNDARIES.md), [crate register](CRATE-REGISTER.md), [target overlay](49-audit-work-packages.md) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | L1: Checklist audit: user-supplied universal SamuelDB capability list | Review section |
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
