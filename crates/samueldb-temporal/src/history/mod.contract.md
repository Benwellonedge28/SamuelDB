---
document_id: "SDB-DOC-85C61ACF3E9C6B2AE68F"
title: "Proposed Temporal phase-1 contract: src/history/mod.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/history/mod.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/history/mod.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/history/mod.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-85C61ACF3E9C6B2AE68F-R230-01","REQ-85C61ACF3E9C6B2AE68F-R230-02","REQ-85C61ACF3E9C6B2AE68F-R239-01","REQ-85C61ACF3E9C6B2AE68F-R240-01"]
test_ids: ["TEST-85C61ACF3E9C6B2AE68F-R230-01","TEST-85C61ACF3E9C6B2AE68F-R230-02","TEST-85C61ACF3E9C6B2AE68F-R239-01","TEST-85C61ACF3E9C6B2AE68F-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-85C61ACF3E9C6B2AE68F-R230-01","test":"TEST-85C61ACF3E9C6B2AE68F-R230-01","status":"NotRun"},{"requirement":"REQ-85C61ACF3E9C6B2AE68F-R230-02","test":"TEST-85C61ACF3E9C6B2AE68F-R230-02","status":"NotRun"},{"requirement":"REQ-85C61ACF3E9C6B2AE68F-R239-01","test":"TEST-85C61ACF3E9C6B2AE68F-R239-01","status":"NotRun"},{"requirement":"REQ-85C61ACF3E9C6B2AE68F-R240-01","test":"TEST-85C61ACF3E9C6B2AE68F-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/history/mod.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns private temporal ownership group for historical eligibility comparison only. One coverage role, no additional manager or provider interface.

## Does not own

No own archive discovery, replay, history retention, data absence inference, change feed or pagination.

## Responsibility and integration

```text
Qualified source coverage evidence + exact request
    ↓
history/coverage
    ↓
exact_commit. Incomplete proof stays unavailable.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-85C61ACF3E9C6B2AE68F-R230-01.** Coverage is a typed, independent owner-supplied prerequisite. Mere range containment, successful current Query or identical row bytes is insufficient. Never forward proof from different immutable lineage, mode, active/unsealed tail or policy generation.

**REQ-85C61ACF3E9C6B2AE68F-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-85C61ACF3E9C6B2AE68F-R230-01 (NotRun; verifies REQ-85C61ACF3E9C6B2AE68F-R230-01).** Construct candidate exact numeric containment with wrong source/missing proof and check no positive selection. Full valid owner witness and exact target matching proceed as inert evidence only.

**TEST-85C61ACF3E9C6B2AE68F-R230-02 (NotRun; verifies REQ-85C61ACF3E9C6B2AE68F-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [93-d1c-h1-archive-coverage.md](../../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [verification.contract.md](../../../samueldb-backup/src/verification.contract.md) · [retention.contract.md](../../../samueldb-mvcc/src/retention.contract.md) · [historical.contract.md](../../../samueldb-query/src/execution/historical.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-85C61ACF3E9C6B2AE68F-R239-01.** Consume original owner proofs; Backup inspect_b1(bytes,g,c) checks embedded footer self-consistency; separate owner compares B1Archive.footer() with expected footer, then compare_snapshot binds independent cut/members. Backup inspect_h1 requires BoundSnapshot.empty_state_checked, verifies complete linked chain and reservations. Recovery retained-genesis route is distinct. New archive semantic adapter must validate typed base and later full extent before selection. Footer or scan count never grants source retention; actual source pins/drain remain owner.

**TEST-85C61ACF3E9C6B2AE68F-R239-01 (NotRun; verifies REQ-85C61ACF3E9C6B2AE68F-R239-01).** Wrong B1, missing predecessor, damaged later member, unqualified nonempty base, mismatched reopened scope or unavailable pin: refuse no alternate source or absence.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../../samueldb-query/src/execution/historical.rs) · [crates/samueldb-backup/src/snapshot.rs](../../../samueldb-backup/src/snapshot.rs) · [crates/samueldb-wal/src/archive.rs](../../../samueldb-wal/src/archive.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-85C61ACF3E9C6B2AE68F-R240-01.** Alias first source to Recovery-owned future semantic point adapter behind proposed StorageApi port, selected static owner registration bound by Core. Keep original B1+H1 bytes/lease alive through typed exact point drain/final release. Backup detached proof and Recovery ArchiveTypedFixture are prerequisites only, not source enrollment.

**TEST-85C61ACF3E9C6B2AE68F-R240-01 (NotRun; verifies REQ-85C61ACF3E9C6B2AE68F-R240-01).** Fake source or archive fixture cannot qualify; source expiration/invalidation before transfer refuses, original owner remains counted until known drain.

Controlling proposal: [Temporal master](../../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
