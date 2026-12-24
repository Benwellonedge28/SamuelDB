---
document_id: "SDB-DOC-27D04641D5B55A4C53A2"
title: "SamuelDB — Temporal crate design proposal"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 240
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
requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-003","REQ-27D04641D5B55A4C53A2-004","REQ-27D04641D5B55A4C53A2-R230-01","REQ-27D04641D5B55A4C53A2-R230-02","REQ-27D04641D5B55A4C53A2-R230-03","REQ-27D04641D5B55A4C53A2-R230-04","REQ-27D04641D5B55A4C53A2-R239-01","REQ-27D04641D5B55A4C53A2-R239-02","REQ-27D04641D5B55A4C53A2-R239-03","REQ-27D04641D5B55A4C53A2-R240-01","REQ-27D04641D5B55A4C53A2-R240-02","REQ-27D04641D5B55A4C53A2-R240-03","REQ-27D04641D5B55A4C53A2-R240-04","REQ-27D04641D5B55A4C53A2-R240-05"]
test_ids: ["TEST-27D04641D5B55A4C53A2-001","TEST-27D04641D5B55A4C53A2-002","TEST-27D04641D5B55A4C53A2-003","TEST-27D04641D5B55A4C53A2-004","TEST-27D04641D5B55A4C53A2-R230-01","TEST-27D04641D5B55A4C53A2-R230-02","TEST-27D04641D5B55A4C53A2-R230-03","TEST-27D04641D5B55A4C53A2-R230-04","TEST-27D04641D5B55A4C53A2-R239-01","TEST-27D04641D5B55A4C53A2-R239-02","TEST-27D04641D5B55A4C53A2-R239-03","TEST-27D04641D5B55A4C53A2-R240-01","TEST-27D04641D5B55A4C53A2-R240-02","TEST-27D04641D5B55A4C53A2-R240-03","TEST-27D04641D5B55A4C53A2-R240-04","TEST-27D04641D5B55A4C53A2-R240-05"]
runtime_evidence: "NotRun"
maturity: "unassessed"
prior_document_sha256: "2693ef7bfd6f6aaff93efbbbdec7f7d2781062ba51ff5acb34ab1650bdbe519b"
paired_requirement_tests: [{"requirement":"REQ-27D04641D5B55A4C53A2-001","test":"TEST-27D04641D5B55A4C53A2-001","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-002","test":"TEST-27D04641D5B55A4C53A2-002","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-003","test":"TEST-27D04641D5B55A4C53A2-003","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-004","test":"TEST-27D04641D5B55A4C53A2-004","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R230-01","test":"TEST-27D04641D5B55A4C53A2-R230-01","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R230-02","test":"TEST-27D04641D5B55A4C53A2-R230-02","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R230-03","test":"TEST-27D04641D5B55A4C53A2-R230-03","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R230-04","test":"TEST-27D04641D5B55A4C53A2-R230-04","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R239-01","test":"TEST-27D04641D5B55A4C53A2-R239-01","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R239-02","test":"TEST-27D04641D5B55A4C53A2-R239-02","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R239-03","test":"TEST-27D04641D5B55A4C53A2-R239-03","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R240-01","test":"TEST-27D04641D5B55A4C53A2-R240-01","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R240-02","test":"TEST-27D04641D5B55A4C53A2-R240-02","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R240-03","test":"TEST-27D04641D5B55A4C53A2-R240-03","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R240-04","test":"TEST-27D04641D5B55A4C53A2-R240-04","status":"NotRun"},{"requirement":"REQ-27D04641D5B55A4C53A2-R240-05","test":"TEST-27D04641D5B55A4C53A2-R240-05","status":"NotRun"}]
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


## Revision 230 — repository-backed exact-commit scope and proposed inventory reconciliation

Reviewed exact repository base `6eb79efe6896623d58d5473c4e8f37fce8b217b3`, tree `a3e807996b2a27837a441c560f291e130e1618a3`. This appendix reconciles the original expansion proposal without deleting any feature or earlier wording. It is a draft design refinement, not D4 certification or a workspace activation. It specializes the Phase 1 sequence: implement and independently verify the narrow exact-commit coordination contract before widening to other axes, interval operations, branch or distributed semantics. A standalone Temporal crate remains a proposed coordination boundary, not a second query, archive, MVCC or transaction engine.

### Controlling owner crosswalk

| Existing authority | Exact binding to preserve |
|---|---|
| [SDL-T1 exact historical read](../../docs/implementation/116-sdl-t1-historical-query-profile.md) and [authorized binding](../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) | Existing parser/language-api owns BASE, COMMIT and TERMINAL syntax; proposed Temporal exact-commit cell does not change grammar, add timestamp or cursor, or turn syntax into authority. |
| [H1 archives](../../docs/implementation/93-d1c-h1-archive-coverage.md), [exact target restore](../../docs/implementation/95-d1c-h1-exact-target-restore.md), [Backup point-in-time](../samueldb-backup/src/point_in_time.contract.md) and [Recovery replay](../samueldb-recovery/src/replay.contract.md) | Owner verifies full named accepted B1/H1 extent, exact StoreID/lineage and coverage including later corruption, resolves exact terminal/cut and builds isolated historical view. CommitThrough(n) strictly after base; BASE separately, TERMINAL separately; mode3 H1-ID1 AllocationThrough is distinct archive-owner behavior, never a temporal COMMIT or SDL parser expansion. |
| [Temporal types](../samueldb-types/src/temporal_context.contract.md), [clock/bitemporal evolution](../../docs/implementation/118-sdl-bitemporal-and-clock-boundary.md) | Typed coordinates, time domains, precision, interval semantics and explicit ambiguity belong to Types and model owner. Recorded commit is a local ordered u64 coordinate in a qualified D1C history lineage, not global time or arbitrary-precision clock. Earlier arbitrary-precision goals remain separate domain capabilities. |
| [MVCC snapshot](../samueldb-mvcc/src/snapshot.contract.md), [visibility](../samueldb-mvcc/src/visibility.contract.md), [retention](../samueldb-mvcc/src/retention.contract.md) | Exact coherent cut/descriptor and counted dependency pins, owner-controlled expiration/drain. Qualified absence/tombstone distinct from unavailable history; no raw token creates a pin. |
| [Query historical execution](../samueldb-query/src/execution/historical.contract.md), [Query policy barrier](../samueldb-query/src/execution/policy_barrier.contract.md), [Catalog metadata](../samueldb-catalog/src/metadata.contract.md) | Query executes over injected sealed typed read-only history view; old descriptor binds by immutable identity at exact cut; current Security/Query release gate separately owns field/predicate/projection/order rights, no latest fallback. |
| [Storage API engine](../samueldb-storage-api/src/engine.contract.md), [Native recovery](../samueldb-storage-native/src/recovery.contract.md), [Security authorization](../samueldb-security/src/authorization.contract.md), [Governance retention](../samueldb-governance/src/retention.contract.md) | Physical readback, stored bytes, structural candidate and current authorization are distinct. Erased history is not reconstructed; no writable promotion or current-open recovery from historical view. |
| [P036 bitemporal mutation](../../docs/implementation/236-p036-bitemporal-mutations.md), [Model temporal relationships](../samueldb-model/src/temporal_relationship.contract.md) | Correction proposals are not actual mutation; Transaction atomic operation and Model constraints remain controlling. Held outside Phase1. |

### Narrow phase-1 behavior (only an exact after-base CommitThrough request)

1. Current authorized host independently selects one accepted immutable B1 base and matching H1 extent of a specifically reviewed profile. No raw StoreID, filename, URL, digest or caller-provided list establishes trust. First validate current access before exposing source/cut existence.
2. Temporal request keeps the owner-provided typed source/context and requested positive existing u64 D1C commit n. Require n strictly after base. n equal to base is BASE, not silently equivalent; target zero, before base, unknown profile, incomparable lineage or foreign extent refuse. H1 mode2 and H1-ID1 mode3 are separate; initial owner interface and exact profile remain unapproved. Temporal does not implement another cutoff walker.
3. Ask existing Backup/Recovery owner to resolve the exact target and independently validate full extent and all required structural, typed schema/key/policy/cut evidence (including corrupt later units). Require a unique verified exact Commit record n within that verified extent. Range containment alone is insufficient. No latest, nearest, inferred timestamp, unsealed tail, live frontier fallback or auto-selection of newer archive.
4. Compare owner response against the original exact request/source, opaque lineage and scope, effective frontier and terminal identity, historical schema/catalog/policy context and coverage. Example: base5 → commit6 → later abort at F6 → commit7. CommitThrough(6) ends at commit6; later abort/commit7 excluded even if data equals. Mode3 AllocationThrough changes H only in its separate archive-owner design; never counts as a Commit or Terminal selection. Unknown/unavailable coverage does not imply data absence.
5. Actual owner pin/custody must persist across construction/execution and drain. Query alone binds historical descriptors and executes a budgeted typed read, rechecking current access at final publication; Temporal candidate cannot publish rows, writer or receipts. Current authorization cannot be inferred from historical rights. Missing dependency, lease expiry, resource denial, cancellation, revoked rights, corruption or erasure returns explicit gated refusal rather than partial/nearest/current output. Do not disclose protected history existence or unselected terminal details.

**REQ-27D04641D5B55A4C53A2-R230-01.** Proposed Phase1 MUST map only exact after-base CommitThrough to existing Backup/Recovery cutoff authority, preserving accepted profile and lineage; row and physical terminal coverage stay distinct.
**TEST-27D04641D5B55A4C53A2-R230-01 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R230-01).** Base5, commit6, abortA at F6, commit7; require exact selected commit6, no abortA/7. Wrong lineage/mode, missing/duplicated exact commit, before/equal base, corrupt later unit refuse rather than another cut.

**REQ-27D04641D5B55A4C53A2-R230-02.** Historical admission and disclosure MUST use current independent Security/Query and exact MVCC/owner pin custody. Never substitute archived permissions, raw source claims, unavailable evidence, equal row values or copied old receipts for those authorities.
**TEST-27D04641D5B55A4C53A2-R230-02 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R230-02).** Revoke after selection before release; wrong schema generation, expired pin, scope-masked existence, erasure and resource/cancellation failure each yield no data or data-dependent refusal detail; original admitted custody drains independently.

### Exact proposed source-role reconciliation

The original section 9 contains **331 distinct proposed Rust roles**: 300 library source positions, 26 test positions, 5 benchmark positions. Count derived by parsing all section-9 directory trees and preserving exact nested paths; no planned source file is present in the merged Temporal crate. This revision supplies **11 colocated draft contracts** for distinct Phase1 roles only, not registered sources. The following inventory is a review crosswalk; aliases mean no separate Temporal implementation at this boundary unless later narrow nonduplicative coordination is independently justified. Deferred rows remain fully tracked, not dropped.

| Disposition | Count |
|---|---:|
| Deferred P2 | 32 |
| Deferred P3 | 28 |
| Deferred P4 | 48 |
| Deferred P5 | 22 |
| Deferred P6 | 38 |
| Deferred P7 | 16 |
| Fold into proposed P1 | 29 |
| Owner alias | 107 |
| P1 draft contract | 11 |

