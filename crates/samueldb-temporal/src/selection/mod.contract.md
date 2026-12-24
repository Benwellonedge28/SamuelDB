---
document_id: "SDB-DOC-0A546590A713C0DBA3CB"
title: "Proposed Temporal phase-1 contract: src/selection/mod.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/selection/mod.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/selection/mod.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/selection/mod.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-0A546590A713C0DBA3CB-R230-01","REQ-0A546590A713C0DBA3CB-R230-02","REQ-0A546590A713C0DBA3CB-R239-01","REQ-0A546590A713C0DBA3CB-R240-01"]
test_ids: ["TEST-0A546590A713C0DBA3CB-R230-01","TEST-0A546590A713C0DBA3CB-R230-02","TEST-0A546590A713C0DBA3CB-R239-01","TEST-0A546590A713C0DBA3CB-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-0A546590A713C0DBA3CB-R230-01","test":"TEST-0A546590A713C0DBA3CB-R230-01","status":"NotRun"},{"requirement":"REQ-0A546590A713C0DBA3CB-R230-02","test":"TEST-0A546590A713C0DBA3CB-R230-02","status":"NotRun"},{"requirement":"REQ-0A546590A713C0DBA3CB-R239-01","test":"TEST-0A546590A713C0DBA3CB-R239-01","status":"NotRun"},{"requirement":"REQ-0A546590A713C0DBA3CB-R240-01","test":"TEST-0A546590A713C0DBA3CB-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/selection/mod.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns internal orchestration boundary for exact CommitThrough selection. Route only explicit selected request to exact_commit and ensure no alternative module selects another cut.

## Does not own

Does not own target syntax, archive resolver, snapshot manager, storage engine or strategy for historical temporal axes.

## Responsibility and integration

```text
api/request
    ↓
exact selection dispatch
    ↓
backup/recovery resolver owner
    ↓
private evidence comparison. Source/rights/budget failures return without fallback.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-0A546590A713C0DBA3CB-R230-01.** The only proposed Phase1 outcome is an inert exact historical-selection intent/candidate; successful classification alone cannot serve data. BASE and TERMINAL selectors remain in authoritative existing designs; valid time, intervals and wall time separate later cells.

**REQ-0A546590A713C0DBA3CB-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-0A546590A713C0DBA3CB-R230-01 (NotRun; verifies REQ-0A546590A713C0DBA3CB-R230-01).** Inject unsupported selector/profile, absent resolver, cancellation and refused authorization independently. Observe no fallback invocation, storage open, pin transfer or returned row. Only exact approved resolver invocation can yield a candidate.

**TEST-0A546590A713C0DBA3CB-R230-02 (NotRun; verifies REQ-0A546590A713C0DBA3CB-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [116-sdl-t1-historical-query-profile.md](../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [point_in_time.contract.md](../../../samueldb-backup/src/point_in_time.contract.md) · [historical.contract.md](../../../samueldb-query/src/execution/historical.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-0A546590A713C0DBA3CB-R239-01.** Only exact CommitThrough after source/profile/current rights and after-base eligibility. Backup cut is inert, Recovery retained historical selector cannot take verified B1/H1. Missing archive semantic adapter returns unavailable, no Query or physical/nearest/latest fallback.

**TEST-0A546590A713C0DBA3CB-R239-01 (NotRun; verifies REQ-0A546590A713C0DBA3CB-R239-01).** Trace denied admission zero backend; eligible n exact single owner request, missing semantic owner zero Query. Later corrupt extent refuses before any disclosure.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../../samueldb-query/src/execution/historical.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-0A546590A713C0DBA3CB-R240-01.** Alias exact CommitThrough selection to existing Backup plus Recovery semantic source owner, no Temporal dispatch. Point historical profile only relation key/projection, never BASE, physical selector or Query T1 base fixture.

**TEST-0A546590A713C0DBA3CB-R240-01 (NotRun; verifies REQ-0A546590A713C0DBA3CB-R240-01).** Denied source rights zero lookup; eligible exact target one selected owner; semantic adapter absent zero query. No physical/latest fallback.

Controlling proposal: [Temporal master](../../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
