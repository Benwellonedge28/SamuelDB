---
document_id: "SDB-DOC-3EF4BF395986F468A42F"
title: "Workspace ownership and file register"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/19-workspace-file-plan"
contract_level: 1
design_path: "docs/design/19-workspace-file-plan.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "d033a5d1f8fcdcc83eb689ca25fe4a58397463a39c5b384f406ffd22ae9c69b9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "20636643f590a691ba89dda821c9cc1ec387235e2ad017b4f2a7118dffe6dcca"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Workspace ownership and file register

Preserves all 902 path entries in section 35 of the [pinned umbrella design](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md). Read entries as proposed responsibilities, not existing files. G0–G6 refer to the [release roadmap](16-roadmap-compatibility.md). A subfolder can be created by a later qualified implementation; do not place stubs in this ZIP. Generic row descriptions represent work items, not frozen Rust signatures; design owners provide the canonical interface and evidence.

## Crate authority map

| Planned crate | Gate | Authority |
|---|---|---|
| samueldb-core | G1 | [database lifecycle, IDs and injected capabilities](01-foundations.md) |
| samueldb-error | G1 | [stable error classifications and retryability](01-foundations.md) |
| samueldb-resource | G1 | [capacity, admission and scoped reservations](01-foundations.md) |
| samueldb-registry | G1 | [provider descriptors and compatibility selection](01-foundations.md) |
| samueldb-types | G1 | [logical typed values, equality and registered comparators](02-types-catalog-models.md) |
| samueldb-numeric | G1 | [exact representations, arithmetic, conversion and diagnostics](03-numeric.md) |
| samueldb-encoding | G1 | [canonical codec, sortable key encoding and version tags](04-formats-storage.md) |
| samueldb-catalog | G2 | [transactional metadata identities, indexes and namespace state](02-types-catalog-models.md) |
| samueldb-schema | G2 | [schema declaration, validation and migration rules](02-types-catalog-models.md) |
| samueldb-model | G2/G6 | [logical model semantics, constraints and interoperable references](02-types-catalog-models.md) |
| samueldb-storage-api | G2 | [provider interface, ranges and barriers](04-formats-storage.md) |
| samueldb-storage-native | G2 | [reference durable segments, manifest and physical states](04-formats-storage.md) |
| samueldb-storage-memory | G1 | [volatile reference provider, never durable](04-formats-storage.md) |
| samueldb-storage-lsm | G6 | [sorted runs, compaction and bounded lower tiers](04-formats-storage.md) |
| samueldb-storage-btree | G6 | [persistent page layout and range lookup](04-formats-storage.md) |
| samueldb-storage-columnar | G6 | [columnar batches, compression and snapshot access](04-formats-storage.md) |
| samueldb-index-api | G2 | [derived index lifecycle and lookup guarantees](06-query-index.md) |
| samueldb-index-hash | G2 | [typed equality index candidate](06-query-index.md) |
| samueldb-index-btree | G2 | [typed comparable range index candidate](06-query-index.md) |
| samueldb-index-inverted | G6 | [versioned token/term access paths](06-query-index.md) |
| samueldb-index-vector | G6 | [declared exact or approximate distance access paths](06-query-index.md) |
| samueldb-index-spatial | G6 | [CRS-aware candidate lookup, with exact refinement](06-query-index.md) |
| samueldb-wal | G2 | [log record format, append, sync and barrier evidence](05-transactions-recovery.md) |
| samueldb-mvcc | G2 | [version chain and snapshot visibility](05-transactions-recovery.md) |
| samueldb-transaction | G2 | [validation, write decision, receipt and publication](05-transactions-recovery.md) |
| samueldb-recovery | G2 | [validated replay, salvage boundary and open recovery](05-transactions-recovery.md) |
| samueldb-checkpoint | G2 | [snapshot watermark and safe retention/truncation](05-transactions-recovery.md) |
| samueldb-query | G2/G6 | [AST/binder, typed logical IR, optimizer and bounded execution](06-query-index.md) |
| samueldb-security | G2/G3 | [identity adapter, scoped authorization and crypto policy](10-security-governance.md) |
| samueldb-protocol | G3 | [wire framing, negotiation and flow control](12-interfaces-extensions.md) |
| samueldb-server | G3 | [standalone service composition and lifecycle](07-deployment-platform.md) |
| samueldb-client | G3 | [transport client and scoped retries](12-interfaces-extensions.md) |
| samueldb-backup | G2/G3 | [manifest, recoverable chain, verify and restore](11-backup-operations.md) |
| samueldb-replication | G4 | [durable log replication and verified snapshot transport](08-distributed.md) |
| samueldb-cluster | G4 | [peer identity, group membership and metadata discovery](08-distributed.md) |
| samueldb-distributed | G4/G5 | [fenced routing, placement, coordination and cross-shard gates](08-distributed.md) |
| samueldb-sync | G5 | [offline operations, dispositions and conflict reconciliation](09-sync-stream-ingestion.md) |
| samueldb-stream | G5 | [flow control and scoped resume semantics](09-sync-stream-ingestion.md) |
| samueldb-cdc | G5 | [committed change feed, snapshot frontier and retention](09-sync-stream-ingestion.md) |
| samueldb-adaptive | G6 | [workload estimates and guarded recommendations](13-adaptive-advanced.md) |
| samueldb-observability | G2/G3 | [privacy-preserving traces, metrics and diagnostics](11-backup-operations.md) |
| samueldb-platform | G1/G2 | [host I/O, entropy, clock, filesystem and capability adapters](07-deployment-platform.md) |
| samueldb-extension-api | G1/G6 | [scoped API contracts and isolation, published later](12-interfaces-extensions.md) |
| samueldb-migration | G3 | [versioned migration, reconciliation and fenced cutover](14-vimbai-migration.md) |
| samueldb-ingestion | G5 | [staged import, source validation and lineage](09-sync-stream-ingestion.md) |
| samueldb-governance | G3/G6 | [classification, retention, masking and residency policy](10-security-governance.md) |
| samueldb-cli | G2/G3 | [authorized operator entry points and diagnostics](11-backup-operations.md) |
| samueldb-config | G1 | [profile options, validation and effective configuration](01-foundations.md) |
| samueldb-testkit | G1+ | [fixtures, fault injection and conformance utilities](15-quality-release.md) |

## File-by-file register