| Proposed path (relative to crates/samueldb-temporal) | Reconciliation disposition | Canonical owner or remaining qualification |
|---|---|---|
| `src/lib.rs` | P1 draft contract | `src/lib.contract.md` |
| `src/prelude.rs` | Fold into proposed P1 | `src/lib.contract.md` |
| `src/api/mod.rs` | P1 draft contract | `src/api/mod.contract.md` |
| `src/api/request.rs` | P1 draft contract | `src/api/request.contract.md` |
| `src/api/response.rs` | Fold into proposed P1 | `src/api/evidence.contract.md` |
| `src/api/context.rs` | Fold into proposed P1 | `src/api/request.contract.md` |
| `src/api/capability.rs` | Owner alias | `crates/samueldb-core/src/capability.contract.md` |
| `src/api/operation.rs` | Fold into proposed P1 | `src/selection/mod.contract.md` |
| `src/api/evidence.rs` | P1 draft contract | `src/api/evidence.contract.md` |
| `src/boundary/mod.rs` | Fold into proposed P1 | `src/lib.contract.md` |
| `src/boundary/types.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/boundary/model.rs` | Owner alias | `crates/samueldb-model/src/temporal_relationship.contract.md` |
| `src/boundary/transaction.rs` | Owner alias | `crates/samueldb-transaction/src/transaction.contract.md` |
| `src/boundary/visibility.rs` | Owner alias | `crates/samueldb-mvcc/src/visibility.contract.md` |
| `src/boundary/storage.rs` | Owner alias | `crates/samueldb-storage-api/src/engine.contract.md` |
| `src/boundary/catalog.rs` | Owner alias | `crates/samueldb-catalog/src/metadata.contract.md` |
| `src/boundary/query.rs` | Owner alias | `crates/samueldb-query/src/execution/historical.contract.md` |
| `src/boundary/governance.rs` | Owner alias | `crates/samueldb-governance/src/retention.contract.md` |
| `src/boundary/security.rs` | Owner alias | `crates/samueldb-security/src/authorization.contract.md` |
| `src/boundary/recovery.rs` | Owner alias | `crates/samueldb-recovery/src/replay.contract.md` |
| `src/boundary/distributed.rs` | Owner alias | `crates/samueldb-distributed/src/coordinator.contract.md` |
| `src/boundary/resource.rs` | Owner alias | `crates/samueldb-resource/src/admission.contract.md` |
| `src/capability/mod.rs` | Owner alias | `crates/samueldb-core/src/capability.contract.md` |
| `src/capability/profile.rs` | Owner alias | `crates/samueldb-core/src/capability.contract.md` |
| `src/capability/negotiation.rs` | Owner alias | `crates/samueldb-core/src/capability.contract.md` |
| `src/capability/qualification.rs` | Owner alias | `crates/samueldb-core/src/capability.contract.md` |
| `src/capability/availability.rs` | Owner alias | `crates/samueldb-core/src/capability.contract.md` |
| `src/dimensions/mod.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/descriptor.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/recorded.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/valid.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/event.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/observation.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/effective.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/simulation.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/custom.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/dimensions/alignment.rs` | Deferred P6 | `Distinct domain-qualified alignment semantics with Types/Model owners` |
| `src/chronology/mod.rs` | P1 draft contract | `src/chronology/mod.contract.md` |
| `src/chronology/ordering.rs` | Fold into proposed P1 | `src/chronology/comparability.contract.md` |
| `src/chronology/comparability.rs` | P1 draft contract | `src/chronology/comparability.contract.md` |
| `src/chronology/partial_order.rs` | Deferred P5 | `Independent distributed causal/partial ordering under Distributed and Types authorities` |
| `src/chronology/causal_relation.rs` | Deferred P5 | `Independent distributed causal/partial ordering under Distributed and Types authorities` |
| `src/chronology/lineage_scope.rs` | Fold into proposed P1 | `src/chronology/comparability.contract.md` |
| `src/clock_mapping/mod.rs` | Deferred P6 | `Qualified wall-clock/time-scale mapping, precision, discontinuity and explicit ambiguity; no existing H1 clock guarantee` |
| `src/clock_mapping/qualification.rs` | Deferred P6 | `Qualified wall-clock/time-scale mapping, precision, discontinuity and explicit ambiguity; no existing H1 clock guarantee` |
| `src/clock_mapping/commit_mapping.rs` | Deferred P6 | `Qualified wall-clock/time-scale mapping, precision, discontinuity and explicit ambiguity; no existing H1 clock guarantee` |
| `src/clock_mapping/selection_policy.rs` | Deferred P6 | `Qualified wall-clock/time-scale mapping, precision, discontinuity and explicit ambiguity; no existing H1 clock guarantee` |
| `src/clock_mapping/uncertainty.rs` | Deferred P6 | `Qualified wall-clock/time-scale mapping, precision, discontinuity and explicit ambiguity; no existing H1 clock guarantee` |
| `src/clock_mapping/discontinuity.rs` | Deferred P6 | `Qualified wall-clock/time-scale mapping, precision, discontinuity and explicit ambiguity; no existing H1 clock guarantee` |
| `src/clock_mapping/coverage.rs` | Deferred P6 | `Qualified wall-clock/time-scale mapping, precision, discontinuity and explicit ambiguity; no existing H1 clock guarantee` |
| `src/interval/mod.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/interval/semantics.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/interval/containment.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/interval/overlap.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/interval/intersection.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/interval/partition.rs` | Deferred P2 | `Temporal correction partition proposal (bitemporal/correction/partition_plan.rs canonical after owner review)` |
| `src/interval/adjacency.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/interval/normalization.rs` | Owner alias | `crates/samueldb-types/src/temporal_context.contract.md` |
| `src/selection/mod.rs` | P1 draft contract | `src/selection/mod.contract.md` |
| `src/selection/selector.rs` | Fold into proposed P1 | `src/api/request.contract.md` |
| `src/selection/exact_commit.rs` | P1 draft contract | `src/selection/exact_commit.contract.md` |
| `src/selection/recorded_through.rs` | Deferred P2 | `Bitemporal independent recorded/valid axes; not an alias for exact CommitThrough` |
| `src/selection/valid_at.rs` | Deferred P2 | `Other temporal-axis/interval selection design held; no new target syntax` |
| `src/selection/time_range.rs` | Deferred P2 | `Other temporal-axis/interval selection design held; no new target syntax` |
| `src/selection/wall_time.rs` | Deferred P6 | `Qualified wall-clock anchor and selection policy; no nearest/latest fallback` |
| `src/selection/relative_time.rs` | Deferred P6 | `Qualified wall-clock anchor and selection policy; no nearest/latest fallback` |
| `src/selection/named_snapshot.rs` | Deferred P3 | `Named historical snapshot lookup by Catalog/Backup owner` |
| `src/selection/resolution/mod.rs` | Fold into proposed P1 | `src/selection/mod.contract.md` |
| `src/selection/resolution/scope.rs` | Fold into proposed P1 | `src/chronology/comparability.contract.md` |
| `src/selection/resolution/ambiguity.rs` | Fold into proposed P1 | `src/selection/exact_commit.contract.md` |
| `src/selection/resolution/frontier.rs` | Fold into proposed P1 | `src/selection/exact_commit.contract.md` |
| `src/selection/resolution/evidence.rs` | Fold into proposed P1 | `src/api/evidence.contract.md` |
| `src/history/mod.rs` | P1 draft contract | `src/history/mod.contract.md` |
| `src/history/request.rs` | Fold into proposed P1 | `src/api/request.contract.md` |
| `src/history/coverage.rs` | P1 draft contract | `src/history/coverage.contract.md` |
| `src/history/availability.rs` | Fold into proposed P1 | `src/history/coverage.contract.md` |
| `src/history/discontinuity.rs` | Fold into proposed P1 | `src/history/coverage.contract.md` |
| `src/history/version_range.rs` | Owner alias | `crates/samueldb-mvcc/src/version.contract.md` |
| `src/history/supersession.rs` | Owner alias | `crates/samueldb-mvcc/src/visibility.contract.md` |
| `src/history/change_sequence.rs` | Deferred P3 | `CDC/typed history owner integration; not independent log sequence` |
| `src/history/pagination.rs` | Deferred P3 | `Query owns result iteration; exact historical continuation interface pending` |
| `src/snapshot/mod.rs` | Owner alias | `crates/samueldb-mvcc/src/snapshot.contract.md` |
| `src/snapshot/descriptor.rs` | Owner alias | `crates/samueldb-mvcc/src/snapshot.contract.md` |
| `src/snapshot/qualification.rs` | Owner alias | `crates/samueldb-mvcc/src/snapshot.contract.md` |
| `src/snapshot/coherent_scope.rs` | Owner alias | `crates/samueldb-mvcc/src/snapshot.contract.md` |
| `src/snapshot/lease_binding.rs` | Owner alias | `crates/samueldb-mvcc/src/snapshot.contract.md` |
| `src/snapshot/dependency_binding.rs` | Owner alias | `crates/samueldb-mvcc/src/retention.contract.md` |
| `src/snapshot/release.rs` | Owner alias | `crates/samueldb-mvcc/src/snapshot.contract.md` |
| `src/bitemporal/mod.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/context.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/selection.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/predicate.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/correction/mod.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/correction/request.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/correction/partition_plan.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/correction/supersession_plan.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/correction/retraction_plan.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/correction/validation.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/correction/transaction_proposal.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/consistency/mod.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/consistency/overlap_policy.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/consistency/frontier_binding.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/bitemporal/consistency/revision_check.rs` | Deferred P2 | `Existing P036 atomic correction/supersession and explicit recorded/valid domain interfaces; Transaction and Model own effects` |
| `src/multitemporal/mod.rs` | Deferred P6 | `Independent typed axes and alignment semantics; Types/Model own data` |
| `src/multitemporal/dimension_set.rs` | Deferred P6 | `Independent typed axes and alignment semantics; Types/Model own data` |
| `src/multitemporal/coordinate_binding.rs` | Deferred P6 | `Independent typed axes and alignment semantics; Types/Model own data` |
| `src/multitemporal/predicate.rs` | Deferred P6 | `Independent typed axes and alignment semantics; Types/Model own data` |
| `src/multitemporal/projection.rs` | Deferred P6 | `Independent typed axes and alignment semantics; Types/Model own data` |
| `src/multitemporal/alignment.rs` | Deferred P6 | `Independent typed axes and alignment semantics; Types/Model own data` |
| `src/multitemporal/intersection.rs` | Deferred P6 | `Independent typed axes and alignment semantics; Types/Model own data` |
| `src/multitemporal/validation.rs` | Deferred P6 | `Independent typed axes and alignment semantics; Types/Model own data` |
| `src/timeline/mod.rs` | Deferred P4 | `Catalog/MVCC own timeline identity, ancestry and lifecycle; proposed temporal relationship requirements need owner crosswalk` |
| `src/timeline/descriptor.rs` | Deferred P4 | `Catalog/MVCC own timeline identity, ancestry and lifecycle; proposed temporal relationship requirements need owner crosswalk` |
| `src/timeline/lineage.rs` | Deferred P4 | `Catalog/MVCC own timeline identity, ancestry and lifecycle; proposed temporal relationship requirements need owner crosswalk` |
| `src/timeline/ancestry.rs` | Deferred P4 | `Catalog/MVCC own timeline identity, ancestry and lifecycle; proposed temporal relationship requirements need owner crosswalk` |
| `src/timeline/relationship.rs` | Deferred P4 | `Catalog/MVCC own timeline identity, ancestry and lifecycle; proposed temporal relationship requirements need owner crosswalk` |
| `src/timeline/lifecycle.rs` | Deferred P4 | `Catalog/MVCC own timeline identity, ancestry and lifecycle; proposed temporal relationship requirements need owner crosswalk` |
| `src/timeline/isolation.rs` | Deferred P4 | `Catalog/MVCC own timeline identity, ancestry and lifecycle; proposed temporal relationship requirements need owner crosswalk` |
| `src/timeline/reference.rs` | Deferred P4 | `Catalog/MVCC own timeline identity, ancestry and lifecycle; proposed temporal relationship requirements need owner crosswalk` |
| `src/branching/mod.rs` | Deferred P4 | `Existing MVCC branch_base and Storage ownership; isolate temporal branching proposal before adoption` |
| `src/branching/request.rs` | Deferred P4 | `Existing MVCC branch_base and Storage ownership; isolate temporal branching proposal before adoption` |
| `src/branching/base_selection.rs` | Deferred P4 | `Existing MVCC branch_base and Storage ownership; isolate temporal branching proposal before adoption` |
| `src/branching/fork_plan.rs` | Deferred P4 | `Existing MVCC branch_base and Storage ownership; isolate temporal branching proposal before adoption` |
| `src/branching/dependency_capture.rs` | Deferred P4 | `Existing MVCC branch_base and Storage ownership; isolate temporal branching proposal before adoption` |
| `src/branching/isolation_plan.rs` | Deferred P4 | `Existing MVCC branch_base and Storage ownership; isolate temporal branching proposal before adoption` |
| `src/branching/qualification.rs` | Deferred P4 | `Existing MVCC branch_base and Storage ownership; isolate temporal branching proposal before adoption` |
| `src/merging/mod.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/request.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/common_ancestor.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/three_way/mod.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/three_way/base.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/three_way/source.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/three_way/target.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/three_way/comparison.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/conflict/mod.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/conflict/classification.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/conflict/interval_conflict.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/conflict/schema_conflict.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/conflict/deletion_conflict.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/conflict/resolution_request.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/merge_plan.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/preconditions.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/transaction_proposal.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/merging/merge_evidence.rs` | Deferred P4 | `Owner-verified ancestry, model/schema conflict semantics and Transaction atomic merge; never auto-resolve` |
| `src/comparison/mod.rs` | Deferred P4 | `Exact independently qualified historical views and Query/Model comparison semantics` |
| `src/comparison/request.rs` | Deferred P4 | `Exact independently qualified historical views and Query/Model comparison semantics` |
| `src/comparison/state_difference.rs` | Deferred P4 | `Exact independently qualified historical views and Query/Model comparison semantics` |
| `src/comparison/interval_difference.rs` | Deferred P4 | `Exact independently qualified historical views and Query/Model comparison semantics` |
| `src/comparison/lineage_difference.rs` | Deferred P4 | `Exact independently qualified historical views and Query/Model comparison semantics` |
| `src/comparison/semantic_difference.rs` | Deferred P4 | `Exact independently qualified historical views and Query/Model comparison semantics` |
| `src/comparison/result.rs` | Deferred P4 | `Exact independently qualified historical views and Query/Model comparison semantics` |
| `src/simulation/mod.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/scenario.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/assumptions.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/base_state.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/virtual_time.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/scenario_branch.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/hypothetical_change.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/reproducibility.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/result_classification.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/simulation/promotion_proposal.rs` | Deferred P6 | `Hypothetical isolated effect proposal; no scheduler, storage branch issuance or production side effects` |
| `src/future/mod.rs` | Deferred P6 | `Future-effective fact semantics only; scheduling, activation and transaction owner separate` |
| `src/future/effective_interval.rs` | Deferred P6 | `Future-effective fact semantics only; scheduling, activation and transaction owner separate` |
| `src/future/scheduled_fact.rs` | Deferred P6 | `Future-effective fact semantics only; scheduling, activation and transaction owner separate` |
| `src/future/future_selection.rs` | Deferred P6 | `Future-effective fact semantics only; scheduling, activation and transaction owner separate` |
| `src/future/cancellation_semantics.rs` | Deferred P6 | `Future-effective fact semantics only; scheduling, activation and transaction owner separate` |
| `src/future/activation_evidence.rs` | Deferred P6 | `Future-effective fact semantics only; scheduling, activation and transaction owner separate` |
| `src/query_semantics/mod.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/temporal_context.rs` | Fold into proposed P1 | `src/api/request.contract.md` |
| `src/query_semantics/predicate_descriptor.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/historical_scope.rs` | Fold into proposed P1 | `src/api/request.contract.md` |
| `src/query_semantics/axis_alignment.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/join/mod.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/join/as_of.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/join/overlap.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/join/containment.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/join/intersection.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/join/coherence.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/aggregation/mod.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/aggregation/window_semantics.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/aggregation/duration_weighting.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/aggregation/boundary_rules.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/result/mod.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/query_semantics/result/historical_metadata.rs` | Fold into proposed P1 | `src/api/evidence.contract.md` |
| `src/query_semantics/result/completeness.rs` | Fold into proposed P1 | `src/history/coverage.contract.md` |
| `src/query_semantics/result/reproducibility.rs` | Deferred P3 | `Approved Query/Model historical join/aggregation/field rights semantics must be reconciled; no duplicate execution` |
| `src/constraints/mod.rs` | Deferred P2 | `Model and Schema constraint authorities; bitemporal policy refinement pending` |
| `src/constraints/temporal_uniqueness.rs` | Deferred P2 | `Model and Schema constraint authorities; bitemporal policy refinement pending` |
| `src/constraints/non_overlap.rs` | Deferred P2 | `Model and Schema constraint authorities; bitemporal policy refinement pending` |
| `src/constraints/continuity.rs` | Deferred P2 | `Model and Schema constraint authorities; bitemporal policy refinement pending` |
| `src/constraints/temporal_reference.rs` | Deferred P2 | `Model and Schema constraint authorities; bitemporal policy refinement pending` |
| `src/constraints/validity_policy.rs` | Deferred P2 | `Model and Schema constraint authorities; bitemporal policy refinement pending` |
| `src/constraints/validation_request.rs` | Deferred P2 | `Model and Schema constraint authorities; bitemporal policy refinement pending` |
| `src/schema_binding/mod.rs` | Owner alias | `crates/samueldb-schema/src/schema.contract.md` |
| `src/schema_binding/historical_descriptor.rs` | Owner alias | `crates/samueldb-schema/src/schema_version.contract.md` |
| `src/schema_binding/version_selection.rs` | Owner alias | `crates/samueldb-schema/src/schema_version.contract.md` |
| `src/schema_binding/interpretation.rs` | Owner alias | `crates/samueldb-schema/src/schema.contract.md` |
| `src/schema_binding/compatibility.rs` | Owner alias | `crates/samueldb-schema/src/compatibility.contract.md` |
| `src/schema_binding/migration_boundary.rs` | Owner alias | `crates/samueldb-schema/src/migration.contract.md` |
| `src/metadata_binding/mod.rs` | Owner alias | `crates/samueldb-catalog/src/metadata.contract.md` |
| `src/metadata_binding/catalog_frontier.rs` | Owner alias | `crates/samueldb-catalog/src/metadata.contract.md` |
| `src/metadata_binding/dependency_version.rs` | Owner alias | `crates/samueldb-catalog/src/dependency.contract.md` |
| `src/metadata_binding/historical_context.rs` | Owner alias | `crates/samueldb-catalog/src/metadata.contract.md` |
| `src/index_requirements/mod.rs` | Owner alias | `crates/samueldb-index-api/src/index.contract.md` |
| `src/index_requirements/historical_coverage.rs` | Owner alias | `crates/samueldb-index-api/src/index_scan.contract.md` |
| `src/index_requirements/interval_capability.rs` | Owner alias | `crates/samueldb-index-api/src/index_descriptor.contract.md` |
| `src/index_requirements/version_qualification.rs` | Owner alias | `crates/samueldb-index-api/src/index_descriptor.contract.md` |
| `src/index_requirements/completeness.rs` | Owner alias | `crates/samueldb-index-api/src/index_scan.contract.md` |
| `src/index_requirements/fallback_requirement.rs` | Owner alias | `crates/samueldb-index-api/src/index_scan.contract.md` |
| `src/recovery_target/mod.rs` | Owner alias | `crates/samueldb-backup/src/restore.contract.md` |
| `src/recovery_target/request.rs` | Owner alias | `crates/samueldb-backup/src/point_in_time.contract.md` |
| `src/recovery_target/target_resolution.rs` | Owner alias | `crates/samueldb-backup/src/point_in_time.contract.md` |
| `src/recovery_target/consistency_requirement.rs` | Owner alias | `crates/samueldb-backup/src/restore.contract.md` |
| `src/recovery_target/dependency_coverage.rs` | Owner alias | `crates/samueldb-backup/src/restore.contract.md` |
| `src/recovery_target/restore_proposal.rs` | Owner alias | `crates/samueldb-backup/src/restore.contract.md` |
| `src/recovery_target/qualification.rs` | Owner alias | `crates/samueldb-backup/src/point_in_time.contract.md` |
| `src/replay/mod.rs` | Owner alias | `crates/samueldb-recovery/src/replay.contract.md` |
| `src/replay/request.rs` | Owner alias | `crates/samueldb-recovery/src/replay.contract.md` |
| `src/replay/range.rs` | Owner alias | `crates/samueldb-recovery/src/replay.contract.md` |
| `src/replay/ordering_requirement.rs` | Owner alias | `crates/samueldb-recovery/src/replay.contract.md` |
| `src/replay/dependency_manifest.rs` | Owner alias | `crates/samueldb-recovery/src/replay.contract.md` |
| `src/replay/reproducibility.rs` | Owner alias | `crates/samueldb-recovery/src/replay.contract.md` |
| `src/replay/result_verification.rs` | Owner alias | `crates/samueldb-recovery/src/replay.contract.md` |
| `src/distributed/mod.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/frontier/mod.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/frontier/descriptor.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/frontier/coherence.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/frontier/coverage.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/frontier/qualification.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/causal_context.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/clock_uncertainty.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/partition_semantics.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/cross_shard_scope.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/distributed/federation_scope.rs` | Deferred P5 | `Distributed/Replication owner vector scope, coherent frontier and partition evidence; no consensus` |
| `src/offline/mod.rs` | Deferred P5 | `Sync and Distributed owner reconciliation and disconnected lineage authority` |
| `src/offline/local_lineage.rs` | Deferred P5 | `Sync and Distributed owner reconciliation and disconnected lineage authority` |
| `src/offline/disconnected_history.rs` | Deferred P5 | `Sync and Distributed owner reconciliation and disconnected lineage authority` |
| `src/offline/reconciliation_plan.rs` | Deferred P5 | `Sync and Distributed owner reconciliation and disconnected lineage authority` |
| `src/offline/concurrent_history.rs` | Deferred P5 | `Sync and Distributed owner reconciliation and disconnected lineage authority` |
| `src/offline/conflict_evidence.rs` | Deferred P5 | `Sync and Distributed owner reconciliation and disconnected lineage authority` |
| `src/offline/authority_transition.rs` | Deferred P5 | `Sync and Distributed owner reconciliation and disconnected lineage authority` |
| `src/retention/mod.rs` | Owner alias | `crates/samueldb-governance/src/retention.contract.md` |
| `src/retention/history_requirement.rs` | Owner alias | `crates/samueldb-mvcc/src/retention.contract.md` |
| `src/retention/retention_binding.rs` | Owner alias | `crates/samueldb-governance/src/retention.contract.md` |
| `src/retention/protected_frontier.rs` | Owner alias | `crates/samueldb-mvcc/src/retention.contract.md` |
| `src/retention/legal_hold_binding.rs` | Owner alias | `crates/samueldb-governance/src/retention.contract.md` |
| `src/retention/dependency_analysis.rs` | Owner alias | `crates/samueldb-mvcc/src/retention.contract.md` |
| `src/retention/release_proposal.rs` | Owner alias | `crates/samueldb-governance/src/retention.contract.md` |
| `src/erasure/mod.rs` | Owner alias | `crates/samueldb-governance/src/retention.contract.md` |
| `src/erasure/historical_scope.rs` | Owner alias | `crates/samueldb-governance/src/retention.contract.md` |
| `src/erasure/branch_impact.rs` | Owner alias | `crates/samueldb-security/src/privacy.contract.md` |
| `src/erasure/reconstruction_prevention.rs` | Owner alias | `crates/samueldb-security/src/privacy.contract.md` |
| `src/erasure/evidence_boundary.rs` | Owner alias | `crates/samueldb-security/src/privacy.contract.md` |
| `src/erasure/availability_update.rs` | Owner alias | `crates/samueldb-governance/src/retention.contract.md` |
| `src/archive/mod.rs` | Owner alias | `crates/samueldb-backup/src/archive.contract.md` |
| `src/archive/historical_locator.rs` | Owner alias | `crates/samueldb-backup/src/archive.contract.md` |
| `src/archive/coverage_manifest.rs` | Owner alias | `crates/samueldb-backup/src/archive.contract.md` |
| `src/archive/retrieval_requirement.rs` | Owner alias | `crates/samueldb-backup/src/archive.contract.md` |
| `src/archive/compatibility.rs` | Owner alias | `crates/samueldb-backup/src/archive.contract.md` |
| `src/archive/qualification.rs` | Owner alias | `crates/samueldb-backup/src/verification.contract.md` |
| `src/provenance/mod.rs` | Deferred P7 | `Governance provenance/lineage/evidence_scope and existing owner references must qualify disclosure` |
| `src/provenance/historical_origin.rs` | Deferred P7 | `Governance provenance/lineage/evidence_scope and existing owner references must qualify disclosure` |
| `src/provenance/lineage_reference.rs` | Deferred P7 | `Governance provenance/lineage/evidence_scope and existing owner references must qualify disclosure` |
| `src/provenance/correction_reference.rs` | Deferred P7 | `Governance provenance/lineage/evidence_scope and existing owner references must qualify disclosure` |
| `src/provenance/branch_reference.rs` | Deferred P7 | `Governance provenance/lineage/evidence_scope and existing owner references must qualify disclosure` |
| `src/provenance/merge_reference.rs` | Deferred P7 | `Governance provenance/lineage/evidence_scope and existing owner references must qualify disclosure` |
| `src/provenance/dependency_reference.rs` | Deferred P7 | `Governance provenance/lineage/evidence_scope and existing owner references must qualify disclosure` |
| `src/verification/mod.rs` | Fold into proposed P1 | `src/lib.contract.md` |
| `src/verification/history_coverage.rs` | Fold into proposed P1 | `src/history/coverage.contract.md` |
| `src/verification/frontier_evidence.rs` | Fold into proposed P1 | `src/api/evidence.contract.md` |
| `src/verification/lineage_integrity.rs` | Fold into proposed P1 | `src/chronology/comparability.contract.md` |
| `src/verification/interval_consistency.rs` | Deferred P2 | `Interval consistency proof owner review, not independent authority` |
| `src/verification/proof_requirement.rs` | Fold into proposed P1 | `src/history/coverage.contract.md` |
| `src/verification/verification_result.rs` | Fold into proposed P1 | `src/api/evidence.contract.md` |
| `src/subscription/mod.rs` | Deferred P3 | `CDC and Stream owner starting cursor, correction and historical subscription integration held` |
| `src/subscription/temporal_filter.rs` | Deferred P3 | `CDC and Stream owner starting cursor, correction and historical subscription integration held` |
| `src/subscription/historical_start.rs` | Deferred P3 | `CDC and Stream owner starting cursor, correction and historical subscription integration held` |
| `src/subscription/correction_semantics.rs` | Deferred P3 | `CDC and Stream owner starting cursor, correction and historical subscription integration held` |
| `src/subscription/frontier_progress.rs` | Deferred P3 | `CDC and Stream owner starting cursor, correction and historical subscription integration held` |
| `src/subscription/resume_context.rs` | Deferred P3 | `CDC and Stream owner starting cursor, correction and historical subscription integration held` |
| `src/policy_binding/mod.rs` | Deferred P4 | `Branch/simulation current Security and Governance authority not inferred` |
| `src/policy_binding/historical_access.rs` | Owner alias | `crates/samueldb-security/src/authorization.contract.md` |
| `src/policy_binding/branch_access.rs` | Deferred P4 | `Branch/simulation current Security and Governance authority not inferred` |
| `src/policy_binding/simulation_access.rs` | Deferred P4 | `Branch/simulation current Security and Governance authority not inferred` |
| `src/policy_binding/policy_epoch.rs` | Owner alias | `crates/samueldb-security/src/policy.contract.md` |
| `src/resource/mod.rs` | Deferred P3 | `Existing Resource/Query exact continuation ownership; scope-specific historical quota pending` |
| `src/resource/work_estimate.rs` | Owner alias | `crates/samueldb-resource/src/estimate.contract.md` |
| `src/resource/budget_binding.rs` | Owner alias | `crates/samueldb-resource/src/budget.contract.md` |
| `src/resource/cancellation.rs` | Owner alias | `crates/samueldb-query/src/cancellation.contract.md` |
| `src/resource/continuation.rs` | Deferred P3 | `Existing Resource/Query exact continuation ownership; scope-specific historical quota pending` |
| `src/serialization/mod.rs` | Owner alias | `crates/samueldb-encoding/src/canonical.contract.md` |
| `src/serialization/descriptor.rs` | Owner alias | `crates/samueldb-encoding/src/canonical.contract.md` |
| `src/serialization/canonical_mapping.rs` | Owner alias | `crates/samueldb-encoding/src/canonical.contract.md` |
| `src/serialization/version.rs` | Owner alias | `crates/samueldb-encoding/src/format_version.contract.md` |
| `src/serialization/compatibility.rs` | Owner alias | `crates/samueldb-encoding/src/compatibility.contract.md` |
| `src/diagnostics/mod.rs` | Owner alias | `crates/samueldb-error/src/diagnostic.contract.md` |
| `src/diagnostics/operation_context.rs` | Owner alias | `crates/samueldb-error/src/error_context.contract.md` |
| `src/diagnostics/refusal_reason.rs` | Owner alias | `crates/samueldb-error/src/diagnostic.contract.md` |
| `src/diagnostics/evidence_summary.rs` | Owner alias | `crates/samueldb-error/src/diagnostic.contract.md` |
| `src/error.rs` | Owner alias | `crates/samueldb-error/src/error.contract.md` |
| `tests/historical_selection.rs` | P1 draft contract | `tests/historical_selection.contract.md` |
| `tests/temporal_dimensions.rs` | Deferred P6 | `Typed axis or simulation/future-effective profile qualification` |
| `tests/bitemporal_correction.rs` | Deferred P2 | `Correction/interval/atomicity scoped verification after actual approved owner implementation` |
| `tests/bitemporal_retraction.rs` | Deferred P2 | `Correction/interval/atomicity scoped verification after actual approved owner implementation` |
| `tests/multitemporal_selection.rs` | Deferred P6 | `Typed axis or simulation/future-effective profile qualification` |
| `tests/interval_boundaries.rs` | Deferred P2 | `Correction/interval/atomicity scoped verification after actual approved owner implementation` |
| `tests/temporal_join_semantics.rs` | Deferred P3 | `Existing Query/Historical schema or cross-model profile acceptance` |
| `tests/timeline_lineage.rs` | Deferred P4 | `Timeline/branch/merge scoped verification after owner approval` |
| `tests/branch_isolation.rs` | Deferred P4 | `Timeline/branch/merge scoped verification after owner approval` |
| `tests/merge_conflicts.rs` | Deferred P4 | `Timeline/branch/merge scoped verification after owner approval` |
| `tests/simulation_isolation.rs` | Deferred P6 | `Typed axis or simulation/future-effective profile qualification` |
| `tests/future_effective.rs` | Deferred P6 | `Typed axis or simulation/future-effective profile qualification` |
| `tests/historical_schema.rs` | Deferred P3 | `Existing Query/Historical schema or cross-model profile acceptance` |
| `tests/historical_coverage.rs` | Fold into proposed P1 | `tests/historical_selection.contract.md` |
| `tests/distributed_frontier.rs` | Deferred P5 | `Distributed/sync profile qualification` |
| `tests/offline_reconciliation.rs` | Deferred P5 | `Distributed/sync profile qualification` |
| `tests/retention_boundary.rs` | Deferred P7 | `Retention/governance/compatibility/recovery owner integration` |
| `tests/erasure_boundary.rs` | Deferred P7 | `Retention/governance/compatibility/recovery owner integration` |
| `tests/authorization_boundary.rs` | Fold into proposed P1 | `tests/historical_selection.contract.md` |
| `tests/deterministic_replay.rs` | Deferred P7 | `Retention/governance/compatibility/recovery owner integration` |
| `tests/serialization_compatibility.rs` | Deferred P7 | `Retention/governance/compatibility/recovery owner integration` |
| `tests/resource_exhaustion.rs` | Fold into proposed P1 | `tests/historical_selection.contract.md` |
| `tests/property/interval_algebra.rs` | Deferred P2 | `Correction/interval/atomicity scoped verification after actual approved owner implementation` |
| `tests/property/lineage_ordering.rs` | Deferred P4 | `Timeline/branch/merge scoped verification after owner approval` |
| `tests/property/correction_preservation.rs` | Deferred P2 | `Correction/interval/atomicity scoped verification after actual approved owner implementation` |
| `tests/property/merge_determinism.rs` | Deferred P4 | `Timeline/branch/merge scoped verification after owner approval` |
| `benches/historical_selection.rs` | Deferred P7 | `Performance evidence only after actual selected owner execution and graph qualification` |
| `benches/interval_operations.rs` | Deferred P7 | `Performance evidence only after actual selected owner execution and graph qualification` |
| `benches/timeline_comparison.rs` | Deferred P7 | `Performance evidence only after actual selected owner execution and graph qualification` |
| `benches/correction_planning.rs` | Deferred P7 | `Performance evidence only after actual selected owner execution and graph qualification` |
| `benches/frontier_qualification.rs` | Deferred P7 | `Performance evidence only after actual selected owner execution and graph qualification` |

