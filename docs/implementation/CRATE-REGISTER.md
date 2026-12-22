---
document_id: "SDB-DOC-A98EFA48A33A30F526FD"
title: "Crate authority register"
document_type: "reference-and-navigation"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/CRATE-REGISTER"
contract_level: null
design_path: "docs/implementation/CRATE-REGISTER.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "4492359ea0863f625f6f662b70e8c75e492fcc51d926943211e1c400cb5f82a7"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a13901d90fc3af57710441dbae6b5041aa397ae25150fc5d08127d9ec00662cc"
coverage_review: {"role":"reference-and-navigation","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Crate authority register

**Revision 023:** [language-api](crates/language-api.md) and [sdl](crates/sdl.md) add two candidate crates under `crates/languages/`. The original 49 plus the two Revision 016 candidates are retained. The query crate may consume language-api, never the SDL frontend.

**Revision 016:** two candidate crates supplement the 49 original designs: [composition](crates/composition.md) and [archive-format](crates/archive-format.md). Both are planned, not workspace members. See the [workspace expansion overlay](81-workspace-expansion-overlay.md) for files and adoption edges.

**Revision 009:** [Safe Rust policy](52-safe-rust-and-contract-governance.md) · [531 Rust source/contract pairs](RUST-CONTRACT-INDEX.md) · [policy reconciliation](54-safe-rust-policy-reconciliation.md). This is design only; source files remain unimplemented.


All 49 original planned crates. These are ownership-specific design documents, not instructions to create stubs. Direct edges are candidate allowed internal dependencies, not a command to use all of them; do not add reverse edges to bypass a contract. Test targets can consume testkit; production crates must not. Core uses injected implementation ports so it does not depend on concrete engine implementations, while composition lives above core.

| Crate | Public contracts | Files |
|---|---|---|
| [error](crates/error.md) | Result,ErrorClass,RetryAdvice,SafeDetail | 8 |
| [resource](crates/resource.md) | Grant,Reservation,Scope,WorkUnits | 10 |
| [registry](crates/registry.md) | FeatureId,ProviderDescriptor,InstallPlan,NegotiatedCapabilities | 9 |
| [core](crates/core.md) | DatabaseId,SnapshotId,OpenContext,EnginePort,DatabaseHandle | 12 |
| [platform](crates/platform.md) | HostCapabilities,StorageHost,Clock,EntropySource,Scheduler | 10 |
| [config](crates/config.md) | EffectiveProfile,HostLimits,ConfigEpoch,Overrides | 7 |
| [numeric](crates/numeric.md) | BigInt,BigDecimal,BigRational,NumericContext,Exactness | 21 |
| [types](crates/types.md) | TypeId,Value,TypeDescriptor,ComparatorId,FieldId | 15 |
| [encoding](crates/encoding.md) | CvFrame,PhysicalFrame,FormatVersion,Encoder,Decoder | 12 |
| [schema](crates/schema.md) | SchemaVersion,FieldDescriptor,Constraint,CompatibilityDelta | 11 |
| [catalog](crates/catalog.md) | CatalogSnapshot,ObjectDescriptor,CatalogDelta,SchemaEpoch | 11 |
| [model](crates/model.md) | ModelDescriptor,LogicalMutation,ModelOp,ModelPredicate | 49 |
| [storage-api](crates/storage-api.md) | StorePort,WriterFence,ReadRange,StagedObject,ProviderBarrier | 10 |
| [storage-memory](crates/storage-memory.md) | MemoryStore,GenerationMap,SnapshotBlob | 5 |
| [security](crates/security.md) | PrincipalContext,AuthorizationDecision,KeyCustodian,AuthenticatedEnvelope | 13 |
| [storage-native](crates/storage-native.md) | NativeStore,ManifestDescriptor,Segment,ChunkRef | 12 |
| [storage-lsm](crates/storage-lsm.md) | LsmProvider,SortedRun,CompactionPlan,RunManifest | 8 |
| [storage-btree](crates/storage-btree.md) | PageTree,PageId,PageRoot,RangeCursor | 7 |
| [storage-columnar](crates/storage-columnar.md) | StripeDescriptor,ColumnBatch,ValidityMap,ProjectionFrontier | 7 |
| [index-api](crates/index-api.md) | IndexPort,IndexDescriptor,ShadowBuild,ActiveIndex | 8 |
| [index-hash](crates/index-hash.md) | EqualityIndex,BucketDigest,CandidateSet | 2 |
| [index-btree](crates/index-btree.md) | RangeIndex,OrderedEntry,RangeBounds,Cursor | 2 |
| [index-inverted](crates/index-inverted.md) | AnalyzerVersion,TermPosting,Position,TextCandidate | 2 |
| [index-vector](crates/index-vector.md) | MetricId,VectorDescriptor,SearchMode,Neighbor | 2 |
| [index-spatial](crates/index-spatial.md) | CrsId,GeometryBounds,SpatialCandidate | 2 |
| [wal](crates/wal.md) | WalWriter,WalRecord,WalPosition,DurableBarrier | 10 |
| [mvcc](crates/mvcc.md) | Version,Snapshot,ReadDependency,RetentionFloor | 9 |
| [transaction](crates/transaction.md) | Transaction,CommitCoordinator,CommitReceipt,OutcomeLookup | 13 |
| [checkpoint](crates/checkpoint.md) | CheckpointPlan,SnapshotRoot,Watermark,ReclaimDecision | 6 |
| [recovery](crates/recovery.md) | RecoveryPlan,VerifiedPrefix,ReplayOutcome,QuarantineReason | 8 |
| [query](crates/query.md) | Ast,BoundQuery,TypedIr,PhysicalPlan,RowStream | 35 |
| [protocol](crates/protocol.md) | WireHeader,Handshake,Request,ServerFrame,EncodedStatus | 9 |
| [server](crates/server.md) | ServiceState,Session,RequestRouter,Health,DrainCommand | 10 |
| [client](crates/client.md) | ClientSession,RetryPolicy,ScopedCursor,StreamReader | 7 |
| [backup](crates/backup.md) | BackupJob,ArchiveManifest,RetentionPin,RestoreVerification | 9 |
| [cluster](crates/cluster.md) | GroupId,NodeDescriptor,MembershipConfig,PeerIdentity | 9 |
| [replication](crates/replication.md) | Term,LogIndex,ReplicaState,AppendEntries,InstallSnapshot | 8 |
| [distributed](crates/distributed.md) | ShardMap,RoutingEpoch,MovePlan,CoordinatorRecord | 10 |
| [stream](crates/stream.md) | StreamId,CreditGrant,StreamBatch,TerminalStatus | 7 |
| [cdc](crates/cdc.md) | Subscription,ScopedCursor,ChangeEnvelope,SnapshotFrontier | 6 |
| [sync](crates/sync.md) | DeviceIncarnation,OfflineOperation,Conflict,Disposition | 9 |
| [observability](crates/observability.md) | TraceId,RedactionPolicy,MetricKey,DiagnosticSnapshot | 8 |
| [governance](crates/governance.md) | Classification,RetentionRule,ResidencyRule,AuditAnchor,Hold | 8 |
| [adaptive](crates/adaptive.md) | WorkloadWindow,Recommendation,CanaryPlan,RollbackMarker | 15 |
| [extension-api](crates/extension-api.md) | ExtensionManifest,HostCapability,PluginState,FuelBudget | 9 |
| [ingestion](crates/ingestion.md) | SourceManifest,StageBatch,RejectedRecord,LineageLink | 7 |
| [migration](crates/migration.md) | MigrationPlan,SchemaMap,CutoverState,ReconciliationReport | 8 |
| [cli](crates/cli.md) | Command,TypedExit,Preview,OperationReceipt | 14 |
| [testkit](crates/testkit.md) | Seed,Schedule,Oracle,FaultPoint,FixtureReport | 9 |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This reference-and-navigation is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