| Proposed path | Gate | Status | Scoped implementation or document purpose |
|---|---|---|---|
| `Cargo.toml` | G0/G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [foundations](01-foundations.md) |
| `Cargo.lock` | G0/G1 | Planned | Reproducible locked dependency graph for the future workspace. [foundations](01-foundations.md) |
| `rust-toolchain.toml` | G0/G1 | Planned | Approved pinned toolchain and targets; establish release/upgrade policy. [foundations](01-foundations.md) |
| `rustfmt.toml` | G0/G1 | Planned | Stable formatting configuration for the native Rust workspace. [foundations](01-foundations.md) |
| `clippy.toml` | G0/G1 | Planned | Core and adapter lint configuration; review exceptions. [foundations](01-foundations.md) |
| `.cargo/` | G1 | Planned | Groups workspace Cargo policy, reproducible compilation. [foundations](01-foundations.md) |
| `.cargo/config.toml` | G1 | Planned | Workspace or integration surface for workspace Cargo policy, reproducible compilation. [foundations](01-foundations.md) |
| `.gitignore` | G0/G1 | Planned | Workspace or integration surface for workspace policy or developer-facing design entry point. [foundations](01-foundations.md) |
| `.gitattributes` | G0/G1 | Planned | Workspace or integration surface for workspace policy or developer-facing design entry point. [foundations](01-foundations.md) |
| `.editorconfig` | G0/G1 | Planned | Workspace or integration surface for workspace policy or developer-facing design entry point. [foundations](01-foundations.md) |
| `LICENSE` | G0/G1 | Existing; unchanged | Existing AGPL v3 license text; unchanged. [foundations](01-foundations.md) |
| `README.md` | G0/G1 | Existing; unchanged | Existing repository introduction; unchanged by documentation archive. [foundations](01-foundations.md) |
| `CONTRIBUTING.md` | G0/G1 | Planned | Explain contributing and link authoritative subsystem and acceptance evidence. [foundations](01-foundations.md) |
| `CODE_OF_CONDUCT.md` | G0/G1 | Planned | Explain code of conduct and link authoritative subsystem and acceptance evidence. [foundations](01-foundations.md) |
| `SECURITY.md` | G0/G1 | Planned | Explain security and link authoritative subsystem and acceptance evidence. [foundations](01-foundations.md) |
| `SUPPORT.md` | G0/G1 | Planned | Explain support and link authoritative subsystem and acceptance evidence. [foundations](01-foundations.md) |
| `CHANGELOG.md` | G0/G1 | Planned | Explain changelog and link authoritative subsystem and acceptance evidence. [foundations](01-foundations.md) |
| `GOVERNANCE.md` | G0/G1 | Planned | Explain governance and link authoritative subsystem and acceptance evidence. [foundations](01-foundations.md) |
| `docs/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/README.md` | G0 | Document in this ZIP | Existing repository introduction; unchanged by documentation archive. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/ARCHITECTURE.md` | G0 | Document in this ZIP | Explain architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/DESIGN_PRINCIPLES.md` | G0 | Document in this ZIP | Explain design principles and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/REQUIREMENTS.md` | G0 | Document in this ZIP | Explain requirements and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/ROADMAP.md` | G0 | Document in this ZIP | Explain roadmap and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/GLOSSARY.md` | G0 | Document in this ZIP | Explain glossary and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/TERMINOLOGY.md` | G0 | Document in this ZIP | Explain terminology and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/SYSTEM_OVERVIEW.md` | G0 | Document in this ZIP | Explain system overview and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/LAYER_BOUNDARIES.md` | G0 | Document in this ZIP | Explain layer boundaries and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/DEPENDENCY_RULES.md` | G0 | Document in this ZIP | Explain dependency rules and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/EMBEDDED_DEPLOYMENT.md` | G0 | Document in this ZIP | Explain embedded deployment and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/SERVER_DEPLOYMENT.md` | G0 | Document in this ZIP | Explain server deployment and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/DISTRIBUTED_DEPLOYMENT.md` | G0 | Document in this ZIP | Explain distributed deployment and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/HARDWARE_ABSTRACTION.md` | G0 | Document in this ZIP | Explain hardware abstraction and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/architecture/EXTENSIBILITY.md` | G0 | Document in this ZIP | Explain extensibility and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/UNIVERSAL_TYPE_SYSTEM.md` | G0 | Document in this ZIP | Explain universal type system and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/RELATIONAL_MODEL.md` | G0 | Document in this ZIP | Explain relational model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/DOCUMENT_MODEL.md` | G0 | Document in this ZIP | Explain document model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/GRAPH_MODEL.md` | G0 | Document in this ZIP | Explain graph model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/KEY_VALUE_MODEL.md` | G0 | Document in this ZIP | Explain key value model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/TIMESERIES_MODEL.md` | G0 | Document in this ZIP | Explain timeseries model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/VECTOR_MODEL.md` | G0 | Document in this ZIP | Explain vector model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/TENSOR_MODEL.md` | G0 | Document in this ZIP | Explain tensor model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/SPATIAL_MODEL.md` | G0 | Document in this ZIP | Explain spatial model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/SCIENTIFIC_MODEL.md` | G0 | Document in this ZIP | Explain scientific model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/data-model/MODEL_INTEROPERABILITY.md` | G0 | Document in this ZIP | Explain model interoperability and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/NUMERICAL_ARCHITECTURE.md` | G0 | Document in this ZIP | Explain numerical architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/BIG_INTEGER.md` | G0 | Document in this ZIP | Explain big integer and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/BIG_DECIMAL.md` | G0 | Document in this ZIP | Explain big decimal and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/BIG_RATIONAL.md` | G0 | Document in this ZIP | Explain big rational and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/BIG_FLOAT.md` | G0 | Document in this ZIP | Explain big float and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/SYMBOLIC_VALUES.md` | G0 | Document in this ZIP | Explain symbolic values and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/ROUNDING.md` | G0 | Document in this ZIP | Explain rounding and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/NUMERICAL_CONVERSIONS.md` | G0 | Document in this ZIP | Explain numerical conversions and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/numerical/NUMERICAL_COMPATIBILITY.md` | G0 | Document in this ZIP | Explain numerical compatibility and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/STORAGE_ARCHITECTURE.md` | G0 | Document in this ZIP | Explain storage architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/CANONICAL_ENCODING.md` | G0 | Document in this ZIP | Explain canonical encoding and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/PAGE_FORMAT.md` | G0 | Document in this ZIP | Explain page format and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/SEGMENT_FORMAT.md` | G0 | Document in this ZIP | Explain segment format and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/MANIFEST_FORMAT.md` | G0 | Document in this ZIP | Explain manifest format and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/STORAGE_PROVIDERS.md` | G0 | Document in this ZIP | Explain storage providers and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/STORAGE_LIFECYCLE.md` | G0 | Document in this ZIP | Explain storage lifecycle and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/storage/FORMAT_COMPATIBILITY.md` | G0 | Document in this ZIP | Explain format compatibility and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/TRANSACTION_MODEL.md` | G0 | Document in this ZIP | Explain transaction model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/ACID.md` | G0 | Document in this ZIP | Explain acid and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/MVCC.md` | G0 | Document in this ZIP | Explain mvcc and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/ISOLATION.md` | G0 | Document in this ZIP | Explain isolation and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/WAL.md` | G0 | Document in this ZIP | Explain wal and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/CHECKPOINTS.md` | G0 | Document in this ZIP | Explain checkpoints and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/RECOVERY.md` | G0 | Document in this ZIP | Explain recovery and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/transactions/CONCURRENCY.md` | G0 | Document in this ZIP | Explain concurrency and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/query/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/query/QUERY_ARCHITECTURE.md` | G0 | Document in this ZIP | Explain query architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/query/QUERY_SEMANTICS.md` | G0 | Document in this ZIP | Explain query semantics and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/query/LOGICAL_PLAN.md` | G0 | Document in this ZIP | Explain logical plan and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/query/OPTIMIZATION.md` | G0 | Document in this ZIP | Explain optimization and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/query/EXECUTION.md` | G0 | Document in this ZIP | Explain execution and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/query/QUERY_COMPATIBILITY.md` | G0 | Document in this ZIP | Explain query compatibility and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/DISTRIBUTED_ARCHITECTURE.md` | G0 | Document in this ZIP | Explain distributed architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/CONSISTENCY.md` | G0 | Document in this ZIP | Explain consistency and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/REPLICATION.md` | G0 | Document in this ZIP | Explain replication and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/PARTITIONING.md` | G0 | Document in this ZIP | Explain partitioning and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/CONSENSUS.md` | G0 | Document in this ZIP | Explain consensus and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/MULTI_REGION.md` | G0 | Document in this ZIP | Explain multi region and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/OFFLINE_SYNC.md` | G0 | Document in this ZIP | Explain offline sync and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/distributed/FAILURE_RECOVERY.md` | G0 | Document in this ZIP | Explain failure recovery and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/SECURITY_MODEL.md` | G0 | Document in this ZIP | Explain security model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/AUTHENTICATION.md` | G0 | Document in this ZIP | Explain authentication and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/AUTHORIZATION.md` | G0 | Document in this ZIP | Explain authorization and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/ENCRYPTION.md` | G0 | Document in this ZIP | Explain encryption and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/KEY_MANAGEMENT.md` | G0 | Document in this ZIP | Explain key management and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/TENANT_ISOLATION.md` | G0 | Document in this ZIP | Explain tenant isolation and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/PRIVACY.md` | G0 | Document in this ZIP | Explain privacy and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/GOVERNANCE.md` | G0 | Document in this ZIP | Explain governance and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/security/EXTENSION_SECURITY.md` | G0 | Document in this ZIP | Explain extension security and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/operations/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/operations/BACKUP.md` | G0 | Document in this ZIP | Explain backup and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/operations/RESTORE.md` | G0 | Document in this ZIP | Explain restore and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/operations/DISASTER_RECOVERY.md` | G0 | Document in this ZIP | Explain disaster recovery and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/operations/OBSERVABILITY.md` | G0 | Document in this ZIP | Explain observability and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/operations/ADMINISTRATION.md` | G0 | Document in this ZIP | Explain administration and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/operations/UPGRADES.md` | G0 | Document in this ZIP | Explain upgrades and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/operations/TROUBLESHOOTING.md` | G0 | Document in this ZIP | Explain troubleshooting and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/developer/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/developer/RUST_SDK.md` | G0 | Document in this ZIP | Explain rust sdk and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/developer/SQL.md` | G0 | Document in this ZIP | Explain sql and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/developer/REST_API.md` | G0 | Document in this ZIP | Explain rest api and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/developer/STREAMING_API.md` | G0 | Document in this ZIP | Explain streaming api and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/developer/EXTENSION_API.md` | G0 | Document in this ZIP | Explain extension api and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/developer/MIGRATIONS.md` | G0 | Document in this ZIP | Explain migrations and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/developer/EXAMPLES.md` | G0 | Document in this ZIP | Explain examples and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/correctness/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/correctness/INVARIANTS.md` | G0 | Document in this ZIP | Explain invariants and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/correctness/FORMAL_METHODS.md` | G0 | Document in this ZIP | Explain formal methods and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/correctness/FAILURE_MODEL.md` | G0 | Document in this ZIP | Explain failure model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/correctness/DETERMINISM.md` | G0 | Document in this ZIP | Explain determinism and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/correctness/CONFORMANCE.md` | G0 | Document in this ZIP | Explain conformance and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/` | G0 | Planned | Groups design and decision navigation. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0001-workspace-architecture.md` | G0 | Document in this ZIP | Explain adr 0001 workspace architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0002-core-boundaries.md` | G0 | Document in this ZIP | Explain adr 0002 core boundaries and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0003-universal-type-system.md` | G0 | Document in this ZIP | Explain adr 0003 universal type system and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0004-numerical-representation.md` | G0 | Document in this ZIP | Explain adr 0004 numerical representation and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0005-canonical-encoding.md` | G0 | Document in this ZIP | Explain adr 0005 canonical encoding and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0006-storage-architecture.md` | G0 | Document in this ZIP | Explain adr 0006 storage architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0007-transaction-model.md` | G0 | Document in this ZIP | Explain adr 0007 transaction model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0008-mvcc-design.md` | G0 | Document in this ZIP | Explain adr 0008 mvcc design and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0009-query-architecture.md` | G0 | Document in this ZIP | Explain adr 0009 query architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0010-index-provider-model.md` | G0 | Document in this ZIP | Explain adr 0010 index provider model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0011-security-architecture.md` | G0 | Document in this ZIP | Explain adr 0011 security architecture and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0012-deployment-model.md` | G0 | Document in this ZIP | Explain adr 0012 deployment model and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0013-distributed-consistency.md` | G0 | Document in this ZIP | Explain adr 0013 distributed consistency and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0014-extension-contracts.md` | G0 | Document in this ZIP | Explain adr 0014 extension contracts and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `docs/decisions/ADR-0015-compatibility-policy.md` | G0 | Document in this ZIP | Explain adr 0015 compatibility policy and link authoritative subsystem and acceptance evidence. [coverage and open decisions](18-coverage-and-open-decisions.md) |
| `crates/` | G0/G1 | Planned | Groups workspace policy or developer-facing design entry point. [foundations](01-foundations.md) |
| `crates/samueldb-core/` | G1 | Planned | Groups database lifecycle, IDs and injected capabilities. [foundations](01-foundations.md) |
| `crates/samueldb-core/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/` | G1 | Planned | Groups database lifecycle, IDs and injected capabilities. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/database.rs` | G1 | Planned | Own the database responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/database_builder.rs` | G1 | Planned | Own the database builder responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/database_descriptor.rs` | G1 | Planned | Own the database descriptor responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/database_id.rs` | G1 | Planned | Own the database id responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/context.rs` | G1 | Planned | Own the context responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/version.rs` | G1 | Planned | Own the version responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/capability.rs` | G1 | Planned | Own the capability responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/identity.rs` | G1 | Planned | Own the identity responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/lifecycle.rs` | G1 | Planned | Own the lifecycle responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-core/src/prelude.rs` | G1 | Planned | Own the prelude responsibility within database lifecycle, IDs and injected capabilities; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-error/` | G1 | Planned | Groups stable error classifications and retryability. [foundations](01-foundations.md) |
| `crates/samueldb-error/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [foundations](01-foundations.md) |
| `crates/samueldb-error/src/` | G1 | Planned | Groups stable error classifications and retryability. [foundations](01-foundations.md) |
| `crates/samueldb-error/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [foundations](01-foundations.md) |
| `crates/samueldb-error/src/error.rs` | G1 | Planned | Own the error responsibility within stable error classifications and retryability; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-error/src/error_code.rs` | G1 | Planned | Own the error code responsibility within stable error classifications and retryability; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-error/src/error_context.rs` | G1 | Planned | Own the error context responsibility within stable error classifications and retryability; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-error/src/error_category.rs` | G1 | Planned | Own the error category responsibility within stable error classifications and retryability; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-error/src/diagnostic.rs` | G1 | Planned | Own the diagnostic responsibility within stable error classifications and retryability; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-error/src/result.rs` | G1 | Planned | Own the result responsibility within stable error classifications and retryability; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-resource/` | G1 | Planned | Groups capacity, admission and scoped reservations. [foundations](01-foundations.md) |
| `crates/samueldb-resource/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/` | G1 | Planned | Groups capacity, admission and scoped reservations. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/budget.rs` | G1 | Planned | Own the budget responsibility within capacity, admission and scoped reservations; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/reservation.rs` | G1 | Planned | Own the reservation responsibility within capacity, admission and scoped reservations; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/accounting.rs` | G1 | Planned | Own the accounting responsibility within capacity, admission and scoped reservations; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/estimate.rs` | G1 | Planned | Own the estimate responsibility within capacity, admission and scoped reservations; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/usage.rs` | G1 | Planned | Own the usage responsibility within capacity, admission and scoped reservations; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/priority.rs` | G1 | Planned | Own the priority responsibility within capacity, admission and scoped reservations; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/admission.rs` | G1 | Planned | Own the admission responsibility within capacity, admission and scoped reservations; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-resource/src/backpressure.rs` | G1 | Planned | Own the backpressure responsibility within capacity, admission and scoped reservations; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-registry/` | G1 | Planned | Groups provider descriptors and compatibility selection. [foundations](01-foundations.md) |
| `crates/samueldb-registry/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/` | G1 | Planned | Groups provider descriptors and compatibility selection. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/registry.rs` | G1 | Planned | Own the registry responsibility within provider descriptors and compatibility selection; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/registration.rs` | G1 | Planned | Own the registration responsibility within provider descriptors and compatibility selection; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/provider.rs` | G1 | Planned | Own the provider responsibility within provider descriptors and compatibility selection; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/descriptor.rs` | G1 | Planned | Own the descriptor responsibility within provider descriptors and compatibility selection; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/discovery.rs` | G1 | Planned | Own the discovery responsibility within provider descriptors and compatibility selection; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/negotiation.rs` | G1 | Planned | Own the negotiation responsibility within provider descriptors and compatibility selection; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-registry/src/compatibility.rs` | G1 | Planned | Own the compatibility responsibility within provider descriptors and compatibility selection; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-types/` | G1 | Planned | Groups logical typed values, equality and registered comparators. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/` | G1 | Planned | Groups logical typed values, equality and registered comparators. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/type_id.rs` | G1 | Planned | Own the type id responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/type_descriptor.rs` | G1 | Planned | Own the type descriptor responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/type_version.rs` | G1 | Planned | Own the type version responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/value.rs` | G1 | Planned | Own the value responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/scalar.rs` | G1 | Planned | Own the scalar responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/composite.rs` | G1 | Planned | Own the composite responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/optional.rs` | G1 | Planned | Own the optional responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/reference.rs` | G1 | Planned | Own the reference responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/array.rs` | G1 | Planned | Own the array responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/map.rs` | G1 | Planned | Own the map responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/record.rs` | G1 | Planned | Own the record responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/validation.rs` | G1 | Planned | Own the validation responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-types/src/extension.rs` | G1 | Planned | Own the extension responsibility within logical typed values, equality and registered comparators; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-numeric/` | G1 | Planned | Groups exact representations, arithmetic, conversion and diagnostics. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/` | G1 | Planned | Groups exact representations, arithmetic, conversion and diagnostics. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/sign.rs` | G1 | Planned | Own the sign responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/limb.rs` | G1 | Planned | Own the limb responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/bigint.rs` | G1 | Planned | Own the bigint responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/bigdecimal.rs` | G1 | Planned | Own the bigdecimal responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/bigrational.rs` | G1 | Planned | Own the bigrational responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/bigfloat.rs` | G1 | Planned | Own the bigfloat responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/complex.rs` | G1 | Planned | Own the complex responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/interval.rs` | G1 | Planned | Own the interval responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/symbolic.rs` | G1 | Planned | Own the symbolic responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/expression.rs` | G1 | Planned | Own the expression responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/rounding.rs` | G1 | Planned | Own the rounding responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/precision.rs` | G1 | Planned | Own the precision responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/arithmetic.rs` | G1 | Planned | Own the arithmetic responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/comparison.rs` | G1 | Planned | Own the comparison responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/conversion.rs` | G1 | Planned | Own the conversion responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/parsing.rs` | G1 | Planned | Own the parsing responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/formatting.rs` | G1 | Planned | Own the formatting responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/digit_count.rs` | G1 | Planned | Own the digit count responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-numeric/src/units.rs` | G1 | Planned | Own the units responsibility within exact representations, arithmetic, conversion and diagnostics; define errors, inputs, and conformance before implementation. [numeric](03-numeric.md) |
| `crates/samueldb-encoding/` | G1 | Planned | Groups canonical codec, sortable key encoding and version tags. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/` | G1 | Planned | Groups canonical codec, sortable key encoding and version tags. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/encoder.rs` | G1 | Planned | Own the encoder responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/decoder.rs` | G1 | Planned | Own the decoder responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/canonical.rs` | G1 | Planned | Own the canonical responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/format_version.rs` | G1 | Planned | Own the format version responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/type_encoding.rs` | G1 | Planned | Own the type encoding responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/numeric_encoding.rs` | G1 | Planned | Own the numeric encoding responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/composite_encoding.rs` | G1 | Planned | Own the composite encoding responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/checksum.rs` | G1 | Planned | Own the checksum responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/validation.rs` | G1 | Planned | Own the validation responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-encoding/src/compatibility.rs` | G1 | Planned | Own the compatibility responsibility within canonical codec, sortable key encoding and version tags; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-catalog/` | G2 | Planned | Groups transactional metadata identities, indexes and namespace state. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/` | G2 | Planned | Groups transactional metadata identities, indexes and namespace state. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/catalog.rs` | G2 | Planned | Own the catalog responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/namespace.rs` | G2 | Planned | Own the namespace responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/object.rs` | G2 | Planned | Own the object responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/object_id.rs` | G2 | Planned | Own the object id responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/metadata.rs` | G2 | Planned | Own the metadata responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/dependency.rs` | G2 | Planned | Own the dependency responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/version.rs` | G2 | Planned | Own the version responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/transaction.rs` | G2 | Planned | Own the transaction responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-catalog/src/validation.rs` | G2 | Planned | Own the validation responsibility within transactional metadata identities, indexes and namespace state; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/` | G2 | Planned | Groups schema declaration, validation and migration rules. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/` | G2 | Planned | Groups schema declaration, validation and migration rules. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/schema.rs` | G2 | Planned | Own the schema responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/schema_id.rs` | G2 | Planned | Own the schema id responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/schema_version.rs` | G2 | Planned | Own the schema version responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/field.rs` | G2 | Planned | Own the field responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/constraint.rs` | G2 | Planned | Own the constraint responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/evolution.rs` | G2 | Planned | Own the evolution responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/migration.rs` | G2 | Planned | Own the migration responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/compatibility.rs` | G2 | Planned | Own the compatibility responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-schema/src/validation.rs` | G2 | Planned | Own the validation responsibility within schema declaration, validation and migration rules; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/lib.rs` | G2/G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/model.rs` | G2/G6 | Planned | Own the model responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/model_id.rs` | G2/G6 | Planned | Own the model id responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/model_descriptor.rs` | G2/G6 | Planned | Own the model descriptor responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/adapter.rs` | G2/G6 | Planned | Own the adapter responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/interoperability.rs` | G2/G6 | Planned | Own the interoperability responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/relational/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/relational/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/relational/table.rs` | G2/G6 | Planned | Own the table responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/relational/row.rs` | G2/G6 | Planned | Own the row responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/relational/column.rs` | G2/G6 | Planned | Own the column responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/relational/constraint.rs` | G2/G6 | Planned | Own the constraint responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/relational/view.rs` | G2/G6 | Planned | Own the view responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/document/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/document/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/document/document.rs` | G2/G6 | Planned | Own the document responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/document/path.rs` | G2/G6 | Planned | Own the path responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/document/update.rs` | G2/G6 | Planned | Own the update responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/graph/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/graph/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/graph/node.rs` | G2/G6 | Planned | Own the node responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/graph/edge.rs` | G2/G6 | Planned | Own the edge responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/graph/traversal.rs` | G2/G6 | Planned | Own the traversal responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/graph/path.rs` | G2/G6 | Planned | Own the path responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/key_value/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/key_value/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/key_value/entry.rs` | G2/G6 | Planned | Own the entry responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/key_value/namespace.rs` | G2/G6 | Planned | Own the namespace responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/timeseries/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/timeseries/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/timeseries/sample.rs` | G2/G6 | Planned | Own the sample responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/timeseries/timestamp.rs` | G2/G6 | Planned | Own the timestamp responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/timeseries/window.rs` | G2/G6 | Planned | Own the window responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/vector/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/vector/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/vector/vector.rs` | G2/G6 | Planned | Own the vector responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/vector/metric.rs` | G2/G6 | Planned | Own the metric responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/vector/embedding.rs` | G2/G6 | Planned | Own the embedding responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/tensor/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/tensor/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/tensor/tensor.rs` | G2/G6 | Planned | Own the tensor responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/tensor/shape.rs` | G2/G6 | Planned | Own the shape responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/tensor/dimension.rs` | G2/G6 | Planned | Own the dimension responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/tensor/sparsity.rs` | G2/G6 | Planned | Own the sparsity responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/spatial/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/spatial/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/spatial/geometry.rs` | G2/G6 | Planned | Own the geometry responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/spatial/coordinate.rs` | G2/G6 | Planned | Own the coordinate responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/spatial/topology.rs` | G2/G6 | Planned | Own the topology responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/scientific/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/scientific/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/scientific/dataset.rs` | G2/G6 | Planned | Own the dataset responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/scientific/measurement.rs` | G2/G6 | Planned | Own the measurement responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/scientific/provenance.rs` | G2/G6 | Planned | Own the provenance responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/event/` | G2/G6 | Planned | Groups logical model semantics, constraints and interoperable references. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/event/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/event/event.rs` | G2/G6 | Planned | Own the event responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-model/src/event/event_metadata.rs` | G2/G6 | Planned | Own the event metadata responsibility within logical model semantics, constraints and interoperable references; define errors, inputs, and conformance before implementation. [types catalog models](02-types-catalog-models.md) |
| `crates/samueldb-storage-api/` | G2 | Planned | Groups provider interface, ranges and barriers. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/` | G2 | Planned | Groups provider interface, ranges and barriers. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/engine.rs` | G2 | Planned | Engine/provider orchestration inside the owning layer, no upward authority dependency. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/instance.rs` | G2 | Planned | Own the instance responsibility within provider interface, ranges and barriers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/transaction.rs` | G2 | Planned | Own the transaction responsibility within provider interface, ranges and barriers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/batch.rs` | G2 | Planned | Own the batch responsibility within provider interface, ranges and barriers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/iterator.rs` | G2 | Planned | Own the iterator responsibility within provider interface, ranges and barriers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/capability.rs` | G2 | Planned | Own the capability responsibility within provider interface, ranges and barriers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/config.rs` | G2 | Planned | Own the config responsibility within provider interface, ranges and barriers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-api/src/error.rs` | G2 | Planned | Own the error responsibility within provider interface, ranges and barriers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/` | G2 | Planned | Groups reference durable segments, manifest and physical states. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/` | G2 | Planned | Groups reference durable segments, manifest and physical states. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/file.rs` | G2 | Planned | Own the file responsibility within reference durable segments, manifest and physical states; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/page.rs` | G2 | Planned | Own the page responsibility within reference durable segments, manifest and physical states; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/page_id.rs` | G2 | Planned | Own the page id responsibility within reference durable segments, manifest and physical states; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/segment.rs` | G2 | Planned | Durable file record ranges, version and verification contract. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/manifest.rs` | G2 | Planned | Manifest generation, validated references and compare-and-publish contract. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/allocator.rs` | G2 | Planned | Own the allocator responsibility within reference durable segments, manifest and physical states; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/free_space.rs` | G2 | Planned | Own the free space responsibility within reference durable segments, manifest and physical states; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/checksum.rs` | G2 | Planned | Own the checksum responsibility within reference durable segments, manifest and physical states; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/io.rs` | G2 | Planned | Own the io responsibility within reference durable segments, manifest and physical states; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-native/src/recovery.rs` | G2 | Planned | Own the recovery responsibility within reference durable segments, manifest and physical states; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-memory/` | G1 | Planned | Groups volatile reference provider, never durable. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-memory/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-memory/src/` | G1 | Planned | Groups volatile reference provider, never durable. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-memory/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-memory/src/engine.rs` | G1 | Planned | Engine/provider orchestration inside the owning layer, no upward authority dependency. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-memory/src/store.rs` | G1 | Planned | Own the store responsibility within volatile reference provider, never durable; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-memory/src/snapshot.rs` | G1 | Planned | Own the snapshot responsibility within volatile reference provider, never durable; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/` | G6 | Planned | Groups sorted runs, compaction and bounded lower tiers. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/Cargo.toml` | G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/src/` | G6 | Planned | Groups sorted runs, compaction and bounded lower tiers. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/src/lib.rs` | G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/src/memtable.rs` | G6 | Planned | Own the memtable responsibility within sorted runs, compaction and bounded lower tiers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/src/run.rs` | G6 | Planned | Own the run responsibility within sorted runs, compaction and bounded lower tiers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/src/manifest.rs` | G6 | Planned | Manifest generation, validated references and compare-and-publish contract. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/src/compaction.rs` | G6 | Planned | Own the compaction responsibility within sorted runs, compaction and bounded lower tiers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/src/bloom.rs` | G6 | Planned | Own the bloom responsibility within sorted runs, compaction and bounded lower tiers; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-lsm/src/engine.rs` | G6 | Planned | Engine/provider orchestration inside the owning layer, no upward authority dependency. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/` | G6 | Planned | Groups persistent page layout and range lookup. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/Cargo.toml` | G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/src/` | G6 | Planned | Groups persistent page layout and range lookup. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/src/lib.rs` | G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/src/tree.rs` | G6 | Planned | Own the tree responsibility within persistent page layout and range lookup; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/src/node.rs` | G6 | Planned | Own the node responsibility within persistent page layout and range lookup; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/src/page.rs` | G6 | Planned | Own the page responsibility within persistent page layout and range lookup; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/src/cursor.rs` | G6 | Planned | Own the cursor responsibility within persistent page layout and range lookup; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-btree/src/engine.rs` | G6 | Planned | Engine/provider orchestration inside the owning layer, no upward authority dependency. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/` | G6 | Planned | Groups columnar batches, compression and snapshot access. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/Cargo.toml` | G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/src/` | G6 | Planned | Groups columnar batches, compression and snapshot access. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/src/lib.rs` | G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/src/column.rs` | G6 | Planned | Own the column responsibility within columnar batches, compression and snapshot access; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/src/chunk.rs` | G6 | Planned | Own the chunk responsibility within columnar batches, compression and snapshot access; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/src/segment.rs` | G6 | Planned | Durable file record ranges, version and verification contract. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/src/encoding.rs` | G6 | Planned | Own the encoding responsibility within columnar batches, compression and snapshot access; define errors, inputs, and conformance before implementation. [formats storage](04-formats-storage.md) |
| `crates/samueldb-storage-columnar/src/engine.rs` | G6 | Planned | Engine/provider orchestration inside the owning layer, no upward authority dependency. [formats storage](04-formats-storage.md) |
| `crates/samueldb-index-api/` | G2 | Planned | Groups derived index lifecycle and lookup guarantees. [query index](06-query-index.md) |
| `crates/samueldb-index-api/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [query index](06-query-index.md) |
| `crates/samueldb-index-api/src/` | G2 | Planned | Groups derived index lifecycle and lookup guarantees. [query index](06-query-index.md) |
| `crates/samueldb-index-api/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [query index](06-query-index.md) |
| `crates/samueldb-index-api/src/index.rs` | G2 | Planned | Own the index responsibility within derived index lifecycle and lookup guarantees; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-index-api/src/index_provider.rs` | G2 | Planned | Own the index provider responsibility within derived index lifecycle and lookup guarantees; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-index-api/src/index_descriptor.rs` | G2 | Planned | Own the index descriptor responsibility within derived index lifecycle and lookup guarantees; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-index-api/src/index_key.rs` | G2 | Planned | Own the index key responsibility within derived index lifecycle and lookup guarantees; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-index-api/src/index_scan.rs` | G2 | Planned | Own the index scan responsibility within derived index lifecycle and lookup guarantees; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-index-api/src/index_error.rs` | G2 | Planned | Own the index error responsibility within derived index lifecycle and lookup guarantees; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-index-hash/` | G2 | Planned | Groups typed equality index candidate. [query index](06-query-index.md) |
| `crates/samueldb-index-hash/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [query index](06-query-index.md) |
| `crates/samueldb-index-hash/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [query index](06-query-index.md) |
| `crates/samueldb-index-btree/` | G2 | Planned | Groups typed comparable range index candidate. [query index](06-query-index.md) |
| `crates/samueldb-index-btree/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [query index](06-query-index.md) |
| `crates/samueldb-index-btree/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [query index](06-query-index.md) |
| `crates/samueldb-index-inverted/` | G6 | Planned | Groups versioned token/term access paths. [query index](06-query-index.md) |
| `crates/samueldb-index-inverted/Cargo.toml` | G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [query index](06-query-index.md) |
| `crates/samueldb-index-inverted/src/lib.rs` | G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [query index](06-query-index.md) |
| `crates/samueldb-index-vector/` | G6 | Planned | Groups declared exact or approximate distance access paths. [query index](06-query-index.md) |
| `crates/samueldb-index-vector/Cargo.toml` | G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [query index](06-query-index.md) |
| `crates/samueldb-index-vector/src/lib.rs` | G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [query index](06-query-index.md) |
| `crates/samueldb-index-spatial/` | G6 | Planned | Groups CRS-aware candidate lookup, with exact refinement. [query index](06-query-index.md) |
| `crates/samueldb-index-spatial/Cargo.toml` | G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [query index](06-query-index.md) |
| `crates/samueldb-index-spatial/src/lib.rs` | G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [query index](06-query-index.md) |
| `crates/samueldb-wal/` | G2 | Planned | Groups log record format, append, sync and barrier evidence. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/` | G2 | Planned | Groups log record format, append, sync and barrier evidence. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/log.rs` | G2 | Planned | Own the log responsibility within log record format, append, sync and barrier evidence; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/record.rs` | G2 | Planned | Own the record responsibility within log record format, append, sync and barrier evidence; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/sequence.rs` | G2 | Planned | Own the sequence responsibility within log record format, append, sync and barrier evidence; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/writer.rs` | G2 | Planned | Own the writer responsibility within log record format, append, sync and barrier evidence; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/reader.rs` | G2 | Planned | Own the reader responsibility within log record format, append, sync and barrier evidence; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/flush.rs` | G2 | Planned | Own the flush responsibility within log record format, append, sync and barrier evidence; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/archive.rs` | G2 | Planned | Own the archive responsibility within log record format, append, sync and barrier evidence; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-wal/src/validation.rs` | G2 | Planned | Own the validation responsibility within log record format, append, sync and barrier evidence; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/` | G2 | Planned | Groups version chain and snapshot visibility. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/` | G2 | Planned | Groups version chain and snapshot visibility. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/version.rs` | G2 | Planned | Own the version responsibility within version chain and snapshot visibility; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/snapshot.rs` | G2 | Planned | Own the snapshot responsibility within version chain and snapshot visibility; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/visibility.rs` | G2 | Planned | Snapshot version selection and own-write visibility rules. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/conflict.rs` | G2 | Planned | Own the conflict responsibility within version chain and snapshot visibility; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/retention.rs` | G2 | Planned | Own the retention responsibility within version chain and snapshot visibility; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/vacuum.rs` | G2 | Planned | Own the vacuum responsibility within version chain and snapshot visibility; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-mvcc/src/garbage_collection.rs` | G2 | Planned | Own the garbage collection responsibility within version chain and snapshot visibility; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/` | G2 | Planned | Groups validation, write decision, receipt and publication. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/` | G2 | Planned | Groups validation, write decision, receipt and publication. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/transaction.rs` | G2 | Planned | Own the transaction responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/transaction_id.rs` | G2 | Planned | Own the transaction id responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/state.rs` | G2 | Planned | Own the state responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/manager.rs` | G2 | Planned | Own the manager responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/isolation.rs` | G2 | Planned | Own the isolation responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/commit.rs` | G2 | Planned | Validated commit or local coordination boundary; bind exact behavior to crate ownership. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/rollback.rs` | G2 | Planned | Own the rollback responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/savepoint.rs` | G2 | Planned | Own the savepoint responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/deadlock.rs` | G2 | Planned | Own the deadlock responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/retry.rs` | G2 | Planned | Own the retry responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-transaction/src/durability.rs` | G2 | Planned | Own the durability responsibility within validation, write decision, receipt and publication; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/` | G2 | Planned | Groups validated replay, salvage boundary and open recovery. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/src/` | G2 | Planned | Groups validated replay, salvage boundary and open recovery. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/src/replay.rs` | G2 | Planned | Replay from ordered validated records; check deterministic effects. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/src/analysis.rs` | G2 | Planned | Own the analysis responsibility within validated replay, salvage boundary and open recovery; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/src/redo.rs` | G2 | Planned | Own the redo responsibility within validated replay, salvage boundary and open recovery; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/src/undo.rs` | G2 | Planned | Own the undo responsibility within validated replay, salvage boundary and open recovery; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/src/validation.rs` | G2 | Planned | Own the validation responsibility within validated replay, salvage boundary and open recovery; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-recovery/src/recovery_state.rs` | G2 | Planned | Own the recovery state responsibility within validated replay, salvage boundary and open recovery; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-checkpoint/` | G2 | Planned | Groups snapshot watermark and safe retention/truncation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-checkpoint/Cargo.toml` | G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-checkpoint/src/` | G2 | Planned | Groups snapshot watermark and safe retention/truncation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-checkpoint/src/lib.rs` | G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-checkpoint/src/checkpoint.rs` | G2 | Planned | Own the checkpoint responsibility within snapshot watermark and safe retention/truncation; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-checkpoint/src/coordinator.rs` | G2 | Planned | Own the coordinator responsibility within snapshot watermark and safe retention/truncation; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-checkpoint/src/metadata.rs` | G2 | Planned | Own the metadata responsibility within snapshot watermark and safe retention/truncation; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-checkpoint/src/validation.rs` | G2 | Planned | Own the validation responsibility within snapshot watermark and safe retention/truncation; define errors, inputs, and conformance before implementation. [transactions recovery](05-transactions-recovery.md) |
| `crates/samueldb-query/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [query index](06-query-index.md) |
| `crates/samueldb-query/src/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/lib.rs` | G2/G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [query index](06-query-index.md) |
| `crates/samueldb-query/src/statement.rs` | G2/G6 | Planned | Own the statement responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/expression.rs` | G2/G6 | Planned | Own the expression responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/logical_plan.rs` | G2/G6 | Planned | Own the logical plan responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/physical_plan.rs` | G2/G6 | Planned | Own the physical plan responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/validation.rs` | G2/G6 | Planned | Own the validation responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/parameter.rs` | G2/G6 | Planned | Own the parameter responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/explain.rs` | G2/G6 | Planned | Own the explain responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/profile.rs` | G2/G6 | Planned | Own the profile responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/cancellation.rs` | G2/G6 | Planned | Own the cancellation responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/optimizer/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/optimizer/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [query index](06-query-index.md) |
| `crates/samueldb-query/src/optimizer/rules.rs` | G2/G6 | Planned | Own the rules responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/optimizer/cost.rs` | G2/G6 | Planned | Own the cost responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/optimizer/statistics.rs` | G2/G6 | Planned | Own the statistics responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/optimizer/plan_selection.rs` | G2/G6 | Planned | Own the plan selection responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/executor.rs` | G2/G6 | Planned | Own the executor responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/operator.rs` | G2/G6 | Planned | Own the operator responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/pipeline.rs` | G2/G6 | Planned | Own the pipeline responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/join.rs` | G2/G6 | Planned | Own the join responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/aggregation.rs` | G2/G6 | Planned | Own the aggregation responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/sort.rs` | G2/G6 | Planned | Own the sort responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/filter.rs` | G2/G6 | Planned | Own the filter responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/execution/spill.rs` | G2/G6 | Planned | Own the spill responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/sql/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/sql/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/sql/lexer.rs` | G2/G6 | Planned | Own the lexer responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/sql/parser.rs` | G2/G6 | Planned | Own the parser responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/sql/ast.rs` | G2/G6 | Planned | Own the ast responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/sql/validation.rs` | G2/G6 | Planned | Own the validation responsibility within AST/binder, typed logical IR, optimizer and bounded execution; define errors, inputs, and conformance before implementation. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/document/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/document/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/graph/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/graph/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/vector/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/vector/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/timeseries/` | G2/G6 | Planned | Groups AST/binder, typed logical IR, optimizer and bounded execution. [query index](06-query-index.md) |
| `crates/samueldb-query/src/language/timeseries/mod.rs` | G2/G6 | Planned | Declare nested module boundaries and deliberately scoped visibility. [query index](06-query-index.md) |
| `crates/samueldb-security/` | G2/G3 | Planned | Groups identity adapter, scoped authorization and crypto policy. [security governance](10-security-governance.md) |
| `crates/samueldb-security/Cargo.toml` | G2/G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/` | G2/G3 | Planned | Groups identity adapter, scoped authorization and crypto policy. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/lib.rs` | G2/G3 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/principal.rs` | G2/G3 | Planned | Own the principal responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/permission.rs` | G2/G3 | Planned | Own the permission responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/policy.rs` | G2/G3 | Planned | Own the policy responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/authorization.rs` | G2/G3 | Planned | Own the authorization responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/encryption.rs` | G2/G3 | Planned | Own the encryption responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/key_management.rs` | G2/G3 | Planned | Own the key management responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/classification.rs` | G2/G3 | Planned | Own the classification responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/masking.rs` | G2/G3 | Planned | Own the masking responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/privacy.rs` | G2/G3 | Planned | Own the privacy responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/retention.rs` | G2/G3 | Planned | Own the retention responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-security/src/audit.rs` | G2/G3 | Planned | Own the audit responsibility within identity adapter, scoped authorization and crypto policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-protocol/` | G3 | Planned | Groups wire framing, negotiation and flow control. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/Cargo.toml` | G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/` | G3 | Planned | Groups wire framing, negotiation and flow control. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/lib.rs` | G3 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/message.rs` | G3 | Planned | Own the message responsibility within wire framing, negotiation and flow control; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/framing.rs` | G3 | Planned | Own the framing responsibility within wire framing, negotiation and flow control; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/codec.rs` | G3 | Planned | Own the codec responsibility within wire framing, negotiation and flow control; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/handshake.rs` | G3 | Planned | Own the handshake responsibility within wire framing, negotiation and flow control; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/negotiation.rs` | G3 | Planned | Own the negotiation responsibility within wire framing, negotiation and flow control; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/version.rs` | G3 | Planned | Own the version responsibility within wire framing, negotiation and flow control; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-protocol/src/error.rs` | G3 | Planned | Own the error responsibility within wire framing, negotiation and flow control; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-server/` | G3 | Planned | Groups standalone service composition and lifecycle. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/Cargo.toml` | G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/` | G3 | Planned | Groups standalone service composition and lifecycle. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/lib.rs` | G3 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/server.rs` | G3 | Planned | Own the server responsibility within standalone service composition and lifecycle; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/listener.rs` | G3 | Planned | Own the listener responsibility within standalone service composition and lifecycle; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/connection.rs` | G3 | Planned | Own the connection responsibility within standalone service composition and lifecycle; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/session.rs` | G3 | Planned | Own the session responsibility within standalone service composition and lifecycle; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/session_manager.rs` | G3 | Planned | Own the session manager responsibility within standalone service composition and lifecycle; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/admission.rs` | G3 | Planned | Own the admission responsibility within standalone service composition and lifecycle; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/request.rs` | G3 | Planned | Own the request responsibility within standalone service composition and lifecycle; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-server/src/shutdown.rs` | G3 | Planned | Own the shutdown responsibility within standalone service composition and lifecycle; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-client/` | G3 | Planned | Groups transport client and scoped retries. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-client/Cargo.toml` | G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-client/src/` | G3 | Planned | Groups transport client and scoped retries. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-client/src/lib.rs` | G3 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-client/src/client.rs` | G3 | Planned | Own the client responsibility within transport client and scoped retries; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-client/src/connection.rs` | G3 | Planned | Own the connection responsibility within transport client and scoped retries; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-client/src/pool.rs` | G3 | Planned | Own the pool responsibility within transport client and scoped retries; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-client/src/transaction.rs` | G3 | Planned | Own the transaction responsibility within transport client and scoped retries; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-client/src/error.rs` | G3 | Planned | Own the error responsibility within transport client and scoped retries; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-backup/` | G2/G3 | Planned | Groups manifest, recoverable chain, verify and restore. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/Cargo.toml` | G2/G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/` | G2/G3 | Planned | Groups manifest, recoverable chain, verify and restore. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/lib.rs` | G2/G3 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/backup.rs` | G2/G3 | Planned | Own the backup responsibility within manifest, recoverable chain, verify and restore; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/snapshot.rs` | G2/G3 | Planned | Own the snapshot responsibility within manifest, recoverable chain, verify and restore; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/incremental.rs` | G2/G3 | Planned | Own the incremental responsibility within manifest, recoverable chain, verify and restore; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/archive.rs` | G2/G3 | Planned | Own the archive responsibility within manifest, recoverable chain, verify and restore; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/restore.rs` | G2/G3 | Planned | Own the restore responsibility within manifest, recoverable chain, verify and restore; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/point_in_time.rs` | G2/G3 | Planned | Own the point in time responsibility within manifest, recoverable chain, verify and restore; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-backup/src/verification.rs` | G2/G3 | Planned | Own the verification responsibility within manifest, recoverable chain, verify and restore; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-replication/` | G4 | Planned | Groups durable log replication and verified snapshot transport. [distributed](08-distributed.md) |
| `crates/samueldb-replication/Cargo.toml` | G4 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [distributed](08-distributed.md) |
| `crates/samueldb-replication/src/` | G4 | Planned | Groups durable log replication and verified snapshot transport. [distributed](08-distributed.md) |
| `crates/samueldb-replication/src/lib.rs` | G4 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [distributed](08-distributed.md) |
| `crates/samueldb-replication/src/replica.rs` | G4 | Planned | Own the replica responsibility within durable log replication and verified snapshot transport; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-replication/src/stream.rs` | G4 | Planned | Own the stream responsibility within durable log replication and verified snapshot transport; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-replication/src/apply.rs` | G4 | Planned | Own the apply responsibility within durable log replication and verified snapshot transport; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-replication/src/acknowledgement.rs` | G4 | Planned | Own the acknowledgement responsibility within durable log replication and verified snapshot transport; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-replication/src/lag.rs` | G4 | Planned | Own the lag responsibility within durable log replication and verified snapshot transport; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-replication/src/verification.rs` | G4 | Planned | Own the verification responsibility within durable log replication and verified snapshot transport; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/` | G4 | Planned | Groups peer identity, group membership and metadata discovery. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/Cargo.toml` | G4 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/` | G4 | Planned | Groups peer identity, group membership and metadata discovery. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/lib.rs` | G4 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/node.rs` | G4 | Planned | Own the node responsibility within peer identity, group membership and metadata discovery; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/membership.rs` | G4 | Planned | Own the membership responsibility within peer identity, group membership and metadata discovery; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/topology.rs` | G4 | Planned | Own the topology responsibility within peer identity, group membership and metadata discovery; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/discovery.rs` | G4 | Planned | Own the discovery responsibility within peer identity, group membership and metadata discovery; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/health.rs` | G4 | Planned | Own the health responsibility within peer identity, group membership and metadata discovery; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/placement.rs` | G4 | Planned | Own the placement responsibility within peer identity, group membership and metadata discovery; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-cluster/src/rebalancing.rs` | G4 | Planned | Own the rebalancing responsibility within peer identity, group membership and metadata discovery; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/` | G4/G5 | Planned | Groups fenced routing, placement, coordination and cross-shard gates. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/Cargo.toml` | G4/G5 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/` | G4/G5 | Planned | Groups fenced routing, placement, coordination and cross-shard gates. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/lib.rs` | G4/G5 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/coordinator.rs` | G4/G5 | Planned | Own the coordinator responsibility within fenced routing, placement, coordination and cross-shard gates; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/partition.rs` | G4/G5 | Planned | Own the partition responsibility within fenced routing, placement, coordination and cross-shard gates; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/shard.rs` | G4/G5 | Planned | Own the shard responsibility within fenced routing, placement, coordination and cross-shard gates; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/consensus.rs` | G4/G5 | Planned | Own the consensus responsibility within fenced routing, placement, coordination and cross-shard gates; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/transaction.rs` | G4/G5 | Planned | Own the transaction responsibility within fenced routing, placement, coordination and cross-shard gates; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/query.rs` | G4/G5 | Planned | Own the query responsibility within fenced routing, placement, coordination and cross-shard gates; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/routing.rs` | G4/G5 | Planned | Own the routing responsibility within fenced routing, placement, coordination and cross-shard gates; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-distributed/src/recovery.rs` | G4/G5 | Planned | Own the recovery responsibility within fenced routing, placement, coordination and cross-shard gates; define errors, inputs, and conformance before implementation. [distributed](08-distributed.md) |
| `crates/samueldb-sync/` | G5 | Planned | Groups offline operations, dispositions and conflict reconciliation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/Cargo.toml` | G5 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/` | G5 | Planned | Groups offline operations, dispositions and conflict reconciliation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/lib.rs` | G5 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/synchronizer.rs` | G5 | Planned | Own the synchronizer responsibility within offline operations, dispositions and conflict reconciliation; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/change.rs` | G5 | Planned | Own the change responsibility within offline operations, dispositions and conflict reconciliation; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/checkpoint.rs` | G5 | Planned | Own the checkpoint responsibility within offline operations, dispositions and conflict reconciliation; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/conflict.rs` | G5 | Planned | Own the conflict responsibility within offline operations, dispositions and conflict reconciliation; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/reconciliation.rs` | G5 | Planned | Own the reconciliation responsibility within offline operations, dispositions and conflict reconciliation; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/offline.rs` | G5 | Planned | Own the offline responsibility within offline operations, dispositions and conflict reconciliation; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-sync/src/schema_sync.rs` | G5 | Planned | Own the schema sync responsibility within offline operations, dispositions and conflict reconciliation; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/` | G5 | Planned | Groups flow control and scoped resume semantics. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/Cargo.toml` | G5 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/src/` | G5 | Planned | Groups flow control and scoped resume semantics. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/src/lib.rs` | G5 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/src/publisher.rs` | G5 | Planned | Own the publisher responsibility within flow control and scoped resume semantics; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/src/subscriber.rs` | G5 | Planned | Own the subscriber responsibility within flow control and scoped resume semantics; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/src/stream.rs` | G5 | Planned | Own the stream responsibility within flow control and scoped resume semantics; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/src/checkpoint.rs` | G5 | Planned | Own the checkpoint responsibility within flow control and scoped resume semantics; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-stream/src/delivery.rs` | G5 | Planned | Own the delivery responsibility within flow control and scoped resume semantics; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-cdc/` | G5 | Planned | Groups committed change feed, snapshot frontier and retention. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-cdc/Cargo.toml` | G5 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-cdc/src/` | G5 | Planned | Groups committed change feed, snapshot frontier and retention. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-cdc/src/lib.rs` | G5 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-cdc/src/change_feed.rs` | G5 | Planned | Own the change feed responsibility within committed change feed, snapshot frontier and retention; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-cdc/src/change_record.rs` | G5 | Planned | Own the change record responsibility within committed change feed, snapshot frontier and retention; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-cdc/src/cursor.rs` | G5 | Planned | Own the cursor responsibility within committed change feed, snapshot frontier and retention; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-cdc/src/retention.rs` | G5 | Planned | Own the retention responsibility within committed change feed, snapshot frontier and retention; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-adaptive/` | G6 | Planned | Groups workload estimates and guarded recommendations. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/Cargo.toml` | G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/` | G6 | Planned | Groups workload estimates and guarded recommendations. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/lib.rs` | G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/intelligence.rs` | G6 | Planned | Own the intelligence responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/observation.rs` | G6 | Planned | Own the observation responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/workload.rs` | G6 | Planned | Own the workload responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/recommendation.rs` | G6 | Planned | Own the recommendation responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/index_advisor.rs` | G6 | Planned | Own the index advisor responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/storage_advisor.rs` | G6 | Planned | Own the storage advisor responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/partition_advisor.rs` | G6 | Planned | Own the partition advisor responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/compression_advisor.rs` | G6 | Planned | Own the compression advisor responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/cache_advisor.rs` | G6 | Planned | Own the cache advisor responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/anomaly.rs` | G6 | Planned | Own the anomaly responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/prediction.rs` | G6 | Planned | Own the prediction responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/policy.rs` | G6 | Planned | Own the policy responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-adaptive/src/rollback.rs` | G6 | Planned | Own the rollback responsibility within workload estimates and guarded recommendations; define errors, inputs, and conformance before implementation. [adaptive advanced](13-adaptive-advanced.md) |
| `crates/samueldb-observability/` | G2/G3 | Planned | Groups privacy-preserving traces, metrics and diagnostics. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/Cargo.toml` | G2/G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/src/` | G2/G3 | Planned | Groups privacy-preserving traces, metrics and diagnostics. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/src/lib.rs` | G2/G3 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/src/metrics.rs` | G2/G3 | Planned | Own the metrics responsibility within privacy-preserving traces, metrics and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/src/logging.rs` | G2/G3 | Planned | Own the logging responsibility within privacy-preserving traces, metrics and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/src/tracing.rs` | G2/G3 | Planned | Own the tracing responsibility within privacy-preserving traces, metrics and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/src/health.rs` | G2/G3 | Planned | Own the health responsibility within privacy-preserving traces, metrics and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/src/diagnostics.rs` | G2/G3 | Planned | Own the diagnostics responsibility within privacy-preserving traces, metrics and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-observability/src/redaction.rs` | G2/G3 | Planned | Own the redaction responsibility within privacy-preserving traces, metrics and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-platform/` | G1/G2 | Planned | Groups host I/O, entropy, clock, filesystem and capability adapters. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/Cargo.toml` | G1/G2 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/` | G1/G2 | Planned | Groups host I/O, entropy, clock, filesystem and capability adapters. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/lib.rs` | G1/G2 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/platform.rs` | G1/G2 | Planned | Own the platform responsibility within host I/O, entropy, clock, filesystem and capability adapters; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/memory.rs` | G1/G2 | Planned | Own the memory responsibility within host I/O, entropy, clock, filesystem and capability adapters; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/filesystem.rs` | G1/G2 | Planned | Own the filesystem responsibility within host I/O, entropy, clock, filesystem and capability adapters; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/processor.rs` | G1/G2 | Planned | Own the processor responsibility within host I/O, entropy, clock, filesystem and capability adapters; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/network.rs` | G1/G2 | Planned | Own the network responsibility within host I/O, entropy, clock, filesystem and capability adapters; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/accelerator.rs` | G1/G2 | Planned | Own the accelerator responsibility within host I/O, entropy, clock, filesystem and capability adapters; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/capabilities.rs` | G1/G2 | Planned | Own the capabilities responsibility within host I/O, entropy, clock, filesystem and capability adapters; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-platform/src/provider.rs` | G1/G2 | Planned | Own the provider responsibility within host I/O, entropy, clock, filesystem and capability adapters; define errors, inputs, and conformance before implementation. [deployment platform](07-deployment-platform.md) |
| `crates/samueldb-extension-api/` | G1/G6 | Planned | Groups scoped API contracts and isolation, published later. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/Cargo.toml` | G1/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/` | G1/G6 | Planned | Groups scoped API contracts and isolation, published later. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/lib.rs` | G1/G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/extension.rs` | G1/G6 | Planned | Own the extension responsibility within scoped API contracts and isolation, published later; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/manifest.rs` | G1/G6 | Planned | Manifest generation, validated references and compare-and-publish contract. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/version.rs` | G1/G6 | Planned | Own the version responsibility within scoped API contracts and isolation, published later; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/capability.rs` | G1/G6 | Planned | Own the capability responsibility within scoped API contracts and isolation, published later; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/permission.rs` | G1/G6 | Planned | Own the permission responsibility within scoped API contracts and isolation, published later; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/lifecycle.rs` | G1/G6 | Planned | Own the lifecycle responsibility within scoped API contracts and isolation, published later; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-extension-api/src/compatibility.rs` | G1/G6 | Planned | Own the compatibility responsibility within scoped API contracts and isolation, published later; define errors, inputs, and conformance before implementation. [interfaces extensions](12-interfaces-extensions.md) |
| `crates/samueldb-migration/` | G3 | Planned | Groups versioned migration, reconciliation and fenced cutover. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/Cargo.toml` | G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/src/` | G3 | Planned | Groups versioned migration, reconciliation and fenced cutover. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/src/lib.rs` | G3 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/src/migration.rs` | G3 | Planned | Own the migration responsibility within versioned migration, reconciliation and fenced cutover; define errors, inputs, and conformance before implementation. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/src/planner.rs` | G3 | Planned | Own the planner responsibility within versioned migration, reconciliation and fenced cutover; define errors, inputs, and conformance before implementation. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/src/validator.rs` | G3 | Planned | Own the validator responsibility within versioned migration, reconciliation and fenced cutover; define errors, inputs, and conformance before implementation. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/src/executor.rs` | G3 | Planned | Own the executor responsibility within versioned migration, reconciliation and fenced cutover; define errors, inputs, and conformance before implementation. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/src/rollback.rs` | G3 | Planned | Own the rollback responsibility within versioned migration, reconciliation and fenced cutover; define errors, inputs, and conformance before implementation. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-migration/src/compatibility.rs` | G3 | Planned | Own the compatibility responsibility within versioned migration, reconciliation and fenced cutover; define errors, inputs, and conformance before implementation. [vimbai migration](14-vimbai-migration.md) |
| `crates/samueldb-ingestion/` | G5 | Planned | Groups staged import, source validation and lineage. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-ingestion/Cargo.toml` | G5 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-ingestion/src/` | G5 | Planned | Groups staged import, source validation and lineage. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-ingestion/src/lib.rs` | G5 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-ingestion/src/source.rs` | G5 | Planned | Own the source responsibility within staged import, source validation and lineage; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-ingestion/src/import.rs` | G5 | Planned | Own the import responsibility within staged import, source validation and lineage; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-ingestion/src/bulk.rs` | G5 | Planned | Own the bulk responsibility within staged import, source validation and lineage; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-ingestion/src/validation.rs` | G5 | Planned | Own the validation responsibility within staged import, source validation and lineage; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-ingestion/src/pipeline.rs` | G5 | Planned | Own the pipeline responsibility within staged import, source validation and lineage; define errors, inputs, and conformance before implementation. [sync stream ingestion](09-sync-stream-ingestion.md) |
| `crates/samueldb-governance/` | G3/G6 | Planned | Groups classification, retention, masking and residency policy. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/Cargo.toml` | G3/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/src/` | G3/G6 | Planned | Groups classification, retention, masking and residency policy. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/src/lib.rs` | G3/G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/src/lineage.rs` | G3/G6 | Planned | Own the lineage responsibility within classification, retention, masking and residency policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/src/provenance.rs` | G3/G6 | Planned | Own the provenance responsibility within classification, retention, masking and residency policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/src/quality.rs` | G3/G6 | Planned | Own the quality responsibility within classification, retention, masking and residency policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/src/classification.rs` | G3/G6 | Planned | Own the classification responsibility within classification, retention, masking and residency policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/src/retention.rs` | G3/G6 | Planned | Own the retention responsibility within classification, retention, masking and residency policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-governance/src/residency.rs` | G3/G6 | Planned | Own the residency responsibility within classification, retention, masking and residency policy; define errors, inputs, and conformance before implementation. [security governance](10-security-governance.md) |
| `crates/samueldb-cli/` | G2/G3 | Planned | Groups authorized operator entry points and diagnostics. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/Cargo.toml` | G2/G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/` | G2/G3 | Planned | Groups authorized operator entry points and diagnostics. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/main.rs` | G2/G3 | Planned | Composition entry point, initialization, cancellation and safe exit. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/lib.rs` | G2/G3 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/` | G2/G3 | Planned | Groups authorized operator entry points and diagnostics. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/mod.rs` | G2/G3 | Planned | Declare nested module boundaries and deliberately scoped visibility. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/database.rs` | G2/G3 | Planned | Own the database responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/schema.rs` | G2/G3 | Planned | Own the schema responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/query.rs` | G2/G3 | Planned | Own the query responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/user.rs` | G2/G3 | Planned | Own the user responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/backup.rs` | G2/G3 | Planned | Own the backup responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/restore.rs` | G2/G3 | Planned | Own the restore responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/cluster.rs` | G2/G3 | Planned | Own the cluster responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/status.rs` | G2/G3 | Planned | Own the status responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | G2/G3 | Planned | Own the diagnostics responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-cli/src/output.rs` | G2/G3 | Planned | Own the output responsibility within authorized operator entry points and diagnostics; define errors, inputs, and conformance before implementation. [backup operations](11-backup-operations.md) |
| `crates/samueldb-config/` | G1 | Planned | Groups profile options, validation and effective configuration. [foundations](01-foundations.md) |
| `crates/samueldb-config/Cargo.toml` | G1 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [foundations](01-foundations.md) |
| `crates/samueldb-config/src/` | G1 | Planned | Groups profile options, validation and effective configuration. [foundations](01-foundations.md) |
| `crates/samueldb-config/src/lib.rs` | G1 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [foundations](01-foundations.md) |
| `crates/samueldb-config/src/config.rs` | G1 | Planned | Own the config responsibility within profile options, validation and effective configuration; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-config/src/loader.rs` | G1 | Planned | Own the loader responsibility within profile options, validation and effective configuration; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-config/src/validation.rs` | G1 | Planned | Own the validation responsibility within profile options, validation and effective configuration; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-config/src/defaults.rs` | G1 | Planned | Own the defaults responsibility within profile options, validation and effective configuration; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-config/src/reload.rs` | G1 | Planned | Own the reload responsibility within profile options, validation and effective configuration; define errors, inputs, and conformance before implementation. [foundations](01-foundations.md) |
| `crates/samueldb-testkit/` | G1+ | Planned | Groups fixtures, fault injection and conformance utilities. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/Cargo.toml` | G1+ | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/` | G1+ | Planned | Groups fixtures, fault injection and conformance utilities. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/lib.rs` | G1+ | Planned | Public facade and exports for only this owner boundary; hide physical internals. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/fixtures.rs` | G1+ | Planned | Own the fixtures responsibility within fixtures, fault injection and conformance utilities; define errors, inputs, and conformance before implementation. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/database.rs` | G1+ | Planned | Own the database responsibility within fixtures, fault injection and conformance utilities; define errors, inputs, and conformance before implementation. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/transactions.rs` | G1+ | Planned | Own the transactions responsibility within fixtures, fault injection and conformance utilities; define errors, inputs, and conformance before implementation. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/storage.rs` | G1+ | Planned | Own the storage responsibility within fixtures, fault injection and conformance utilities; define errors, inputs, and conformance before implementation. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/recovery.rs` | G1+ | Planned | Own the recovery responsibility within fixtures, fault injection and conformance utilities; define errors, inputs, and conformance before implementation. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/fault_injection.rs` | G1+ | Planned | Own the fault injection responsibility within fixtures, fault injection and conformance utilities; define errors, inputs, and conformance before implementation. [quality release](15-quality-release.md) |
| `crates/samueldb-testkit/src/property.rs` | G1+ | Planned | Own the property responsibility within fixtures, fault injection and conformance utilities; define errors, inputs, and conformance before implementation. [quality release](15-quality-release.md) |
| `apps/` | G3 | Planned | Groups application composition, startup and deployment entry points. [deployment platform](07-deployment-platform.md) |
| `apps/samueldb-server/` | G3 | Planned | Groups application composition, startup and deployment entry points. [deployment platform](07-deployment-platform.md) |
| `apps/samueldb-server/Cargo.toml` | G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [deployment platform](07-deployment-platform.md) |
| `apps/samueldb-server/src/main.rs` | G3 | Planned | Composition entry point, initialization, cancellation and safe exit. [deployment platform](07-deployment-platform.md) |
| `apps/samueldb-admin/` | G3 | Planned | Groups application composition, startup and deployment entry points. [deployment platform](07-deployment-platform.md) |
| `apps/samueldb-admin/Cargo.toml` | G3 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [deployment platform](07-deployment-platform.md) |
| `apps/samueldb-admin/src/main.rs` | G3 | Planned | Composition entry point, initialization, cancellation and safe exit. [deployment platform](07-deployment-platform.md) |
| `sdks/` | G2/G6 | Planned | Groups public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/rust/` | G2/G6 | Planned | Groups public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/rust/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/rust/src/lib.rs` | G2/G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/c/` | G2/G6 | Planned | Groups public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/c/include/samueldb.h` | G2/G6 | Planned | Workspace or integration surface for public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/c/src/lib.rs` | G2/G6 | Planned | Public facade and exports for only this owner boundary; hide physical internals. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/python/` | G2/G6 | Planned | Groups public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/python/pyproject.toml` | G2/G6 | Planned | Workspace or integration surface for public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/python/README.md` | G2/G6 | Planned | Existing repository introduction; unchanged by documentation archive. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/python/src/samueldb/__init__.py` | G2/G6 | Planned | Workspace or integration surface for public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/javascript/` | G2/G6 | Planned | Groups public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/javascript/package.json` | G2/G6 | Planned | Workspace or integration surface for public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/javascript/src/index.ts` | G2/G6 | Planned | Workspace or integration surface for public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/java/` | G2/G6 | Planned | Groups public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/java/pom.xml` | G2/G6 | Planned | Workspace or integration surface for public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/java/src/main/java/` | G2/G6 | Planned | Groups public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/go/` | G2/G6 | Planned | Groups public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/go/go.mod` | G2/G6 | Planned | Workspace or integration surface for public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `sdks/go/samueldb.go` | G2/G6 | Planned | Workspace or integration surface for public binding and ownership semantics. [interfaces extensions](12-interfaces-extensions.md) |
| `examples/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/embedded/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/embedded/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/embedded/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `examples/relational/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/relational/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/relational/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `examples/document/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/document/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/document/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `examples/graph/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/graph/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/graph/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `examples/vector/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/vector/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/vector/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `examples/arbitrary_precision/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/arbitrary_precision/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/arbitrary_precision/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `examples/transactions/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/transactions/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/transactions/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `examples/backup_restore/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/backup_restore/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/backup_restore/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `examples/distributed/` | G2/G6 | Planned | Groups synthetic executable acceptance examples planned. [quality release](15-quality-release.md) |
| `examples/distributed/Cargo.toml` | G2/G6 | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `examples/distributed/src/main.rs` | G2/G6 | Planned | Composition entry point, initialization, cancellation and safe exit. [quality release](15-quality-release.md) |
| `tests/` | G1+ | Planned | Groups cross-crate and black-box verification scenarios. [quality release](15-quality-release.md) |
| `tests/integration/` | G1+ | Planned | Groups cross-crate and black-box verification scenarios. [quality release](15-quality-release.md) |
| `tests/integration/database_lifecycle.rs` | G1+ | Planned | Planned evidence for database lifecycle; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/integration/model_interoperability.rs` | G1+ | Planned | Planned evidence for model interoperability; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/integration/numeric_roundtrip.rs` | G1+ | Planned | Planned evidence for numeric roundtrip; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/integration/transaction_atomicity.rs` | G1+ | Planned | Planned evidence for transaction atomicity; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/integration/isolation.rs` | G1+ | Planned | Planned evidence for isolation; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/integration/crash_recovery.rs` | G1+ | Planned | Planned evidence for crash recovery; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/integration/backup_restore.rs` | G1+ | Planned | Planned evidence for backup restore; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/integration/security_isolation.rs` | G1+ | Planned | Planned evidence for security isolation; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/integration/distributed_consistency.rs` | G1+ | Planned | Planned evidence for distributed consistency; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/compatibility/` | G1+ | Planned | Groups cross-crate and black-box verification scenarios. [quality release](15-quality-release.md) |
| `tests/compatibility/storage_formats.rs` | G1+ | Planned | Planned evidence for storage formats; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/compatibility/schema_versions.rs` | G1+ | Planned | Planned evidence for schema versions; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/compatibility/driver_protocol.rs` | G1+ | Planned | Planned evidence for driver protocol; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/compatibility/extension_versions.rs` | G1+ | Planned | Planned evidence for extension versions; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/fault/` | G1+ | Planned | Groups cross-crate and black-box verification scenarios. [quality release](15-quality-release.md) |
| `tests/fault/process_crash.rs` | G1+ | Planned | Planned evidence for process crash; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/fault/storage_failure.rs` | G1+ | Planned | Planned evidence for storage failure; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/fault/network_partition.rs` | G1+ | Planned | Planned evidence for network partition; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/fault/replica_failure.rs` | G1+ | Planned | Planned evidence for replica failure; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/security/` | G1+ | Planned | Groups cross-crate and black-box verification scenarios. [quality release](15-quality-release.md) |
| `tests/security/authorization.rs` | G1+ | Planned | Planned evidence for authorization; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/security/tenant_isolation.rs` | G1+ | Planned | Planned evidence for tenant isolation; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `tests/security/malformed_inputs.rs` | G1+ | Planned | Planned evidence for malformed inputs; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `fixtures/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `fixtures/numeric/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `fixtures/encoding/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `fixtures/schemas/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `fixtures/queries/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `fixtures/transactions/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `fixtures/recovery/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `fixtures/distributed/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `fixtures/security/` | G1+ | Planned | Groups canonical test inputs, results and replay histories. [quality release](15-quality-release.md) |
| `benchmarks/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `benchmarks/Cargo.toml` | G2+ | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `benchmarks/numeric/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `benchmarks/storage/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `benchmarks/indexing/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `benchmarks/query/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `benchmarks/transactions/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `benchmarks/concurrency/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `benchmarks/distributed/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `benchmarks/workloads/` | G2+ | Planned | Groups workload drivers, equal-guarantee performance reports. [quality release](15-quality-release.md) |
| `fuzz/` | G1+ | Planned | Groups bounded decoder/parser/replay fuzz plans. [quality release](15-quality-release.md) |
| `fuzz/Cargo.toml` | G1+ | Planned | Declare exact intended workspace members and feature graph; no code stubs to satisfy paths. [quality release](15-quality-release.md) |
| `fuzz/fuzz_targets/` | G1+ | Planned | Groups bounded decoder/parser/replay fuzz plans. [quality release](15-quality-release.md) |
| `fuzz/fuzz_targets/numeric_parse.rs` | G1+ | Planned | Planned evidence for numeric parse; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `fuzz/fuzz_targets/encoding_decode.rs` | G1+ | Planned | Planned evidence for encoding decode; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `fuzz/fuzz_targets/schema_parse.rs` | G1+ | Planned | Planned evidence for schema parse; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `fuzz/fuzz_targets/query_parse.rs` | G1+ | Planned | Planned evidence for query parse; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `fuzz/fuzz_targets/wal_replay.rs` | G1+ | Planned | Planned evidence for wal replay; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `fuzz/fuzz_targets/protocol_decode.rs` | G1+ | Planned | Planned evidence for protocol decode; assert behavior and publish artifacts/reference inputs. [quality release](15-quality-release.md) |
| `formal/` | G0+ | Planned | Groups formal invariants, model descriptions and counterexample mapping. [quality release](15-quality-release.md) |
| `formal/README.md` | G0+ | Document in this ZIP | Existing repository introduction; unchanged by documentation archive. [quality release](15-quality-release.md) |
| `formal/transactions/` | G0+ | Planned | Groups formal invariants, model descriptions and counterexample mapping. [quality release](15-quality-release.md) |
| `formal/mvcc/` | G0+ | Planned | Groups formal invariants, model descriptions and counterexample mapping. [quality release](15-quality-release.md) |
| `formal/wal/` | G0+ | Planned | Groups formal invariants, model descriptions and counterexample mapping. [quality release](15-quality-release.md) |
| `formal/recovery/` | G0+ | Planned | Groups formal invariants, model descriptions and counterexample mapping. [quality release](15-quality-release.md) |
| `formal/replication/` | G0+ | Planned | Groups formal invariants, model descriptions and counterexample mapping. [quality release](15-quality-release.md) |
| `formal/consensus/` | G0+ | Planned | Groups formal invariants, model descriptions and counterexample mapping. [quality release](15-quality-release.md) |
| `scripts/` | G1+ | Planned | Groups reproducible developer and verification entry points. [quality release](15-quality-release.md) |
| `scripts/check.sh` | G1+ | Planned | Planned reproducible command for check. [quality release](15-quality-release.md) |
| `scripts/test.sh` | G1+ | Planned | Planned reproducible command for test. [quality release](15-quality-release.md) |
| `scripts/lint.sh` | G1+ | Planned | Planned reproducible command for lint. [quality release](15-quality-release.md) |
| `scripts/benchmark.sh` | G1+ | Planned | Planned reproducible command for benchmark. [quality release](15-quality-release.md) |
| `scripts/verify-format.sh` | G1+ | Planned | Planned reproducible command for verify format. [quality release](15-quality-release.md) |
| `scripts/security-audit.sh` | G1+ | Planned | Planned reproducible command for security audit. [quality release](15-quality-release.md) |
| `scripts/release-check.sh` | G1+ | Planned | Planned reproducible command for release check. [quality release](15-quality-release.md) |
| `deployments/` | G2+ | Planned | Groups profile configuration, launch and qualified platform assumptions. [deployment platform](07-deployment-platform.md) |
| `deployments/embedded/` | G2+ | Planned | Groups profile configuration, launch and qualified platform assumptions. [deployment platform](07-deployment-platform.md) |
| `deployments/standalone/` | G2+ | Planned | Groups profile configuration, launch and qualified platform assumptions. [deployment platform](07-deployment-platform.md) |
| `deployments/replicated/` | G2+ | Planned | Groups profile configuration, launch and qualified platform assumptions. [deployment platform](07-deployment-platform.md) |
| `deployments/distributed/` | G2+ | Planned | Groups profile configuration, launch and qualified platform assumptions. [deployment platform](07-deployment-platform.md) |
| `deployments/multi-region/` | G2+ | Planned | Groups profile configuration, launch and qualified platform assumptions. [deployment platform](07-deployment-platform.md) |
| `packaging/` | G2+ | Planned | Groups signed portable distribution and target packaging. [quality release](15-quality-release.md) |
| `packaging/linux/` | G2+ | Planned | Groups signed portable distribution and target packaging. [quality release](15-quality-release.md) |
| `packaging/windows/` | G2+ | Planned | Groups signed portable distribution and target packaging. [quality release](15-quality-release.md) |
| `packaging/macos/` | G2+ | Planned | Groups signed portable distribution and target packaging. [quality release](15-quality-release.md) |
| `packaging/containers/` | G2+ | Planned | Groups signed portable distribution and target packaging. [quality release](15-quality-release.md) |
| `.github/` | G1+ | Planned | Groups CI, checks, and approval/release workflows. [quality release](15-quality-release.md) |
| `.github/workflows/` | G1+ | Planned | Groups CI, checks, and approval/release workflows. [quality release](15-quality-release.md) |
| `.github/workflows/format.yml` | G1+ | Planned | Define qualified automation or deployment setup for format. [quality release](15-quality-release.md) |
| `.github/workflows/check.yml` | G1+ | Planned | Define qualified automation or deployment setup for check. [quality release](15-quality-release.md) |
| `.github/workflows/test.yml` | G1+ | Planned | Define qualified automation or deployment setup for test. [quality release](15-quality-release.md) |
| `.github/workflows/clippy.yml` | G1+ | Planned | Define qualified automation or deployment setup for clippy. [quality release](15-quality-release.md) |
| `.github/workflows/security.yml` | G1+ | Planned | Define qualified automation or deployment setup for security. [quality release](15-quality-release.md) |
| `.github/workflows/fuzz.yml` | G1+ | Planned | Define qualified automation or deployment setup for fuzz. [quality release](15-quality-release.md) |
| `.github/workflows/release.yml` | G1+ | Planned | Define qualified automation or deployment setup for release. [quality release](15-quality-release.md) |
| `.github/ISSUE_TEMPLATE/` | G1+ | Planned | Groups CI, checks, and approval/release workflows. [quality release](15-quality-release.md) |
| `.github/PULL_REQUEST_TEMPLATE.md` | G1+ | Planned | Explain pull request template and link authoritative subsystem and acceptance evidence. [quality release](15-quality-release.md) |
| `security/` | G0+ | Planned | Groups threat-model, licensing and supply-chain evidence specifications. [security governance](10-security-governance.md) |
| `security/THREAT_MODEL.md` | G0+ | Document in this ZIP | Explain threat model and link authoritative subsystem and acceptance evidence. [security governance](10-security-governance.md) |
| `security/DEPENDENCY_POLICY.md` | G0+ | Document in this ZIP | Explain dependency policy and link authoritative subsystem and acceptance evidence. [security governance](10-security-governance.md) |
| `security/SUPPLY_CHAIN.md` | G0+ | Document in this ZIP | Explain supply chain and link authoritative subsystem and acceptance evidence. [security governance](10-security-governance.md) |
| `security/SBOM_POLICY.md` | G0+ | Document in this ZIP | Explain sbom policy and link authoritative subsystem and acceptance evidence. [security governance](10-security-governance.md) |
| `security/SECURITY_TESTING.md` | G0+ | Document in this ZIP | Explain security testing and link authoritative subsystem and acceptance evidence. [security governance](10-security-governance.md) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Scope | L3: literal candidate | Review context |
| Ownership | L1: Workspace ownership and file register | Review section |
| Does not own | L5: Crate authority map | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L3: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Workspace ownership and file register | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L3: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Workspace ownership and file register; L4: Preserves all 902 path entries in section 35 of the [pinned umbrella design](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md). Read entries as proposed responsibilities, not existing files. G0–G6 refer to the [release roadmap](16-roadmap-compatibility.md). A subfolder can be created by a later qualified implementation; do not place stubs in this ZIP. Generic row descriptions represent work items, not frozen Rust signatures; design owne […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L2–5, Workspace ownership and file register; L4: Preserves all 902 path entries in section 35 of the [pinned umbrella design](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md). Read entries as proposed responsibilities, not existing files. G0–G6 refer to the [release roadmap](16-roadmap-compatibility.md). A subfolder can be created by a later qualified implementation; do not place stubs in this ZIP. Generic row descriptions represent work items, not frozen Rust signatures; design owne […] | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