Original root proposal artifacts: `SAMUELDB-TEMPORAL-DESIGN.md`, `TEMPORAL-CONTRACT.md`, `TEMPORAL-REQUIREMENTS.md`, `TEMPORAL-INVARIANTS.md`, `TEMPORAL-DEPENDENCIES.md`, `TEMPORAL-TRACEABILITY.md`, and `TEMPORAL-IMPLEMENTATION-PLAN.md` remain fulfilled as sections of this canonical proposal until a distinct substantial document is needed; do not create duplicate master contracts. README and Cargo.toml plus its companion remain pending separate active crate graph approval. Section-9.15 fixture directories are prospective data organization only, no empty directories or fixtures minted.

### Complete capability backlog (all original TMP-001 through TMP-040 retained)

| Capability IDs | Status / authoritative next scope |
|---|---|
| TMP-001, TMP-010, TMP-023, TMP-024, TMP-037, TMP-038, TMP-039, TMP-040 | P1 exact-commit comparative design only. Exact historical operational qualification, snapshot/descriptor ownership, evidence and capability admission remain held. |
| TMP-002, TMP-003, TMP-004, TMP-009, TMP-011, TMP-012, TMP-013, TMP-016 | P2 recorded+valid typed dimensions and P036 interval/correction semantics; Types, Model, Transaction owner interfaces. |
| TMP-014, TMP-015, TMP-025, TMP-035, TMP-036 | P3 cross-model historical Query/Model, index and subscription integration; CDC/Stream owners. |
| TMP-017, TMP-018, TMP-019, TMP-020 | P4 timeline identity, branch, merge and comparisons; Catalog/MVCC/Storage/Transaction authorities. |
| TMP-028, TMP-029 | P5 independent Distributed/Replication/Sync frontier and offline history qualification. |
| TMP-005, TMP-006, TMP-007, TMP-008, TMP-021, TMP-022 | P6 multitemporal/event/observation/wall-clock/simulation/future-effective semantics; no shortcut to exact commit or hypothetical promotion. |
| TMP-026, TMP-027, TMP-030, TMP-031, TMP-032, TMP-033, TMP-034 | P7 independently verified replay/recovery targets, provenance/integrity, retention/erasure/archive and production qualification. Existing owners unchanged. |

