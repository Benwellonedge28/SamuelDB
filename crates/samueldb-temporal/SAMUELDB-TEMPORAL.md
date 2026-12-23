---
document_id: "SDB-DOC-27D04641D5B55A4C53A2"
title: "SamuelDB — Temporal crate design proposal"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "not-started"
component: "samueldb-temporal"
contract_level: 2
design_path: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "existing crate ownership and architectural hierarchy"
dependencies: []
dependency_status: "proposed architecture only; exact dependency edges and source inventory require independent review"
requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-003","REQ-27D04641D5B55A4C53A2-004"]
test_ids: ["TEST-27D04641D5B55A4C53A2-001","TEST-27D04641D5B55A4C53A2-002","TEST-27D04641D5B55A4C53A2-003","TEST-27D04641D5B55A4C53A2-004"]
runtime_evidence: "NotRun"
maturity: "unassessed"
prior_document_sha256: "2693ef7bfd6f6aaff93efbbbdec7f7d2781062ba51ff5acb34ab1650bdbe519b"
paired_requirement_tests: [{"requirement":"REQ-27D04641D5B55A4C53A2-001","test":"TEST-27D04641D5B55A4C53A2-001","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-002","test":"TEST-27D04641D5B55A4C53A2-002","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-003","test":"TEST-27D04641D5B55A4C53A2-003","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-004","test":"TEST-27D04641D5B55A4C53A2-004","status":"NotRun"}]
---

# SamuelDB — Temporal crate design

## MSDS admission and scope

This document is an architectural proposal only. The D0 documentation check verifies document identity, metadata, existing parent references and inventory; it does not certify D4 or activate a crate. Existing temporal type, Model, MVCC, Transaction, Storage, Query, Recovery, Security and Governance authorities remain in their current owners. No Cargo member, dependency edge, source inventory, runtime evidence, or release policy is added by this proposal.

**REQ-27D04641D5B55A4C53A2-001.** Temporal orchestration MUST reuse existing owners rather than duplicate temporal types, version visibility, transaction, storage, security, governance or recovery.

**TEST-27D04641D5B55A4C53A2-001 (NotRun; verifies REQ-27D04641D5B55A4C53A2-001).** Reconcile proposed public interfaces and direct dependency graph against the original owner contracts; detect overlapping ownership or new circular dependencies. See section 5.

**REQ-27D04641D5B55A4C53A2-002.** Recorded, valid and external clock coordinates MUST remain distinct; historical absence MUST NOT be inferred from unavailable retained history.

**TEST-27D04641D5B55A4C53A2-002 (NotRun; verifies REQ-27D04641D5B55A4C53A2-002).** Verify separately pinned historical and wall-clock boundary cases and explicit unavailable-history refusal. See sections 7, 13–14 and 18.

**REQ-27D04641D5B55A4C53A2-003.** Temporal mutation and branch/correction candidates MUST preserve existing transaction authorization, atomic publication, version retention and recoverability.

**TEST-27D04641D5B55A4C53A2-003 (NotRun; verifies REQ-27D04641D5B55A4C53A2-003).** Verify correction across multiple intervals, rejected stale/unauthorized reads, interruption and recovery without lost original versions. See sections 12–20.

**REQ-27D04641D5B55A4C53A2-004.** Every future source role MUST have a colocated implementation contract, validated ownership and reviewed dependency/acceptance obligations before claiming D4.

**TEST-27D04641D5B55A4C53A2-004 (NotRun; verifies REQ-27D04641D5B55A4C53A2-004).** Inventory planned roles against existing contracts, verify stable requirement-to-test traceability and no unsupported readiness claim. See sections 22–25.



