---
document_id: "SDB-DOC-D5798AB1F2EC1CB54357"
title: "Feature register: implementation entry points"
document_type: "reference-and-navigation"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/FEATURE-REGISTER"
contract_level: null
design_path: "docs/implementation/FEATURE-REGISTER.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F02","F03","F04","F05","F06","F07","F08","F09","F10","F11","F12","F13","F14","F15","F16","F17","F18","F19","F20","F21","F22","F23","F24","F25","F26","F27","F28","F29","F30","F31","F32","F33","F34","F35","F36","F37","F38","F39","F40","F41","F42","F43","F44","F45","F46","F47","F48","F49","F50","F51","F52","F53","F54","F55","F56","F57","F58","F59","F60","F61","F62","F63","F64","F65","F66","F67","F68","F69","F70","F71","F72","F73","F74","F75","F76","F77","F78","F79","F80","F81","F82","F83","F84"]
prior_document_sha256: "3d7e52be9282292143b34e6acae196c3599d7c92618154232ed0c158cb75f59b"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0c641da79317a4781a83b18234958d087082aa9a20c28169b0901a539f7aed3f"
coverage_review: {"role":"reference-and-navigation","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Feature register: implementation entry points

**Revision 059:** [Fourteenth design-depth audit](396-r059-fourteenth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Adaptive tuning handoff](401-r059-adaptive-implementation-handoff.md). Final closure gates remain open.

**Revision 058:** [Thirteenth design-depth audit](389-r058-thirteenth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Offline and CDC handoff](395-r058-offline-cdc-implementation-handoff.md). Final closure gates remain open.

**Revision 057:** [Twelfth design-depth audit](381-r057-twelfth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Cross-shard handoff](388-r057-cross-shard-implementation-handoff.md). Final closure gates remain open.

**Revision 056:** [Eleventh design-depth audit](375-r056-eleventh-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Replication handoff](380-r056-single-group-replication-handoff.md). Final closure gates remain open.

**Revision 055:** [Tenth design-depth audit](369-r055-tenth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Recovery and movement handoff](374-r055-recovery-and-movement-handoff.md). Final closure gates remain open.

**Revision 054:** [Ninth design-depth audit](362-r054-ninth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [First server handoff](368-r054-first-server-handoff.md). Final closure gates remain open.

**Revision 053:** [Eighth design-depth audit](356-r053-eighth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Read pipeline handoff](361-r053-query-implementation-handoff.md). Final closure gates remain open.

**Revision 052:** [Seventh design-depth audit](350-r052-seventh-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Durable handoff](355-r052-durable-implementation-handoff.md). Final closure gates remain open.

**Revision 051:** [Sixth design-depth audit](344-r051-sixth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [First slice](349-r051-first-implementation-handoff.md). Final closure gates remain open.

**Revision 050:** [Fifth design-depth audit](336-r050-fifth-depth-pass.md) · [Current clause ledger](depth-audit/README.md). Both final closure gates remain open.

**Revision 049:** [Fourth design-depth audit](328-r049-fourth-depth-pass.md) · [Current clause ledger](depth-audit/README.md). Both final closure gates remain open.

**Revision 048:** [Third design-depth audit](321-r048-third-depth-pass.md) · [Current clause ledger](depth-audit/README.md). Both final closure gates remain open.

**Revision 047:** [Second design-depth audit](313-r047-second-depth-pass.md) · [Current clause ledger](depth-audit/README.md). Both final closure gates remain open.

**Revision 046:** [Master audit first pass](307-master-depth-audit-r046.md) · [per-clause status](depth-audit/README.md) · [package check](312-package-reproducibility-checkpoint.md). The two final gates remain open.

**Revision 045:** [Thirty-eight additional candidate designs](306-r045-parallel-lane-handoff.md); backlog is 98 specified and 2 queued. Full historical master-depth audit and runtime evidence remain separate.

**Revision 044:** [Eighteen additional candidate designs](267-r044-parallel-lane-handoff.md); backlog is 60 specified and 40 queued. Full historical master-depth audit and runtime evidence remain separate.

**Revision 043:** [Eighteen additional candidate designs](248-r043-parallel-lane-handoff.md); backlog is 42 specified and 58 queued. Full historical master-depth audit and runtime evidence remain separate.

**Revision 042:** [Eighteen additional candidate designs](229-r042-parallel-lane-handoff.md); backlog is 24 specified and 76 queued. Full historical master-depth audit and runtime evidence remain separate.

**Revision 041:** [Six selected backlog tasks](210-r041-backlog-and-conformance-handoff.md) have detailed candidate designs and test contracts. Historical master dispositions remain unchanged.

**Revision 040:** [Six workstreams](203-cross-lane-decisions-and-evidence.md) specify narrow candidate profiles; [100 follow-on tasks](202-parallel-design-backlog.md) are queued, not done. Historical audit counts remain unchanged.

**Revision 035:** Use the [completion matrix](163-design-completion-matrix.md) to track remaining design and validation work independently of initial feature mapping.

**Revision 017:** the [file-level crosswalk](82-feature-to-file-crosswalk.md) ties every registered feature to concrete planned files and an acceptance assertion.

**Revision 016:** [Architecture](../ARCHITECTURE.md) maps all 82 IDs to implementing or participating crate contracts. It adds no feature ID and changes no qualification gate.

**First durable release reconciliation:** [Revision 011 crosswalk](62-first-release-conformance-crosswalk.md) points to the controlling local outcomes, recovery and exact-value decisions. Existing feature IDs remain intact.


**Master design supplement:** [additional standalone specifications and clause mapping](MASTER-DESIGN-TRACE.md) complement these 82 registered feature dossiers without duplicating feature authority.


**Revision 009:** [Safe Rust policy](52-safe-rust-and-contract-governance.md) · [531 Rust source/contract pairs](RUST-CONTRACT-INDEX.md) · [policy reconciliation](54-safe-rust-policy-reconciliation.md). This is design only; source files remain unimplemented.


> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Retitle F54 C-compatible wire and non-Rust interoperability; make F79 mapping/persistence capability conditional on Safe Rust evidence, with explicit Unsupported.


Use the [82 detailed dossiers](features/README.md), [107-item trace](50-detailed-checklist-traceability.md) and [cross-feature exercises](51-cross-feature-acceptance.md). Use feature IDs to assign work. The links specify owner, dependencies, candidate profile, inputs, failure behavior and an observable assertion. Required evidence is not yet executed.

| ID | Gate | Feature | Contract | Detailed specification |
|---|---|---|---|---|
| [F01](#f01) | G1 | Database lifecycle and capabilities | [02-core-api-identities](02-core-api-identities.md) | [Detailed](features/F01.md) |
| [F02](#f02) | G1 | Budgeted admission and cancellation | [01-profiles-and-defaults](01-profiles-and-defaults.md) | [Detailed](features/F02.md) |
| [F03](#f03) | G1 | Platform and volatile reference | [14-storage-provider-qualification](14-storage-provider-qualification.md) | [Detailed](features/F03.md) |
| [F04](#f04) | G1 | Error identity, replay windows and digest | [02-core-api-identities](02-core-api-identities.md) | [Detailed](features/F04.md) |
| [F05](#f05) | G1 | Big integer | [05-numeric-algorithms](05-numeric-algorithms.md) | [Detailed](features/F05.md) |
| [F06](#f06) | G1 | Exact decimal, scale and rounding | [05-numeric-algorithms](05-numeric-algorithms.md) | [Detailed](features/F06.md) |
| [F07](#f07) | G1 | Reduced rational and conversion | [05-numeric-algorithms](05-numeric-algorithms.md) | [Detailed](features/F07.md) |
| [F08](#f08) | G1 | Canonical typed codec and key ordering | [05-numeric-algorithms](05-numeric-algorithms.md) | [Detailed](features/F08.md) |
| [F09](#f09) | G2 | Native F1 files and authority slots | [03-native-storage-protocol](03-native-storage-protocol.md) | [Detailed](features/F09.md) |
| [F10](#f10) | G2 | Chunked large values | [03-native-storage-protocol](03-native-storage-protocol.md) | [Detailed](features/F10.md) |
| [F11](#f11) | G2 | WAL and replay decisions | [04-wal-and-local-commit](04-wal-and-local-commit.md) | [Detailed](features/F11.md) |
| [F12](#f12) | G2 | MVCC, retained versions and savepoints | [04-wal-and-local-commit](04-wal-and-local-commit.md) | [Detailed](features/F12.md) |
| [F13](#f13) | G2 | Serializable constraints and conflict | [04-wal-and-local-commit](04-wal-and-local-commit.md) | [Detailed](features/F13.md) |
| [F14](#f14) | G2 | Catalog, schema and DDL | [06-catalog-schema-and-constraints](06-catalog-schema-and-constraints.md) | [Detailed](features/F14.md) |
| [F15](#f15) | G2 | Relational rows and integrity | [08-model-feature-contracts](08-model-feature-contracts.md) | [Detailed](features/F15.md) |
| [F16](#f16) | G2 | KV and conditional effects | [08-model-feature-contracts](08-model-feature-contracts.md) | [Detailed](features/F16.md) |
| [F17](#f17) | G2 | SQL binder/evaluator/optimizer | [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) | [Detailed](features/F17.md) |
| [F18](#f18) | G2 | B-tree/hash derived exact index | [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) | [Detailed](features/F18.md) |
| [F19](#f19) | G2 | Local backup and PITR | [11-backup-migration-ops](11-backup-migration-ops.md) | [Detailed](features/F19.md) |
| [F20](#f20) | G2 | Embedded and air-gapped deployment | [17-hardware-and-deployment-automation](17-hardware-and-deployment-automation.md) | [Detailed](features/F20.md) |
| [F21](#f21) | G3 | Principal identity and tenant scopes | [09-security-and-crypto-profile](09-security-and-crypto-profile.md) | [Detailed](features/F21.md) |
| [F22](#f22) | G3 | At-rest envelope and key rotation | [09-security-and-crypto-profile](09-security-and-crypto-profile.md) | [Detailed](features/F22.md) |
| [F23](#f23) | G3 | RBAC/ABAC, masking and revocation | [09-security-and-crypto-profile](09-security-and-crypto-profile.md) | [Detailed](features/F23.md) |
| [F24](#f24) | G3 | Server W1, TLS and streaming credits | [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) | [Detailed](features/F24.md) |
| [F25](#f25) | G3 | Rust SDK and typed REST adapter | [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) | [Detailed](features/F25.md) |
| [F26](#f26) | G3 | Standalone readiness, support and audit | [17-hardware-and-deployment-automation](17-hardware-and-deployment-automation.md) | [Detailed](features/F26.md) |
| [F27](#f27) | G3 | Schema/import migration and Vimbai parity | [11-backup-migration-ops](11-backup-migration-ops.md) | [Detailed](features/F27.md) |
| [F28](#f28) | G3 | Retention, classification and audit evidence | [15-adaptive-governance-and-integrity](15-adaptive-governance-and-integrity.md) | [Detailed](features/F28.md) |
| [F29](#f29) | G4 | Replication log and quorum | [12-replication-and-placement](12-replication-and-placement.md) | [Detailed](features/F29.md) |
| [F30](#f30) | G4 | Peer votes, membership and snapshots | [12-replication-and-placement](12-replication-and-placement.md) | [Detailed](features/F30.md) |
| [F31](#f31) | G4 | Strong and stale read profiles | [12-replication-and-placement](12-replication-and-placement.md) | [Detailed](features/F31.md) |
| [F32](#f32) | G5 | Shard routing epoch and region move | [12-replication-and-placement](12-replication-and-placement.md) | [Detailed](features/F32.md) |
| [F33](#f33) | G5 | Distributed atomic decision and isolation | [12-replication-and-placement](12-replication-and-placement.md) | [Detailed](features/F33.md) |
| [F34](#f34) | G5 | CDC, outbox and backpressure | [13-sync-cdc-and-ingestion](13-sync-cdc-and-ingestion.md) | [Detailed](features/F34.md) |
| [F35](#f35) | G5 | Offline synchronization and scoped merge | [13-sync-cdc-and-ingestion](13-sync-cdc-and-ingestion.md) | [Detailed](features/F35.md) |
| [F36](#f36) | G5 | Bulk/stream ingestion and quality | [13-sync-cdc-and-ingestion](13-sync-cdc-and-ingestion.md) | [Detailed](features/F36.md) |
| [F37](#f37) | G5 | Lineage, metadata, transform provenance | [13-sync-cdc-and-ingestion](13-sync-cdc-and-ingestion.md) | [Detailed](features/F37.md) |
| [F38](#f38) | G6 | Document operations and query | [08-model-feature-contracts](08-model-feature-contracts.md) | [Detailed](features/F38.md) |
| [F39](#f39) | G6 | Graph and relationship semantics | [08-model-feature-contracts](08-model-feature-contracts.md) | [Detailed](features/F39.md) |
| [F40](#f40) | G6 | Time series, streaming windows and bitemporal | [08-model-feature-contracts](08-model-feature-contracts.md) | [Detailed](features/F40.md) |
| [F41](#f41) | G6 | Spatial values and queries | [08-model-feature-contracts](08-model-feature-contracts.md) | [Detailed](features/F41.md) |
| [F42](#f42) | G6 | Vector, ANN and retrieval | [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) | [Detailed](features/F42.md) |
| [F43](#f43) | G6 | Tensor, scientific and specialty profiles | [08-model-feature-contracts](08-model-feature-contracts.md) | [Detailed](features/F43.md) |
| [F44](#f44) | G6 | BigFloat, interval and complex | [05-numeric-algorithms](05-numeric-algorithms.md) | [Detailed](features/F44.md) |
| [F45](#f45) | G6 | Symbolic, units, precision and AD | [05-numeric-algorithms](05-numeric-algorithms.md) | [Detailed](features/F45.md) |
| [F46](#f46) | G6 | Composite/bitmap/full-text indexes | [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) | [Detailed](features/F46.md) |
| [F47](#f47) | G6 | Analytics, materialized views and columnar exchange | [14-storage-provider-qualification](14-storage-provider-qualification.md) | [Detailed](features/F47.md) |
| [F48](#f48) | G6 | B-tree page and LSM storage | [14-storage-provider-qualification](14-storage-provider-qualification.md) | [Detailed](features/F48.md) |
| [F49](#f49) | G6 | Object tiers, compression, dedup and erasure | [14-storage-provider-qualification](14-storage-provider-qualification.md) | [Detailed](features/F49.md) |
| [F50](#f50) | G6 | Alternate host and accelerators | [17-hardware-and-deployment-automation](17-hardware-and-deployment-automation.md) | [Detailed](features/F50.md) |
| [F51](#f51) | G6 | Merkle proofs and immutable integrity | [15-adaptive-governance-and-integrity](15-adaptive-governance-and-integrity.md) | [Detailed](features/F51.md) |
| [F52](#f52) | G6 | Adaptive intelligence coordination | [15-adaptive-governance-and-integrity](15-adaptive-governance-and-integrity.md) | [Detailed](features/F52.md) |
| [F53](#f53) | G6 | Extension sandbox, provider registry and custom host | [16-extensions-foreign-interfaces](16-extensions-foreign-interfaces.md) | [Detailed](features/F53.md) |
| [F54](#f54) | G6 | C-compatible wire and Python, JavaScript, Java, Go interoperability | [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) | [Detailed](features/F54.md) |
| [F55](#f55) | G6 | Studio, schema designer, query and observation workbench | [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) | [Detailed](features/F55.md) |
| [F56](#f56) | G0+ | Compatibility, CI and evidence register | [18-conformance-and-implementation-order](18-conformance-and-implementation-order.md) | [Detailed](features/F56.md) |
| [F57](#f57) | G6 | Quantum, HDL, event/spike and robotics data | [08-model-feature-contracts](08-model-feature-contracts.md) | [Detailed](features/F57.md) |
| [F58](#f58) | G3+ | Packaging, upgrade, version and disaster recovery | [11-backup-migration-ops](11-backup-migration-ops.md) | [Detailed](features/F58.md) |
| [F59](#f59) | G6 | Cross-model typed queries and joins | [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) | [Detailed](features/F59.md) |
| [F60](#f60) | G6 | Alternative wire transports and extended query families | [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) | [Detailed](features/F60.md) |
| [F61](#f61) | G3 | Lossless typed interchange | [22-lossless-interchange](22-lossless-interchange.md) | [Detailed](features/F61.md) |
| [F62](#f62) | G6 | Source-aware read-only federation | [23-read-only-federation](23-read-only-federation.md) | [Detailed](features/F62.md) |
| [F63](#f63) | G6 | Portable deterministic validators and transforms | [24-portable-data-functions](24-portable-data-functions.md) | [Detailed](features/F63.md) |
| [F64](#f64) | G3 | Independent offline archive verification and import | [25-independent-archive-reader](25-independent-archive-reader.md) | [Detailed](features/F64.md) |
| [F65](#f65) | G6 | Branchable what-if workspaces | [28-branch-snapshots-what-if](28-branch-snapshots-what-if.md) | [Detailed](features/F65.md) |
| [F66](#f66) | G6 | Query and calculation reproducibility receipts | [29-query-replay-and-evidence](29-query-replay-and-evidence.md) | [Detailed](features/F66.md) |
| [F67](#f67) | G6 | Durable jobs and compensated workflows | [30-durable-workflows-and-sagas](30-durable-workflows-and-sagas.md) | [Detailed](features/F67.md) |
| [F68](#f68) | G6 | Temporal, calendar and measurement contexts | [31-temporal-and-measurement-contexts](31-temporal-and-measurement-contexts.md) | [Detailed](features/F68.md) |
| [F69](#f69) | G6 | Incremental exact reports and views | [32-incremental-exact-views](32-incremental-exact-views.md) | [Detailed](features/F69.md) |
| [F70](#f70) | G6 | Governed sharing and revocable read access | [33-governed-data-sharing](33-governed-data-sharing.md) | [Detailed](features/F70.md) |
| [F71](#f71) | G6 | Privacy-preserving aggregate releases | [34-privacy-preserving-aggregates](34-privacy-preserving-aggregates.md) | [Detailed](features/F71.md) |
| [F72](#f72) | G6 | Native AI data and semantic retrieval | [37-native-ai-data-and-retrieval](37-native-ai-data-and-retrieval.md) | [Detailed](features/F72.md) |
| [F73](#f73) | G6 | Temporal relationship, dependency and recursive engine | [38-temporal-relationships-and-recursion](38-temporal-relationships-and-recursion.md) | [Detailed](features/F73.md) |
| [F74](#f74) | G6 | Specialized adaptive controllers | [39-adaptive-systems-control](39-adaptive-systems-control.md) | [Detailed](features/F74.md) |
| [F75](#f75) | G4/G6 | Continuous integrity scrub, verified repair and regional DR | [40-resilience-scrub-repair-and-dr](40-resilience-scrub-repair-and-dr.md) | [Detailed](features/F75.md) |
| [F76](#f76) | G6 | Pessimistic transactions, closed nesting and deadlock response | [41-locking-nested-transactions-and-audit](41-locking-nested-transactions-and-audit.md) | [Detailed](features/F76.md) |
| [F77](#f77) | G6 | Automatic sharding, elasticity and distributed query | [42-elastic-sharding-and-distributed-query](42-elastic-sharding-and-distributed-query.md) | [Detailed](features/F77.md) |
| [F78](#f78) | G6 | Geospatial topology and spatial joins | [43-geospatial-topology-and-spatial-joins](43-geospatial-topology-and-spatial-joins.md) | [Detailed](features/F78.md) |
| [F79](#f79) | G6 | Mapped, resident, spill and persistent-memory providers | [44-memory-and-storage-media](44-memory-and-storage-media.md) | [Detailed](features/F79.md) |
| [F80](#f80) | G6 | Durable event sourcing and digital-twin state | [45-event-sourcing-and-digital-twins](45-event-sourcing-and-digital-twins.md) | [Detailed](features/F80.md) |
| [F81](#f81) | G6 | Ecosystem delivery and deterministic documentation generation | [46-developer-contracts-and-doc-generation](46-developer-contracts-and-doc-generation.md) | [Detailed](features/F81.md) |
| [F82](#f82) | G0–G3+ | Defensive assurance and foundation gate coverage | [47-security-assurance-and-foundation-gates](47-security-assurance-and-foundation-gates.md) | [Detailed](features/F82.md) |
| [F83](#f83) | G1/G2+ | SamuelDB Language and shared frontend conformance | [SDL foundation](105-sdl-foundation-and-workspace.md) | [Detailed](features/F83.md) |
| [F84](#f84) | G3+ | Multimodal assets, lineage and native reads | [Multimodal model](153-multimodal-model-and-authority.md) | [Detailed](features/F84.md) |
## F01
[Detailed implementation specification](features/F01.md).
**Database lifecycle and capabilities** · G1. **Owners:** [core](crates/core.md), [registry](crates/registry.md). **Prerequisites:** none.
**Implement:** follow [02-core-api-identities](02-core-api-identities.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Open returns resolved provider/profile and recovery frontier; wrong store, disabled flag and close during commit behave distinctly.

## F02
[Detailed implementation specification](features/F02.md).
**Budgeted admission and cancellation** · G1. **Owners:** [resource](crates/resource.md), [config](crates/config.md). **Prerequisites:** [F01](#f01).
**Implement:** follow [01-profiles-and-defaults](01-profiles-and-defaults.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Charge decoding, limbs, query and background grants; cancel releases child reservations without a leaked pin.

## F03
[Detailed implementation specification](features/F03.md).
**Platform and volatile reference** · G1. **Owners:** [platform](crates/platform.md), [storage-memory](crates/storage-memory.md), [storage-api](crates/storage-api.md). **Prerequisites:** [F02](#f02).
**Implement:** follow [14-storage-provider-qualification](14-storage-provider-qualification.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** In-memory store gives deterministic generations and explicitly cannot confirm durable results.

## F04
[Detailed implementation specification](features/F04.md).
**Error identity, replay windows and digest** · G1. **Owners:** [error](crates/error.md), [transaction](crates/transaction.md), [core](crates/core.md). **Prerequisites:** [F01](#f01).
**Implement:** follow [02-core-api-identities](02-core-api-identities.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Duplicate scoped digest returns same decision; different digest conflicts; expired/revoked scope never executes as new.

## F05
[Detailed implementation specification](features/F05.md).
**Big integer** · G1. **Owners:** [numeric](crates/numeric.md). **Prerequisites:** [F02](#f02).
**Implement:** follow [05-numeric-algorithms](05-numeric-algorithms.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Signed division oracle -7 / 3 = -2 remainder -1; arbitrary-width digits round-trip.

## F06
[Detailed implementation specification](features/F06.md).
**Exact decimal, scale and rounding** · G1. **Owners:** [numeric](crates/numeric.md), [types](crates/types.md). **Prerequisites:** [F05](#f05).
**Implement:** follow [05-numeric-algorithms](05-numeric-algorithms.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Exact 1/8 and NonTerminating 1/3, midpoint modes, no expansion for simple sparse comparison.

## F07
[Detailed implementation specification](features/F07.md).
**Reduced rational and conversion** · G1. **Owners:** [numeric](crates/numeric.md), [types](crates/types.md). **Prerequisites:** [F05](#f05).
**Implement:** follow [05-numeric-algorithms](05-numeric-algorithms.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Canonical 6/-8 → -3/4; division-by-zero fails; no floating fallback.

## F08
[Detailed implementation specification](features/F08.md).
**Canonical typed codec and key ordering** · G1. **Owners:** [encoding](crates/encoding.md), [types](crates/types.md). **Prerequisites:** [F05](#f05), [F06](#f06), [F07](#f07).
**Implement:** follow [05-numeric-algorithms](05-numeric-algorithms.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** CV1 vectors and rejection goldens; exact format roundtrip; comparator ordering distinct from canonical bytes.

## F09
[Detailed implementation specification](features/F09.md).
**Native F1 files and authority slots** · G2. **Owners:** [storage-native](crates/storage-native.md), [storage-api](crates/storage-api.md), [platform](crates/platform.md). **Prerequisites:** [F03](#f03), [F08](#f08).
**Implement:** follow [03-native-storage-protocol](03-native-storage-protocol.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Kill before/after descriptor parity slot replacement; reject mismatched digest, stale writer and failed marked medium.

## F10
[Detailed implementation specification](features/F10.md).
**Chunked large values** · G2. **Owners:** [storage-native](crates/storage-native.md), [encoding](crates/encoding.md). **Prerequisites:** [F09](#f09).
**Implement:** follow [03-native-storage-protocol](03-native-storage-protocol.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Missing object, budget refusal, wrong digest, zero vs empty and proper streaming without truncation.

## F11
[Detailed implementation specification](features/F11.md).
**WAL and replay decisions** · G2. **Owners:** [wal](crates/wal.md), [recovery](crates/recovery.md), [checkpoint](crates/checkpoint.md). **Prerequisites:** [F04](#f04), [F09](#f09).
**Implement:** follow [04-wal-and-local-commit](04-wal-and-local-commit.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Kill after durable record before publication; receipt after reopen must be original and applied once.

## F12
[Detailed implementation specification](features/F12.md).
**MVCC, retained versions and savepoints** · G2. **Owners:** [mvcc](crates/mvcc.md), [transaction](crates/transaction.md). **Prerequisites:** [F11](#f11).
**Implement:** follow [04-wal-and-local-commit](04-wal-and-local-commit.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Old reader retains state over vacuum, aborted savepoint remains invisible, dependencies cannot disappear.

## F13
[Detailed implementation specification](features/F13.md).
**Serializable constraints and conflict** · G2. **Owners:** [transaction](crates/transaction.md), [mvcc](crates/mvcc.md). **Prerequisites:** [F12](#f12).
**Implement:** follow [04-wal-and-local-commit](04-wal-and-local-commit.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Phantom on empty indexed range and write skew produce legal serialization or explicit retry.

## F14
[Detailed implementation specification](features/F14.md).
**Catalog, schema and DDL** · G2. **Owners:** [catalog](crates/catalog.md), [schema](crates/schema.md), [transaction](crates/transaction.md). **Prerequisites:** [F13](#f13).
**Implement:** follow [06-catalog-schema-and-constraints](06-catalog-schema-and-constraints.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Rename preserves ID; stale DDL epoch rejects; conflicting backfill cutover never partially publishes.

## F15
[Detailed implementation specification](features/F15.md).
**Relational rows and integrity** · G2. **Owners:** [model](crates/model.md), [schema](crates/schema.md), [query](crates/query.md). **Prerequisites:** [F14](#f14).
**Implement:** follow [08-model-feature-contracts](08-model-feature-contracts.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Non-null, key, FK and default semantics at commit; parent delete child insert race cannot violate constraints.

## F16
[Detailed implementation specification](features/F16.md).
**KV and conditional effects** · G2. **Owners:** [model](crates/model.md), [transaction](crates/transaction.md). **Prerequisites:** [F13](#f13).
**Implement:** follow [08-model-feature-contracts](08-model-feature-contracts.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Versioned CAS, tombstone visibility and ordered half-open range behavior.

## F17
[Detailed implementation specification](features/F17.md).
**SQL binder/evaluator/optimizer** · G2. **Owners:** [query](crates/query.md). **Prerequisites:** [F14](#f14), [F15](#f15).
**Implement:** follow [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Optimizer differential including UNKNOWN, empty SUM, order and typed casts; unauthorized data excluded.

## F18
[Detailed implementation specification](features/F18.md).
**B-tree/hash derived exact index** · G2. **Owners:** [index-api](crates/index-api.md), [index-btree](crates/index-btree.md), [index-hash](crates/index-hash.md). **Prerequisites:** [F17](#f17).
**Implement:** follow [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Shadow build and concurrent mutation activate matching comparator/snapshot; stale index is not used.

## F19
[Detailed implementation specification](features/F19.md).
**Local backup and PITR** · G2. **Owners:** [backup](crates/backup.md), [checkpoint](crates/checkpoint.md), [recovery](crates/recovery.md). **Prerequisites:** [F11](#f11), [F12](#f12).
**Implement:** follow [11-backup-migration-ops](11-backup-migration-ops.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Restore to exact coordinate with audited receipts; missing key/log fails; original store untouched.

## F20
[Detailed implementation specification](features/F20.md).
**Embedded and air-gapped deployment** · G2. **Owners:** [platform](crates/platform.md), [core](crates/core.md), [cli](crates/cli.md). **Prerequisites:** [F09](#f09), [F13](#f13), [F19](#f19).
**Implement:** follow [17-hardware-and-deployment-automation](17-hardware-and-deployment-automation.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Real local clean install creates record in airplane mode and reopens exact data; no mandatory service.

## F21
[Detailed implementation specification](features/F21.md).
**Principal identity and tenant scopes** · G3. **Owners:** [security](crates/security.md), [governance](crates/governance.md), [server](crates/server.md). **Prerequisites:** [F01](#f01), [F14](#f14).
**Implement:** follow [09-security-and-crypto-profile](09-security-and-crypto-profile.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Denied from another tenant through query, cursor, admin, stats and restore.

## F22
[Detailed implementation specification](features/F22.md).
**At-rest envelope and key rotation** · G3. **Owners:** [security](crates/security.md), [storage-native](crates/storage-native.md). **Prerequisites:** [F09](#f09), [F21](#f21).
**Implement:** follow [09-security-and-crypto-profile](09-security-and-crypto-profile.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Tag or scope mismatch rejects; repeated key/nonce cannot occur across crash, clone or writable reopen.

## F23
[Detailed implementation specification](features/F23.md).
**RBAC/ABAC, masking and revocation** · G3. **Owners:** [security](crates/security.md), [governance](crates/governance.md), [query](crates/query.md). **Prerequisites:** [F17](#f17), [F21](#f21).
**Implement:** follow [09-security-and-crypto-profile](09-security-and-crypto-profile.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Policy epoch changes abort write at decision or stop stream at batch boundary; deny precedence holds.

## F24
[Detailed implementation specification](features/F24.md).
**Server W1, TLS and streaming credits** · G3. **Owners:** [protocol](crates/protocol.md), [server](crates/server.md), [client](crates/client.md), [stream](crates/stream.md). **Prerequisites:** [F04](#f04), [F17](#f17), [F21](#f21).
**Implement:** follow [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Unknown handshake/overlength prefix rejected; over-credit never delivered and Resolve returns durable decision.

## F25
[Detailed implementation specification](features/F25.md).
**Rust SDK and typed REST adapter** · G3. **Owners:** [client](crates/client.md), [protocol](crates/protocol.md), [server](crates/server.md). **Prerequisites:** [F24](#f24).
**Implement:** follow [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Value >2^53 round-trips and request retry uses scoped durable key; signed-in scope maintained.

## F26
[Detailed implementation specification](features/F26.md).
**Standalone readiness, support and audit** · G3. **Owners:** [server](crates/server.md), [cli](crates/cli.md), [observability](crates/observability.md). **Prerequisites:** [F19](#f19), [F21](#f21), [F24](#f24).
**Implement:** follow [17-hardware-and-deployment-automation](17-hardware-and-deployment-automation.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Health does not imply Ready; startup finishes recovery, canceled query releases resources, backup drills tracked.

## F27
[Detailed implementation specification](features/F27.md).
**Schema/import migration and Vimbai parity** · G3. **Owners:** [migration](crates/migration.md), [backup](crates/backup.md). **Prerequisites:** [F19](#f19), [F21](#f21).
**Implement:** follow [11-backup-migration-ops](11-backup-migration-ops.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Synthetic compare exact amounts, fenced cut and recover new writes on rollback; no Vimbai rules in engine.

## F28
[Detailed implementation specification](features/F28.md).
**Retention, classification and audit evidence** · G3. **Owners:** [governance](crates/governance.md), [security](crates/security.md), [observability](crates/observability.md). **Prerequisites:** [F21](#f21), [F23](#f23).
**Implement:** follow [15-adaptive-governance-and-integrity](15-adaptive-governance-and-integrity.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Legal hold overrides scheduled deletion; report backup retention; signed root under qualified trust.

## F29
[Detailed implementation specification](features/F29.md).
**Replication log and quorum** · G4. **Owners:** [replication](crates/replication.md), [cluster](crates/cluster.md). **Prerequisites:** [F11](#f11), [F21](#f21), [F24](#f24).
**Implement:** follow [12-replication-and-placement](12-replication-and-placement.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** No commit certified without durable majority; retry after lost leader returns same receipt.

## F30
[Detailed implementation specification](features/F30.md).
**Peer votes, membership and snapshots** · G4. **Owners:** [cluster](crates/cluster.md), [replication](crates/replication.md). **Prerequisites:** [F29](#f29).
**Implement:** follow [12-replication-and-placement](12-replication-and-placement.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Election safety, learner then verified joint config; invalid/partial snapshot and stale leader rejected.

## F31
[Detailed implementation specification](features/F31.md).
**Strong and stale read profiles** · G4. **Owners:** [distributed](crates/distributed.md), [replication](crates/replication.md). **Prerequisites:** [F30](#f30).
**Implement:** follow [12-replication-and-placement](12-replication-and-placement.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Read index waits for applied frontier; without quorum reject strong but label explicit stale result.

## F32
[Detailed implementation specification](features/F32.md).
**Shard routing epoch and region move** · G5. **Owners:** [distributed](crates/distributed.md), [cluster](crates/cluster.md), [governance](crates/governance.md). **Prerequisites:** [F31](#f31), [F28](#f28).
**Implement:** follow [12-replication-and-placement](12-replication-and-placement.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Target cannot become writer before old fence; residency applies to staging; cannot drop unsettled prepares.

## F33
[Detailed implementation specification](features/F33.md).
**Distributed atomic decision and isolation** · G5. **Owners:** [distributed](crates/distributed.md), [transaction](crates/transaction.md). **Prerequisites:** [F32](#f32), [F13](#f13).
**Implement:** follow [12-replication-and-placement](12-replication-and-placement.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Durable coordinator+prepare histories resolve after coordinator failure without unilateral participant abort.

## F34
[Detailed implementation specification](features/F34.md).
**CDC, outbox and backpressure** · G5. **Owners:** [cdc](crates/cdc.md), [stream](crates/stream.md), [transaction](crates/transaction.md). **Prerequisites:** [F11](#f11), [F23](#f23), [F24](#f24).
**Implement:** follow [13-sync-cdc-and-ingestion](13-sync-cdc-and-ingestion.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Authenticated snapshot/cursor crossover no gaps; repeat allowed; expired pin gives resnapshot not silent drop.

## F35
[Detailed implementation specification](features/F35.md).
**Offline synchronization and scoped merge** · G5. **Owners:** [sync](crates/sync.md), [model](crates/model.md). **Prerequisites:** [F20](#f20), [F23](#f23), [F34](#f34).
**Implement:** follow [13-sync-cdc-and-ingestion](13-sync-cdc-and-ingestion.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Device retry dedup; expire/revoke/resolve visible. Nonfinancial grow-only set eligible, money conflict explicit.

## F36
[Detailed implementation specification](features/F36.md).
**Bulk/stream ingestion and quality** · G5. **Owners:** [ingestion](crates/ingestion.md), [migration](crates/migration.md), [schema](crates/schema.md). **Prerequisites:** [F14](#f14), [F23](#f23), [F34](#f34).
**Implement:** follow [13-sync-cdc-and-ingestion](13-sync-cdc-and-ingestion.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Preview exact conversions and reject report; no duplicate writes after interrupted staged import.

## F37
[Detailed implementation specification](features/F37.md).
**Lineage, metadata, transform provenance** · G5. **Owners:** [ingestion](crates/ingestion.md), [catalog](crates/catalog.md), [governance](crates/governance.md). **Prerequisites:** [F28](#f28), [F36](#f36).
**Implement:** follow [13-sync-cdc-and-ingestion](13-sync-cdc-and-ingestion.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Identity+digest preserve origin; unauthorized observer learns neither lineage nor source.

## F38
[Detailed implementation specification](features/F38.md).
**Document operations and query** · G6. **Owners:** [model](crates/model.md), [query](crates/query.md). **Prerequisites:** [F15](#f15), [F17](#f17).
**Implement:** follow [08-model-feature-contracts](08-model-feature-contracts.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Remove differs from null, full patch atomic and concurrent conflict checked.

## F39
[Detailed implementation specification](features/F39.md).
**Graph and relationship semantics** · G6. **Owners:** [model](crates/model.md), [query](crates/query.md). **Prerequisites:** [F15](#f15), [F17](#f17).
**Implement:** follow [08-model-feature-contracts](08-model-feature-contracts.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Cyclic traversal bounded, depth budgets and foreign edge creation respect scope.

## F40
[Detailed implementation specification](features/F40.md).
**Time series, streaming windows and bitemporal** · G6. **Owners:** [model](crates/model.md), [query](crates/query.md), [stream](crates/stream.md). **Prerequisites:** [F15](#f15), [F34](#f34).
**Implement:** follow [08-model-feature-contracts](08-model-feature-contracts.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Event-vs-recorded time, late event correction and half-open valid boundaries tested.

## F41
[Detailed implementation specification](features/F41.md).
**Spatial values and queries** · G6. **Owners:** [model](crates/model.md), [index-spatial](crates/index-spatial.md), [query](crates/query.md). **Prerequisites:** [F15](#f15), [F17](#f17).
**Implement:** follow [08-model-feature-contracts](08-model-feature-contracts.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Exact same-CRS planar reference; cross-CRS request rejects unless explicit supported transform.

## F42
[Detailed implementation specification](features/F42.md).
**Vector, ANN and retrieval** · G6. **Owners:** [model](crates/model.md), [index-vector](crates/index-vector.md), [query](crates/query.md). **Prerequisites:** [F17](#f17), [F18](#f18).
**Implement:** follow [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Exact distance and ties; ANN declared with recall oracle and no unauthorized counts.

## F43
[Detailed implementation specification](features/F43.md).
**Tensor, scientific and specialty profiles** · G6. **Owners:** [model](crates/model.md), [types](crates/types.md), [numeric](crates/numeric.md). **Prerequisites:** [F08](#f08), [F15](#f15).
**Implement:** follow [08-model-feature-contracts](08-model-feature-contracts.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Shape × size checked, units/uncertainty valid, qualified specialized data survives export.

## F44
[Detailed implementation specification](features/F44.md).
**BigFloat, interval and complex** · G6. **Owners:** [numeric](crates/numeric.md), [types](crates/types.md). **Prerequisites:** [F05](#f05), [F06](#f06), [F07](#f07).
**Implement:** follow [05-numeric-algorithms](05-numeric-algorithms.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Explicit rounding/context; contain interval result or reject unavailable division; NaN not admitted by first profile.

## F45
[Detailed implementation specification](features/F45.md).
**Symbolic, units, precision and AD** · G6. **Owners:** [numeric](crates/numeric.md), [model](crates/model.md). **Prerequisites:** [F44](#f44), [F43](#f43).
**Implement:** follow [05-numeric-algorithms](05-numeric-algorithms.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Exact simple derivative, unsupported node fails and units permit only declared transforms.

## F46
[Detailed implementation specification](features/F46.md).
**Composite/bitmap/full-text indexes** · G6. **Owners:** [index-inverted](crates/index-inverted.md), [index-api](crates/index-api.md), [query](crates/query.md). **Prerequisites:** [F17](#f17), [F18](#f18).
**Implement:** follow [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Analyzer/version binding, bitmap snapshot, comparator/collation reload; always refine as declared.

## F47
[Detailed implementation specification](features/F47.md).
**Analytics, materialized views and columnar exchange** · G6. **Owners:** [storage-columnar](crates/storage-columnar.md), [query](crates/query.md). **Prerequisites:** [F17](#f17), [F34](#f34).
**Implement:** follow [14-storage-provider-qualification](14-storage-provider-qualification.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Pinned freshness and exact Oracle, tagged values outside Arrow fixed representations preserved.

## F48
[Detailed implementation specification](features/F48.md).
**B-tree page and LSM storage** · G6. **Owners:** [storage-btree](crates/storage-btree.md), [storage-lsm](crates/storage-lsm.md). **Prerequisites:** [F09](#f09), [F12](#f12).
**Implement:** follow [14-storage-provider-qualification](14-storage-provider-qualification.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Independent providers verified against exact scan, interrupted root/compaction and pinned version.

## F49
[Detailed implementation specification](features/F49.md).
**Object tiers, compression, dedup and erasure** · G6. **Owners:** [storage-api](crates/storage-api.md), [storage-native](crates/storage-native.md), [governance](crates/governance.md). **Prerequisites:** [F10](#f10), [F22](#f22), [F28](#f28).
**Implement:** follow [14-storage-provider-qualification](14-storage-provider-qualification.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Digest/placement check at cutover, bounded decompression, no cross-tenant hash oracle, erasure failure defined.

## F50
[Detailed implementation specification](features/F50.md).
**Alternate host and accelerators** · G6. **Owners:** [platform](crates/platform.md), [numeric](crates/numeric.md), [storage-api](crates/storage-api.md). **Prerequisites:** [F20](#f20), [F44](#f44).
**Implement:** follow [17-hardware-and-deployment-automation](17-hardware-and-deployment-automation.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Power/flush qualification before durable flags and equal numeric reference behavior.

## F51
[Detailed implementation specification](features/F51.md).
**Merkle proofs and immutable integrity** · G6. **Owners:** [governance](crates/governance.md), [security](crates/security.md). **Prerequisites:** [F22](#f22), [F28](#f28).
**Implement:** follow [15-adaptive-governance-and-integrity](15-adaptive-governance-and-integrity.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Leaf order, wrong signed scope/frontier and empty tree deterministic. No blockchain runtime.

## F52
[Detailed implementation specification](features/F52.md).
**Adaptive intelligence coordination** · G6. **Owners:** [adaptive](crates/adaptive.md), [observability](crates/observability.md). **Prerequisites:** [F26](#f26), [F28](#f28), [F47](#f47).
**Implement:** follow [15-adaptive-governance-and-integrity](15-adaptive-governance-and-integrity.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Guarded recommendation/canary/revert, no privacy/precision/isolation change.

## F53
[Detailed implementation specification](features/F53.md).
**Extension sandbox, provider registry and custom host** · G6. **Owners:** [extension-api](crates/extension-api.md), [registry](crates/registry.md), [security](crates/security.md). **Prerequisites:** [F01](#f01), [F21](#f21), [F24](#f24).
**Implement:** follow [16-extensions-foreign-interfaces](16-extensions-foreign-interfaces.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Deny-by-default imports, staged activation, fuel/cleanup and deterministic replay.

## F54
[Detailed implementation specification](features/F54.md).
**C-compatible wire and Python, JavaScript, Java, Go interoperability** · G6. **Owners:** [client](crates/client.md), [protocol](crates/protocol.md). **Prerequisites:** [F25](#f25).
**Implement:** follow [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Lossless typed big numbers and opaque handle ownership, cancel without leaking or double-release.

## F55
[Detailed implementation specification](features/F55.md).
**Studio, schema designer, query and observation workbench** · G6. **Owners:** [cli](crates/cli.md), [server](crates/server.md), [observability](crates/observability.md). **Prerequisites:** [F26](#f26), [F54](#f54).
**Implement:** follow [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Default read-only; preview/verify data mutation and report local/remote capability plus actual decision.

## F56
[Detailed implementation specification](features/F56.md).
**Compatibility, CI and evidence register** · G0+. **Owners:** [testkit](crates/testkit.md), [encoding](crates/encoding.md), [protocol](crates/protocol.md). **Prerequisites:** [F01](#f01).
**Implement:** follow [18-conformance-and-implementation-order](18-conformance-and-implementation-order.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Separate source, docs, physical, wire and SDK evidence; no pass for skipped fixtures.

## F57
[Detailed implementation specification](features/F57.md).
**Quantum, HDL, event/spike and robotics data** · G6. **Owners:** [model](crates/model.md), [types](crates/types.md), [extension-api](crates/extension-api.md). **Prerequisites:** [F43](#f43), [F53](#f53).
**Implement:** follow [08-model-feature-contracts](08-model-feature-contracts.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Exact portable registered values and metadata; do not execute uploaded design/compute instructions.

## F58
[Detailed implementation specification](features/F58.md).
**Packaging, upgrade, version and disaster recovery** · G3+. **Owners:** [backup](crates/backup.md), [migration](crates/migration.md), [cli](crates/cli.md). **Prerequisites:** [F19](#f19), [F26](#f26).
**Implement:** follow [11-backup-migration-ops](11-backup-migration-ops.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Signed release evidence requires verified restore and tested rollback; air-gapped export available.

## F59
[Detailed implementation specification](features/F59.md).
**Cross-model typed queries and joins** · G6. **Owners:** [model](crates/model.md), [query](crates/query.md). **Prerequisites:** [F38](#f38), [F39](#f39), [F42](#f42).
**Implement:** follow [07-query-runtime-and-indexes](07-query-runtime-and-indexes.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** Reference typed joins and coordinated snapshot; user scope before materialized statistics.

## F60
[Detailed implementation specification](features/F60.md).
**Alternative wire transports and extended query families** · G6. **Owners:** [protocol](crates/protocol.md), [query](crates/query.md). **Prerequisites:** [F24](#f24), [F59](#f59).
**Implement:** follow [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) at the owner boundaries; use the named profile defaults and controlled gates.
**Acceptance:** No implicit QUIC/adapter feature parity, unsupported flow returns typed capability error.

## F61
[Detailed implementation specification](features/F61.md).
**Lossless typed interchange** · G3. **Owners:** encoding, schema, migration and ingestion. **Prerequisites:** F08, F14, F27.
**Implement:** follow [Lossless typed interchange](22-lossless-interchange.md) and [universality work packages](26-universality-work-packages.md).
**Acceptance:** U-61: exact rationals, decimal scale, wide digits, type/schema and zone round-trip; missing companion or lossy mode is not reported as exact.

## F62
[Detailed implementation specification](features/F62.md).
**Source-aware read-only federation** · G6. **Owners:** query, registry, security and client. **Prerequisites:** F17, F23, F24; F64 for signed-file adapter.
**Implement:** follow [Source-aware read-only federation](23-read-only-federation.md) and [universality work packages](26-universality-work-packages.md).
**Acceptance:** U-62: bounded remote read, provenance and failure/partial labeling. Reject unapproved egress, foreign writes and invented global snapshots.

## F63
[Detailed implementation specification](features/F63.md).
**Portable deterministic validators and transforms** · G6. **Owners:** extension-api, registry, numeric, resource, security and query. **Prerequisites:** F05, F08, F23, F53.
**Implement:** follow [Portable deterministic validators and transforms](24-portable-data-functions.md) and [universality work packages](26-universality-work-packages.md).
**Acceptance:** U-63: portable exact fixture vectors, effect sandbox, resource refusal and replay with no re-execution.

## F64
[Detailed implementation specification](features/F64.md).
**Independent offline archive verification and import** · G3. **Owners:** encoding and migration; backup plus independent offline verifier. **Prerequisites:** F19, F61; F22/F28 for protected data or audit coverage.
**Implement:** follow [Independent offline archive verification and import](25-independent-archive-reader.md) and [universality work packages](26-universality-work-packages.md).
**Acceptance:** U-64: verify a scoped snapshot and covered receipts independently on a second offline machine; prove exact logical import or report precise gaps.

## F65
[Detailed implementation specification](features/F65.md).
**Branchable what-if workspaces** · G6 (optional until qualified). **Owners:** MVCC, catalog, transaction and migration. **Prerequisites:** F12, F14, F22 (protected copies), F27.
**Implement:** follow [Branchable what-if workspaces](28-branch-snapshots-what-if.md) and [advanced work packages](35-advanced-features-work-packages.md).
**Acceptance:** A-65: isolated branch effects, typed three-way conflicts, new writer identity and safe parent publication.

## F66
[Detailed implementation specification](features/F66.md).
**Query and calculation reproducibility receipts** · G6 (optional until qualified). **Owners:** query, encoding and governance. **Prerequisites:** F17, F28, F64.
**Implement:** follow [Query and calculation reproducibility receipts](29-query-replay-and-evidence.md) and [advanced work packages](35-advanced-features-work-packages.md).
**Acceptance:** A-66: authorized exact recomputation, sensible verdict on expired or untrusted inputs, scope enforcement.

## F67
[Detailed implementation specification](features/F67.md).
**Durable jobs and compensated workflows** · G6 (optional until qualified). **Owners:** transaction, CDC, security and optional workflow runner. **Prerequisites:** F04, F24, F28, F34.
**Implement:** follow [Durable jobs and compensated workflows](30-durable-workflows-and-sagas.md) and [advanced work packages](35-advanced-features-work-packages.md).
**Acceptance:** A-67: fenced retry with durable receipts, unresolved external outcome stops rather than duplicates.

## F68
[Detailed implementation specification](features/F68.md).
**Temporal, calendar and measurement contexts** · G6 (optional until qualified). **Owners:** types, numeric, catalog and application-owned policies. **Prerequisites:** F08, F14, F40, F61.
**Implement:** follow [Temporal, calendar and measurement contexts](31-temporal-and-measurement-contexts.md) and [advanced work packages](35-advanced-features-work-packages.md).
**Acceptance:** A-68: versioned calendars, correct DST disambiguation, exact unit conversion and unavailable reference refusal.

## F69
[Detailed implementation specification](features/F69.md).
**Incremental exact reports and views** · G6 (optional until qualified). **Owners:** query, model, CDC and qualified storage. **Prerequisites:** F17, F34, F47.
**Implement:** follow [Incremental exact reports and views](32-incremental-exact-views.md) and [advanced work packages](35-advanced-features-work-packages.md).
**Acceptance:** A-69: validate update/retraction against full query, crash-safe frontier, gap/resnapshot and revocation.

## F70
[Detailed implementation specification](features/F70.md).
**Governed sharing and revocable read access** · G6 (optional until qualified). **Owners:** security, governance, client/server and archive adapters. **Prerequisites:** F22, F23, F28, F64.
**Implement:** follow [Governed sharing and revocable read access](33-governed-data-sharing.md) and [advanced work packages](35-advanced-features-work-packages.md).
**Acceptance:** A-70: scoped approved share, live revocation and explicitly documented offline limitations.

## F71
[Detailed implementation specification](features/F71.md).
**Privacy-preserving aggregate releases** · G6 (optional until qualified). **Owners:** governance, query, transaction and independently reviewed mechanism provider. **Prerequisites:** F23, F28, F66, F69.
**Implement:** follow [Privacy-preserving aggregate releases](34-privacy-preserving-aggregates.md) and [advanced work packages](35-advanced-features-work-packages.md).
**Acceptance:** A-71: atomic privacy budget, immutable scoped retry result, synthetic fixtures and independent mathematical review before enable.

## F72
[Detailed implementation specification](features/F72.md).
**Native AI data and semantic retrieval** · G6. **Owners:** model, schema, query and vector index. **Prerequisites:** F42, F43 and F59.
**Implement:** follow [Native AI data and semantic retrieval](37-native-ai-data-and-retrieval.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-72: exact+ANN/hybrid retrieval, versioned model/metadata, no mandatory model runtime, scoped knowledge links.

## F73
[Detailed implementation specification](features/F73.md).
**Temporal relationship, dependency and recursive engine** · G6. **Owners:** catalog, model and query. **Prerequisites:** F39, F40 and F59.
**Implement:** follow [Temporal relationship, dependency and recursive engine](38-temporal-relationships-and-recursion.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-73: bounded recursion, DAG integrity, two-time joins and no unauthorized history leakage.

## F74
[Detailed implementation specification](features/F74.md).
**Specialized adaptive controllers** · G6. **Owners:** adaptive, query, resource and governance. **Prerequisites:** F52, F18, F28; F77 for automated moves.
**Implement:** follow [Specialized adaptive controllers](39-adaptive-systems-control.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-74: workload/anomaly/controller evidence, authorized canary and no guarantee degradation.

## F75
[Detailed implementation specification](features/F75.md).
**Continuous integrity scrub, verified repair and regional DR** · G4/G6. **Owners:** recovery, backup, replication and governance. **Prerequisites:** F19, F21, F29, F30 and F51 for attestations.
**Implement:** follow [Continuous integrity scrub, verified repair and regional DR](40-resilience-scrub-repair-and-dr.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-75: qualified restore/repaired redundant copy only; measure RPO/RTO and reject incomparable evidence.

## F76
[Detailed implementation specification](features/F76.md).
**Pessimistic transactions, closed nesting and deadlock response** · G6. **Owners:** transaction and MVCC. **Prerequisites:** F12, F13, F23 and F33 only for prepared distribution.
**Implement:** follow [Pessimistic transactions, closed nesting and deadlock response](41-locking-nested-transactions-and-audit.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-76: scoped wait-for diagnosis, deterministic abortable victim, parent all-or-none and durable outcome.

## F77
[Detailed implementation specification](features/F77.md).
**Automatic sharding, elasticity and distributed query** · G6. **Owners:** distributed, cluster, governance and query. **Prerequisites:** F29–F33, F59 for cross-model queries and F75.
**Implement:** follow [Automatic sharding, elasticity and distributed query](42-elastic-sharding-and-distributed-query.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-77: bounded automatic policy, complete ranges/fences, coherent frontier or honest refusal.

## F78
[Detailed implementation specification](features/F78.md).
**Geospatial topology and spatial joins** · G6. **Owners:** model, index-spatial and query. **Prerequisites:** F41, F59 and F68.
**Implement:** follow [Geospatial topology and spatial joins](43-geospatial-topology-and-spatial-joins.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-78: exact geometry/CRS, boundary and invalid cases, no hidden geographic conventions.

## F79
[Detailed implementation specification](features/F79.md).
**Mapped, resident, spill and persistent-memory providers** · G6. **Owners:** platform, resource and storage API. **Prerequisites:** F03, F20, F49, F50.
**Implement:** follow [Mapped, resident, spill and persistent-memory providers](44-memory-and-storage-media.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-79: volatile profiles explicit, protected spill, real hardware qualification for durable memory.

## F80
[Detailed implementation specification](features/F80.md).
**Durable event sourcing and digital-twin state** · G6. **Owners:** model, schema, CDC and query. **Prerequisites:** F40, F43, F65, F68, F69.
**Implement:** follow [Durable event sourcing and digital-twin state](45-event-sourcing-and-digital-twins.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-80: versioned event replay, typed observations/history, and no simulated/control side effects.

## F81
[Detailed implementation specification](features/F81.md).
**Ecosystem delivery and deterministic documentation generation** · G6. **Owners:** SDK adapters, protocol, CLI and tooling. **Prerequisites:** F25, F54, F55, F60.
**Implement:** follow [Ecosystem delivery and deterministic documentation generation](46-developer-contracts-and-doc-generation.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-81: reproducible docs and typed binding/runtime assertions for correct advertised capability.

## F82
[Detailed implementation specification](features/F82.md).
**Defensive assurance and foundation gate coverage** · G0–G3+. **Owners:** security, governance, resource and testkit. **Prerequisites:** F01, F02, F08, F11, F21–F23, F53 when extensions enabled, F56.
**Implement:** follow [Defensive assurance and foundation gate coverage](47-security-assurance-and-foundation-gates.md), [checklist audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md).
**Acceptance:** C-82: access/resource denial, reviewed supply-chain/provenance and tested version/upgrade promises.

## F83

**SamuelDB Language and shared frontend conformance.** Open [F83 dossier](features/F83.md), [SDL-0 grammar](106-sdl0-grammar-and-type-rules.md) and [UIR authority](107-sdl-universal-ir-and-authority.md). This supplemental feature preserves all 82 original IDs.

## F84

Multimodal original assets, scoped derived lineage and native reads. See [F84 detailed design](features/F84.md). No prior feature IDs were removed or renumbered.


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This reference-and-navigation is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