**REQ-27D04641D5B55A4C53A2-R230-03.** All 331 proposed Rust roles MUST retain explicit inventory disposition. Phase1 draft contracts alone do not register source roles, create Cargo/dependency edges, claim build or D4 maturity or erase future functionality.
**TEST-27D04641D5B55A4C53A2-R230-03 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R230-03).** Validate original section-9 distinct exact paths vs this reconciliation, presence/nonduplication of 11 proposed contracts, exact owner alias references, preserved proposal body, all TMP-001..040 accounted, zero implementation/manifest/feature/CI policy changes.

### Decision holds before implementation or D4

- **T230-H1:** Independent owner-approved sealed/injected historical source interface and exact static profile. Existing SDL-T1 syntax-only and B1/H1 owner profiles do not activate actual historical execution. Decide exact initial B1/H1 mode2 or B1-ID1/H1-ID1 mode3 integration; no mode equivalence or expansion to AllocationThrough.
- **T230-H2:** Exact owner interface and lifetime for selected source identity/lineage, complete coverage/cut result, original current authorization, opaque historical pin and Query final publication/release. No raw Boolean or returned structural digest grants data/writer authority. Reconcile with Backup/Recovery, MVCC, Query, Catalog, Security, Governance and Resource before implementation.
- **T230-H3:** Reviewed dependency graph/source inventory and static composition activation policy. New drafts intentionally set `implementation_path:null` with exact `proposed_implementation_path` so protected D0 source-companion registry remains unchanged. Register source/companion and Cargo target only via separately reviewed protected policy change, never by padding numbers or implicit direct dependencies.
- **T230-H4:** Exact supported current rights and nondisclosure, retention/erasure, failure/cancel and cleanup evidence; no actual runtime or production qualification. Prove actual source, independently verified archive and typed Query execution through owner end-to-end tests; no hosted/production claim.
- All deferred phase families remain queued per the inventory. Existing MVP/D1C implementation progress is not historical read capability. The design may reach D4 only after these dependencies and interfaces, approval, implementation plan and acceptance are independently reconciled; actual test evidence remains separate.

**REQ-27D04641D5B55A4C53A2-R230-04.** Every distinct proposed phase-1 source MUST have colocated stable metadata and requirement-to-test contract, while unresolved decisions block registration/readiness. Existing protected inventory and source capability are unchanged.
**TEST-27D04641D5B55A4C53A2-R230-04 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R230-04).** Check exact doc/requirement/test ID ownership and parent references; review each T230-H1..H4 owner interface and profile decision with actual dependency and admission evidence before changing any runtime/source inventory. No D4 from schema validation.

### Verification state
Documentary inventory and exact path/alias checks are executed in separate review register; all proposed implementation/acceptance tests remain NotRun. No new Rust file, Cargo manifest, Cargo feature, active workspace edge, runtime activation, production release or source publication was performed by this reconciliation.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-27D04641D5B55A4C53A2-R239-01.** Frozen repository evidence: Rev238 exact tree `8509b499916d3fce97f094cdd290a1c2e5ba593e`, commit `402166d53a5106515525158f1ec5d22dffec0246`. Preserve all 331 proposed source roles, 40 TMP capabilities and 11 draft Phase1 contracts. Existing selected owner cells MUST remain distinct:

| Actual owner entry | Available result | Excluded interpretation |
|---|---|---|
| Backup archive-ID1 inspect_b1(bytes, g, c) → B1Archive; caller independently compares archive.footer() with accepted expected B1 footer; compare_snapshot(&B1Archive, SnapshotExpectation, g, c) → BoundSnapshot | Exact framing and self-consistency footer; original expected cut/member inventory; separate independent footer binding confirmed by host; narrow empty-state check | Arbitrary nonempty typed state; source grant |
| Backup inspect_h1(&BoundSnapshot, ArchiveAnchor, bytes, expected_footer, g, c) → H1Archive | Exact linked B1/H1 v1.1 flag1, original active header, manifest predecessor/prior sealed inventory, complete sealed chain and full allocation continuity; same ledger and empty_state_checked required (F=0/E=0, no segment, no terminal/fence entries; selected B1 parser requires policy epoch 0) | Semantic replay; source enrollment or current permission |
| Backup inspect_exact_target(&H1Archive, StructuralTarget::CommitThrough(n), expected StructuralCut, g,c) → StructuralInspection | Complete expected store/base footer/extent footer/physical writer,file,ordinal,kind/F/H match | Catalog/policy epochs, typed rows, actual receipt or live historical pin |
| WAL verify_sealed_history / SealedHistory::find_commit | Complete original checked scans, full predecessor chain including reserve-only/abort-only members, exact post-base Commit, distinct physical selector | Source authority, semantic replay, archive provenance |
| Recovery MixedReopenedCandidate::historical_scope / select_historical(HistoricalScope, HistoricalTarget::CommitThrough(n),g,c) | Retained-genesis reopened source only; Selected(HistoricalSelection), Unavailable, Incomparable; read-only descriptor/catalog/point/live inventory after source recheck | Arbitrary B1/H1 archive proof, authorized query or live MVCC pin |
| Query query-t1-base-fixture, historical::select | BASE-only synthetic typed projection; Commit and Terminal refused; synthetic current_allowed/order_allowed flags | Actual history executor, current Security authorization or final T1 release |
| Rev238 backup_restore host | Independent linked 909/1308-byte B1/H1 structural allocation cursor F1/H3 excluding later abort, reserve-only 2009-byte B1 F0/E0/H2, corrupt suffix refused | Destination materialization; host explicitly reports isolated read-only target inspection HELD |

The two exact-cut types are NOT interchangeable. Recovery HistoricalScope uses MediaTuple(store,incarnation,provider,generation,fence,namespace), manifest digest, active digest; no B1/H1 footer pair. Recovery HistoricalCut embeds RecoveryCut(F,E,H,physical), kind, commits, aborts; no policy epoch or archive footer. Backup StructuralCut contains exact footers and F/H but no typed catalog/rows/receipts or policy epoch. Neither may create common trusted proof via copied fields, StoreID or numeric equality.

**TEST-27D04641D5B55A4C53A2-R239-01 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R239-01).** Inspect actual declarations and selected feature manifests at frozen tree; all prior role/TMP identities preserved. Future negative controls: same StoreID/F/H different MediaTuple or footer, BASE-only Query with Commit, nonempty unqualified B1 or fabricated StructuralCut. Refuse without rows or current-store fallback.

**REQ-27D04641D5B55A4C53A2-R239-02.** Proposed Phase1 gating order (design only): current independent scope authorization before any protected lookup; select original admitted immutable B1-ID1/H1-ID1 context (B1 parser checks its own footer; owner must independently compare B1Archive.footer() against accepted expected footer before compare_snapshot/inspect_h1); positive u64 n strictly after B1.position; Backup exact target structural match (expected cut independently prepared by owner, not derived from result); keep original source pins, bytes and grant through independent full validation. Require a future Recovery-owned archive-specific read-only semantic adapter to validate all required typed base inventory, schema/key/old-version, allocations, original scoped receipts and later contradictory units (even beyond selection). Bind original B1/H1 opaque provenance and exact selected Commit coordinate, F/E/H/historical policy and full checked extent. No conversion from retained-genesis HistoricalScope. This adapter does not exist at Rev238. Independently qualify current Security and owner-held retention; Query binds exact historical descriptors and permitted fields/predicates/order/cardinality under final release, then drains original custody. Query BASE-only synthetic fixture is not the needed runtime. Temporal owns comparative orchestration only, never replay/query/publication. Same-frontier later abort, later allocation and later commit excluded from selected state despite checking entire required extent. No fallback or row on any failure.

**TEST-27D04641D5B55A4C53A2-R239-02 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R239-02).** Independent base F0/E0/H1 → Commit1 → later reservation H3/abort at F1 → Commit2; target Commit1 includes only its selected terminal and H at that record. Corrupt later semantic unit, wrong footer, stale rights, expired pin, missing E/policy/historical catalog, u64::MAX uncovered: refuse ordinary output and drain original custody. Nonempty base F5 positive test remains held until typed state qualification.

**REQ-27D04641D5B55A4C53A2-R239-03.** Decision register, still open: T239-A recommend mode3 B1-ID1/H1-ID1 only, no mode2/clock/BASE/physical selector or implied nonempty typed base. T239-B approve Recovery-owned archive semantic adapter, actual opaque source/lease and full extent/replay proof, source provenance and recheck. T239-C approve concrete Security historical authorization and exact Query Commit-only typed execution/final release, distinct from Q0 and BASE fixture. T239-D after B/C decide whether standalone Temporal is needed; if only alias of Backup/Recovery/Query, retain owner and defer proposed role. If genuine comparative coordination remains, propose only actual owner interface(s), Resource/Error d1c-id1 where local work requires, no direct WAL/Encoding/Native/Model/Transaction/Registry/provider convenience edge. Exact concrete signatures/lifetimes, static feature, normal/dev/build and acyclic graph, 11 proposed roles, Cargo and protected inventory changes need explicit review/approval. T239-E qualify independent source enrollment/retention/erasure/release and fault matrix. All former T230-H1..H4 open and refined, not removed. Existing design-only metadata dependencies stay empty and implementation_path null. No workspace/lock/source registry change.