Repository: [Benwellonedge28/SamuelDB](https://github.com/Benwellonedge28/SamuelDB?utm_source=chatgpt.com) Verified commit: `d3de7b6c6cfb957e89754830b65f8f7ee61f54c1` Design status: Proposed architectural expansion Implementation language: Native, safe Rust

### 1\. Repository findings

The design is based on the pinned SamuelDB repository inventory (1,863 entries at the reviewed snapshot).

There is currently no standalone `samueldb-temporal` crate in the inspected tree. However, SamuelDB already contains temporal design contracts distributed across its existing architecture.

These include:

* `crates/samueldb-types/src/temporal_context.contract.md`

* `crates/samueldb-model/src/temporal_relationship.contract.md`

* `crates/languages/samueldb-language-api/src/surface/temporal.contract.md`

* `crates/languages/samueldb-sdl/src/parser/temporal.contract.md`

* `docs/implementation/118-sdl-bitemporal-and-clock-boundary.md`

* `docs/implementation/236-p036-bitemporal-mutations.md`

* `docs/implementation/31-temporal-and-measurement-contexts.md`

* `docs/implementation/38-temporal-relationships-and-recursion.md`

* `docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md`

* `tests/integration/temporal_and_spatial_profiles.contract.md`

Following the repository's existing naming convention, the proposed crate should be located at:

```text
SamuelDB/
└── crates/
    └── samueldb-temporal/
```

The crate must expand SamuelDB's temporal capabilities without replacing its existing temporal types, transaction management, storage engines, MVCC, query processing or recovery mechanisms.

### 2\. Reconciliation with existing design contracts

Reading the existing temporal contracts reveals several important architectural decisions that must be preserved.

| Existing contract             | Decision to preserve                                                                    |
| ----------------------------- | --------------------------------------------------------------------------------------- |
| Temporal context              | Typed temporal coordinates, explicit time domains, calendar and timezone rules.         |
| Temporal relationships        | Model-owned relationships and endpoint visibility.                                      |
| Bitemporal and clock boundary | Recorded time, valid time and wall-clock time must remain distinct.                     |
| P036 bitemporal mutations     | Atomic interval correction, supersession and preservation of historical recorded views. |

The existing contracts explicitly prohibit treating commit numbers as globally comparable across independent database histories.

They also distinguish between unavailable history and evidence that a record did not exist.

These requirements remain authoritative.

### SAMUELDB-TEMPORAL-DESIGN.md

### 3\. Purpose

The `samueldb-temporal` crate shall provide reusable, consumer-independent temporal semantics and historical-operation coordination across SamuelDB.

It shall enable SamuelDB to reason about:

* What existed.

* When it existed.

* When it became known.

* When it was applicable.

* How it changed.

* What was subsequently corrected.

* What could have happened under alternative conditions.

* Which historical states remain available and verifiable.

Temporal functionality shall be available to embedded, standalone, distributed, federated, offline and sovereign deployments.

### 4\. Architectural position

Conceptual integration architecture. Connections represent cooperation through approved interfaces, not necessarily direct Cargo dependencies.

The temporal crate must not become a second database engine.

It shall coordinate temporal operations using authoritative capabilities supplied by other crates.

### 5\. Ownership and non-duplication

| Existing crate              | Authority retained by existing crate                    |
| --------------------------- | ------------------------------------------------------- |
| samueldb-core               | Fundamental database contracts and shared primitives    |
| samueldb-types              | Temporal data types, time domains and typed coordinates |
| samueldb-numeric            | Arbitrary-precision arithmetic                          |
| samueldb-model              | Data models, relationships and model constraints        |
| samueldb-transaction        | Transaction lifecycle, commit authority and atomicity   |
| samueldb-mvcc               | Version visibility and snapshot isolation               |
| samueldb-wal                | Write-ahead logging                                     |
| samueldb-storage-api        | Storage interfaces                                      |
| Storage engine crates       | Physical persistence and retrieval                      |
| samueldb-index-api          | Index contracts                                         |
| Index implementation crates | Physical indexing algorithms                            |
| samueldb-query              | Query planning, optimization and execution              |
| samueldb-schema             | Schema definitions and evolution                        |
| samueldb-catalog            | Authoritative database metadata                         |
| samueldb-recovery           | Crash recovery and recovery execution                   |
| samueldb-checkpoint         | Checkpoint lifecycle                                    |
| samueldb-backup             | Backup and restoration mechanisms                       |
| samueldb-archive-format     | Archive representation                                  |
| samueldb-security           | Authorization, cryptography and security enforcement    |
| samueldb-governance         | Retention, erasure and governance policy                |
| samueldb-distributed        | Distributed coordination                                |
| samueldb-replication        | Replication                                             |
| samueldb-sync               | Offline synchronization                                 |
| samueldb-cdc                | Change-data capture                                     |
| samueldb-stream             | Streaming execution                                     |
| samueldb-resource           | Resource allocation and enforcement                     |
| samueldb-encoding           | Canonical encoding primitives                           |
| samueldb-platform           | Platform-specific services                              |
| samueldb-observability      | Metrics, logging and tracing                            |
| Language crates             | Parsing, syntax, diagnostics and language lowering      |

No accounting ledger, double-entry accounting, journal posting, financial balance calculation or `ledger_core` functionality shall be implemented within the temporal crate.

No `ledger_core` crate was identified in the inspected SamuelDB repository tree.

### 6\. Functional capabilities

| ID      | Capability                         |
| ------- | ---------------------------------- |
| TMP-001 | Exact historical commit selection  |
| TMP-002 | Recorded-time reasoning            |
| TMP-003 | Valid-time reasoning               |
| TMP-004 | Bitemporal semantics               |
| TMP-005 | Multitemporal semantics            |
| TMP-006 | Event-time correlation             |
| TMP-007 | Observation-time correlation       |
| TMP-008 | Qualified wall-clock targeting     |
| TMP-009 | Historical interval selection      |
| TMP-010 | Historical snapshot coordination   |
| TMP-011 | Temporal corrections               |
| TMP-012 | Historical retractions             |
| TMP-013 | Supersession reasoning             |
| TMP-014 | Temporal joins                     |
| TMP-015 | Historical relationships           |
| TMP-016 | Temporal constraints               |
| TMP-017 | Timeline management                |
| TMP-018 | Temporal branching                 |
| TMP-019 | Temporal merging                   |
| TMP-020 | Historical comparisons             |
| TMP-021 | Counterfactual simulation          |
| TMP-022 | Future-effective records           |
| TMP-023 | Historical schema binding          |
| TMP-024 | Historical metadata binding        |
| TMP-025 | Historical index qualification     |
| TMP-026 | Transaction replay coordination    |
| TMP-027 | Point-in-time recovery targeting   |
| TMP-028 | Distributed temporal frontiers     |
| TMP-029 | Offline temporal reconciliation    |
| TMP-030 | Historical provenance              |
| TMP-031 | Temporal integrity verification    |
| TMP-032 | Historical retention coordination  |
| TMP-033 | Historical erasure coordination    |
| TMP-034 | Temporal archive discovery         |
| TMP-035 | Cross-model historical consistency |
| TMP-036 | Temporal subscriptions             |
| TMP-037 | Historical reproducibility         |
| TMP-038 | Temporal uncertainty               |
| TMP-039 | Historical coverage verification   |
| TMP-040 | Temporal capability negotiation    |

These are proposed local requirement identifiers, not replacements for existing repository requirement IDs.

### 7\. Temporal dimensions

SamuelDB shall distinguish multiple independently qualified dimensions.

| Dimension           | Meaning                                                 |
| ------------------- | ------------------------------------------------------- |
| Recorded time       | When information became visible in an authority lineage |
| Valid time          | When information applies in the modeled world           |
| Event time          | When an event reportedly occurred                       |
| Observation time    | When an event was observed                              |
| Ingestion time      | When information entered an ingestion boundary          |
| Processing time     | When an operation processed information                 |
| Publication time    | When information became externally available            |
| Effective time      | When a scheduled change takes effect                    |
| Expiration time     | When a declared validity ends                           |
| Logical time        | An ordering coordinate independent of physical clocks   |
| Simulation time     | Time within an explicitly hypothetical environment      |
| Domain-defined time | Additional typed dimensions declared by consumers       |

The temporal crate must reuse the temporal representations supplied by `samueldb-types`.

It must not implement a competing calendar library, numeric representation, timezone database or physical clock.

### 7.1 Arbitrary precision

Temporal coordinates shall support arbitrary precision where supported by the authoritative type system.

Requirements include negative coordinates, extremely distant dates, fractional precision, explicit infinity, uncertainty intervals and custom time domains.

There shall be no arbitrary semantic maximum year, timestamp precision, number of temporal dimensions or historical duration.

Physical resource limitations remain enforceable.

### 8\. Bitemporal architecture

Bitemporal operations shall combine recorded time and valid time independently.

### Interactive bitemporal example

A value originally recorded as 100 is later corrected to 150 for the interval \[3,5).Recorded frontier

Commit 10Commit 20

Valid-time coordinate

### 4

Value visible at selected coordinates

### 150

The original recorded view remains unchanged after correction.

A correction shall produce a new transaction proposal containing the necessary interval splits and supersession references. The transaction crate shall execute and publish that proposal atomically.

### 9\. Complete proposed directory structure

The following tree defines the target implementation layout. It is an expansion proposal, not a claim that these files already exist.

Every proposed Rust source file shall have its corresponding `.contract.md` file alongside it, following SamuelDB's existing convention.

### 9.1 Crate root

```text
crates/samueldb-temporal/
├── Cargo.toml
├── Cargo.toml.contract.md
├── README.md
├── SAMUELDB-TEMPORAL-DESIGN.md
├── TEMPORAL-CONTRACT.md
├── TEMPORAL-REQUIREMENTS.md
├── TEMPORAL-INVARIANTS.md
├── TEMPORAL-DEPENDENCIES.md
├── TEMPORAL-TRACEABILITY.md
├── TEMPORAL-IMPLEMENTATION-PLAN.md
├── src/
├── tests/
├── benches/
└── fixtures/
```

### 9.2 Public interface and authority boundaries

```text
src/
├── lib.rs
├── prelude.rs
├── api/
│   ├── mod.rs
│   ├── request.rs
│   ├── response.rs
│   ├── context.rs
│   ├── capability.rs
│   ├── operation.rs
│   └── evidence.rs
├── boundary/
│   ├── mod.rs
│   ├── types.rs
│   ├── model.rs
│   ├── transaction.rs
│   ├── visibility.rs
│   ├── storage.rs
│   ├── catalog.rs
│   ├── query.rs
│   ├── governance.rs
│   ├── security.rs
│   ├── recovery.rs
│   ├── distributed.rs
│   └── resource.rs
└── capability/
    ├── mod.rs
    ├── profile.rs
    ├── negotiation.rs
    ├── qualification.rs
    └── availability.rs
```

Boundary modules shall express temporal-specific requirements of existing authorities. They shall not recreate their interfaces unnecessarily.

### 9.3 Temporal dimensions and chronology

```text
src/
├── dimensions/
│   ├── mod.rs
│   ├── descriptor.rs
│   ├── recorded.rs
│   ├── valid.rs
│   ├── event.rs
│   ├── observation.rs
│   ├── effective.rs
│   ├── simulation.rs
│   ├── custom.rs
│   └── alignment.rs
├── chronology/
│   ├── mod.rs
│   ├── ordering.rs
│   ├── comparability.rs
│   ├── partial_order.rs
│   ├── causal_relation.rs
│   └── lineage_scope.rs
├── clock_mapping/
│   ├── mod.rs
│   ├── qualification.rs
│   ├── commit_mapping.rs
│   ├── selection_policy.rs
│   ├── uncertainty.rs
│   ├── discontinuity.rs
│   └── coverage.rs
└── interval/
    ├── mod.rs
    ├── semantics.rs
    ├── containment.rs
    ├── overlap.rs
    ├── intersection.rs
    ├── partition.rs
    ├── adjacency.rs
    └── normalization.rs
```

The interval modules own temporal-operation semantics not already owned by the types or model crates. Existing interval primitives must be reused.

### 9.4 Historical selection

```text
src/
├── selection/
│   ├── mod.rs
│   ├── selector.rs
│   ├── exact_commit.rs
│   ├── recorded_through.rs
│   ├── valid_at.rs
│   ├── time_range.rs
│   ├── wall_time.rs
│   ├── relative_time.rs
│   ├── named_snapshot.rs
│   └── resolution/
│       ├── mod.rs
│       ├── scope.rs
│       ├── ambiguity.rs
│       ├── frontier.rs
│       └── evidence.rs
├── history/
│   ├── mod.rs
│   ├── request.rs
│   ├── coverage.rs
│   ├── availability.rs
│   ├── discontinuity.rs
│   ├── version_range.rs
│   ├── supersession.rs
│   ├── change_sequence.rs
│   └── pagination.rs
└── snapshot/
    ├── mod.rs
    ├── descriptor.rs
    ├── qualification.rs
    ├── coherent_scope.rs
    ├── lease_binding.rs
    ├── dependency_binding.rs
    └── release.rs
```

Snapshot modules shall consume authoritative MVCC snapshot handles rather than implement another snapshot manager.

### 9.5 Bitemporal and multitemporal operations

```text
src/
├── bitemporal/
│   ├── mod.rs
│   ├── context.rs
│   ├── selection.rs
│   ├── predicate.rs
│   ├── correction/
│   │   ├── mod.rs
│   │   ├── request.rs
│   │   ├── partition_plan.rs
│   │   ├── supersession_plan.rs
│   │   ├── retraction_plan.rs
│   │   ├── validation.rs
│   │   └── transaction_proposal.rs
│   └── consistency/
│       ├── mod.rs
│       ├── overlap_policy.rs
│       ├── frontier_binding.rs
│       └── revision_check.rs
└── multitemporal/
    ├── mod.rs
    ├── dimension_set.rs
    ├── coordinate_binding.rs
    ├── predicate.rs
    ├── projection.rs
    ├── alignment.rs
    ├── intersection.rs
    └── validation.rs
```

Correction plans are declarative. The temporal crate cannot allocate authoritative commit positions or publish mutations independently.

### 9.6 Timelines, branching and merging

```text
src/
├── timeline/
│   ├── mod.rs
│   ├── descriptor.rs
│   ├── lineage.rs
│   ├── ancestry.rs
│   ├── relationship.rs
│   ├── lifecycle.rs
│   ├── isolation.rs
│   └── reference.rs
├── branching/
│   ├── mod.rs
│   ├── request.rs
│   ├── base_selection.rs
│   ├── fork_plan.rs
│   ├── dependency_capture.rs
│   ├── isolation_plan.rs
│   └── qualification.rs
├── merging/
│   ├── mod.rs
│   ├── request.rs
│   ├── common_ancestor.rs
│   ├── three_way/
│   │   ├── mod.rs
│   │   ├── base.rs
│   │   ├── source.rs
│   │   ├── target.rs
│   │   └── comparison.rs
│   ├── conflict/
│   │   ├── mod.rs
│   │   ├── classification.rs
│   │   ├── interval_conflict.rs
│   │   ├── schema_conflict.rs
│   │   ├── deletion_conflict.rs
│   │   └── resolution_request.rs
│   ├── merge_plan.rs
│   ├── preconditions.rs
│   ├── transaction_proposal.rs
│   └── merge_evidence.rs
└── comparison/
    ├── mod.rs
    ├── request.rs
    ├── state_difference.rs
    ├── interval_difference.rs
    ├── lineage_difference.rs
    ├── semantic_difference.rs
    └── result.rs
```

Timeline metadata persistence belongs to the catalog authority. Physical branching and structural sharing belong to storage engines.

Temporal merging shall not silently resolve model-specific conflicts.

### 9.7 Simulation and future-effective information

```text
src/
├── simulation/
│   ├── mod.rs
│   ├── scenario.rs
│   ├── assumptions.rs
│   ├── base_state.rs
│   ├── virtual_time.rs
│   ├── scenario_branch.rs
│   ├── hypothetical_change.rs
│   ├── reproducibility.rs
│   ├── result_classification.rs
│   └── promotion_proposal.rs
└── future/
    ├── mod.rs
    ├── effective_interval.rs
    ├── scheduled_fact.rs
    ├── future_selection.rs
    ├── cancellation_semantics.rs
    └── activation_evidence.rs
```

Simulation must not execute external side effects. Scheduling execution, numerical forecasting and domain-specific calculations remain outside the temporal crate.

### 9.8 Query semantics

```text
src/
├── query_semantics/
│   ├── mod.rs
│   ├── temporal_context.rs
│   ├── predicate_descriptor.rs
│   ├── historical_scope.rs
│   ├── axis_alignment.rs
│   ├── join/
│   │   ├── mod.rs
│   │   ├── as_of.rs
│   │   ├── overlap.rs
│   │   ├── containment.rs
│   │   ├── intersection.rs
│   │   └── coherence.rs
│   ├── aggregation/
│   │   ├── mod.rs
│   │   ├── window_semantics.rs
│   │   ├── duration_weighting.rs
│   │   └── boundary_rules.rs
│   └── result/
│       ├── mod.rs
│       ├── historical_metadata.rs
│       ├── completeness.rs
│       └── reproducibility.rs
└── constraints/
    ├── mod.rs
    ├── temporal_uniqueness.rs
    ├── non_overlap.rs
    ├── continuity.rs
    ├── temporal_reference.rs
    ├── validity_policy.rs
    └── validation_request.rs
```

These modules define semantics and requirements for query and model authorities. They do not execute general queries, aggregation algorithms or model constraints independently.

### 9.9 Historical schema and index coordination

```text
src/
├── schema_binding/
│   ├── mod.rs
│   ├── historical_descriptor.rs
│   ├── version_selection.rs
│   ├── interpretation.rs
│   ├── compatibility.rs
│   └── migration_boundary.rs
├── metadata_binding/
│   ├── mod.rs
│   ├── catalog_frontier.rs
│   ├── dependency_version.rs
│   └── historical_context.rs
└── index_requirements/
    ├── mod.rs
    ├── historical_coverage.rs
    ├── interval_capability.rs
    ├── version_qualification.rs
    ├── completeness.rs
    └── fallback_requirement.rs
```

An index must never grant visibility that the transaction and MVCC authorities have not established.

### 9.10 Recovery and replay

```text
src/
├── recovery_target/
│   ├── mod.rs
│   ├── request.rs
│   ├── target_resolution.rs
│   ├── consistency_requirement.rs
│   ├── dependency_coverage.rs
│   ├── restore_proposal.rs
│   └── qualification.rs
└── replay/
    ├── mod.rs
    ├── request.rs
    ├── range.rs
    ├── ordering_requirement.rs
    ├── dependency_manifest.rs
    ├── reproducibility.rs
    └── result_verification.rs
```

Actual WAL replay, recovery execution and backup restoration remain the responsibilities of their existing crates.

### 9.11 Distributed and offline temporal coordination

```text
src/
├── distributed/
│   ├── mod.rs
│   ├── frontier/
│   │   ├── mod.rs
│   │   ├── descriptor.rs
│   │   ├── coherence.rs
│   │   ├── coverage.rs
│   │   └── qualification.rs
│   ├── causal_context.rs
│   ├── clock_uncertainty.rs
│   ├── partition_semantics.rs
│   ├── cross_shard_scope.rs
│   └── federation_scope.rs
└── offline/
    ├── mod.rs
    ├── local_lineage.rs
    ├── disconnected_history.rs
    ├── reconciliation_plan.rs
    ├── concurrent_history.rs
    ├── conflict_evidence.rs
    └── authority_transition.rs
```

No consensus algorithm, replication protocol, network transport or synchronization engine shall be duplicated.

### 9.12 Retention, erasure and historical archives

```text
src/
├── retention/
│   ├── mod.rs
│   ├── history_requirement.rs
│   ├── retention_binding.rs
│   ├── protected_frontier.rs
│   ├── legal_hold_binding.rs
│   ├── dependency_analysis.rs
│   └── release_proposal.rs
├── erasure/
│   ├── mod.rs
│   ├── historical_scope.rs
│   ├── branch_impact.rs
│   ├── reconstruction_prevention.rs
│   ├── evidence_boundary.rs
│   └── availability_update.rs
└── archive/
    ├── mod.rs
    ├── historical_locator.rs
    ├── coverage_manifest.rs
    ├── retrieval_requirement.rs
    ├── compatibility.rs
    └── qualification.rs
```

Governance determines whether historical information may be retained or erased. Storage and archive authorities execute the approved operations.

### 9.13 Evidence, provenance and verification

```text
src/
├── provenance/
│   ├── mod.rs
│   ├── historical_origin.rs
│   ├── lineage_reference.rs
│   ├── correction_reference.rs
│   ├── branch_reference.rs
│   ├── merge_reference.rs
│   └── dependency_reference.rs
├── verification/
│   ├── mod.rs
│   ├── history_coverage.rs
│   ├── frontier_evidence.rs
│   ├── lineage_integrity.rs
│   ├── interval_consistency.rs
│   ├── proof_requirement.rs
│   └── verification_result.rs
└── subscription/
    ├── mod.rs
    ├── temporal_filter.rs
    ├── historical_start.rs
    ├── correction_semantics.rs
    ├── frontier_progress.rs
    └── resume_context.rs
```

Cryptographic proof construction shall use existing authoritative security and storage facilities.

### 9.14 Operational support

```text
src/
├── policy_binding/
│   ├── mod.rs
│   ├── historical_access.rs
│   ├── branch_access.rs
│   ├── simulation_access.rs
│   └── policy_epoch.rs
├── resource/
│   ├── mod.rs
│   ├── work_estimate.rs
│   ├── budget_binding.rs
│   ├── cancellation.rs
│   └── continuation.rs
├── serialization/
│   ├── mod.rs
│   ├── descriptor.rs
│   ├── canonical_mapping.rs
│   ├── version.rs
│   └── compatibility.rs
├── diagnostics/
│   ├── mod.rs
│   ├── operation_context.rs
│   ├── refusal_reason.rs
│   └── evidence_summary.rs
└── error.rs
```

These modules adapt temporal operations to shared resource, encoding, error and observability authorities.

### 9.15 Testing and verification structure

```text
tests/
├── historical_selection.rs
├── temporal_dimensions.rs
├── bitemporal_correction.rs
├── bitemporal_retraction.rs
├── multitemporal_selection.rs
├── interval_boundaries.rs
├── temporal_join_semantics.rs
├── timeline_lineage.rs
├── branch_isolation.rs
├── merge_conflicts.rs
├── simulation_isolation.rs
├── future_effective.rs
├── historical_schema.rs
├── historical_coverage.rs
├── distributed_frontier.rs
├── offline_reconciliation.rs
├── retention_boundary.rs
├── erasure_boundary.rs
├── authorization_boundary.rs
├── deterministic_replay.rs
├── serialization_compatibility.rs
├── resource_exhaustion.rs
└── property/
    ├── interval_algebra.rs
    ├── lineage_ordering.rs
    ├── correction_preservation.rs
    └── merge_determinism.rs

benches/
├── historical_selection.rs
├── interval_operations.rs
├── timeline_comparison.rs
├── correction_planning.rs
└── frontier_qualification.rs

fixtures/
├── intervals/
├── bitemporal/
├── multitemporal/
├── timelines/
├── clock_mapping/
├── distributed/
├── erasure/
└── compatibility/
```

Shared test infrastructure must be obtained from `samueldb-testkit`.

### 10\. Logical data contracts

| Proposed contract      | Responsibility                                     |
| ---------------------- | -------------------------------------------------- |
| TemporalSelector       | Describes the requested historical coordinates     |
| TemporalScope          | Binds database, lineage, model and authority scope |
| TemporalAxisSet        | References qualified temporal dimensions           |
| HistoricalReadRequest  | Requests an authorized historical view             |
| HistoricalReadEvidence | Describes the resolved view and coverage           |
| TemporalCorrectionPlan | Describes interval corrections                     |
| TemporalRetractionPlan | Describes historical retractions                   |
| TimelineDescriptor     | Describes a logical timeline                       |
| BranchProposal         | Requests creation of an isolated branch            |
| MergeProposal          | Describes a proposed timeline merge                |
| TemporalConflict       | Describes an unresolved conflict                   |
| TemporalCoverage       | Identifies available and unavailable history       |
| RecoveryTarget         | Identifies a qualified restoration target          |
| SimulationContext      | Binds hypothetical assumptions and history         |
| TemporalContinuation   | Supports resumable historical operations           |

These are proposed temporal-specific descriptors. Shared identifiers, coordinates, transaction handles and data values shall use existing authoritative types.

### 11\. Public interfaces

The following are conceptual interface names, not implemented Rust APIs.

| Operation                     | Output                               |
| ----------------------------- | ------------------------------------ |
| resolve_selector              | Qualified historical coordinate      |
| qualify_history               | Historical coverage evidence         |
| prepare_historical_read       | Authorized read requirements         |
| prepare_correction            | Atomic correction proposal           |
| prepare_retraction            | Atomic retraction proposal           |
| prepare_branch                | Branch creation proposal             |
| compare_timelines             | Historical difference descriptor     |
| prepare_merge                 | Merge proposal or conflict report    |
| prepare_simulation            | Isolated simulation context          |
| resolve_recovery_target       | Qualified recovery target            |
| verify_temporal_evidence      | Verification result                  |
| prepare_temporal_subscription | Historical subscription requirements |

Operations must be explicitly fallible and resource-aware.

### 12\. Universal multi-model integration

| Model        | Temporal integration                                 |
| ------------ | ---------------------------------------------------- |
| Relational   | Historical row visibility                            |
| Document     | Historical document versions                         |
| Graph        | Historical vertices, edges and relationship validity |
| Key-value    | Historical key states                                |
| Spatial      | Historical geometry and spatial relationships        |
| Vector       | Historical embeddings and index qualification        |
| Time-series  | Original and corrected observations                  |
| Tensor       | Historical tensor descriptors and values             |
| Multimedia   | Historical media references and metadata             |
| Hierarchical | Historical parent-child relationships                |
| Composite    | Coherent historical views across models              |

The temporal crate must not hardcode these models into its core operation algorithms. Model-specific behavior shall be supplied through qualified capabilities.

### 13\. Temporal operation lifecycle

1

Receive typed temporal request

2

Validate authority, scope and capability

3

Resolve temporal coordinates

4

Verify historical coverage

5

Bind current authorization and resource grants

6

Prepare operation using authoritative providers

7

Execute through the responsible engine

8

Return result with temporal evidence

If any required evidence or authority is unavailable, the operation must refuse rather than silently substitute another historical state.

### 14\. Invariants

| ID      | Mandatory invariant                                                          |
| ------- | ---------------------------------------------------------------------------- |
| INV-T01 | Historical recorded views cannot be silently rewritten.                      |
| INV-T02 | Valid time cannot allocate recorded commit coordinates.                      |
| INV-T03 | Independent lineages cannot be compared without qualification.               |
| INV-T04 | Historical reads cannot expose uncommitted data.                             |
| INV-T05 | Historical corrections must be atomic.                                       |
| INV-T06 | Interval endpoint semantics must be explicit.                                |
| INV-T07 | Unavailable history is not equivalent to absent data.                        |
| INV-T08 | Current authorization governs historical access.                             |
| INV-T09 | Simulated changes cannot mutate production state.                            |
| INV-T10 | Merges must preserve authoritative conflict evidence.                        |
| INV-T11 | Derived indexes cannot establish independent visibility.                     |
| INV-T12 | Historical schema interpretation must be version-qualified.                  |
| INV-T13 | Clock ambiguity cannot be silently resolved.                                 |
| INV-T14 | Resource exhaustion cannot cause partial publication.                        |
| INV-T15 | Lawfully erased information cannot be reconstructed through temporal access. |
| INV-T16 | Distributed historical reads must establish coherent frontiers.              |
| INV-T17 | No temporal operation may bypass an existing authoritative crate.            |

### 15\. Native concurrency

Concurrency shall be supported natively throughout the temporal architecture.

Independent historical reads, interval evaluations, comparison partitions, evidence checks and simulation branches may execute concurrently.

However, the crate must delegate authoritative mutation serialization, snapshot pinning, distributed coordination and resource scheduling to their respective owners.

Concurrent operations must preserve:

* Deterministic result semantics.

* Cancellation safety.

* Bounded physical resource consumption.

* Snapshot coherence.

* Atomic correction publication.

* Conflict detection.

* Backpressure.

* Safe resumability.

No independent temporal transaction manager shall be introduced.

### 16\. Scalability

The temporal architecture shall support deployment from embedded devices to globally distributed databases.

There shall be no arbitrary hardcoded semantic limit on:

* Number of timelines or branches.

* Historical duration.

* Number of retained versions.

* Number of temporal dimensions.

* Temporal precision.

* Number of corrections.

* Number of participating nodes.

* Historical query result size.

Actual execution shall remain subject to available resources, approved policies and provider capabilities.

Large operations must support incremental processing, streaming results, pagination, continuation tokens and cancellation.

Storage compression, deduplication and structural sharing must be provided by existing storage authorities.

### 17\. Security and privacy

Temporal access shall be treated as a privileged data operation.

A historical snapshot must not restore obsolete permissions, revoked credentials or expired authorization grants.

Historical data access must be evaluated against current authorization and governance requirements.

Branching, merging, historical exports, replay and simulation promotion shall require independently qualified permissions.

Retention and erasure must cover all relevant historical versions, branches, archives and derived representations.

### 18\. Error architecture

Proposed temporal-specific error classifications include:

| Error                        | Meaning                                              |
| ---------------------------- | ---------------------------------------------------- |
| HistoryUnavailable           | Required history cannot be retrieved                 |
| HistoryIncomplete            | Historical coverage is insufficient                  |
| AmbiguousTime                | Temporal coordinate cannot be resolved uniquely      |
| UnsupportedTimeDomain        | Requested time domain is unsupported                 |
| IncomparableLineage          | Historical coordinates cannot be compared            |
| InvalidInterval              | Interval violates declared semantics                 |
| StaleRevision                | Correction targets outdated recorded evidence        |
| TemporalConflict             | Concurrent or incompatible temporal changes          |
| SnapshotExpired              | Required snapshot lease is unavailable               |
| IncoherentFrontier           | Distributed historical state is inconsistent         |
| HistoricalSchemaUnavailable  | Required historical interpretation is unavailable    |
| PolicyDenied                 | Current authorization refuses the operation          |
| ErasedHistory                | Historical information has been lawfully erased      |
| SimulationIsolationViolation | Hypothetical operation attempts unauthorized effects |
| ResourceExhausted            | Physical resource grant is insufficient              |

These classifications must be reconciled with `samueldb-error`, not implemented as an unrelated global error system.

Security-sensitive errors must avoid revealing the existence of inaccessible records.

### 19\. Serialization and compatibility

Temporal descriptors shall use SamuelDB's authoritative encoding facilities.

Serialization shall preserve:

* Exact temporal precision.

* Qualified time domains.

* Explicit interval endpoints.

* Lineage identity.

* Historical schema references.

* Evidence references.

* Format versions.

* Deterministic ordering.

* Unknown-field compatibility rules.

Unsupported semantic versions must be explicitly refused where safe interpretation is impossible.

### 20\. Testing strategy

| Test category         | Acceptance requirement                                     |
| --------------------- | ---------------------------------------------------------- |
| Unit testing          | Verify each temporal operation's semantics                 |
| Property testing      | Verify interval and lineage invariants                     |
| Concurrency testing   | Detect overlapping correction races                        |
| Integration testing   | Verify cooperation with authoritative crates               |
| Fault injection       | Verify interrupted operations do not publish partial state |
| Security testing      | Prevent historical authorization bypass                    |
| Privacy testing       | Prevent reconstruction of erased history                   |
| Distributed testing   | Verify coherent historical frontiers                       |
| Compatibility testing | Preserve historical interpretation across upgrades         |
| Fuzz testing          | Reject malformed temporal descriptors safely               |
| Performance testing   | Measure historical selection and comparison costs          |
| Formal verification   | Model correction, visibility and lineage invariants        |

All implementation shall follow SamuelDB's safe-Rust requirements, including its restrictions on unsafe dependencies and hidden native linkage.

### 21\. Implementation roadmap

Phase 0

Architectural reconciliation

Approve ownership, dependency direction, requirements and existing contract integration.

Phase 1

Foundational temporal semantics

Exact commit selection, qualified dimensions, interval semantics and historical coverage.

Phase 2

Bitemporal operations

Recorded and valid-time selection, correction proposals and retractions.

Phase 3

Universal historical queries

Cross-model semantics, historical schemas, joins and index qualification.

Phase 4

Timeline operations

Branching, comparison, ancestry and merge proposals.

Phase 5

Distributed temporal operations

Coherent frontiers, offline history and reconciliation.

Phase 6

Simulation and advanced capabilities

Multitemporal operations, hypothetical scenarios and future-effective records.

Phase 7

Production qualification

Security, recovery, performance, compatibility and formal evidence.

Exact commit-based historical operations should precede wall-clock time travel. This preserves the existing SDL-T1 boundary.

### 22. Per-file design contracts and applicable coverage

Every implementation file shall have a corresponding design contract in its own implementation directory.

For example:

```text
src/bitemporal/correction/
├── partition_plan.rs
└── partition_plan.contract.md
```

The following are applicable coverage topics, not a fixed heading count or a maximum. Each contract MUST address the obligations relevant to that component and may add or reorganize topics as needed. Inapplicability must be explained; generic placeholders do not establish readiness:

```text
1. Metadata
2. Purpose
3. Ownership
4. Does not own
5. Requirements
6. Invariants
7. Dependencies
8. Data model
9. Interfaces
10. Behaviour
11. Integration
12. Concurrency
13. Scalability
14. Determinism
15. Resource safety
16. Security
17. Errors
18. Recovery
19. Serialization
20. Compatibility
21. Observability
22. Testing
23. Traceability
24. Completion criteria
```

Integration shall explicitly identify:

```text
Producer
   ↓
This module
   ↓
Consumer
```

No contract shall be considered implementation-ready solely because it contains headings.

### 23\. Implementation readiness criteria

### D4 readiness checklist

0/11

Existing temporal contracts fully reconciled

Crate ownership approved

Dependency graph verified as acyclic

Shared types and interfaces reconciled

All per-file contracts completed

Requirements mapped to test obligations

Concurrency and resource contracts approved

Security and erasure semantics approved

Historical compatibility contracts approved

Workspace and CI integration approved

D4 design evidence independently reviewed

### 24\. Final architectural decision

SamuelDB should introduce `samueldb-temporal` as a universal temporal semantics and historical-operation coordination crate.

It should be:

* Native Rust.

* Consumer-independent.

* Model-independent.

* Storage-engine-independent.

* Language-independent.

* Arbitrary-precision compatible.

* Offline-first compatible.

* Distributed-ready.

* Deterministic.

* Sovereign.

* Free from arbitrary semantic limits.

Its purpose is to make time a fundamental dimension of SamuelDB while preserving the authority and independence of every existing crate.

### 25\. Verification status

| Activity                                          | Status        |
| ------------------------------------------------- | ------------- |
| Actual repository accessed                        | Verified      |
| Repository commit pinned                          | Verified      |
| Repository directory inventory inspected          | Verified      |
| Existing standalone temporal crate                | Not found     |
| Existing temporal contract excerpts inspected     | Completed     |
| Existing ownership boundaries identified          | Preliminary   |
| Expanded temporal architecture                    | Drafted       |
| Complete reconciliation of every related contract | Pending       |
| Individual file design contracts                  | Pending       |
| Cargo dependency graph verification               | Pending       |
| D4 certification                                  | Pending       |
| Repository modification                           | Draft design document only; implementation not performed |

The proposed directory structure is a new architectural expansion based on the repository inventory and relevant contract excerpts. Complete reconciliation at individual owner, interface and file level still requires verification.

