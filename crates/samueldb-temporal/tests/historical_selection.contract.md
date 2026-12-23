---
document_id: "SDB-DOC-EE122835205752012A3A"
title: "Proposed Temporal phase-1 contract: tests/historical_selection.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/tests/historical_selection.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/tests/historical_selection.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/tests/historical_selection.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-EE122835205752012A3A-R230-01","REQ-EE122835205752012A3A-R230-02","REQ-EE122835205752012A3A-R239-01","REQ-EE122835205752012A3A-R240-01"]
test_ids: ["TEST-EE122835205752012A3A-R230-01","TEST-EE122835205752012A3A-R230-02","TEST-EE122835205752012A3A-R239-01","TEST-EE122835205752012A3A-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-EE122835205752012A3A-R230-01","test":"TEST-EE122835205752012A3A-R230-01","status":"NotRun"},{"requirement":"REQ-EE122835205752012A3A-R230-02","test":"TEST-EE122835205752012A3A-R230-02","status":"NotRun"},{"requirement":"REQ-EE122835205752012A3A-R239-01","test":"TEST-EE122835205752012A3A-R239-01","status":"NotRun"},{"requirement":"REQ-EE122835205752012A3A-R240-01","test":"TEST-EE122835205752012A3A-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — tests/historical_selection.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns distinct proposed Temporal orchestration integration acceptance harness, exercising only the Phase1 exact-commit candidate boundary and exact refusal semantics with injected source owner; full storage/replay/query tests remain in their existing crates.

## Does not own

Do not duplicate tests/integration/temporal_and_spatial_profiles, query execution/historical runtime qualification, backup/archive parser, or fake provider certification. No arbitrary fake fixtures presented as trusted owner evidence.

## Responsibility and integration

```text
Independently generated synthetic complete history/source/policy fixtures from approved Testkit + original request
    ↓
Temporal candidate boundary
    ↓
expected calls and output disclosure checks; actual qualified source adapter integration is separate gate.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-EE122835205752012A3A-R230-01.** Require one exact selected source/after-base target, same lineage, complete extent proof, exact commit (not later abort), current scoped authorization, no latest/nearest fallback. Observe no row disclosure/active DB on local success or refusal. Test checked resource/cancel and lease drain via supplied owner mechanism. Negative tests exercise wrong profile/lineage, missing/duplicate target, corrupt later extent, same data frontier later abort, stale rights, expired lease, incomplete/corrupt and erased history, exact u64 bounds. Build target/dependency closure remains unapproved; all cases NotRun.

**REQ-EE122835205752012A3A-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-EE122835205752012A3A-R230-01 (NotRun; verifies REQ-EE122835205752012A3A-R230-01).** Test fixture base5 → commit6 → abortA → commit7. Independent reference says 6 must include only through commit6; compare source A vs foreign source B same StoreID and values. Distinguish authorized missing history from nondisclosing permission refusal. Unknown/cancel before release returns no data and expected cleanup calls; no mutation/retry/alternate source. Actual owner test and exact count/status independently reviewed before D4.

**TEST-EE122835205752012A3A-R230-02 (NotRun; verifies REQ-EE122835205752012A3A-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [116-sdl-t1-historical-query-profile.md](../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [fixtures.contract.md](../../samueldb-testkit/src/fixtures.contract.md) · [historical.contract.md](../../samueldb-query/src/execution/historical.contract.md) · [temporal_and_spatial_profiles.contract.md](../../../tests/integration/temporal_and_spatial_profiles.contract.md) · [snapshot.contract.md](../../samueldb-mvcc/src/snapshot.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-EE122835205752012A3A-R239-01.** Future proof levels: A existing owner regressions, WAL full chain/nine digest KATs and Backup linked genesis structural host; B new Recovery archive semantic proof/full typed state incl nonempty/later receipts and exact selected F/E/H/policy/locator; C current Security+Query exact Commit typed release/nondisclosure/grant pin lifecycle. Actual Temporal owner acceptance NotRun. Query BASE fixture and retained-genesis route distinct controls. No mock provider accepted as live source.

**TEST-EE122835205752012A3A-R239-01 (NotRun; verifies REQ-EE122835205752012A3A-R239-01).** Future negative matrix: same store different footer/MediaTuple, stale rights/erase/incomplete owner, n0/base/maximum uncovered, structurally valid but semantically corrupt later units, same F later abort and allocation, insufficient grants/cancel each phase. No alternate source/data/receipt/writer. Positive typed oracle only after exact owner admission and observed release/drain.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../samueldb-query/src/execution/historical.rs) · [examples/backup_restore/src/main.rs](../../../examples/backup_restore/src/main.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-EE122835205752012A3A-R240-01.** Alias first end-to-end acceptance to actual owner-host proof matrix; no Temporal test target until distinct role. Separate archived structural, detached typed fixture, actual source and final current release evidence. Require independent exact key/fields oracle, hidden-vs-absent and deterministic revoke/cancel/retention/close vs transfer, known drain and original custody accounting.

**TEST-EE122835205752012A3A-R240-01 (NotRun; verifies REQ-EE122835205752012A3A-R240-01).** All proposed point tests NotRun. Fixture typed data is not actual current source. Confirm no output before shared gate, result-first once, revoke-first none, unknown cleanup fences. Preserve other future test inventory.

Controlling proposal: [Temporal master](../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