**TEST-27D04641D5B55A4C53A2-R239-03 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R239-03).** Review decisions against actual owner signatures and graph. Inventory remains exactly 331 planned roles/11 companion proposals; no new Rust/Cargo/CI policy. No scope certified D4 from structural checks or user design approval.

Source observations: [crates/samueldb-backup/src/archive.rs](../samueldb-backup/src/archive.rs) · [crates/samueldb-backup/src/snapshot.rs](../samueldb-backup/src/snapshot.rs) · [crates/samueldb-backup/src/point_in_time.rs](../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../samueldb-backup/src/restore.rs) · [crates/samueldb-wal/src/archive.rs](../samueldb-wal/src/archive.rs) · [crates/samueldb-recovery/src/replay.rs](../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../samueldb-query/src/execution/historical.rs) · [crates/samueldb-security/src/authorization.rs](../samueldb-security/src/authorization.rs) · [examples/backup_restore/src/main.rs](../../examples/backup_restore/src/main.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Proposed exact historical point authorization and release boundary

**REQ-27D04641D5B55A4C53A2-R240-01.** Review base exact Rev239 tree `a5bc79bcce369faee6d103cb69d8c1024b713b46`. Resolve T239-A *as design recommendation* to first mode3 B1-ID1/H1-ID1 v1.1 required flag1, structurally and semantically verified base, initial only empty genesis/reserve-only state F0/E0/policy0 because current H1 extension still requires the narrow empty-state BoundSnapshot; Rev240 nonempty B1 typed verification is a separate selected owner prerequisite, not a qualified nonempty H1 extension. Exact after-base CommitThrough(n) only, n>base F. One immutable relation ObjectID, one complete typed primary key, nonempty ordered projection of distinct immutable FieldIDs. No name resolution, scan, predicate, order/range, SQL/SDL syntax, KV projection, receipt or writer, BASE/terminal/allocation selector, mode2 substitution or clock. Do not remove any later capability or change existing parser. The first point read is a narrower typed local history cell, not complete SDL-T1.

Temporal does not own a new algorithm in this cell: Backup already selects exact detached structural cut, Recovery must own actual semantic historical source and cutoff, Security owns authorization, Query owns point decoding/projection/private candidate, Core controls counted admission and final release. Recommend **no standalone Temporal package, manifest, feature/edge or Rust role now** (T239-D). Retain all 331 planned role dispositions and 11 proposed companions; aliased phase1 roles are planned/evaluated only, not deleted or counted as implemented. Future independently justified coordination across comparable qualified axes/source domains may justify a crate; require new scope/dependency approval then.

**TEST-27D04641D5B55A4C53A2-R240-01 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R240-01).** Check no Temporal package, no new source/manifest/lock/CI policy and unchanged 331/40/11 inventory. Exact mode3 point fixture with immutable relation+key+projection succeeds only once all owner gates below exist. Reject mixed old mode, BASE, equal-base, terminal/allocation, scan/order/range/SQL and no fallback.

**REQ-27D04641D5B55A4C53A2-R240-02.** T239-C exact current authority proposal: observed Security DurableAuthorization borrows original DurablePrincipal and Core DurableAttempt, validates same instance/provider/generation/store/scope/ledger, action phase and current policy; Get/Scan limited to Read/Stage, object check name/id, no archived source identity, historical action, field rights or shared release fence. Existing DurablePolicy revoke uses AtomicBool, which is a current check, not a common linearization with result transfer. Existing Query T1 fixture uses synthetic booleans and only BASE, q0-reference G1-V; cannot be used by selecting D1C in same graph.

Propose **distinct Core-issued historical point attempt** (names below are proposed, not actual declarations). Existing Core static trusted host + Registry review must approve one concrete owner adapter, exact mode3 source identity, incarnation, immutable original base/extent provenance, current principal and independent retained-source lease. Do not mint from a copied tuple or public generic constructor. Resource and cancellation borrow original attempt. Public-to-approved-owner view only:

```text
Core::HistoryCommitAttempt<'p,'a>  // opaque, !Clone, private construction
  scope(&self) -> &HistoryBinding<'p,'a> // opaque original root/source/epoch binding
  validate_current(&self, g: &RequestGrant<'a>) -> Result<()>
  lineage(&self) -> AttemptLineage<'a>
Security::HistoricalPointPermit<'p,'a>  // original policy + exact Core attempt borrowed
  authorize_point<'p,'a>(
    authority: &'p HistoricalReadAuthority<'p,'a>,
    attempt: &'p HistoryCommitAttempt<'p,'a>,
    request: &'p HistoryPointRequest<'a>,
    g: &mut RequestGrant<'a>
  ) -> Result<HistoricalPointPermit<'p,'a>>
  revalidate(&self, attempt: &HistoryCommitAttempt<'_, 'a>, g: &RequestGrant<'a>) -> Result<()>
```

HistoricalReadAuthority is a proposed Security opaque host-qualified current policy projection bound to exactly the same Core root/source. No public constructor from a raw policy, bool, digest or source lookup; static host registration/review obtains it before exposing source existence. The authority validates independently selected source scope, tenant/principal, exact source/incarnation/policy generation, allowed after-base commit scope and explicit immutable object/field rights. Independent permissions default false: history-source existence/access, exact key use, point presence disclosure and each requested field projection. Key-use does not grant projecting primary field; presence does not grant key or projection; ordinary live Get/Scan, historical policy, receipt grant and arbitrary current-name rights cannot substitute. Preauthorize requested IDs, key use and presence before any source or descriptor lookup; wrong/unknown grant emits nondisclosing Denied, zero backend calls. Once descriptor obtained at exact cutoff, require relation and each requested historical FieldID within exact descriptor/type context; lacking mapping or descriptor about which caller lacks rights returns same nondisclosing response. No field/predicate/order side channel. Current grant revalidated independent of historical policy. No raw access Boolean or stale token.

**TEST-27D04641D5B55A4C53A2-R240-02 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R240-02).** Independent hidden-vs-absent pairs: no history grant, key-use denied, presence denied, one projected field denied, foreign same-label source/root or stale policy generation all Denied with identical outward class and zero source lookup; live Get/Scan alone does not qualify. Reject projection key without its field permission, unknown/unmappable immutable IDs. Compile-negative forged/moved or foreign permit, wrong ledger; no rows.

**REQ-27D04641D5B55A4C53A2-R240-03.** T239-B/C proposed owner-neutral proof port and concrete point flow; signatures pending owner review and need no new crate. StorageApi existing engine role is the neutral injected read-only port, Query never imports Backup/Recovery/WAL/Encoding/Native. Host registers *concrete* reviewed Recovery adapter with its original scoped immutable cut/source lease; a freely implementable trait or a digest never qualifies an adapter or grants Query authority. Rev240 parallel owner evidence (separate candidate overlays, not part of this design-only change): Backup verify_reopened_typed_b1(archive, source: &S where S: ReopenedMaterialization, proof: &MaterializedCutProof, expected: TypedSnapshotExpectation, g,c) returns TypedReopenedSnapshot borrowing original source/proof/archive; its facts() / recheck() verify actual selected B1 typed state F6/E2/H4 from independently expected media/cut/high_water/coverage. Local native fixture four tests passed, including missing member, stale old row and original digest mismatch. This is B1-only evidence, not nonempty H1 extension or live authorization. Recovery’s independent archive-typed-fixture selector now implements replay_archive_genesis_fixture(&SealedHistory, ArchiveFixtureExpected{context,active_header,members},g,c) -> ArchiveTypedFixture, using Checkpoint verify_sealed_genesis_fixture; select(ArchiveFixtureTarget::CommitThrough(n) or PhysicalThrough, independent ArchiveFixtureCut{cut,kind,aborts},g,c) -> ArchiveFixtureSelection with inert point/catalog/original outcome observations. Full semantic fixture replay and local exact selected tests passed (2 unit and 9 compile-fail proofs). It accepts genesis sealed chain only (base F0, zero predecessor and no prior sealed objects, matching original full member identities/digests); it cannot establish actual B1/H1 provenance, current access, qualified destination or source lease. These separate typed fixture owners materially advance T239-B prerequisites but do not create the integrated semantic archive adapter or current-authorized historical query. Neither fixture may become this port or owner permit by construction. Source semantic proof must independently bind full verified B1/H1 extent including later contradictory units and exact selected Commit cut, no retained-genesis HistoricalScope substitution. Lifetimes: 'p is original counted request/source/permit lifetime; 'b is original retained immutable archive/verified owner bytes with 'b:'p, 'a original resource ledger lifetime. Borrow source/pin until full read/drain or refusal. Proposed neutral surface:

```text
HistoryPointRequest<'a> {
    commit: NonZeroU64, object: [u8;16],
    key: Value<'a>, projection: charged ordered field IDs
}
StorageApi::HistoricalPointPort<'a>  // reviewed concrete static adapter only
  descriptor<'p>(&'p self, attempt: &HistoryCommitAttempt<'p,'a>,
    object:[u8;16], g:&mut RequestGrant<'a>, c:&AtomicBool)
    -> Result<Option<HistoryDescriptor<'p>>>
  point<'p>(&'p self, attempt:&HistoryCommitAttempt<'p,'a>,
    descriptor:&HistoryDescriptor<'p>, canonical_key:&[u8],
    g:&mut RequestGrant<'a>, c:&AtomicBool) -> Result<HistoricalPointFact<'p>>
  finish_read(&self, attempt:&HistoryCommitAttempt<'_,'a>,
    g:&mut RequestGrant<'a>, c:&AtomicBool) -> Result<HistoryDrainWitness>
```

HistoryDescriptor and HistoricalPointFact are neutral owner-bound borrowed facts, not public authority constructors; exact owner-adapter binding and opaque same-attempt witness must be checked at each stage, not only Eq on copy fields. Fact distinguishes exact live canonical relation row/row version, known missing/tombstone after *complete* retained verified source, incomplete/unavailable separately. Descriptor includes exact owned identity/creation version and original canonical bytes; no raw caller schema. Source drain witness must certify completed original exact point observation and no outstanding provider/page borrow/uncertain cleanup, not a Boolean. Core validates original static binding to prevent synthetic adapter substitution. Query historical point algorithm (only after Security precheck) decodes descriptor via actual StorageApi decode_d1c_descriptor; requires Relation; encodes caller's charged typed key via encode_d1c_key, validates same ledger and owner type; asks exact point; complete live row uses actual decode_d1c_row(view,key_bytes,row_bytes,g,c), enforcing complete descriptor order and exact primary key identity. Retain only requested field values in caller order with each nested owner grant settled; never copy unselected values or publish raw row/descriptor. Absent and Tombstone can map to one authorized PointAbsent only where descriptor and presence authorization proved; unknown/corrupt/erased history never maps to absent, hidden descriptor vs denied nondisclosing. Output is private pending candidate until Core gate. Only scoped requested F and permitted projection (or authorized absence) may be returned; no H, archive footers, physical locators, receipts, later allocation/abort or raw descriptor disclosure.

**TEST-27D04641D5B55A4C53A2-R240-03 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R240-03).** Independent exact Integer key 9007199254740993, relation field values wide Decimal/Rational, text/bytes, nullable value: project exact requested ordered IDs; primary field may be omitted, no other data. Check key wrong type/foreign ledger, row primary mismatch, malformed/trailing row, undeclared/duplicate/empty projection, wrong descriptor creation/cut, hidden-vs-absent, tombstone vs unavailable, foreign adapter and injected partial/uncertain drain. Verify late malformed suffix blocks any prior point success, separate from point attempt.

**REQ-27D04641D5B55A4C53A2-R240-04.** T239-C/E proposed shared final gate and lifetime. Use existing Core Q0 staged custody protocol as precedent only, not reuse its G1-V attempt or release witness. Core historical attempt state counted Registered → Prepared → Transferred → Settled (or Refusing/Draining → Settled; uncertain cleanup fences). Security owner policy generation/revocation and source pin generation/invalidations, cancellation, lifecycle close and final transfer must serialize on one Core-owned historical release gate; policy-owner revocation is a typed original generation operation submitted to that gate, never merely an atomic flag checked before transfer. Preparation outside gate: full semantic source proof and current auth recheck, original point completion/drain witness, validate exact selected cut/descriptor/request IDs and original candidate charged buffer lineage/custody, no fallible callback after movement. Proposed
```text
Core::finish_historical_point(
  attempt: HistoryCommitAttempt<'p,'a>,
  prepared: HistoryPrepared<'p,'a,T>,
  authorization: HistoryReleaseWitness<'p,'a>,
  dispose: impl FnOnce(ChargedBuffer<'a,T>) -> Result<()>
) -> Result<ChargedBuffer<'a,T>>
```
Core must mint its own release witness from an original policy slot installed by approved host Security binding; Security supplies only checked rights evidence under that slot and invokes shared gate revocation. No public arbitrary slot/witness registration; precise sealed host installation is an explicit interface-review prerequisite, not a raw Security callback. Witness and prepared ticket opaque, single-use, same original Core gate/key/owner/policy epoch/source epoch, typed selected completion and exact retained candidate. Generic T is *private trusted adapter output only*; no public arbitrary output/witness construction. Gate uses preallocated escrow/result discriminant, no callbacks, heap allocation, IO or destructor under lock. On winning revoke/cancel/close/retention change before transfer, refuse and dispose private candidate outside lock; result-first winner retains transferred result and later revocation prevents new attempts, not retroactive retraction. Source pin held through original known drain and transfer; losing release cannot release another owner pin. Unknown drain/poison/accounting failure fences, retains unresolved original custody, zero ordinary output. No check-then-release race, no second attempt, no serialization of permit/lease. Existing Q0 release and old DurablePolicy::revoke unchanged; new gate/typed Security revocation interface requires review.

**TEST-27D04641D5B55A4C53A2-R240-04 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R240-04).** Use deterministic race barrier before gate acquisition: revoke-first, cancel-first, erase/invalidate-first, close-first, same-label foreign witness and old generation must produce no transferred row; transfer-first has exactly one owned result and later revoke cannot revoke it. No callback or drop while gate locked. Fail injected cleanup/drain: retained original unresolved charge and fence, never success; after failure reattempt requires new authorized request. Resource zero after known cleanup, no backdoor release.

**REQ-27D04641D5B55A4C53A2-R240-05.** T239-D exact **proposed** selected graph (not approved). Independent default-off proposed selector `history-commit-point1`, mode3 D1C only, not existing G1-V q0-reference/query-t1-base-fixture, no AP1, protected/encryption, network, write or public syntax activation. No Temporal crate. Query direct normal edges for this cell only: Core (new review required), StorageApi (new review required), Security, Types, Resource, Error, all corresponding D1C selected owner features; no Numeric direct dependency (use existing Encoding reexport through StorageApi and Types Value); exclude Catalog/Model/Transaction/language-api for the narrow immutable-ID point, no Backup/Recovery/WAL direct edge. Core existing edges Registry/Resource/Error only, never StorageApi/Recovery/Security; Registry stays existing Resource/Error. Security existing Core/Types/Resource/Platform/Error only. StorageApi existing Core/Encoding/Resource/Error only. Recovery existing Checkpoint/WAL/Transaction/StorageApi/Catalog/Core/Error; host binds Backup structural and future Recovery semantic proof without Reverse Recovery→Backup or Query→Recovery, no new graph edge until exact owner interface/adapter approval. Backup retains existing graph. Host alone composes concrete reviewed owner binding, original source lease/current policy, and static query driver; ordinary live Core Ready not silently extended.
Existing source positions proposed for review (not new roles): Core context/lifecycle/database/capability/lib and Registry registration/registry/descriptor/lib as necessary to qualify separate binding; Security permission/policy/principal/authorization/lib; StorageApi engine/lib; Recovery replay/lib (separate B owner design); Query lib/execution/mod/historical/policy_barrier. Exact source/dependency build units and any host target registration reviewed after concrete typed ABI and kernel/lifetime qualification; no dev/build/external edges proposed. Keep original feature exclusivity and default-off. Mixed historical and volatile profiles fail compile. Existing unregistered 331 Temporal inventory remains unchanged; docs not claim active implementation. D4 not asserted: T239-B semantic archive adapter + source enrollment lease, exact A/C gate approval, D graph and E fault evidence independently required.

**TEST-27D04641D5B55A4C53A2-R240-05 (NotRun; verifies REQ-27D04641D5B55A4C53A2-R240-05).** Review exact candidate graph for no reverse owner cycles and no new direct edge without explicit approval. Build separately mode3 point cell after selected source roles admitted; actual old D1C, G1-V, Query T1 BASE and Q0 regression unchanged, new mixed feature refused, all selected actual entry and compile-negative source/authority controls. Do not certify runtime from design or fixture.

Source/contract references: [crates/samueldb-backup/src/restore.rs](../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../samueldb-recovery/src/replay.rs) · [crates/samueldb-core/src/context.rs](../samueldb-core/src/context.rs) · [crates/samueldb-core/src/lifecycle.rs](../samueldb-core/src/lifecycle.rs) · [crates/samueldb-security/src/authorization.rs](../samueldb-security/src/authorization.rs) · [crates/samueldb-security/src/permission.rs](../samueldb-security/src/permission.rs) · [crates/samueldb-security/src/policy.rs](../samueldb-security/src/policy.rs) · [crates/samueldb-query/src/execution/historical.rs](../samueldb-query/src/execution/historical.rs) · [crates/samueldb-storage-api/src/lib.rs](../samueldb-storage-api/src/lib.rs) · [crates/samueldb-encoding/src/canonical.rs](../samueldb-encoding/src/canonical.rs).

This is a concrete design proposal, not owner API, Cargo, feature, runtime qualification, release or D4 approval. Existing owner/source roles and prior requirements remain unchanged; tests NotRun.

### Revision 241 evidence bridge and approved isolated scope

Detached original genesis B1/H1 structural proof and Recovery full typed semantic replay now bind one exact independently expected archive pair, retaining original owner identity; byte-equal separately parsed histories are not interchangeable. Exact historical typed point facts and full extent semantic refusal verified. Nonempty B1 suffix continuation remains held. StorageAPI neutral fixture preserves original attempt resource lineage, canonical descriptor/key/row, reported absence/tombstone and completion but is not trusted live source or provider drain. Private Security and Core fixture tests exercise independent permissions and release-custody races, without real common live authority. Owner approved local default-off isolated historical Query candidate on 23 December 2026; only Query-to-StorageAPI optional direct internal edge is needed, no Core direct edge. Private projection uses original concrete StorageAPI fixture facts; no ordinary release. All proposed R240 actual historical query gates remain NotRun for live source authorization and release, no new Temporal crate or source roles, no production recovery/encryption/hosted CI. This is reconstructed verified scope from exact Rev240 after interrupted workspace, not another count of the previous Rev241 work.

### Revision 242 — nonempty typed continuation and retained point fixture evidence

The earlier genesis-only H1 fixture limitation is now narrowed by an independent nonempty B1 continuation candidate. Backup inspect_typed_base_h1 verifies the independently expected original B1 and H1 bytes, old active header, complete sealed source inventory and allocation continuity without manufacturing authority. Recovery replay_archive_continuation_fixture reuses the original materialized prior history and verified suffix, validates exact original F/E/H and original operation/key/transaction identities before any selected output, and retains the old proof borrow. An actual native F6/E2/H4 base advances to F7/E2/H4 and later H5 allocation/Abort; unchanged older relation and newly changed KV rows remain distinct. Tests reject cross-boundary stale old version, recycled/reserved IDs, duplicate original keys or TxID, later contradictory bytes, foreign grants and stale CURRENT; independently pinned B1/H1 oracle and local fixture scope only.

Separate existing Backup archive-history-point-fixture concrete retained genesis selection observes canonical descriptor/key/row directly from the original selected owner, rechecks the same resource attempt and exact cut and returns only the neutral StorageAPI fixture fact whose lifetime is tied to the original selection. Actual scratch composition uses the existing Query private projection source without adding a repository Query or host edge. Five exact cuts verify reported absence, typed wide key and Decimal values, tombstone and reinsert; wrong expected scope, malformed key/projection and unsupported selection refuse. This is not current-authorized historical query, real provider lease or public transfer.

Core and Security tests now independently exercise actual selected Registry/root/current principal lease identity, same-label foreign roots, stale generation, unrelated ledger admission, original close and successor scope, and current revocation. Proposed true historical static source/policy enrollment and common Core transfer ABI remain NotRun and require reviewed exact owner installation; current live Get does not imply history. No new source roles, production recovery/encryption, hosted CI or GitHub modification. Original capability inventory unchanged.

### Revision 243 — exact retained nonempty owner and linked diagnostic authorization/transfer

The nonempty continuation owner now binds actual retained TypedBaseH1, original pointer-identical prior Native proof and suffix, independently expected full structural and semantic target. Its typed selected point/catalog/inventory rechecks original source on both sides of each observation and does not expose a raw Recovery selection. An independently rehashed later repeated original Abort refuses the entire typed continuation before an earlier structurally valid F7 result. No public read or write authority follows.

Within the separately selected fixture-only path, actual selected Core DurableDatabase now admits a counted history diagnostic registration bound to the original instance and Resource lineage, one-shot policy/source slots, exact root-grant settlement and shared cancel/revoke/source/close gate. Current Security fixture binds original DurablePrincipal to moved Core policy slot and explicit separate history/key/presence/field rights, refuses foreign same-label original and stale rights, invokes shared typed revoke. The concrete Backup genesis-H1 fixture source lease borrows original TypedH1Selection and owns moved original Core source slot and private origin marker; actual same-attempt Security permit required before access, exact source/cut compared, observations and completion recheck original live slot/permit, marker identity and Resource lineage. Wrong/unbound completion and reuse refuse. No generic trait or arbitrary input creates true source authority.

The scratch composition exercises the actual original private Query projection and selected owner fixture APIs with exact Core adopted Registry lease, actual Security original slot, concrete Backup lease, neutral StorageApi completion and same-lineage Core diagnostic movement. Positive exact selected point, field denial before lookup, revoke-after-prepare, source invalidation and cancellation controls verified in the detached host; Core returns disposition only, no ordinary row or receipt. Independently checked actual static production source enrollment/provider drain and current historical policy qualification still remain held, as do public write/restore, encryption, hosted CI1 and new Temporal crate. Existing ordinary roles and capability inventory preserved.

### Revision 244 — retained nonempty source and exact local custody

The nonempty point-source fixture is an extension of the existing concrete Backup owner, not a separate Temporal engine. A checked nonempty B1/H1 selection uses the retained Native materialization and original typed suffix, exact independently expected store/base/extent/cut/epoch and committed target. Selection ownership cannot be replaced after enrollment on the existing original counted Core source slot. The initial diagnostic registration specifies expected labels; initial owner enrollment does not prove production provenance merely from equal labels. Every subsequent observation and completion checks the actual retained selection and original current authorization. Recovery independently qualifies each complete newly inspected extent; a larger sealed history is not an in-place upgrade of an earlier immutable selection.

A one-shot counted owner-local source work obligation records Pending before actual observation. Successful local completion requires the original neutral point completion and owner rechecks, or explicit known synchronous no-exposure cleanup. Dropped or unresolved work fences the original gate and retained root/child charge; cancel, revoke, source invalidation and close do not manufacture drain. The neutral source-origin marker cannot be attached a second time or successfully complete twice, even across separate attempts or concurrent checks. The same original Security policy authority may issue one positive diagnostic permit; denied/foreign attempts cannot substitute an alternate positive permit. The selected fixture path retains diagnostic disposition only and no public data transfer.

Known owner-local completion does not certify physical provider drain. No caller-supplied fixture registration, marker, point label, policy permit or diagnostic disposition is an ordinary production authority. Actual sealed source provenance/retention installation and physical drain qualification, private-to-public trusted release, broader valid-time/system-time query and mutation coverage, encryption, hosted CI-1 and deployment remain distinct unqualified obligations. Existing document inventories and normal profile boundaries are unchanged.

### Revision 245 — native read-disposal qualification and staged diagnostic boundary

The historical local fixture distinguishes exact retained source ownership, point projection completion, read-handle drain, Resource custody settlement, and current policy revalidation. These are distinct facts and none can be inferred from an equal digest or a caller's boolean. Concrete Native ReopenInspection retains the actual qualified fixture fence and all existing member handles and charges; its independent terminal read disposal validates exact original ownership, rechecks source, settles the retained members, and invokes Platform's checked original unlock. An explicit unlock and consumed Rust File are local mechanical observations only; not OS close status, production provider durability, or logical write readiness.

The existing isolated historical fixture explicitly registers a counted, once-only provider-side accounting obligation on its exact original Core child. Native's selected diagnostic path settles the exact Resource charge only after its concrete local drain; the host independently matches the Native origin. A Resource settlement by itself is NOT an attestation of any provider operation. Pending/lost/mismatched provider obligation cannot be used to finish the staged diagnostic candidate or refund unresolved root custody. No positive ordinary result or receipt is produced. The existing default-off local marks forward only previously present first-party edges and leave ordinary profile admission and external dependency set unchanged.

Final observation of the exact Prepared candidate rechecks the retained nonempty Backup selection and original source slot; genuine observed source failure invalidates that same gate (foreign staged candidates do not). The exact original Security owner checks current principal and original issued lineage against the same Prepared candidate; an observed old-policy revocation is mirrored into the original diagnostic gate, not into unrelated roots. The positive diagnostic path checks concrete Native read disposal and exact Resource accounting as separate necessary conditions. Production shared policy-revocation linearization is still unqualified.

For production, physical read drain is not the retention pin. A distinct provider-owned immutable-version retention obligation MUST remain valid through the final common Core gate linearization, even if actual read handles have already been drained or closed. Unlock-to-transfer races otherwise permit path/namespace change after the last read check. A separately reviewed static trusted host must bind the concrete physical source and policy authorities, authenticate the same original retention obligation (not a public trait implementation, equal label, or neutral marker), and make invalidate/revoke/close and ordinary result transfer choose one winning shared gate transition. Unknown drain/cleanup retains custody; no plaintext fallback or native unsafe code. Exact ordinary release ABI and production provider retention, real live source enrolment, comprehensive temporal coverage, hosted CI-1 and deployment remain unqualified. No new Temporal crate or role introduced.

### Revision 246 — distinct retained lock custody through terminal diagnostic gate

Within the existing closed, cooperative local fixture, original Native read-member handles/charges are disposed and exact provider-work accounting settles while the same original Platform exclusive root lock remains held in a separate move-only retention state. The original witness and retained charge are not labels or substitute copies. The Platform retained state rechecks its own root/namespace/anchor/no-pending conditions and cannot expose new read/write operations; an observed original failure is sticky, abandonment fences, and an unrelated witness cannot mutate genuine original state. The Native wrapper independently checks original retained evidence, presents its still-owned exact retention charge, and consumes the actual opaque original Core postterminal release permit before checked unlock and exact accounting settlement. Host verifies actual matching owner evidence separately; no Resource fact proves a physical lock on its own.

After point completion the Backup lease consumes the exact Prepared-bound original source slot (not a fresh/unfinished/foreign lease), allowing all source/member borrows to end while preserving same original slot for host retention checks/invalidation. Core holds a distinct counted retention obligation. Enrolled retention requires the exact live, unconsumed original charge borrowed during terminal selection, independently settled provider accounting and same original current gate. Early release, sibling charge, duplicate permit, stale or foreign custody cannot produce positive diagnostic transfer; lost/unknown work remains counted and retains debt. Exact original policy and source invalidation, cancel and close race before terminal; result-first disposition is retained. Postterminal release is once-only and cannot precede terminal. Actual contender lock is blocked through member drain and terminal decision; after checked original unlock the contender and successor acquire only then. Actual replaced parent/namespace causes sticky failure, even if restored. No ordinary private result is returned to any caller here.

This is qualification of cooperative closed-fixture retention mechanics, not arbitrary external writer exclusion or an independently qualified production immutable-version retention provider. Same-path hostile byte modification after read-member disposal is not prevented by a cooperative lock. Real production admission still needs static trusted provider enrollment and immutable version retention/durable authority through common gate, independently qualified shared production policy revocation and private-to-public exact result transfer. Writable promotion/restore additionally needs fresh disjoint destination identity, full typed materialization, conditional no-overwrite publication, original writer exclusion, actual source-tail recapture, governance and file/parent durability, not a successful read fixture. Broader temporal valid-time/system-time, correction, branching, distributed time and dual-cut comparisons remain explicit capability obligations rather than asserted by one point fixture. Reused owner boundaries and existing proposed role inventories are retained.

Independent CI-1 local rebind and linker-map audit documents the exact preceding source/lock and selected feature graph; trusted hosted qualification not implied. Encryption remains held: fresh upstream screening did not establish the exact selected P-SAFE, key-clearing and authenticated-encryption closure. No plaintext fallback, unsafe exception, external service, production deployment or GitHub main mutation is implied by the user's instruction to complete held work.

## Rev247 — isolated destination staging and paired historical diagnostic boundary

The existing Storage Native rotation stage MUST dispose original and temporary member resources explicitly on known preflight failures. If any proposed immutable member may have been submitted, a failed staging attempt preserves those possible side effects and fences the original attempt; original committed CURRENT/manifest/WAL are unchanged. No rollback, file deletion or manifest installation is inferred from a failed copy or sync. This is a local closed-fixture custody rule, not writable promotion.

The independently retained typed B1 source plan binds exact selected cut, footer, high-water and coverage. The existing Native/Platform owner can create a fresh physically disjoint fixture destination under a separately captured parent, with no existing path adoption or overwrite. It uses provider-generated ordinal names, checks exact member identities, same-device/stable private parent conditions, source fence/current original identity, actual file and directory/parent synchronization calls and complete independent byte readback. Repeated names, nested/source paths, symlink/hardlink substitutions, foreign lineage, same-length mutation, extra/missing members and parent replacement refuse. Failed/staged data remains inert and quarantined; release of known local custody does not mean successful restore or rollback. No database CURRENT or Store.meta publication or write-open authority follows. Production requires static qualified namespace/retention authority, independently proven durable conditional publication, source-tail/current-writer exclusion and destination governance. Exact verification evidence is in the separate register.

A private historical comparison candidate admits two independently registered exact retained points over the same immutable object, canonical key, ordered projection, source, extent and base frontier, with strictly increasing committed cuts. Core owns one original paired diagnostic terminal gate, not two sequential releases. Both counted attempts, private backing and independent provider/retention debts remain exact. The existing shared revoke/invalidate/cancel/close fence wins if either original side is no longer current; no single-side completion can bypass the pair. Security must independently accept both point requests against the same actual root/principal/scope; comparing two typed values produces no separate human-visible comparison authority. No ordinary historical or comparison disclosure follows from this fixture, nor from hash equality or a neutral descriptor.

No new Temporal crate, source role or public temporal semantics are activated. All earlier temporal design roles and capability IDs remain in force. Actual production historical release, dual production retention, writable restoration/promotion, distributed/valid-time authority and encryption remain subject to their independently qualified owners; no default downgrade.

## Rev248 — actual paired fixture custody and independent staged restore replay

The closed private historical fixture can enroll exactly one provider-owned fixed H1 archive member into each original cooperative Native source fence by exclusive creation from independently expected bytes. The raw SHA-256, length, exact readback, actual file identity and original source witness remain checked through each original member drain. The existing file MUST NOT be adopted merely because its bytes match; stale pre-enrollment drain identity, mutation, replacement, foreign grant and repeated enrollment are refusals. The B1/H1 semantic owner independently decodes the actual borrowed archive member against its original base/footer and applies the existing full historical replay. This is controlled fixture enrollment, not authority over an externally retained historical version or production source admission.

The two independently retained closed physical sources and original separately counted point grants may reach one exact shared diagnostic terminal gate only after both current original point checks, exact typed private comparison, original source completion, physical member disposition and independently held retention charges. A successful comparison diagnostic never yields an ordinary data or derived result; each source still owes its own one-use checked postterminal physical unlock. A known early refusal may jointly terminate the two counted roles only if both original source and provider work dispositions are independently known, any already prepared candidate is supplied exactly, and actual outstanding retention work/charge is matched. Unknown, omitted, stale, foreign or abandoned obligations remain fenced, never refunded by another role. No independent ordinary authorization is inferred from two diagnostic observations.

Backup stage readback now retains an exact captured original immutable roster and both cooperative source/destination locks while semantic replay inspects charged views. The fresh B1 and its independently parsed actual WAL scans/materialized objects must reconstruct the original footer, exact selected frontier and coverage, state digest, outcomes, allocation history, exact typed points and catalog/row facts. Reusing original scans or missing/changed/aliased bytes never establishes independent verification. Physical state MUST revalidate before and after the capture and replay; observed target modification remains refused even if bytes are restored. The exact original token is returned on recoverable foreign-grant release/finish refusals, permitting rightful cleanup rather than settling via the wrong grant. Abandoned or consuming foreign dispositions preserve unresolved custody and leave inert staged bytes, not proof of rollback or promotion.

Actual local tests cover the disjoint staged copy and dual closed-fixture historical custody, not a new writable database. Production immutable version retention across independently governed writers, public historical and comparison disclosure, old-writer exclusion, identity-controlled destination promotion/CURRENT publication, encryption, and hosted CI-1 remain separately qualified obligations. No Temporal package creation, default activation, weakening of strict Safe Rust or remote mutation follows.

## Rev249 — actual local no-overwrite marker, sealed source-tail, and separately authorized equality result

Restore stage publication remains a local closed-fixture candidate, not a database publication. The exact original full physical readback and independently replayed typed B1 yield a move-only Backup marker candidate. Its local diagnostic SDBSTG01 encoding binds the exact original selected store/cut, manifest/state/footer, high-water, coverage, complete member roster and verified counts with an exact digest. Its original attempt and observed roster remain borrowed. Same bytes from a distinct copied roster cannot substitute; equally verified independent replays of the same exact roster may compute the same inert bytes, not independent physical dispatch or promotion authority. The semantic owner MUST NOT infer physical publication from supplied bytes.

Platform owns the fixed candidate-pending and candidate-ready names under the original private disjoint stage. Candidate readiness requires exclusive new pending creation, complete write and file sync, exact source/target revalidation, directory and parent sync, atomic conditional no-overwrite final hard link, exact linked inode and identity checks, removal of only the original pending name, final sync and complete independent readback including full original member roster. Existing ready/pending bytes, alias, failure or uncertain process interruption never authorize overwrite, adoption, cleanup of unrelated paths, source mutation or retry. Actual abrupt process boundary controls characterize incomplete/ambiguous inert files; no live writer, power-loss, hostile namespace or database CURRENT promise. Backup compares exact final marker under the separately qualified concrete original Platform roster/lineage and rechecks source before final local disposition.

Native independently captures the exact actual retained active sealed-tail file against the independently verified H1 first sealed member, full bytes, checked pair, predecessor, last commit, exact digest and physical End framing/prefix. A header-only B1 source or torn/mismatched/foreign source refuses. The selected private closed fixture is installed whole from independently known archive bytes, not a live writer seal or permanent postrelease exclusion. Actual source lock contention persists while retained, not after release. Backup and WAL own semantic typed validation; Native physical framing alone is not logical history evidence. A fresh destination marker does not mint a Native writer-ready root, restore identity or old-writer authority. The existing restore mandate requires independent old writer exclusion and fresh approved writer proof before any production promotion.

Historical comparison now advances a narrow exact equality-only selected fixture. A separate Security compare-derived policy MUST explicitly permit the exact original ordered points, source/extent/frontier/object/key/projection and same actual principal under both independent original point authorizations. One original Core comparison provenance slot is enrolled before either attempt, revocable under the shared paired terminal gate; an ordinary diagnostic completion cannot bypass enrolled disclosure. The actual private Query fixture reserves exactly measured one-Boolean output memory, retained and output entitlement before source work, records the original typed equality without accepting a caller Boolean, binds exact original charged backing to Security, and verifies both detached current owner checks before the single paired diagnostic disposition. Core returns only a move-only exact slot-bound successful terminal marker, not data or ordinary authority. Exact original physical source drains and independent terminal releases and registration cleanup MUST complete before the trusted static fixture can consume the Security-bound marker and move the exact original charged answer outside the lock. Wrong scopes, missing derived right, sibling backing substitution, omitted current-owner check, revoke-first, cancellation or close cannot disclose. The separately controlled result-first race remains decisive for that selected fixture, but production ordinary owner co-revocation and ordinary public result transfer require independently proven provider and authority.

No new Temporal package, external dependency, ordinary result API, production publication, writer admission or encryption activation follows from this revision. The no-overwrite inert marker and local authorized one-Boolean result are actual scoped prerequisites; production static integration, independently qualified immutable-version retention, fresh target incarnation/writer exclusion, and hosted CI-1 remain independently qualified obligations.

## Rev250 — separate writable restore designs and local identity/read-only/result prerequisites

The owner approved two separate future writable restore directions in [the authoritative restore contract](../../docs/implementation/79-d1c-restore-and-promotion.md): same-database relocation retains the exact verified StoreID and source-scoped terminal outcomes only after independently enforced old-writer exclusion and monotonic transfer authority; new-database import receives a new non-reused StoreID, independently authorized genesis, checked logical mapping and target outcomes; source receipts, grants and writer authority never become target authority. Neither is an upgrade of an inspected view. These designs preserve rather than activate the remaining Branch/Recovery/Simulation roles. No same-database mode-3 promotion or new-store import has been qualified.

The selected local Registry counts the exact StoreID claim on the original pending durable lease before Core calls its adapter. It refuses another same-StoreID claim within that Registry root across pending/adopted/retired binding generations and unresolved original custody; durable adoption requires its exact original prior claim. The local claim is independent of raw display/path identity and different stores remain independent. Only known owner drain settles the original counted claim and stale Core handles cannot gain fresh incarnation authority on reopen. This is not persistent global authority, proof of old-writer I/O exclusion outside the registry, or permission to relocate either root.

Platform and Native can create an exact new private selected-only, database-shaped **read-only inspection namespace** under a disjoint captured parent while borrowing the original cooperative source fence. The selected Store.meta, exactly one actual CURRENT, selected manifest, provider-named required immutable members and active WAL header are validated as the original role roster; no fabricated older parity slot or predecessor is introduced to make an ordinary reopen look healthy. Fresh exclusive namespace/anchor and exact member identities, file/directory/parent synchronization and independent rechecks preserve local custody. Existing paths, aliases, incorrect parity/roster, source or target mutation, partial creation or foreign attempt do not allow adoption, conversion to writer or inferred rollback. Native owns the actual selected-only typed physical layout, no ordinary FixtureRoot/writer conversion. Backup independently checks two separately backed fresh target byte observations and replays the exact typed B1 state with coordinates, coverage, receipts, typed point and allocation evidence. Reusing one capture's backing as both independent observations refuses. The original Native source borrow is a transitional closed-fixture prerequisite, not detached portable archive retention authority. Original source/target bytes and lock disposition remain independently settled; a successful output is not writable restore or production publication.

Security now specifies an ordinary inert historical read policy descriptor across exact logical and provider source coordinates, extent, permitted cut window, object, canonical key and independent selected field rights. It validates compatibility against the actual original durable Core open and principal lineage; no inherited live Get/Scan permission or actual immutable-version enrollment follows. Local historical point disclosure advances a separate selected fixture: exact Security authority and source/attempt identity, current owner checks under the original single retained Core diagnostic gate, an opaque transfer terminal and the exact original charged projected fields. Query reserves an explicit OutputBytes ceiling before provider work; measured local typed extent is checked independently of canonical wire size. The trusted static fixture cannot unwrap the original selected fields until actual physical source disposition, exact terminal acceptance and original registration settlement. No hidden nonprojected data, caller-supplied replacement buffer, absent/tombstone disclosure without specific permission, or new public query path follows. Private comparison and existing historical diagnostics remain independently gated.

These are actual scoped implementation prerequisites, with test evidence recorded separately. Ordinary historical public result transfer and independently qualified immutable version retention/co-revocation, detached physical archive enrollment, production writable authority and hosted CI-1 remain held pending their specific owner qualification. No external dependency, encryption exception, arbitrary semantic limit or remote mutation is implied. Existing temporal design coverage remains intact.

## Rev251 — detached selected archive restoration and separate writable-mode prerequisites

The exact [R251 restore authority design](../../docs/implementation/79-d1c-restore-and-promotion.md) refines the two owner-approved future writable modes without enabling either. Same-store relocation must be mediated by an independently controlled durable monotonic authority outside both roots, exact complete prior-record CAS and original-operation resolution, and actual writer admission/freeze/drain/exclusion through the lifetime of all physical effects. A proposed sovereign single-host provider is distinct from a later replicated provider; no local lock, path, checksum chain, Registry metadata or test fact qualifies it. Registry's private selected structural reference exercises the ordered phases, wrong predecessor/cut/root/identity, lost reply and checked exhaustion but supplies no persistence, qualified I/O fencing or writer admission. New-database import instead requires an independently issued fresh StoreID, genesis, authorized private target staging and verified target-specific terminal publication. Original source receipts, grants and writer epochs are never target outcome authority. An exact typed Catalog mapping proposal is not actual allocation, full catalog qualification, row conversion, imported state or authorization.

Detached B1 inspection advances the previous transitional source-borrow path. Platform provisions a distinct fresh private physical archive namespace with an exact original expected archive buffer, immutable observed file bytes and stable parent/root/anchor/archive identities held through checked source read and independent target readbacks. The Native selected fixture independently checks expected raw digest and exact original ordered nonoverlapping payload slices, Store.meta, selected CURRENT, manifest, provider-named immutable objects and header-only active WAL. Fresh target uses the same checked isolated selected-only shape; it does not need an original Native database root, does not fabricate missing older CURRENT/predecessor and cannot become an ordinary writer. Namespace/path alias, copied equal data, unknown/partial submission, mutation or mismatched source/target lineage refuses; neither archive nor target path is adopted. Actual selected tests characterize cooperative retention and process interruption; external immutable archive provider/hostile rollback or durable production authority does not follow.

Backup and Checkpoint now have a detached selected semantic branch that can verify the complete archive-owned nonempty generation/cut using original expected footer, checked allocation high-water and coverage, full typed sealed WAL ancestry and actual materialized selected objects. It independently reconstructs the selected state and compares two fresh separate target byte observations and their full semantic replay. The original live database or predecessor manifest is not a required input for this scoped complete-ancestry inspection; no ordinary Native reopen proof, source admission, fabricated parent or target activation follows. Unsupported/incomplete ancestry, mismatched coverage, semantic object/version omission, substituted roster, invalid typed values and uncertain provider custody withhold the result. Host qualification must separately retain the exact physical archive and target through known original disposal.

Security's restore-mode scope keeps source read/export, relocation-out and destination create/import/write/relocation-in explicit and context-bound, rather than inheriting current live read/write or archived authority. An independently pinned mapping digest is an expected owner fact, not actual target mapping or catalog authority. Governance evaluates exact scoped route and retained-copy observations without issuing disposal, placement or publication authority. Catalog's separately selected default-off new-store mapping validates an explicit bijection over supplied typed relation/KV inventories and parent-scoped field IDs with exact source/target identities and epochs, checked resource admission and canonical source-ID ordering. Unsupported model/schema/reference mapping refuses instead of inventing conversions. This is only a structural proposal against supplied inventories, not proof of completeness of an actual database.

All original temporal design roles remain intact. Production immutable retention/co-revocation, ordinary public historical data release, actual durable writable transfer or new-store import, hosted CI-1 and strict Safe Rust encryption remain independently qualified boundaries. Exact scoped local execution evidence and proposed future tests remain separate.

## Rev252 — local authority mechanics, distinct target creation and detached B1 point access

The owner-approved two writable modes remain distinct. [R252 restore and promotion](../../docs/implementation/79-d1c-restore-and-promotion.md) records progress from inert relocation reference to a separately selected default-off canonical Registry relocation record/intent codec and typed transition candidate. SDBRLR01/SDBRLI01 are local candidate wire formats only, with exact full predecessor, source/target coordinates, phase and cut, original operation, checked monotonic generation and strict decode. The opaque transition candidate is not a persisted external record, provider verification or grant. Selected Core/StorageAPI/Native forwarding reuses existing edges and does not modify ordinary default admission.

Platform's selected third-root actual authority journal retains independently observed disjoint source/target endpoints, original root/anchor identity and immutable complete record history under a real process-shared guard; each conditional append compares full prior bytes and predecessor identity, checked next generation, actual no-overwrite publication and exact independent readback. Parent-retained original witness allows selected child interruption/lost-reply controls and complete exact current observation, not general restart via path adoption. Same-byte replacement, torn or pending records, altered identity or unexpected generation refuse. Native's distinct selected source-assigned effect port binds exact typed original authority observation/physical endpoint and holds the real original journal guard through append/barrier and checked return. Actual other-root and altered-journal preflight refuse; mutation observed after original physical append but before barrier leaves unresolved decision, exact submitted prefix and no positive terminal receipt. TargetAssigned ordinary writer admission is refused pending the actual independently verified successor layout and external exclusion. Ordinary D1C is not retroactively mediated by this selected port. No actual qualified global/persistent anti-rollback authority, source retirement outside the mediated port or production writable restore follows.

For new-database import, Backup verifies exact complete typed live inventory of a selected detached original cut (including exact currently selected descriptors/versions/rows and original lineage), not source grants or runtime receipts. A separate linked fixture physically removes the original source database, retains the verified archive and obtains exact selected relation values, creates an independently identified fresh Native target genesis and actual target-owned catalog allocation and private create terminal. The exact target descriptor mapping and fresh canonical target row/key proposal are checked. Core's actual DecidedUnpublished gate refuses a subsequent ordinary row dispatch, leaving the target's reopened physical WAL at its exact prior reservation/create evidence and no imported row terminal. This proves fresh target creation and checked mapping, not actual row import, visibility, ordinary target receipt or source-to-target external effect.

Historical point access advances a separate B1-only checkpoint selector, not an H1 lookup with a forged extent. Core's explicit B1 point kind and constructor bind exact independent B1 store/footer/commit/catalog epoch, source cut and projected fields; existing H1 requires its own nonzero extent and strictly increasing cut, and comparison pairing stays H1-only. StorageAPI's explicit B1 checkpoint fixture constructor, Security independent exact B1 scope and current rights (source, key use, presence and per-field selection), and Backup's original detached selected replay/source completion remain separately checked. Actual private Query host obtains only authorized projected field values from the physical retained B1 archive after the original database is removed. The original source/attempt and retained physical Native archive continue through terminal and exact postterminal checked disposal/registration settlement. Hidden vs absent and invalid B1 footer/catalog, H1 bind substitution, late revoke and actual same-length physical archive mutation are refused or fenced; no ordinary output capability or current public production authorization follows.

The root developer quickstart documents only actual selected synthetic commands and exact expected output. All earlier temporal feature IDs and source-role inventories remain in force. Independent externally governed authority and production immutable retention/policy qualification, complete actual new-store row import and atomic visibility, hosted CI-1 and strict Safe Rust encryption remain open. Separate local evidence records test results, not production maturity.

## Rev253 — original operation witness, staged successor and private target recovery comparison

The [R253 restore/promotion design refinement](../../docs/implementation/79-d1c-restore-and-promotion.md) preserves same-store relocation and independently identified new-store import as separate future writable modes. The selected Platform journal now retains a move-only original local record witness, including original independent descriptor identity and entire immutable envelope, separately from the current guard. Historical exact record verification may run after later complete records under actual current process lock, complete contiguous predecessor chain, original witness and exact retained owner identity; it establishes no writer guard, semantic result or receipt. Changed record, same-byte replacement/coordinated suffix change, missing witness, wrong store, foreign grant or incomplete chain refuses. Local selected process evidence is not rollback-resistant production authority.

Native selected physical verification now independently compares an actual retained closed original source against the exact current FrozenSource/NoWriter/TargetPrepared record and sealed tail/header/end chain, exact provider/root/writer/cut fields and retained physical manifest. Separately staged copied target base uses exact original source and target retained rosters, checked successor descriptor and header-only target WAL candidate. The target's CURRENT remains unchanged; wrong endpoint, phase or generation, altered target or stale source refuses. This physical-only proof does not establish actual typed logical state, an independently qualified live seal/drain, external old-writer exclusion, target assignment or publication. Selected old-source Registry retirement is a separate local lifetime obligation; known owner drain and retained old-source exclusion can never confer a target writer.

New-store import now independently reconstructs the fresh target create-only prefix from exact independently supplied original target WAL context/digest and operation bindings. A complete typed genesis replay checks F/E/H, exact operation keys/transactions/digests, complete terminal census and fresh independently observed target catalog/rows. Backup's separately selected complete comparison classifies verified CatalogOnly versus actual LiveRowsCompared; CatalogOnly permits no imported rows, and cannot be treated as completion of the requested nonempty source import. Actual linked fixture removes original live source, verifies detached source and independent newly created target; the actual current Core gate still returns DecidedUnpublished and refuses later ordinary row dispatch. Known typed reconstruction and target comparison are inert evidence, not new writer adoption, source receipt transfer or ordinary publication.

The proposed future private staging continuation retains original fenced ordinary owner and exact target identity, requires independently qualified distinct private target admission after known owner disposition, plans each subsequent fresh operation, observes exact private outcomes, then independently compares full target mapped inventory before a separate qualified atomic visibility transition. It is not an approved activation and must not convert DecidedUnpublished into public Completed or infer new writer authority from a local replay. No fixed semantic count limit or partial ordinary visibility follows; streaming budget/unknown-effect handling remain explicit.

Selected detached B1 historical and H1 source/policy controls remain separate, including expanded wrong source/store/cut and current ordinary owner revocation-before-access tests. Production immutable archive and current ordinary authorization, actual independent rollback-resistant writer authority and full private import qualification, hosted CI-1 and strict Safe Rust encryption remain open. Existing temporal capability identifiers and owner boundaries are preserved.

## Rev254 — Exact retained temporal inventory and isolated restore verification

MVCC's existing selected MVCC-PLAN-V1 cell now retains the exact complete immutable synthetic original roster (identity plus row effect) in separately charged ownership. New full-inventory revalidation checks the current independently observed roster against that original, in addition to exact pin/scope/generation metadata; equal metadata or equal substituted current observations alone are insufficient. Missing/reordered/substituted values and tombstones refuse, as do cancellation and work shortage. The 2,048-key/8,192-record sparse-horizon fixture compares independent winners and absence at retained horizons without an arbitrary semantic cardinality cap. This is a conservative existing-owner prerequisite: actual pin authority, historical source release, physical reclamation and erasure do not move into Temporal.

Native selected stage reacquisition under newly obtained original source/target physical guards and current journal guard verifies an already materialized successor against independently supplied exact descriptor/manifest and original base members. Changed or missing successor files refuse without implicit recreation or CURRENT publication. Original and target retained file identity across process restart are not inferred; fresh read-only reacquisition differs from continuity of an old inode or owner session.

Platform selected local authority quiescence uses exact original endpoint internal directory identities and real cooperative dual-endpoint locks under the independent journal guard. It verifies physical local exclusion across actual contenders and higher-generation fixture transitions without offering a new writer or a claim of irreversible global exclusion. Production rollback-resistant authority, same-store assignment, and qualified physical/semantic access remain separate.

Transaction's selected inert staged-import verifier checks the independently retained exact create prefix and independently proposed complete insert-only row prefix, typed canonical request preimages, fresh target operation bindings and exact full valid terminal census. Duplicate keys, changed/foreign operations, cancelled, uncertain or incomplete effects refuse; no source receipt or original source versions become target effects. Backup explicitly binds every expected target row to its original selected source member key and source version, uses the original canonical byte ordering and a grant-charged per-object seen table for logarithmic lookup and complete one-to-one coverage, and separately compares target bytes and exact new target positions. Actual test-only physically retained synthetic candidate F2/E1/H2 compares against the unchanged Native catalog-only original F1/E1/H2. No native target row was dispatched, committed or published in this test; positive comparison is not writable import completion. Actual row execution and final atomic publication remain unqualified.

A locally executed diagnostic CI controller exercised exact staged prior-candidate bytes under a real inherited socket-creation filter and independently checked compiler invocations, artifacts and input bytes. Same-UID filesystem control remains a demonstrated blocker; this is partial local evidence, not a hosted CI-1 admission or source registration. The Temporal proposal's 331 planned roles are not silently included in the original active 669-role implementation register. No independent Temporal package or source registration is added by this revision.

Core's newly isolated selected private-staging retirement path retains the exact original counted child and Registry claim through any owner-reported DecidedUnpublished and original owner drain attempt. Its move-only original-operation inspection witness neither resolves the unpublished write nor admits a further writer. The actual Native import adapter's original writer must be retired through its own independently verified consume/drain path, not by synthesizing a positive observation. No Temporal runtime façade or package is needed for these selected existing-owner prerequisites.

## Rev255 — independent Temporal inventory reconciliation

Independent reconstruction of the original Section 9 directory trees identifies 331 distinct proposed Rust roles: 300 source, 26 test and five benchmark roles. All 40 original TMP-001 through TMP-040 identifiers and names remain represented. The existing reconciliation maps 107 proposed aliases to 39 distinct canonical existing owner source/companion pairs, folds 29 proposed roles into eleven draft Phase 1 contracts, and defers 184 roles to subsequent phases. Those eleven draft companions name no actual registered implementation path and record their tests as NotRun. The independent inventory refuses a missing or duplicate proposed role, a substituted canonical mapping, and a dropped capability. Source presence in a canonical owner is not evidence that its entire mapped Temporal capability is implemented or D4-ready. None of the proposed Temporal Rust paths, a Temporal package manifest, or a Temporal workspace member is registered. The original 669 active implementation-role count MUST NOT be presented as coverage of this separate Temporal roadmap.

## Rev256 — exact retained successor prerequisite

The existing MVCC-PLAN-V1 cell now compares the actually proposed logical retained successor against the independently retained complete original record roster and the original retention plan, including each retained value, zero value, version and tombstone. Two independent complete original and successor observations must agree; equality of substituted metadata or matching retained identities is insufficient. A missing predecessor, changed effect, duplicate or reordered record, extra row, stale horizon, foreign Resource ledger, cancellation or insufficient work refuses. Validation is a checked linear cursor over the exact original inventory and retained successor, without allocating another result or transferring pins. The selected scale fixture compares 2,048 keys, 8,192 original records and 6,144 retained successor records against independently derived horizon winners. This is an existing-owner logical prerequisite for physical retention work, not authority to delete, reclaim, refund or release history. The 331-role Temporal proposal, its 40 capability IDs, and its registration boundary from Rev255 remain intact; this does not imply a standalone Temporal implementation or D4 completion.

## Rev257 — exact original branch-base and detached copy verification

The existing MVCC-PLAN-V1 branch-base selected cell now revalidates the exact original retained fixture and branch/parent cut using a separately observed complete exact roster. It refuses copied/substituted original backing even if labels and values match; branch scope, original parent and exact version selection cannot be replaced by latest or a newer parent. A detached copied base keeps original same-ledger charged backing after the original parent borrow ends and verifies two distinct complete observed copy rosters against exact retained values and order, distinguishing absence, zero and extreme values. Nonempty aliased readbacks, missing/extra/reordered rows, substituted values/branch/parent, foreign grant, cancellation and work shortage refuse; empty complete inventory is supported. The selected 2,048-row verification is linear and does not introduce an arbitrary semantic size cap. Neither the retained nor detached verifier is a durable branch admission, write authority, historical result release, garbage collection or physical provider claim. The original 331 proposed Temporal paths and 40 capabilities remain separately reconciled and unregistered where appropriate; existing selected owner verification is not D4 completion of that roadmap.
